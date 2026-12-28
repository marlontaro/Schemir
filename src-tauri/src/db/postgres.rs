//! Lectura del esquema de una base PostgreSQL usando `tokio-postgres`.
//!
//! Lee los catálogos del sistema (`pg_catalog`): tablas con columnas (PK incluida),
//! vistas, funciones/procedimientos, claves foráneas, índices y restricciones CHECK.
//!
//! Conecta por TLS y, de serie, validando el certificado del servidor. Este
//! comentario decía hasta ahora que conectaba sin TLS «para el MVP»; eso dejó
//! de ser verdad cuando se añadió el conector, y un comentario que miente
//! sobre la seguridad es peor que no tener comentario, porque el que lo lee ya
//! no va a mirar el código.

use std::collections::BTreeMap;

use native_tls::TlsConnector;
use postgres_native_tls::MakeTlsConnector;
use schemir_core::{
    CheckConstraint, Column, ColumnKind, Computed, DataColumn, DataShape, DataTable, ForeignKey, Grant, Identity,
    Index, Routine, RoutineKind, Schema, Sequence, Table, Trigger, UserType, UserTypeKind, DATA_PAGE_ROWS,
    DATA_ROW_CAP,
};
use tokio_postgres::config::SslMode;
use tokio_postgres::{Client, Config};

use super::{ConnectionConfig, DbResult};

/// Arma los datos de conexión, aparte de abrirla.
///
/// Aparte a propósito: el modo SSL es una decisión que no se ve en ninguna
/// pantalla y que ya se quedó mal puesta una vez sin que nadie lo notara.
/// Separada, se puede comprobar en una prueba sin tener delante un servidor.
fn pg_config(cfg: &ConnectionConfig) -> Config {
    let mut config = Config::new();
    config.host(&cfg.host).port(cfg.port).dbname(&cfg.database).user(&cfg.user).password(&cfg.password);
    // El modo SSL, que hasta ahora no se fijaba en ninguna parte y se quedaba
    // en el valor por omisión de `tokio-postgres`: `Prefer`. Eso intenta cifrar
    // y, si el servidor contesta que no, SIGUE EN CLARO SIN DECIR NADA. O sea
    // que se podía pedir «valida el certificado» y acabar en una conexión sin
    // cifrar, sin certificado que validar y sin un solo aviso. La casilla
    // prometía una cosa y pasaba otra.
    //
    // El trato es el mismo que en MySQL, que es la política de la casa:
    // validando se exige cifrado y no hay vuelta atrás —si el servidor no
    // puede, el error lo dice y `tls_hint` explica qué tildar—; confiando en
    // cualquiera se acepta el retroceso a texto plano, que es lo que hace falta
    // para un PostgreSQL local recién instalado, donde `ssl = off` viene de
    // serie. Quien tilda esa casilla ya ha dicho que no le importa con quién
    // habla; quien no la tilda no debería acabar en claro por accidente.
    config.ssl_mode(if cfg.tls.trusts_anything() { SslMode::Prefer } else { SslMode::Require });
    config
}

/// Abre una conexión y lanza la tarea que maneja el protocolo.
async fn connect(cfg: &ConnectionConfig) -> DbResult<Client> {
    let config = pg_config(cfg);
    // El certificado del servidor. De serie se VALIDA, y con `ca_file` se valida
    // contra una CA propia: una base detrás de una CA interna no la valida el
    // almacén del sistema, y sin eso la única salida sería confiar a ciegas.
    let mut tb = TlsConnector::builder();
    if !cfg.ca_file.trim().is_empty() {
        let pem = std::fs::read(cfg.ca_file.trim()).map_err(|e| -> super::DbError {
            format!("no se pudo leer el certificado de CA «{}»: {e}", cfg.ca_file.trim()).into()
        })?;
        let ca = native_tls::Certificate::from_pem(&pem).map_err(|e| -> super::DbError {
            format!("el archivo «{}» no es un certificado PEM válido: {e}", cfg.ca_file.trim()).into()
        })?;
        tb.add_root_certificate(ca);
    }
    if cfg.tls.trusts_anything() {
        tb.danger_accept_invalid_certs(true);
    }
    let tls = tb.build()?;
    let (client, connection) = config.connect(MakeTlsConnector::new(tls)).await?;
    tokio::spawn(async move {
        let _ = connection.await;
    });
    Ok(client)
}

/// Prueba la conexión y devuelve la versión del servidor.
/// Lista las bases del servidor. En PostgreSQL hay que estar conectado a
/// ALGUNA base para poder preguntar, así que se usa la que haya escrita y, si no
/// hay ninguna, `postgres`, que existe en toda instalación.
pub async fn list_databases(cfg: &ConnectionConfig) -> DbResult<Vec<String>> {
    let base = if cfg.database.is_empty() { "postgres".to_string() } else { cfg.database.clone() };
    let client = connect(&ConnectionConfig { database: base, ..cfg.clone() }).await?;
    let filas = client
        .query(
            "SELECT datname FROM pg_database \
             WHERE datistemplate = false AND has_database_privilege(datname, 'CONNECT') \
             ORDER BY datname",
            &[],
        )
        .await?;
    Ok(filas.iter().map(|r| r.get::<_, String>("datname")).collect())
}

pub async fn test_connection(cfg: &ConnectionConfig) -> DbResult<String> {
    let client = connect(cfg).await?;
    let version: String = client.query_one("SELECT version()", &[]).await?.get(0);
    let tables: i64 = client
        .query_one(
            "SELECT count(*) FROM information_schema.tables \
             WHERE table_type = 'BASE TABLE' AND table_schema NOT IN ('pg_catalog','information_schema')",
            &[],
        )
        .await?
        .get(0);
    let short = version.split_whitespace().take(2).collect::<Vec<_>>().join(" ");
    Ok(format!("Conexión OK · {short} · {tables} tablas"))
}

// ─────────────────────────── Datos de las filas ─────────────────────────────

/// Un identificador entre comillas dobles. La comilla se escapa duplicandola.
fn quote_ident(ident: &str) -> String {
    format!("\"{}\"", ident.replace('"', "\"\""))
}

/// Un texto como literal SQL. La comilla se escapa duplicandola.
fn quote_literal(v: &str) -> String {
    format!("'{}'", v.replace('\'', "''"))
}

/// Las columnas de UNA tabla, con su tipo y si forman la clave primaria.
const DATA_COLS_SQL: &str = "\
SELECT a.attname AS column_name, format_type(a.atttypid, a.atttypmod) AS data_type,
       a.attnum AS ordinal,
       COALESCE(pk.ord, 0) AS pk_order
FROM pg_attribute a
JOIN pg_class c ON c.oid = a.attrelid
JOIN pg_namespace n ON n.oid = c.relnamespace
LEFT JOIN LATERAL (
  SELECT k.ord FROM pg_index i
  JOIN LATERAL unnest(i.indkey) WITH ORDINALITY AS k(attnum, ord) ON true
  WHERE i.indrelid = c.oid AND i.indisprimary AND k.attnum = a.attnum
) pk ON true
WHERE n.nspname = {ESQUEMA} AND c.relname = {TABLA}
  AND a.attnum > 0 AND NOT a.attisdropped
ORDER BY a.attnum";

/// Como entrecomillar cada tipo al escribir el INSERT.
fn postgres_kind(ty: &str) -> ColumnKind {
    let t = ty.to_lowercase();
    // Un array se lee como `{1,2,3}` y un `money` como `$12.34`. Ninguno de
    // los dos es un numero que se pueda escribir pelado en un INSERT: lo
    // numerico va sin comillas, y `VALUES ({1,2,3})` no es SQL, mientras que
    // `VALUES ($12.34)` es todavia peor porque `$12` es un PARAMETRO
    // posicional en PostgreSQL. Como texto si funcionan, porque PostgreSQL
    // acepta de vuelta la misma forma literal que acaba de devolver.
    //
    // `integer[]` entraba como numerico porque el nombre se partia tambien
    // por `[` y quedaba «integer». Se mira el corchete antes que nada.
    if t.contains('[') {
        return ColumnKind::Text;
    }
    let base = t.split('(').next().unwrap_or(&t).trim();
    match base {
        "boolean" | "bool" => ColumnKind::Bool,
        "bytea" => ColumnKind::Blob,
        "smallint" | "integer" | "bigint" | "int2" | "int4" | "int8" | "numeric" | "decimal" | "real"
        | "double precision" | "float4" | "float8" => ColumnKind::Numeric,
        _ => ColumnKind::Text,
    }
}

/// Como pedirle a PostgreSQL esa columna YA convertida a texto.
///
/// Igual que en SQL Server, la conversion la hace el motor. Aqui el motivo no
/// es que el driver no sepa decodificar, sino que son DECENAS de tipos —uno
/// por cada `Type` de tokio-postgres, mas los array y los definidos por el
/// usuario— y cualquiera que faltara se leeria mal o abortaria la lectura.
/// Pidiendo texto, el lector no tiene que conocer ningun tipo.
///
/// El `bytea` es la excepcion: `::text` lo daria como `\x4142`, y el
/// comparador guarda el hexadecimal PELADO porque el prefijo lo pone despues
/// el generador segun el motor. De ahi el `encode`.
fn data_cast(col: &str, ty: &str) -> String {
    let q = quote_ident(col);
    let base = ty.to_lowercase();
    if base.starts_with("bytea") {
        format!("upper(encode({q}, 'hex')) AS {q}")
    } else {
        format!("{q}::text AS {q}")
    }
}

/// El SELECT que trae la tabla entera como texto.
fn data_select(schema: &str, table: &str, cols: &[(String, String)]) -> String {
    let lista = cols.iter().map(|(n, t)| data_cast(n, t)).collect::<Vec<_>>().join(", ");
    format!("SELECT {lista} FROM {}.{}", quote_ident(schema), quote_ident(table))
}

/// Lee las filas de una tabla para compararlas.
/// La forma de la tabla —columnas, clases y clave— y los tipos que necesita el
/// `SELECT` para convertir cada valor a texto.
///
/// Estaba dentro de `read_table_data`, que la usaba y seguía. Ahora hace falta
/// por separado: para decidir por qué camino va la comparación hay que conocer la
/// forma ANTES de leer filas, y para recorrerla por páginas hace falta otra vez.
async fn lee_la_forma(
    client: &Client,
    esquema: &str,
    tabla: &str,
    qualified: &str,
) -> DbResult<(DataShape, Vec<(String, String)>)> {
    let meta_sql =
        DATA_COLS_SQL.replace("{ESQUEMA}", &quote_literal(esquema)).replace("{TABLA}", &quote_literal(tabla));
    let meta = client.query(meta_sql.as_str(), &[]).await?;
    if meta.is_empty() {
        return Err(format!("La tabla «{qualified}» no existe o no tiene columnas.").into());
    }

    let mut columns = Vec::with_capacity(meta.len());
    let mut tipos: Vec<(String, String)> = Vec::with_capacity(meta.len());
    let mut pk_order: Vec<(i64, String)> = Vec::new();
    for r in &meta {
        let nombre: String = r.get("column_name");
        let ty: String = r.get("data_type");
        columns.push(DataColumn { name: nombre.clone(), kind: postgres_kind(&ty) });
        let ord: i64 = r.get::<_, Option<i64>>("pk_order").unwrap_or(0);
        if ord > 0 {
            pk_order.push((ord, nombre.clone()));
        }
        tipos.push((nombre, ty));
    }
    pk_order.sort();
    let pk: Vec<String> = pk_order.into_iter().map(|(_, n)| n).collect();
    Ok((DataShape { table: qualified.to_string(), columns, pk }, tipos))
}

/// El corte de la página, escrito como lo entiende el motor.
///
/// El valor llega como TEXTO —es lo que devolvió la página anterior— y aquí se
/// escribe como literal **sin decir de qué tipo es**: `WHERE t."id" > '1500000'`.
/// PostgreSQL ve un literal sin tipo y lo convierte al de la columna, y lo
/// importante es que al convertir el LITERAL —y no la columna— el índice sigue
/// sirviendo. El `EXPLAIN` lo confirma: `Index Cond: (id > 1500000)`.
///
/// La excepción es `bytea`, y no es un capricho: su texto es el hexadecimal que
/// escribió `upper(encode(…))`, así que un literal suelto se leería como bytes
/// de una cadena y no como esos bytes. `decode(…, 'hex')` lo deshace.
fn pk_cut(col_ty: &str, valor: &str) -> String {
    if col_ty.to_lowercase().starts_with("bytea") {
        format!("decode({}, 'hex')", quote_literal(valor))
    } else {
        quote_literal(valor)
    }
}

/// Una página de filas, a partir de la última clave leída.
///
/// **Se ordena por la columna, no por su texto, y eso costó una medición.** La
/// primera versión ordenaba por `id::text` para no tener que acertar con el tipo
/// del literal. Funcionaba —las cuentas salían exactas contra tres millones de
/// filas— pero un `ORDER BY id::text` NO PUEDE usar el índice de la clave: el
/// `EXPLAIN` enseñaba un `Sort` sobre un recorrido completo de la tabla, 350 ms,
/// y eso una vez por página. Ordenando por la columna son 8 ms. Cuarenta veces,
/// y el coste deja de crecer con filas × páginas.
///
/// **Por qué la columna va CALIFICADA con un alias de tabla.** Aquí estaba la
/// trampa. La lista del `SELECT` devuelve `"id"::text AS "id"`, así que la
/// columna de SALIDA se llama igual que la de la tabla; y un `ORDER BY "id"` sin
/// calificar PostgreSQL lo resuelve contra la salida, o sea contra el texto. El
/// plan lo delataba —`Sort Key: ((id)::text)`— aunque el SQL dijera `ORDER BY
/// "id"`. Con `FROM … AS t` y `t."id"` no hay ambigüedad posible.
///
/// **Y por qué ya no hace falta forzar una intercalación binaria.** Antes se
/// forzaba para que el orden fuera TOTAL: con una que ignore mayúsculas, `'a'` y
/// `'A'` empatan, y un empate en el corte entre dos páginas se salta o repite una
/// fila. Pero eso era resolver un problema que la clave primaria ya resuelve: una
/// clave única compara con la intercalación de SU columna, así que dos filas
/// distintas se diferencian en alguna columna de la clave bajo esa misma
/// intercalación. Ordenar por la clave con su propia intercalación es, por
/// definición, un orden total. Se vio en MySQL, que no deja ni insertar la
/// pareja: ese empate no existe donde importa. Y forzar la binaria era justo lo
/// que rompía el índice.
///
/// Se escribe como cadena de `OR` y no como `(a, b) > (x, y)` aunque PostgreSQL
/// la tenga: SQL Server no, y tener una sola forma en los cuatro vale más.
fn page_select(
    schema: &str,
    table: &str,
    cols: &[(String, String)],
    pk: &[String],
    after: Option<&[Option<String>]>,
    limit: i64,
) -> String {
    let lista = cols.iter().map(|(n, t)| data_cast(n, t)).collect::<Vec<_>>().join(", ");
    let tipo_de = |nombre: &str| {
        cols.iter().find(|(n, _)| n == nombre).map(|(_, t)| t.clone()).unwrap_or_else(|| "text".to_string())
    };
    let cols_pk: Vec<String> = pk.iter().map(|n| format!("t.{}", quote_ident(n))).collect();

    let mut sql = format!("SELECT {lista} FROM {}.{} AS t", quote_ident(schema), quote_ident(table));
    if let Some(ultima) = after {
        let mut ramas: Vec<String> = Vec::with_capacity(cols_pk.len());
        for i in 0..cols_pk.len() {
            let mut partes: Vec<String> = Vec::with_capacity(i + 1);
            // Las columnas de una clave primaria son NOT NULL por definición, así
            // que aquí nunca hay un NULL que escribir; el `unwrap_or` es para no
            // reventar si algún día lo hubiera, no porque se espere.
            for j in 0..i {
                let v = pk_cut(&tipo_de(&pk[j]), ultima.get(j).and_then(|x| x.as_deref()).unwrap_or(""));
                partes.push(format!("{} = {}", cols_pk[j], v));
            }
            let v = pk_cut(&tipo_de(&pk[i]), ultima.get(i).and_then(|x| x.as_deref()).unwrap_or(""));
            partes.push(format!("{} > {}", cols_pk[i], v));
            ramas.push(format!("({})", partes.join(" AND ")));
        }
        sql.push_str(&format!(" WHERE {}", ramas.join(" OR ")));
    }
    sql.push_str(&format!(" ORDER BY {} LIMIT {limit}", cols_pk.join(", ")));
    sql
}

/// La forma de una tabla de datos y cuántas filas tiene, sin leer ninguna.
///
/// Se pregunta ANTES de leer para poder decidir por qué camino va la
/// comparación, y para poder decir que no se puede comparar —sin clave primaria,
/// por ejemplo— sin haber leído un millón de filas para nada.
pub async fn read_table_shape(cfg: &ConnectionConfig, qualified: &str) -> DbResult<(DataShape, i64)> {
    let (esquema, tabla) = match qualified.split_once('.') {
        Some((e, t)) => (e.to_string(), t.to_string()),
        None => ("public".to_string(), qualified.to_string()),
    };
    let client = connect(cfg).await?;
    let (forma, _tipos) = lee_la_forma(&client, &esquema, &tabla, qualified).await?;
    let cuenta = client
        .query_one(format!("SELECT COUNT(*) AS n FROM {}.{}", quote_ident(&esquema), quote_ident(&tabla)).as_str(), &[])
        .await?;
    Ok((forma, cuenta.get::<_, i64>("n")))
}

/// Recorre TODAS las filas de una tabla, página a página, sin tenerlas a la vez.
///
/// La conexión y la configuración de sesión se hacen UNA vez y valen para todas
/// las páginas: `datestyle` y `extra_float_digits` son de sesión, así que
/// reconectar por página daría textos distintos en la misma tabla.
pub async fn for_each_row(
    cfg: &ConnectionConfig,
    qualified: &str,
    mut f: impl FnMut(&[Option<String>]),
) -> DbResult<DataShape> {
    let (esquema, tabla) = match qualified.split_once('.') {
        Some((e, t)) => (e.to_string(), t.to_string()),
        None => ("public".to_string(), qualified.to_string()),
    };
    let client = connect(cfg).await?;
    client.batch_execute("SET datestyle = 'ISO, YMD'; SET extra_float_digits = 3;").await?;
    let (forma, tipos) = lee_la_forma(&client, &esquema, &tabla, qualified).await?;
    if forma.pk.is_empty() {
        return Ok(forma);
    }

    // Índices de la clave dentro de la fila que se devuelve, para saber por dónde
    // seguir en la página siguiente.
    let pk_idx: Vec<usize> = forma.pk.iter().filter_map(|n| tipos.iter().position(|(c, _)| c == n)).collect();

    let mut ultima: Option<Vec<Option<String>>> = None;
    loop {
        let sql = page_select(&esquema, &tabla, &tipos, &forma.pk, ultima.as_deref(), DATA_PAGE_ROWS);
        let filas = client.query(sql.as_str(), &[]).await?;
        if filas.is_empty() {
            break;
        }
        let cuantas = filas.len();
        // Con qué cursor se pidió esta página, para saber luego si ha avanzado.
        let anterior = ultima.take();
        for r in &filas {
            let fila: Vec<Option<String>> = (0..tipos.len()).map(|i| r.get::<_, Option<String>>(i)).collect();
            ultima = Some(pk_idx.iter().map(|&i| fila.get(i).cloned().flatten()).collect());
            f(&fila);
        }
        // Una página corta es la última: pedir otra solo para que venga vacía es
        // una consulta de más por cada tabla.
        // Antes de pedir otra: que el cursor se haya movido. Si no, la siguiente
        // consulta sería idéntica a esta y no habría forma de salir.
        super::cursor_atascado(&anterior, &ultima, qualified)?;
        if (cuantas as i64) < DATA_PAGE_ROWS {
            break;
        }
    }
    Ok(forma)
}

pub async fn read_table_data(cfg: &ConnectionConfig, qualified: &str) -> DbResult<DataTable> {
    let (esquema, tabla) = match qualified.split_once('.') {
        Some((e, t)) => (e.to_string(), t.to_string()),
        None => ("public".to_string(), qualified.to_string()),
    };
    let client = connect(cfg).await?;

    // Que el texto de las fechas y de los float no dependa de como este
    // configurado el servidor. Sin esto, un servidor con `datestyle = 'SQL,
    // DMY'` daria `15/01/2024` y otro `2024-01-15`, y comparar dos bases
    // diria que todas las fechas son distintas. `extra_float_digits = 3`
    // pide todos los digitos, que es lo que evita discrepar por el ultimo.
    client.batch_execute("SET datestyle = 'ISO, YMD'; SET extra_float_digits = 3;").await?;

    let (forma, tipos) = lee_la_forma(&client, &esquema, &tabla, qualified).await?;
    let (columns, pk) = (forma.columns.clone(), forma.pk.clone());

    // Demasiado grande: no se compara, que seria parcial y peligroso.
    let cuenta = client
        .query_one(format!("SELECT COUNT(*) AS n FROM {}.{}", quote_ident(&esquema), quote_ident(&tabla)).as_str(), &[])
        .await?;
    let n: i64 = cuenta.get("n");
    if n > DATA_ROW_CAP {
        return Ok(DataTable::too_big(qualified, columns, pk));
    }

    let filas = client.query(data_select(&esquema, &tabla, &tipos).as_str(), &[]).await?;
    let rows: Vec<Vec<Option<String>>> =
        filas.iter().map(|r| (0..tipos.len()).map(|i| r.get::<_, Option<String>>(i)).collect()).collect();

    Ok(DataTable { table: qualified.to_string(), columns, pk, rows, truncated: false })
}

/// Las secuencias.
///
/// De `pg_sequences` y no de `pg_class`: la vista trae ya el inicio, el salto y
/// los limites, que en `pg_class` estan repartidos. Existe desde la 10; antes de
/// eso se leen una a una, que es como habia que hacerlo entonces.
///
/// `last_value` NO se lee. Es por donde va, no lo que la secuencia ES, y
/// compararlo diria que dos bases identicas son distintas en cuanto alguien
/// inserte una fila en una de ellas.
const SEQ_SQL: &str = "\
SELECT schemaname AS schema_name, sequencename AS seq_name, data_type::text AS data_type,
       start_value::text AS start_value, increment_by::text AS increment_by,
       min_value::text AS min_value, max_value::text AS max_value,
       cycle AS cycle, cache_size::text AS cache_size
FROM pg_sequences
WHERE schemaname NOT IN ('pg_catalog','information_schema')
ORDER BY schemaname, sequencename";

/// Las secuencias antes de la 10, que es donde no hay `pg_sequences`.
///
/// Alli una secuencia se consulta como si fuera una tabla de una fila, asi que
/// hay que saber primero cuales hay. Las dos consultas van en DOS viajes y no en
/// uno por secuencia: el `UNION ALL` las junta todas. Una base vieja con
/// doscientas secuencias no merece doscientas idas y venidas.
///
/// En aquellas versiones toda secuencia era `bigint` —el tipo se puede elegir
/// desde la 10—, asi que ahi va fijo y no inventado.
/// Una fila a `Sequence`. Los dos caminos —la vista de la 10 y la lectura a mano
/// de antes— dan las MISMAS columnas con los mismos nombres a proposito, para
/// que de aqui en adelante den exactamente lo mismo y nada tenga que preguntar
/// por donde vino.
fn fila_a_secuencia(r: &tokio_postgres::Row) -> Sequence {
    Sequence {
        schema: r.get("schema_name"),
        name: r.get("seq_name"),
        data_type: r.get("data_type"),
        start: r.get("start_value"),
        increment: r.get("increment_by"),
        min_value: r.get("min_value"),
        max_value: r.get("max_value"),
        cycle: r.get("cycle"),
        cache: r.get("cache_size"),
    }
}

async fn read_sequences_pre_10(client: &Client) -> DbResult<Vec<Sequence>> {
    const LISTA: &str = "\
SELECT n.nspname AS schema_name, c.relname AS seq_name
FROM pg_class c
JOIN pg_namespace n ON n.oid = c.relnamespace
WHERE c.relkind = 'S' AND n.nspname NOT IN ('pg_catalog','information_schema')
ORDER BY n.nspname, c.relname";

    let lista = client.query(LISTA, &[]).await?;
    if lista.is_empty() {
        return Ok(Vec::new());
    }
    let trozos: Vec<String> = lista
        .iter()
        .map(|r| {
            let (e, n): (String, String) = (r.get("schema_name"), r.get("seq_name"));
            format!(
                "SELECT {} AS schema_name, {} AS seq_name, 'bigint'::text AS data_type,
       start_value::text AS start_value, increment_by::text AS increment_by,
       min_value::text AS min_value, max_value::text AS max_value,
       is_cycled AS cycle, cache_value::text AS cache_size
FROM {}.{}",
                quote_literal(&e),
                quote_literal(&n),
                quote_ident(&e),
                quote_ident(&n)
            )
        })
        .collect();
    let rows = client.query(&trozos.join("\nUNION ALL\n"), &[]).await?;
    Ok(rows.iter().map(fila_a_secuencia).collect())
}

async fn read_sequences(client: &Client, version: i32) -> DbResult<Vec<Sequence>> {
    if version < 100000 {
        return read_sequences_pre_10(client).await;
    }
    let rows = client.query(SEQ_SQL, &[]).await?;
    Ok(rows.iter().map(fila_a_secuencia).collect())
}

/// Los tipos que creo alguien: dominios y enumeraciones.
///
/// Los compuestos tambien salen, pero marcados y sin cuerpo: su DDL no cabe en
/// estos campos. Se leen igualmente para poder DECIR que existen, que es mas
/// honesto que callarlos y dejar que el script falle al crear una columna de un
/// tipo que el destino no tiene.
///
/// Los de las tablas quedan fuera: PostgreSQL le crea a cada tabla un tipo
/// compuesto con su mismo nombre, y listarlos pondria una entrada «Tipo» por
/// cada tabla del esquema. De ahi el `relkind` del filtro.
const UTYPE_SQL: &str = "\
SELECT n.nspname AS schema_name, t.typname AS type_name, t.typtype::text AS kind,
       CASE WHEN t.typtype = 'd' THEN format_type(t.typbasetype, t.typtypmod) ELSE '' END AS base_type,
       CASE WHEN t.typtype = 'd' THEN NOT t.typnotnull ELSE NULL END AS is_nullable,
       (SELECT pg_get_constraintdef(c.oid) FROM pg_constraint c
         WHERE c.contypid = t.oid AND c.contype = 'c' LIMIT 1) AS check_def,
       t.typdefault AS default_value,
       (SELECT array_agg(e.enumlabel::text ORDER BY e.enumsortorder)
          FROM pg_enum e WHERE e.enumtypid = t.oid) AS enum_values
FROM pg_type t
JOIN pg_namespace n ON n.oid = t.typnamespace
LEFT JOIN pg_class c ON c.oid = t.typrelid
WHERE n.nspname NOT IN ('pg_catalog','information_schema')
  AND t.typtype IN ('d','e','c')
  AND (c.oid IS NULL OR c.relkind = 'c')
  -- El tipo que PostgreSQL crea para cada array (`_pedido`) no es de nadie.
  AND t.typcategory <> 'A'
ORDER BY n.nspname, t.typname";

async fn read_user_types(client: &Client) -> DbResult<Vec<UserType>> {
    let rows = client.query(UTYPE_SQL, &[]).await?;
    Ok(rows
        .iter()
        .map(|r| {
            let k: String = r.get("kind");
            let valores: Option<Vec<String>> = r.get("enum_values");
            UserType {
                schema: r.get("schema_name"),
                name: r.get("type_name"),
                kind: match k.as_str() {
                    "d" => UserTypeKind::Domain,
                    "e" => UserTypeKind::Enum,
                    _ => UserTypeKind::Composite,
                },
                base_type: r.get("base_type"),
                is_nullable: r.get("is_nullable"),
                check: r.get("check_def"),
                default_value: r.get("default_value"),
                values: valores.unwrap_or_default(),
            }
        })
        .collect())
}

/// Los permisos de las tablas, vistas y secuencias del esquema.
///
/// De `information_schema.role_table_grants` y no de `table_privileges`: la
/// primera trae tambien el permiso cuyo dueño no es quien consulta, que es
/// justo el caso que interesa cuando se compara una base ajena.
///
/// Los del propio dueño del objeto quedan fuera: PostgreSQL se los da solos al
/// crearlo, no los puso nadie, y listarlos pondria siete lineas por tabla que
/// en el destino van a estar igual de todos modos.
const GRANT_SQL: &str = "\
SELECT g.grantee AS grantee, g.privilege_type AS privilege,
       g.table_schema || '.' || g.table_name AS object_name,
       'table' AS object_type,
       (g.is_grantable = 'YES') AS with_grant
FROM information_schema.role_table_grants g
JOIN pg_class c ON c.relname = g.table_name
JOIN pg_namespace n ON n.oid = c.relnamespace AND n.nspname = g.table_schema
WHERE g.table_schema NOT IN ('pg_catalog','information_schema')
  AND g.grantee <> 'PUBLIC'
  AND g.grantee <> pg_get_userbyid(c.relowner)
ORDER BY g.grantee, g.table_schema, g.table_name, g.privilege_type";

async fn read_grants(client: &Client) -> DbResult<Vec<Grant>> {
    let rows = match client.query(GRANT_SQL, &[]).await {
        Ok(r) => r,
        // Sin permiso para leer el catalogo de permisos, la lista queda vacia.
        // Plantarse aqui dejaria sin comparar una base entera por algo que el
        // usuario ni siquiera pidio mirar.
        Err(_) => return Ok(Vec::new()),
    };
    Ok(rows
        .iter()
        .map(|r| Grant {
            grantee: r.get("grantee"),
            privilege: r.get("privilege"),
            object: r.get("object_name"),
            object_type: r.get("object_type"),
            with_grant: r.get("with_grant"),
        })
        .collect())
}

/// Version del servidor como numero, igual que `server_version_num`: la 9.6.24
/// es 90624 y la 17.2 es 170002.
///
/// Se pregunta UNA vez por lectura y se pasa a quien la necesita, en vez de que
/// cada consulta lo averigue por su cuenta. Tres de ellas piden columnas del
/// catalogo que no existen en todas las versiones, y una columna que no existe
/// no es un valor vacio: es un error de sintaxis que tumba la consulta ENTERA.
/// Contra un 9.6 eso no dejaba sin identidades, dejaba sin tablas.
///
/// `current_setting` existe desde la 8.2, asi que esta pregunta no necesita a su
/// vez saber la version.
async fn server_version_num(client: &Client) -> DbResult<i32> {
    let row = client.query_one("SELECT current_setting('server_version_num')::int AS v", &[]).await?;
    Ok(row.get("v"))
}

/// Lee el esquema completo.
pub async fn read_schema(cfg: &ConnectionConfig) -> DbResult<Schema> {
    let client = connect(cfg).await?;
    let version = server_version_num(&client).await?;
    let tables = read_tables(&client, version).await?;
    let (views, procedures, functions) = read_routines(&client, version).await?;
    let foreign_keys = read_foreign_keys(&client).await?;
    let indexes = read_indexes(&client).await?;
    let checks = read_checks(&client).await?;
    let triggers = read_triggers(&client).await?;
    let sequences = read_sequences(&client, version).await?;
    let user_types = read_user_types(&client).await?;
    let grants = read_grants(&client).await?;
    Ok(Schema {
        engine_label: format!("PostgreSQL · {}", cfg.database),
        tables,
        views,
        procedures,
        functions,
        foreign_keys,
        indexes,
        checks,
        triggers,
        sequences,
        user_types,
        grants,
    })
}

/// Ejecuta el script contra la base. Postgres corre un lote multi-sentencia como
/// una sola transacción implícita, así que un error revierte todo.
pub async fn apply_script(cfg: &ConnectionConfig, script: &str) -> DbResult<String> {
    let client = connect(cfg).await?;
    client.batch_execute(script).await?;
    Ok("Cambios aplicados a PostgreSQL.".to_string())
}

/// Las columnas, con las dos marcas que dependen de la version.
///
/// `attidentity` aparece en la 10 —que es cuando PostgreSQL estrena las columnas
/// de identidad— y `attgenerated` en la 12, con las columnas generadas. Pedirlas
/// a un servidor mas viejo no devuelve vacio: es «column a.attidentity does not
/// exist», y se lleva por delante la lectura de TODAS las tablas.
///
/// Devolver cadena vacia en esos casos no esconde nada, y conviene decirlo
/// porque parece lo contrario: antes de la 10 una columna de identidad no
/// existe, asi que no hay nada que perder. Lo que en un 9.6 hace de
/// autoincremento es un `serial`, que es un `DEFAULT nextval(...)` y se lee por
/// el camino normal, igual que en la 17.
fn tables_sql(version: i32) -> String {
    let identidad = if version >= 100000 { "a.attidentity::text" } else { "''::text" };
    let generada = if version >= 120000 { "a.attgenerated::text" } else { "''::text" };
    format!(
        "\
SELECT
    n.nspname AS schema_name,
    c.relname AS table_name,
    a.attname AS column_name,
    format_type(a.atttypid, a.atttypmod) AS data_type,
    (NOT a.attnotnull) AS is_nullable,
    pg_get_expr(d.adbin, d.adrelid) AS default_value,
    a.attnum::int AS ordinal,
    COALESCE(pk.is_pk, false) AS is_primary_key,
    {identidad} AS identity_kind,
    {generada} AS generated_kind
FROM pg_class c
JOIN pg_namespace n ON n.oid = c.relnamespace
JOIN pg_attribute a ON a.attrelid = c.oid
LEFT JOIN pg_attrdef d ON d.adrelid = c.oid AND d.adnum = a.attnum
LEFT JOIN (
    SELECT i.indrelid, a2.attnum, true AS is_pk
    FROM pg_index i
    JOIN pg_attribute a2 ON a2.attrelid = i.indrelid AND a2.attnum = ANY (i.indkey)
    WHERE i.indisprimary
) pk ON pk.indrelid = c.oid AND pk.attnum = a.attnum
WHERE c.relkind = 'r' AND a.attnum > 0 AND NOT a.attisdropped
  AND n.nspname NOT IN ('pg_catalog','information_schema')
ORDER BY n.nspname, c.relname, a.attnum"
    )
}

/// ¿Este valor por defecto es el `nextval(...)` de una columna `serial`?
fn is_nextval(default: &str) -> bool {
    default.trim_start().to_ascii_lowercase().starts_with("nextval(")
}

async fn read_tables(client: &Client, version: i32) -> DbResult<Vec<Table>> {
    let rows = client.query(&tables_sql(version), &[]).await?;
    let mut order: Vec<String> = Vec::new();
    let mut map: BTreeMap<String, Table> = BTreeMap::new();

    for row in &rows {
        let schema: String = row.get("schema_name");
        let table: String = row.get("table_name");
        let key = format!("{schema}.{table}");
        if !map.contains_key(&key) {
            order.push(key.clone());
            map.insert(
                key.clone(),
                Table { schema: schema.clone(), name: table.clone(), columns: Vec::new(), pk_name: None },
            );
        }
        if let Some(t) = map.get_mut(&key) {
            // PostgreSQL marca la identidad en `attidentity`: 'a' = GENERATED
            // ALWAYS (no se puede escribir a mano), 'd' = GENERATED BY DEFAULT,
            // '' = ninguna. El inicio y el incremento no están ahí (viven en la
            // secuencia, que este modelo todavía no lee), así que van en 1.
            let identity_kind: String = row.get("identity_kind");
            let default_value: Option<String> = row.get("default_value");
            // Una columna `serial` NO es una columna de identidad: es un
            // `DEFAULT nextval(...)` apuntando a una secuencia aparte. Como las
            // secuencias no se leen, el script copiaba ese DEFAULT y fallaba en
            // el destino; traducirla a identidad deja una columna que se
            // autogenera de verdad y sin secuencia suelta que crear.
            // Una columna generada guarda su expresion en el MISMO sitio que
            // un valor por defecto, `pg_attrdef`: lo que las distingue es
            // `attgenerated`, que trae 's' cuando lo es. Sin mirarlo, la
            // expresion saldria como un DEFAULT y el destino la rechazaria.
            //
            // PostgreSQL solo sabe hacerlas guardadas, de ahi el `true` fijo.
            let generado: String = row.get("generated_kind");
            let computed = (!generado.trim().is_empty())
                .then(|| Computed { expression: default_value.clone().unwrap_or_default(), persisted: true });
            let default_value = if computed.is_some() { None } else { default_value };

            let (identity, default_value) = match identity_kind.as_str() {
                "a" => (Some(Identity { seed: 1, increment: 1, always: true }), None),
                "d" => (Some(Identity::simple()), None),
                _ if default_value.as_deref().is_some_and(is_nextval) => (Some(Identity::simple()), None),
                _ => (None, default_value),
            };
            t.columns.push(Column {
                name: row.get("column_name"),
                data_type: row.get("data_type"),
                is_nullable: row.get("is_nullable"),
                default_value,
                ordinal: row.get("ordinal"),
                is_primary_key: row.get("is_primary_key"),
                identity,
                computed,
            });
        }
    }

    // Nombre de la restricción de PK de cada tabla (hace falta para poder
    // emitir el DROP CONSTRAINT cuando la clave primaria cambia).
    for row in &client.query(PK_NAME_SQL, &[]).await? {
        let key = format!("{}.{}", row.get::<_, String>("schema_name"), row.get::<_, String>("table_name"));
        if let Some(t) = map.get_mut(&key) {
            t.pk_name = Some(row.get("pk_name"));
        }
    }

    Ok(order.into_iter().filter_map(|k| map.remove(&k)).collect())
}

const PK_NAME_SQL: &str = "\
SELECT ns.nspname AS schema_name, cl.relname AS table_name, con.conname AS pk_name
FROM pg_constraint con
JOIN pg_class cl ON cl.oid = con.conrelid
JOIN pg_namespace ns ON ns.oid = cl.relnamespace
WHERE con.contype = 'p' AND ns.nspname NOT IN ('pg_catalog','information_schema')";

const VIEWS_SQL: &str = "\
SELECT schemaname AS schema_name, viewname AS view_name, definition
FROM pg_views
WHERE schemaname NOT IN ('pg_catalog','information_schema')
ORDER BY schemaname, viewname";

/// Funciones y procedimientos, con el mismo cuidado por la version.
///
/// `prokind` llega en la 11, que es cuando PostgreSQL estrena los
/// PROCEDIMIENTOS; hasta entonces todo era funcion y habia dos banderas,
/// `proisagg` y `proiswindow`, para apartar las de agregado y las de ventana.
/// Asi que en un servidor anterior se pide `'f'` fijo y se filtra con las
/// banderas: no es una aproximacion, es que alli de verdad no hay otra cosa.
fn routines_sql(version: i32) -> String {
    let (clase, filtro) = if version >= 110000 {
        ("p.prokind::text", "p.prokind IN ('f','p')")
    } else {
        ("'f'::text", "NOT p.proisagg AND NOT p.proiswindow")
    };
    format!(
        "\
SELECT n.nspname AS schema_name, p.proname AS name, {clase} AS kind,
       pg_get_functiondef(p.oid) AS definition
FROM pg_proc p
JOIN pg_namespace n ON n.oid = p.pronamespace
WHERE n.nspname NOT IN ('pg_catalog','information_schema')
  AND {filtro}
ORDER BY n.nspname, p.proname"
    )
}

async fn read_routines(client: &Client, version: i32) -> DbResult<(Vec<Routine>, Vec<Routine>, Vec<Routine>)> {
    let mut views = Vec::new();
    for row in &client.query(VIEWS_SQL, &[]).await? {
        let schema: String = row.get("schema_name");
        let name: String = row.get("view_name");
        let def: String = row.get("definition");
        let definition = format!("CREATE OR REPLACE VIEW \"{schema}\".\"{name}\" AS {def}");
        // PostgreSQL guarda las vistas ya resueltas y no deja quitar una columna
        // que una vista usa, así que no hay metadatos viejos que refrescar.
        views.push(Routine { schema, name, kind: RoutineKind::View, definition, references: vec![] });
    }

    let mut procedures = Vec::new();
    let mut functions = Vec::new();
    for row in &client.query(&routines_sql(version), &[]).await? {
        let schema: String = row.get("schema_name");
        let name: String = row.get("name");
        let kind: String = row.get("kind");
        let definition: String = row.get("definition");
        if kind == "p" {
            procedures.push(Routine { schema, name, kind: RoutineKind::Procedure, definition, references: vec![] });
        } else {
            functions.push(Routine { schema, name, kind: RoutineKind::ScalarFunction, definition, references: vec![] });
        }
    }

    Ok((views, procedures, functions))
}

const FK_SQL: &str = "\
SELECT con.conname AS fk_name,
       ns.nspname  AS from_schema, cl.relname  AS from_table, att.attname  AS from_col,
       fns.nspname AS to_schema,  fcl.relname AS to_table,  fatt.attname AS to_col
FROM pg_constraint con
JOIN pg_class cl ON cl.oid = con.conrelid
JOIN pg_namespace ns ON ns.oid = cl.relnamespace
JOIN pg_class fcl ON fcl.oid = con.confrelid
JOIN pg_namespace fns ON fns.oid = fcl.relnamespace
JOIN LATERAL unnest(con.conkey) WITH ORDINALITY AS k(attnum, ord) ON true
JOIN pg_attribute att  ON att.attrelid = con.conrelid  AND att.attnum = k.attnum
JOIN pg_attribute fatt ON fatt.attrelid = con.confrelid AND fatt.attnum = con.confkey[k.ord]
WHERE con.contype = 'f' AND ns.nspname NOT IN ('pg_catalog','information_schema')
ORDER BY con.conname, k.ord";

async fn read_foreign_keys(client: &Client) -> DbResult<Vec<ForeignKey>> {
    let rows = client.query(FK_SQL, &[]).await?;
    let mut order: Vec<String> = Vec::new();
    let mut map: BTreeMap<String, ForeignKey> = BTreeMap::new();
    for row in &rows {
        let name: String = row.get("fk_name");
        let from_table = format!("{}.{}", row.get::<_, String>("from_schema"), row.get::<_, String>("from_table"));
        let to_table = format!("{}.{}", row.get::<_, String>("to_schema"), row.get::<_, String>("to_table"));
        if !map.contains_key(&name) {
            order.push(name.clone());
            // PostgreSQL deriva el nombre automático de la tabla y las columnas
            // (`pedidos_idcliente_fkey`), igual en las dos bases, así que el nombre
            // sirve para emparejar y no hace falta marcar nada.
            map.insert(
                name.clone(),
                ForeignKey {
                    name: name.clone(),
                    system_named: false,
                    from_table,
                    from_columns: Vec::new(),
                    to_table,
                    to_columns: Vec::new(),
                },
            );
        }
        if let Some(fk) = map.get_mut(&name) {
            fk.from_columns.push(row.get("from_col"));
            fk.to_columns.push(row.get("to_col"));
        }
    }
    Ok(order.into_iter().filter_map(|k| map.remove(&k)).collect())
}

const INDEX_SQL: &str = "\
SELECT ns.nspname AS schema_name, t.relname AS table_name, i.relname AS index_name,
       ix.indisunique AS is_unique,
       -- Una pieza por EXPRESION lleva `attnum = 0`: no es ninguna columna de la
       -- tabla, asi que no hay `attname` que leer. Antes se descartaba —el WHERE
       -- pedia `attnum > 0`— y eso no dejaba el indice incompleto, dejaba OTRO
       -- indice: `(precio, lower(nombre))` se leia como `(precio)` a secas, y uno
       -- solo por expresion se leia SIN columnas. Para un comparador eso es peor
       -- que no leerlo, porque parece una respuesta.
       --
       -- `pg_get_indexdef` con el numero de pieza da la expresion de esa pieza, y
       -- existe desde la 7.4, asi que aqui no hay version que mirar. Va entre
       -- parentesis, que es el convenio del modelo para decir «esto no es un
       -- nombre»; para las columnas de verdad se sigue usando `attname`, que
       -- viene SIN comillas, que es como viajan los nombres.
       CASE WHEN k.attnum = 0
            THEN '(' || pg_get_indexdef(ix.indexrelid, k.ord::int, true) || ')'
            ELSE a.attname END AS col_name,
       -- `indkey` trae la clave y DETRAS las columnas del INCLUDE, asi que sin
       -- esto las incluidas se leian como si fueran parte de la clave.
       -- `indnkeyatts` dice cuantas son de clave, pero no existe antes de la
       -- 11; se pide por `to_jsonb` para que alli devuelva NULL en vez de
       -- romper la lectura entera, y se cae a `indnatts`, que en esas
       -- versiones es lo correcto porque INCLUDE todavia no existia.
       (k.ord > COALESCE((to_jsonb(ix) ->> 'indnkeyatts')::int, ix.indnatts)) AS is_included,
       pg_get_expr(ix.indpred, ix.indrelid) AS filter_def,
       -- El bit 0 de `indoption` es DESC. El vector va indexado desde 0 y
       -- `WITH ORDINALITY` cuenta desde 1, de ahi el -1.
       ((ix.indoption[k.ord - 1] & 1) = 1) AS is_desc,
       -- Una restriccion UNIQUE no se distingue en `pg_index`: alli es un
       -- indice unico mas. Lo que la delata es tener fila en `pg_constraint`
       -- con `contype = 'u'`, que es lo que PostgreSQL mira cuando le piden
       -- soltarla con DROP CONSTRAINT.
       (co.oid IS NOT NULL) AS is_unique_constraint
FROM pg_index ix
JOIN pg_class i ON i.oid = ix.indexrelid
JOIN pg_class t ON t.oid = ix.indrelid
JOIN pg_namespace ns ON ns.oid = t.relnamespace
JOIN LATERAL unnest(ix.indkey) WITH ORDINALITY AS k(attnum, ord) ON true
LEFT JOIN pg_attribute a ON a.attrelid = t.oid AND a.attnum = k.attnum
LEFT JOIN pg_constraint co ON co.conindid = ix.indexrelid AND co.contype = 'u'
-- `>= 0` y no `> 0`: el cero es una expresion y se queda; los negativos son
-- columnas de sistema y esos si sobran.
WHERE NOT ix.indisprimary AND k.attnum >= 0
  AND ns.nspname NOT IN ('pg_catalog','information_schema')
ORDER BY ns.nspname, t.relname, i.relname, k.ord";

async fn read_indexes(client: &Client) -> DbResult<Vec<Index>> {
    let rows = client.query(INDEX_SQL, &[]).await?;
    let mut order: Vec<String> = Vec::new();
    let mut map: BTreeMap<String, Index> = BTreeMap::new();
    for row in &rows {
        let schema: String = row.get("schema_name");
        let table: String = row.get("table_name");
        let iname: String = row.get("index_name");
        let key = format!("{schema}.{table}.{iname}");
        if !map.contains_key(&key) {
            order.push(key.clone());
            map.insert(
                key.clone(),
                Index {
                    prefixes: Vec::new(),
                    name: iname.clone(),
                    system_named: false,
                    table: format!("{schema}.{table}"),
                    columns: Vec::new(),
                    is_unique: row.get("is_unique"),
                    is_constraint: row.get("is_unique_constraint"),
                    include: Vec::new(),
                    filter: row.get("filter_def"),
                    descending: Vec::new(),
                },
            );
        }
        if let Some(ix) = map.get_mut(&key) {
            if row.get::<_, Option<bool>>("is_included").unwrap_or(false) {
                // Una columna INCLUDE no se ordena.
                ix.include.push(row.get("col_name"));
            } else {
                ix.columns.push(row.get("col_name"));
                ix.descending.push(row.get::<_, Option<bool>>("is_desc").unwrap_or(false));
            }
        }
    }
    Ok(order.into_iter().filter_map(|k| map.remove(&k)).collect())
}

const CHECK_SQL: &str = "\
SELECT ns.nspname AS schema_name, cl.relname AS table_name, con.conname AS check_name,
       pg_get_constraintdef(con.oid) AS definition
FROM pg_constraint con
JOIN pg_class cl ON cl.oid = con.conrelid
JOIN pg_namespace ns ON ns.oid = cl.relnamespace
WHERE con.contype = 'c' AND ns.nspname NOT IN ('pg_catalog','information_schema')
ORDER BY ns.nspname, cl.relname, con.conname";

async fn read_checks(client: &Client) -> DbResult<Vec<CheckConstraint>> {
    let rows = client.query(CHECK_SQL, &[]).await?;
    let mut out = Vec::new();
    for row in &rows {
        let schema: String = row.get("schema_name");
        let table: String = row.get("table_name");
        out.push(CheckConstraint {
            name: row.get("check_name"),
            system_named: false,
            table: format!("{schema}.{table}"),
            definition: row.get("definition"),
        });
    }
    Ok(out)
}

const TRIGGER_SQL: &str = "\
SELECT ns.nspname AS schema_name, cl.relname AS table_name, tg.tgname AS trigger_name,
       pg_get_triggerdef(tg.oid) AS definition
FROM pg_trigger tg
JOIN pg_class cl ON cl.oid = tg.tgrelid
JOIN pg_namespace ns ON ns.oid = cl.relnamespace
WHERE NOT tg.tgisinternal AND ns.nspname NOT IN ('pg_catalog','information_schema')
ORDER BY ns.nspname, cl.relname, tg.tgname";

async fn read_triggers(client: &Client) -> DbResult<Vec<Trigger>> {
    let rows = client.query(TRIGGER_SQL, &[]).await?;
    let mut out = Vec::new();
    for row in &rows {
        let schema: String = row.get("schema_name");
        let table: String = row.get("table_name");
        out.push(Trigger {
            schema: schema.clone(),
            name: row.get("trigger_name"),
            table: format!("{schema}.{table}"),
            definition: row.get("definition"),
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {

    /// La página ordena por la COLUMNA y la deja calificada.
    ///
    /// Esta prueba existe por un fallo que no daba error. La primera versión
    /// ordenaba por el texto de la clave y era correcta pero lenta; al arreglarla
    /// para que ordenara por la columna, el plan SEGUÍA ordenando por el texto,
    /// porque la lista del `SELECT` llama a la columna de salida igual que a la de
    /// la tabla y un `ORDER BY` sin calificar se resuelve contra la salida. El SQL
    /// decía una cosa y el motor hacía otra, y lo único que lo delataba era el
    /// `EXPLAIN`. Así que aquí se fija la FORMA del SQL: el alias de tabla y la
    /// columna calificada, que es lo que no se puede volver a perder.
    #[test]
    fn la_pagina_ordena_por_la_columna_calificada() {
        let cols = vec![("id".to_string(), "integer".to_string()), ("nota".to_string(), "text".to_string())];
        let pk = vec!["id".to_string()];

        let primera = page_select("public", "movimiento", &cols, &pk, None, 20_000);
        assert!(primera.contains(r#"FROM "public"."movimiento" AS t"#), "sin alias de tabla: {primera}");
        assert!(primera.ends_with(r#"ORDER BY t."id" LIMIT 20000"#), "no ordena por la columna: {primera}");

        let v = vec![Some("1500000".to_string())];
        let luego = page_select("public", "movimiento", &cols, &pk, Some(&v), 20_000);
        // El literal va SIN tipo: el motor lo convierte al de la columna y el
        // indice sigue sirviendo.
        assert!(luego.contains(r#"WHERE (t."id" > '1500000')"#), "el corte no es el que se espera: {luego}");
        // Y no queda ni rastro de ordenar por el texto, que era el fallo.
        assert!(!luego.contains("::text COLLATE"), "sigue ordenando por el texto: {luego}");

        // Clave compuesta: cadena de OR, no comparacion de tuplas.
        let cols2 = vec![("pais".to_string(), "text".to_string()), ("anio".to_string(), "integer".to_string())];
        let pk2 = vec!["pais".to_string(), "anio".to_string()];
        let v2 = vec![Some("PE".to_string()), Some("2024".to_string())];
        let dos = page_select("dbo", "v", &cols2, &pk2, Some(&v2), 100);
        assert!(
            dos.contains(r#"WHERE (t."pais" > 'PE') OR (t."pais" = 'PE' AND t."anio" > '2024')"#),
            "la cadena de OR no es la que se espera: {dos}"
        );
        assert!(dos.ends_with(r#"ORDER BY t."pais", t."anio" LIMIT 100"#), "{dos}");
    }

    /// Una clave binaria vuelve de su hexadecimal, que si no se compararia la
    /// cadena «AB» con los bytes 0xAB.
    #[test]
    fn una_clave_binaria_se_deshace_del_hexadecimal() {
        assert_eq!(pk_cut("bytea", "AB01"), "decode('AB01', 'hex')");
        assert_eq!(pk_cut("integer", "42"), "'42'");
        // Y las comillas se escapan, que una clave de texto puede llevarlas.
        assert_eq!(pk_cut("text", "O'Hara"), "'O''Hara'");
    }
    use super::*;

    const DIALECTO: schemir_core::Dialect = schemir_core::Dialect::Postgres;

    /// La misma configuración, leyendo las variables con el prefijo que se diga.
    /// Hay DOS servidores en juego: el moderno y uno anterior a la 10.
    fn cfg_con_prefijo(p: &str) -> Option<ConnectionConfig> {
        let host = std::env::var(format!("{p}_HOST")).ok()?;
        Some(ConnectionConfig {
            engine: crate::db::EngineKind::Postgres,
            host,
            port: std::env::var(format!("{p}_PORT")).ok()?.parse().ok()?,
            database: std::env::var(format!("{p}_DB")).unwrap_or_default(),
            user: std::env::var(format!("{p}_USER")).unwrap_or_default(),
            password: std::env::var(format!("{p}_PASS")).unwrap_or_default(),
            windows_auth: false,
            tls: crate::db::TlsMode::TrustServer,
            ca_file: String::new(),
            path: String::new(),
        })
    }

    fn cfg_del_entorno() -> Option<ConnectionConfig> {
        cfg_con_prefijo("SCHEMIR_PG")
    }

    /// Un servidor ANTERIOR a la 10, que es otro contenedor y otras variables.
    fn cfg_del_viejo() -> Option<ConnectionConfig> {
        cfg_con_prefijo("SCHEMIR_PG_VIEJO")
    }

    /// Un PostgreSQL anterior a la 10 se lee ENTERO.
    ///
    /// Antes no se leía nada. Tres consultas pedían columnas del catálogo que en
    /// un 9.6 no existen —`attidentity` (llega en la 10), `attgenerated` (12) y
    /// `prokind` (11)—, y una columna que no existe no devuelve vacío: es
    /// «column a.attidentity does not exist», y se lleva por delante la consulta
    /// entera. Así que contra un 9.6 no faltaban las identidades, faltaban las
    /// TABLAS, las funciones y los procedimientos.
    ///
    /// La prueba no se conforma con que la lectura no reviente: comprueba que
    /// cada cosa está. Que no reviente es el fallo que había, y una lista vacía
    /// no revienta.
    #[tokio::test]
    #[ignore]
    async fn lee_el_esquema_de_un_servidor_anterior_a_la_10() {
        let cfg = match cfg_del_viejo() {
            Some(c) => c,
            None => {
                println!("sin SCHEMIR_PG_VIEJO_HOST: no se hace nada");
                return;
            }
        };
        {
            let ruta = concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/semillas/postgres-viejo.sql");
            let sql = std::fs::read_to_string(ruta).unwrap_or_else(|e| panic!("no se pudo leer {ruta}: {e}"));
            connect(&cfg)
                .await
                .expect("no se pudo conectar")
                .batch_execute(&sql)
                .await
                .expect("no se pudo sembrar el escenario viejo");
        }

        // Si esto apunta por error al servidor moderno, la prueba no prueba nada
        // de lo que dice probar, así que se para aquí y lo dice.
        let client = connect(&cfg).await.expect("no se pudo conectar");
        let version = server_version_num(&client).await.expect("no se pudo leer la versión");
        assert!(version < 100000, "SCHEMIR_PG_VIEJO_* apunta a un servidor {version}, que NO es anterior a la 10");

        let esquema = read_schema(&cfg).await.expect("no se pudo leer el esquema");
        let del_viejo = |n: &str| esquema.tables.iter().any(|t| t.schema == "viejo" && t.name == n);
        assert!(
            del_viejo("cliente") && del_viejo("pedido"),
            "faltan tablas: {:?}",
            esquema.tables.iter().map(|t| format!("{}.{}", t.schema, t.name)).collect::<Vec<_>>()
        );

        // La función: es lo que se perdía por `prokind`. Los procedimientos no se
        // miran porque antes de la 11 no existen.
        assert!(
            esquema.functions.iter().any(|f| f.name == "fn_saldo"),
            "falta la función: {:?}",
            esquema.functions.iter().map(|f| &f.name).collect::<Vec<_>>()
        );
        assert!(esquema.views.iter().any(|v| v.name == "v_cliente"), "falta la vista");
        assert!(esquema.foreign_keys.iter().any(|f| f.name == "fk_pedido_cliente"), "falta la foránea");
        assert!(esquema.checks.iter().any(|c| c.name == "ck_cliente_saldo"), "falta el check");
        assert!(esquema.triggers.iter().any(|t| t.name == "tr_pedido_fecha"), "falta el disparador");
        assert!(esquema.indexes.iter().any(|i| i.name == "ix_pedido_fecha"), "falta el índice");

        // Y la secuencia suelta, con SUS valores. Aquí no hay `pg_sequences`, así
        // que esto se lee consultando la secuencia como si fuera una tabla: una
        // con los valores de serie no distinguiría un lector que los trae de uno
        // que los inventa, y por eso la semilla los cambia todos.
        let folio = esquema.sequences.iter().find(|s| s.name == "folio").unwrap_or_else(|| {
            panic!("falta la secuencia «folio»: {:?}", esquema.sequences.iter().map(|s| &s.name).collect::<Vec<_>>())
        });
        let opt = |o: &Option<String>| o.clone().unwrap_or_else(|| "(sin valor)".into());
        assert_eq!(
            (
                folio.start.clone(),
                folio.increment.clone(),
                opt(&folio.min_value),
                opt(&folio.max_value),
                opt(&folio.cache),
                folio.cycle
            ),
            ("100".to_string(), "5".to_string(), "10".to_string(), "9999".to_string(), "3".to_string(), true),
            "la secuencia se leyó mal: {folio:?}"
        );

        // Lo que en la 10 sería una identidad, aquí es un `serial`. El lector lo
        // traduce a identidad a propósito —está razonado donde lo hace: así no
        // queda una secuencia suelta que crear en el destino—, y eso es
        // exactamente lo que se quiere: que un `serial` de un 9.6 y uno de un 17
        // den el MISMO modelo, que es de lo que vive un comparador.
        let cliente = esquema.tables.iter().find(|t| t.schema == "viejo" && t.name == "cliente").unwrap();
        let id = cliente.columns.iter().find(|c| c.name == "id").expect("falta la columna id");
        assert!(id.identity.is_some(), "el `serial` tenía que leerse como identidad, igual que en un 17");
        assert!(
            esquema.sequences.iter().any(|s| s.name == "cliente_id_seq"),
            "falta la secuencia que el `serial` crea por detrás"
        );

        // Y la comprobación de verdad, si hay también un servidor moderno: la
        // MISMA semilla, leída de un 9.6 y de un 17, tiene que dar el mismo
        // modelo. Es lo que hace que comparar una base vieja con una nueva
        // signifique algo; si no, el comparador diría que son distintas por la
        // versión del servidor y no por el esquema.
        let moderno = match cfg_del_entorno() {
            Some(c) => c,
            None => {
                println!("sin SCHEMIR_PG_HOST: no se compara contra un servidor moderno");
                return;
            }
        };
        // La copia moderna va en una base PROPIA, no en un esquema aparte de la
        // compartida, y esto costó entenderlo: en PostgreSQL `read_schema` lee
        // TODOS los esquemas de la base, así que un esquema propio no aísla a
        // nadie de nadie. Sembrar aquí mientras otra prueba leía el catálogo de
        // la misma base daba «could not open relation with OID …» —un objeto que
        // se desvanece entre que la consulta lo lista y `pg_get_functiondef` lo
        // abre—, 18 pasadas rojas de 25, y el rojo caía en LA OTRA prueba. La
        // unidad que aísla en PostgreSQL es la base, igual que en MySQL.
        let moderno = {
            let admin = connect(&moderno).await.expect("no se pudo conectar al moderno");
            // Cada una en su sentencia: PostgreSQL no admite `CREATE DATABASE`
            // dentro de un bloque de transacción, y un lote de varias lo es.
            admin
                .batch_execute("DROP DATABASE IF EXISTS schemir_viejo")
                .await
                .expect("no se pudo tirar la base de la prueba");
            admin.batch_execute("CREATE DATABASE schemir_viejo").await.expect("no se pudo crear la base de la prueba");
            ConnectionConfig { database: "schemir_viejo".into(), ..moderno }
        };
        {
            let ruta = concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/semillas/postgres-viejo.sql");
            let sql = std::fs::read_to_string(ruta).unwrap();
            connect(&moderno)
                .await
                .expect("no se pudo conectar a schemir_viejo")
                .batch_execute(&sql)
                .await
                .expect("la semilla no corre en el servidor moderno");
        }
        let nuevo = read_schema(&moderno).await.expect("no se pudo leer el moderno");
        let solo_viejo = |e: &schemir_core::Schema| {
            let mut v: Vec<String> = e
                .tables
                .iter()
                .filter(|t| t.schema == "viejo")
                .flat_map(|t| {
                    t.columns.iter().map(move |c| {
                        format!(
                            "{}.{} {} {} nulo={} identidad={}",
                            t.name,
                            c.name,
                            c.data_type,
                            c.default_value.clone().unwrap_or_default(),
                            c.is_nullable,
                            c.identity.is_some()
                        )
                    })
                })
                .collect();
            v.sort();
            v
        };
        let (a, b) = (solo_viejo(&esquema), solo_viejo(&nuevo));
        assert_eq!(a, b, "el mismo esquema se lee distinto en un {version} que en un servidor moderno");
        println!(
            "las columnas del esquema «viejo» se leen igual en el {version} y en el moderno: {} columnas",
            a.len()
        );
    }

    /// Sin servidor: que cada versión pida lo que puede pedir.
    #[test]
    fn las_consultas_no_piden_columnas_que_su_version_no_tiene() {
        // 9.6: ni identidad ni generadas; 10 y 11: identidad sí, generadas no.
        assert!(!tables_sql(90624).contains("attidentity"), "un 9.6 no tiene attidentity");
        assert!(!tables_sql(90624).contains("attgenerated"));
        assert!(tables_sql(100000).contains("a.attidentity"), "desde la 10 sí hay identidad");
        assert!(!tables_sql(110000).contains("attgenerated"), "attgenerated no llega hasta la 12");
        assert!(tables_sql(120000).contains("a.attgenerated"));
        assert!(tables_sql(170002).contains("a.attidentity") && tables_sql(170002).contains("a.attgenerated"));

        // `prokind` llega en la 11; antes se filtra con las dos banderas, que son
        // las que luego desaparecen.
        assert!(!routines_sql(90624).contains("prokind"), "un 9.6 no tiene prokind");
        assert!(routines_sql(90624).contains("proisagg") && routines_sql(90624).contains("proiswindow"));
        assert!(routines_sql(100000).contains("proisagg"), "en la 10 tampoco hay prokind");
        assert!(routines_sql(110000).contains("p.prokind"), "desde la 11 sí");
        assert!(!routines_sql(110000).contains("proisagg"), "y ahí ya no existen las banderas");

        // Y las columnas que la consulta promete salen con el mismo nombre en las
        // dos formas, porque quien las lee las pide por nombre.
        for v in [90624, 100000, 120000, 170002] {
            assert!(
                tables_sql(v).contains("AS identity_kind") && tables_sql(v).contains("AS generated_kind"),
                "la versión {v} dejó de dar alguna de las dos columnas"
            );
            assert!(routines_sql(v).contains("AS kind"), "la versión {v} dejó de dar «kind»");
        }
    }

    fn cfg_del_guardia() -> Option<ConnectionConfig> {
        // En PostgreSQL el escenario es un ESQUEMA de la base, no una base, asi
        // que cada prueba trae el suyo por nombre en vez de cambiar de conexion.
        cfg_del_entorno()
    }

    async fn cuenta_filas(cfg: &ConnectionConfig, esq: &str, tabla: &str) -> i64 {
        let client = connect(cfg).await.expect("no se pudo conectar");
        let f = client
            .query_one(format!("SELECT count(*) FROM {esq}.{tabla}").as_str(), &[])
            .await
            .expect("no se pudo contar");
        f.get(0)
    }

    // PostgreSQL recibe el script entero en un solo mensaje (`batch_execute`), y
    // eso va dentro de una transaccion implicita: si algo falla, no queda nada.
    thread_local! { static REVIERTE_LO_ANTERIOR: Option<bool> = const { Some(true) }; }

    /// Inserta dando solo el nombre y devuelve el id que puso el motor.
    async fn inserta_sin_id(cfg: &ConnectionConfig, esq: &str, tabla: &str) -> i64 {
        let client = connect(cfg).await.expect("no se pudo conectar");
        let f = client
            .query_one(format!("INSERT INTO {esq}.{tabla} (nombre) VALUES ('sin id') RETURNING id").as_str(), &[])
            .await
            .expect("el INSERT sin id falló: la identidad no quedó puesta");
        f.get::<_, i32>(0) as i64
    }

    /// El DDL de identidad, APLICADO de verdad.
    ///
    /// Que el SQL se genere bien ya estaba cubierto por pruebas de mesa. Lo que
    /// no se había visto nunca es que el motor lo ACEPTE y que, después, numere
    /// solo. Eso último es la prueba de verdad: una columna puede quedar
    /// marcada como identidad en el catálogo y aun así no servir para nada si
    /// el DDL se aplicó a medias.
    ///
    /// La tabla se la prepara ella misma: `sin_identidad`, vacía y con un `id`
    /// que NO se autogenera.
    #[tokio::test]
    #[ignore]
    async fn el_ddl_de_identidad_se_aplica_y_el_motor_numera_solo() {
        // Su propio esquema: la de abajo usa `guardia`, y las dos lo rehacen.
        const ESQ: &str = "identidad";
        let cfg = match cfg_del_guardia() {
            Some(c) => c,
            None => {
                println!("sin servidor: no se hace nada");
                return;
            }
        };
        prepara_escenario(&cfg, ESQ).await;

        let destino = read_schema(&cfg).await.expect("no se pudo leer el esquema");
        let mut origen = destino.clone();
        let mut encontrada = false;
        for t in origen.tables.iter_mut().filter(|t| t.name == "sin_identidad" && t.schema == ESQ) {
            for c in t.columns.iter_mut().filter(|c| c.name == "id") {
                c.identity = Some(schemir_core::Identity { seed: 1, increment: 1, always: false });
                encontrada = true;
            }
        }
        assert!(encontrada, "falta la tabla sin_identidad tras preparar el escenario");

        let o = schemir_core::CompareOptions { block_on_data_loss: true, ..Default::default() };
        let script = schemir_core::generate_sync_script_opts(&origen, &destino, DIALECTO, &o);
        println!("--- script ---\n{}\n--------------", script.trim());

        apply_script(&cfg, &script).await.expect("el motor RECHAZO el DDL de identidad");

        // 1) El catálogo lo ve.
        let despues = read_schema(&cfg).await.expect("no se pudo releer el esquema");
        let id = despues
            .tables
            .iter()
            .find(|t| t.name == "sin_identidad" && t.schema == ESQ)
            .expect("falta sin_identidad")
            .columns
            .iter()
            .find(|c| c.name == "id")
            .expect("falta id")
            .clone();
        assert!(id.identity.is_some(), "el DDL se aplicó pero la columna no quedó como identidad");

        // 2) Y, que es lo que de verdad importa, el motor numera solo.
        let n = inserta_sin_id(&cfg, ESQ, "sin_identidad").await;
        assert!(n > 0, "la identidad no numera: el id salió {n}");
        println!("insertada sin dar el id → quedó id={n}");
    }

    /// Deja el escenario como lo necesitan las dos pruebas de abajo, en el
    /// ESQUEMA que se le diga.
    ///
    /// El esquema va por parametro y no fijo, que es lo que era: las dos pruebas
    /// empiezan por `DROP SCHEMA … CASCADE` y `cargo test` las corre A LA VEZ,
    /// asi que con un esquema compartido una tiraba el escenario mientras la
    /// otra lo estaba usando. Se veia como un rojo que cambiaba de prueba en
    /// cada pasada, que es la peor forma de verlo porque parece cosa del motor y
    /// es cosa de las pruebas. En MySQL ya estaba arreglado dandole a cada una su
    /// base; este lado se habia quedado sin hacer.
    ///
    /// Se rehace en cada pasada, igual que en MySQL, para que repetirla diga
    /// siempre lo mismo.
    async fn prepara_escenario(cfg: &ConnectionConfig, esq: &str) {
        let client = connect(cfg).await.expect("no se pudo conectar");
        client
            .batch_execute(&format!(
                "DROP SCHEMA IF EXISTS {esq} CASCADE;
                 CREATE SCHEMA {esq};
                 CREATE TABLE {esq}.con_filas (id integer NOT NULL PRIMARY KEY, sobra varchar(60));
                 INSERT INTO {esq}.con_filas VALUES (1, 'dato que no se puede perder');
                 CREATE TABLE {esq}.antes (n integer);
                 CREATE TABLE {esq}.sin_identidad (id integer NOT NULL PRIMARY KEY, nombre varchar(40));"
            ))
            .await
            .unwrap_or_else(|e| panic!("no se pudo preparar el escenario en {esq}: {e}"));
    }

    /// El guardia de pérdida de datos, APLICADO de verdad.
    ///
    /// Hasta ahora solo estaba comprobado el SQL que se genera, que es como
    /// comprobar que el freno está puesto sin pisarlo nunca. Aquí se pisa: se
    /// lee el esquema del servidor, se le pide a Schemir el script que quitaría
    /// una columna CON DATOS, y se aplica. Tiene que fallar, y la columna tiene
    /// que seguir ahí.
    ///
    /// El escenario se lo prepara ella misma: `con_filas` con una fila y una
    /// columna `sobra` que sobra, y `antes` vacía, que sirve para la segunda
    /// pregunta —si lo que el script hizo ANTES de toparse con el guardia se
    /// revierte o se queda—.
    #[tokio::test]
    #[ignore]
    async fn el_guardia_de_perdida_de_datos_para_el_script_de_verdad() {
        // Su propio esquema: la de arriba usa `identidad`, y las dos lo rehacen.
        const ESQ: &str = "guardia";
        let cfg = match cfg_del_guardia() {
            Some(c) => c,
            None => {
                println!("sin servidor: no se hace nada");
                return;
            }
        };
        prepara_escenario(&cfg, ESQ).await;

        // El destino es lo que hay en el servidor. El origen es lo que
        // queremos: `con_filas` sin `sobra`, y `antes` con una columna nueva
        // que no pone en riesgo nada.
        let destino = read_schema(&cfg).await.expect("no se pudo leer el esquema");
        let mut origen = destino.clone();
        for t in origen.tables.iter_mut().filter(|t| t.schema == ESQ) {
            if t.name == "con_filas" {
                t.columns.retain(|c| c.name != "sobra");
            } else if t.name == "antes" {
                let mut nueva = t.columns[0].clone();
                nueva.name = "marca".into();
                nueva.ordinal = 900;
                nueva.is_nullable = true;
                t.columns.push(nueva);
            }
        }

        let o = schemir_core::CompareOptions { block_on_data_loss: true, ..Default::default() };
        let script = schemir_core::generate_sync_script_opts(&origen, &destino, DIALECTO, &o);
        assert!(script.contains("DROP COLUMN"), "el script no trae el DROP:\n{script}");
        assert!(script.to_lowercase().contains("marca"), "el script no trae el ADD:\n{script}");

        // Que el inofensivo vaya ANTES del guardia es lo que hace que la
        // segunda pregunta tenga sentido.
        let i_add = script.to_lowercase().find("marca").unwrap_or(usize::MAX);
        let i_drop = script.find("DROP COLUMN").unwrap_or(0);
        println!("el ADD va {} del DROP", if i_add < i_drop { "ANTES" } else { "DESPUES" });

        let r = apply_script(&cfg, &script).await;
        assert!(r.is_err(), "EL GUARDIA NO PARO EL SCRIPT, se aplicó entero: {r:?}");
        println!("paró con: {}", r.unwrap_err().to_string().lines().next().unwrap_or(""));

        // Lo que de verdad importa: el dato sigue ahí.
        let despues = read_schema(&cfg).await.expect("no se pudo releer el esquema");
        let tabla = |n: &str| {
            despues
                .tables
                .iter()
                .find(|t| t.name == n && t.schema == ESQ)
                .unwrap_or_else(|| panic!("falta la tabla {n} en {ESQ}"))
                .clone()
        };
        assert!(
            tabla("con_filas").columns.iter().any(|c| c.name == "sobra"),
            "el guardia no frenó el DROP: la columna con datos se perdió"
        );
        let filas = cuenta_filas(&cfg, ESQ, "con_filas").await;
        assert_eq!(filas, 1, "la fila no está: se perdieron datos");

        // Y la segunda pregunta, que se reporta en vez de afirmarse: lo que
        // pasó antes del guardia, ¿se revirtió?
        let se_quedo = tabla("antes").columns.iter().any(|c| c.name == "marca");
        println!(
            "lo de ANTES del guardia: la columna «marca» {}",
            if se_quedo { "SE QUEDO APLICADA (no hubo vuelta atras)" } else { "se revirtio" }
        );
        REVIERTE_LO_ANTERIOR.with(|esperado| {
            if let Some(esp) = *esperado {
                assert_eq!(
                    !se_quedo, esp,
                    "cambió si este motor revierte lo anterior o no; estaba documentado al revés"
                );
            }
        });
    }

    /// Aplica la semilla del repositorio, por lo mismo que en MySQL: que haya
    /// UNA sola definicion del escenario y la prueba no dependa de que alguien
    /// la haya corrido a mano.
    async fn siembra_las_filas(cfg: &ConnectionConfig) {
        aplica_semilla(cfg, concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/semillas/postgres.sql")).await;
    }

    /// Siembra el escenario de SINCRONIZACIÓN: dos copias que se diferencian.
    async fn siembra_la_sincronizacion(cfg: &ConnectionConfig) {
        aplica_semilla(cfg, concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/semillas/postgres-sincro.sql")).await;
    }

    async fn aplica_semilla(cfg: &ConnectionConfig, ruta: &str) {
        let sql = std::fs::read_to_string(ruta).unwrap_or_else(|e| panic!("no se pudo leer {ruta}: {e}"));
        let client = connect(cfg).await.expect("no se pudo conectar");
        client.batch_execute(&sql).await.unwrap_or_else(|e| panic!("no se pudo sembrar {ruta}: {e}"));
    }

    /// Los índices por EXPRESIÓN de PostgreSQL: leerlos y volver a crearlos.
    ///
    /// Aquí no se perdían por falta de soporte del motor —PostgreSQL los tiene
    /// desde siempre— sino porque la consulta los filtraba: una pieza por
    /// expresión lleva `attnum = 0` en `indkey` y el `WHERE` pedía `attnum > 0`.
    /// Eso no dejaba el índice incompleto, dejaba **otro** índice:
    /// `(precio, lower(nombre))` se leía como `(precio)` a secas, y uno solo por
    /// expresión se leía SIN columnas. Para un comparador es peor que no leerlo,
    /// porque un índice sobre `(precio)` existe y sirve para otra cosa.
    ///
    /// Corre contra el servidor que haya puesto en `SCHEMIR_PG_*`, sea el que
    /// sea, y DICE su versión: `pg_get_indexdef` con el número de pieza existe
    /// desde la 7.4, así que apuntando esas variables a un 9.6 se comprueba
    /// también allí, con la misma prueba y sin un ayudante repetido.
    #[tokio::test]
    #[ignore]
    async fn los_indices_por_expresion_se_leen_y_se_vuelven_a_crear() {
        {
            let Some(cfg) = cfg_del_entorno() else {
                println!("sin SCHEMIR_PG_HOST: no se hace nada");
                return;
            };
            let cual = {
                let c = connect(&cfg).await.expect("no se pudo conectar");
                let v: String = c
                    .query_one("SELECT current_setting('server_version') AS v", &[])
                    .await
                    .expect("no se pudo preguntar la versión")
                    .get("v");
                v
            };
            let cual = &cual;
            // Base propia, por lo de siempre en PostgreSQL: `read_schema` lee
            // TODOS los esquemas de la base, así que hacer y deshacer índices en
            // la compartida le revienta la lectura a otra prueba.
            let cfg = {
                let admin = connect(&cfg).await.expect("no se pudo conectar");
                admin
                    .batch_execute("DROP DATABASE IF EXISTS schemir_expresion")
                    .await
                    .expect("no se pudo tirar la base de la prueba");
                admin
                    .batch_execute("CREATE DATABASE schemir_expresion")
                    .await
                    .expect("no se pudo crear la base de la prueba");
                ConnectionConfig { database: "schemir_expresion".into(), ..cfg }
            };
            aplica_semilla(&cfg, concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/semillas/postgres-expresion.sql"))
                .await;

            let antes = read_schema(&cfg).await.expect("no se pudo leer el esquema");
            let idx = |e: &schemir_core::Schema, n: &str| {
                e.indexes
                    .iter()
                    .find(|i| i.name == n)
                    .unwrap_or_else(|| {
                        panic!(
                            "falta el índice {n} en el {cual}: {:?}",
                            e.indexes.iter().map(|i| &i.name).collect::<Vec<_>>()
                        )
                    })
                    .clone()
            };

            // Solo expresión: antes venía sin ninguna columna.
            let minus = idx(&antes, "ix_minus");
            assert_eq!(minus.columns.len(), 1, "{cual}: {minus:?}");
            assert!(
                schemir_core::Index::es_expresion(&minus.columns[0]),
                "{cual}: la expresión tiene que venir entre paréntesis: {:?}",
                minus.columns[0]
            );
            assert!(minus.columns[0].contains("lower"), "{cual}: {:?}", minus.columns[0]);

            // El mixto, que es donde el filtro dejaba OTRO índice.
            let mixto = idx(&antes, "ix_mixto");
            assert_eq!(mixto.columns.len(), 2, "{cual}: el mixto perdió una pieza: {mixto:?}");
            assert_eq!(mixto.columns[0], "precio", "{cual}: la columna normal del mixto");
            assert!(schemir_core::Index::es_expresion(&mixto.columns[1]), "{cual}: {mixto:?}");

            // Y el único por expresión sigue siendo único: eso se lee por otro
            // camino que la clave, y es fácil perderlo al tocar este.
            assert!(idx(&antes, "ix_correo_unico").is_unique, "{cual}: dejó de ser único");
            assert_eq!(idx(&antes, "ix_junto").columns.len(), 1, "{cual}: la expresión de varias columnas");
            println!("{cual}: ix_minus={:?} ix_mixto={:?}", minus.columns, mixto.columns);

            // Se tiran y se le pide a Schemir que los reponga.
            apply_script(
                &cfg,
                "DROP INDEX expr.ix_minus; DROP INDEX expr.ix_mixto;
                                DROP INDEX expr.ix_junto; DROP INDEX expr.ix_correo_unico;",
            )
            .await
            .expect("no se pudieron tirar los índices");
            let sin = read_schema(&cfg).await.expect("no se pudo releer");
            assert_eq!(sin.indexes.len(), antes.indexes.len() - 4, "{cual}: el DROP no se los llevó");

            let o = schemir_core::CompareOptions::default();
            let script = schemir_core::generate_sync_script_opts(&antes, &sin, DIALECTO, &o);
            println!("--- script ({cual}) ---\n{}\n--------------", script.trim());
            apply_script(&cfg, &script)
                .await
                .unwrap_or_else(|e| panic!("{cual}: el motor RECHAZÓ el CREATE INDEX: {e}\n{script}"));

            // Y que lo repuesto sea LO MISMO, no algo parecido.
            let despues = read_schema(&cfg).await.expect("no se pudo releer");
            for n in ["ix_minus", "ix_mixto", "ix_junto", "ix_correo_unico"] {
                assert_eq!(
                    idx(&despues, n).key_signature(),
                    idx(&antes, n).key_signature(),
                    "{cual}: el índice {n} volvió distinto"
                );
                assert_eq!(
                    idx(&despues, n).is_unique,
                    idx(&antes, n).is_unique,
                    "{cual}: el índice {n} cambió de único a no único o al revés"
                );
            }
            println!("{cual}: los cuatro índices por expresión volvieron iguales");
        }
    }

    /// El script de DATOS, **aplicado**. La otra mitad de leer filas.
    ///
    /// Hasta ahora de esto solo estaba comprobado el SQL que sale, que es la
    /// misma frase que se usó del guardia antes de probarlo —«comprobar que el
    /// freno está puesto sin pisarlo»—, y allí aparecieron dos fallos. Aquí se
    /// pisa: dos tablas que se diferencian en una fila de cada clase, se le pide
    /// a Schemir el script que las iguala, se APLICA, y después las dos tienen
    /// que salir idénticas.
    ///
    /// Es donde más duele equivocarse, porque escribe encima de datos buenos: un
    /// literal mal entrecomillado aquí no da un error, da un dato cambiado.
    #[tokio::test]
    #[ignore]
    async fn el_script_de_datos_aplicado_deja_las_dos_tablas_iguales() {
        let cfg = match cfg_del_entorno() {
            Some(c) => c,
            None => {
                println!("sin SCHEMIR_PG_HOST: no se hace nada");
                return;
            }
        };
        siembra_la_sincronizacion(&cfg).await;

        let a = read_table_data(&cfg, "sincro_a.sincro").await.expect("no se pudo leer A");
        let b = read_table_data(&cfg, "sincro_b.sincro").await.expect("no se pudo leer B");

        // Primero, que el escenario sea el que se cree que es. Si esto falla, lo
        // que está mal es la semilla, y conviene saberlo antes de culpar al
        // script: una de cada clase —igual, distinta, solo en A, solo en B—.
        let antes = schemir_core::compare_table_data(&a, &b, DIALECTO);
        assert_eq!(
            (antes.equal, antes.different, antes.only_in_left, antes.only_in_right),
            (2, 1, 1, 1),
            "el escenario no es el esperado: {antes:?}"
        );
        assert!(!antes.dml.trim().is_empty(), "no se generó ningún script de datos");
        assert!(!antes.dml_truncated, "el script salió cortado, así que no prueba nada entero");
        println!("--- script de datos ---\n{}\n-----------------------", antes.dml.trim());

        apply_script(&cfg, &antes.dml)
            .await
            .unwrap_or_else(|e| panic!("el motor RECHAZÓ el script de datos: {e}\n{}", antes.dml));

        // Y ahora lo que de verdad se quería saber. Se relee del servidor: dar
        // por bueno lo que el script decía que iba a hacer sería volver a
        // comprobar el freno sin pisarlo.
        let b2 = read_table_data(&cfg, "sincro_b.sincro").await.expect("no se pudo releer B");
        let despues = schemir_core::compare_table_data(&a, &b2, DIALECTO);
        assert_eq!(
            (despues.equal, despues.different, despues.only_in_left, despues.only_in_right),
            (4, 0, 0, 0),
            "aplicar el script NO dejó las dos tablas iguales: {despues:?}\nel script fue:\n{}",
            antes.dml
        );
    }

    /// Lo mismo contra PostgreSQL: `prueba_a` y `prueba_b` son esquemas
    /// identicos de la misma base, asi que comparar uno con otro tiene que dar
    /// todo igual.
    #[tokio::test]
    #[ignore]
    async fn lee_las_filas_de_un_servidor_de_verdad() {
        let cfg = match cfg_del_entorno() {
            Some(c) => c,
            None => {
                println!("sin SCHEMIR_PG_HOST: no se hace nada");
                return;
            }
        };
        siembra_las_filas(&cfg).await;
        let a = read_table_data(&cfg, "prueba_a.tipos").await.expect("no se pudo leer A");
        let b = read_table_data(&cfg, "prueba_b.tipos").await.expect("no se pudo leer B");

        let clase =
            |n: &str| a.columns.iter().find(|c| c.name == n).unwrap_or_else(|| panic!("falta la columna {n}")).kind;

        // `money` y los arrays NO son numericos para escribirlos: lo numerico
        // va sin comillas en el INSERT, y ni `{1,2,3}` ni `$12.34` son SQL
        // valido pelados —`$12` es ademas un parametro posicional—.
        assert_eq!(clase("m"), ColumnKind::Text, "money sigue entrando como numerico");
        assert_eq!(clase("arr"), ColumnKind::Text, "un array sigue entrando como numerico");
        assert_eq!(clase("num"), ColumnKind::Numeric, "un numeric de verdad dejo de serlo");
        assert_eq!(clase("flag"), ColumnKind::Bool);
        assert_eq!(clase("dato"), ColumnKind::Blob);

        let t = a.rows[0][a.columns.iter().position(|c| c.name == "t").unwrap()].clone().unwrap();
        assert!(t.contains("líneas") && t.contains('\u{1F600}'), "texto mal leido: {t:?}");

        let cmp = schemir_core::compare_table_data(&a, &b, DIALECTO);
        assert_eq!(
            (cmp.equal, cmp.different, cmp.only_in_left, cmp.only_in_right),
            (3, 0, 0, 0),
            "dos tablas identicas no salieron iguales: {cmp:?}"
        );
    }

    /// Sin servidor: la clasificacion sola, que es donde estaba el fallo.
    #[test]
    fn money_y_los_arrays_no_se_escriben_como_numeros() {
        assert_eq!(postgres_kind("money"), ColumnKind::Text);
        assert_eq!(postgres_kind("integer[]"), ColumnKind::Text);
        assert_eq!(postgres_kind("text[]"), ColumnKind::Text);
        // Y los numeros de verdad siguen siendo numeros.
        assert_eq!(postgres_kind("numeric(12,4)"), ColumnKind::Numeric);
        assert_eq!(postgres_kind("double precision"), ColumnKind::Numeric);
        assert_eq!(postgres_kind("bytea"), ColumnKind::Blob);
        assert_eq!(postgres_kind("boolean"), ColumnKind::Bool);
    }

    fn cfg_de(tls: crate::db::TlsMode) -> ConnectionConfig {
        ConnectionConfig {
            engine: crate::db::EngineKind::Postgres,
            host: "ejemplo.postgres.database.azure.com".into(),
            port: 5432,
            database: "alinetwork".into(),
            user: "lector".into(),
            password: String::new(),
            windows_auth: false,
            tls,
            ca_file: String::new(),
            path: String::new(),
        }
    }

    /// Contra un servidor no se puede probar aquí, pero el modo SSL que se pide
    /// sí, y es donde está la decisión.
    ///
    /// Esta prueba existe porque esto ya se rompió en silencio: nadie lo fijaba
    /// y `tokio-postgres` se quedaba en `Prefer`, que se conecta en claro si el
    /// servidor rechaza el cifrado. Un fallo así no da error, no sale en
    /// pantalla y no se nota nunca; la única forma de que no vuelva es que algo
    /// lo mire por nosotros.
    #[test]
    fn validando_se_exige_el_cifrado_y_no_hay_vuelta_a_texto_plano() {
        use crate::db::TlsMode;
        assert_eq!(pg_config(&cfg_de(TlsMode::Verify)).get_ssl_mode(), SslMode::Require);
        // Confiando en cualquiera sí se admite el retroceso, igual que en MySQL:
        // es lo que hace falta para un PostgreSQL local con `ssl = off`.
        assert_eq!(pg_config(&cfg_de(TlsMode::TrustServer)).get_ssl_mode(), SslMode::Prefer);
    }

    /// Comparar filas se apoya entero en que el SELECT pida los valores YA en
    /// texto. Contra un servidor no se puede probar aqui, pero el SQL que se
    /// arma si, y es donde esta la decision.
    #[test]
    fn el_select_de_datos_pide_el_texto_al_motor() {
        let cols = vec![
            ("id".to_string(), "integer".to_string()),
            ("nombre".to_string(), "character varying(80)".to_string()),
            ("alta".to_string(), "timestamp without time zone".to_string()),
            ("foto".to_string(), "bytea".to_string()),
        ];
        let sql = data_select("public", "cliente", &cols);
        assert!(sql.contains("\"id\"::text AS \"id\""), "{sql}");
        assert!(sql.contains("\"nombre\"::text AS \"nombre\""), "{sql}");
        assert!(sql.contains("\"alta\"::text AS \"alta\""), "{sql}");
        // El bytea NO va por ::text: daria `\x4142`, y el comparador guarda el
        // hexadecimal pelado porque el prefijo lo pone luego el generador.
        assert!(sql.contains("upper(encode(\"foto\", 'hex')) AS \"foto\""), "{sql}");
        assert!(!sql.contains("\"foto\"::text"), "{sql}");
        assert!(sql.ends_with("FROM \"public\".\"cliente\""), "{sql}");
    }

    #[test]
    fn el_tipo_dice_como_se_entrecomilla_al_escribir_el_insert() {
        assert!(matches!(postgres_kind("integer"), ColumnKind::Numeric));
        assert!(matches!(postgres_kind("numeric(10,2)"), ColumnKind::Numeric));
        assert!(matches!(postgres_kind("double precision"), ColumnKind::Numeric));
        assert!(matches!(postgres_kind("boolean"), ColumnKind::Bool));
        assert!(matches!(postgres_kind("bytea"), ColumnKind::Blob));
        assert!(matches!(postgres_kind("character varying(80)"), ColumnKind::Text));
        assert!(matches!(postgres_kind("uuid"), ColumnKind::Text));
        // Uno que no conocemos se trata como texto, que es lo que no rompe.
        assert!(matches!(postgres_kind("jsonb"), ColumnKind::Text));
    }

    #[test]
    fn los_nombres_raros_no_rompen_la_consulta() {
        assert_eq!(quote_ident("cliente"), "\"cliente\"");
        assert_eq!(quote_ident("con\"comilla"), "\"con\"\"comilla\"");
        assert_eq!(quote_literal("O'Brien"), "'O''Brien'");
        assert_eq!(quote_literal("'; DROP TABLE x --"), "'''; DROP TABLE x --'");
        let sql =
            DATA_COLS_SQL.replace("{ESQUEMA}", &quote_literal("public")).replace("{TABLA}", &quote_literal("o'hara"));
        assert!(sql.contains("c.relname = 'o''hara'"), "{sql}");
        assert!(!sql.contains('{'), "sin rellenar: {sql}");
    }
}
