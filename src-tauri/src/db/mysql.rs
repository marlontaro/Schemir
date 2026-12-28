//! Lectura del esquema de una base MySQL o MariaDB usando `mysql_async`.
//!
//! Los dos motores hablan el mismo protocolo y exponen los mismos catálogos, así
//! que un solo lector cubre ambos. Todo sale de `information_schema`: tablas con
//! columnas (PK incluida), vistas, procedimientos y funciones, claves foráneas,
//! índices, restricciones CHECK y disparadores.
//!
//! Dos detalles propios de MySQL que conviene tener presentes:
//!
//! * El «esquema» ES la base de datos. Lo que en SQL Server es `dbo.Clientes`
//!   aquí es `tienda.clientes`, y `Schema.engine_label` queda como
//!   `MySQL · tienda`.
//! * Siempre se filtran las bases del sistema (`information_schema`, `mysql`,
//!   `performance_schema`, `sys`): si no, cada comparación arrastraría cientos
//!   de objetos internos.

use std::collections::BTreeMap;

use mysql_async::prelude::Queryable;
use mysql_async::{Conn, Opts, OptsBuilder, SslOpts};
use schemir_core::{
    CheckConstraint, Column, ColumnKind, Computed, DataColumn, DataShape, DataTable, ForeignKey, Grant, Identity,
    Index, Routine, RoutineKind, Schema, Table, Trigger, DATA_PAGE_ROWS, DATA_ROW_CAP,
};

use super::{ConnectionConfig, DbResult};

/// Bases internas del motor: nunca entran en la comparación.
const SYSTEM_SCHEMAS: &str = "'information_schema','mysql','performance_schema','sys'";

/// Entrecomilla un identificador al estilo MySQL (acento grave, duplicado para
/// escaparlo). Es el mismo criterio que `Dialect::MySql` usa en el generador de
/// script, repetido aquí porque ese método es privado del núcleo.
fn q(ident: &str) -> String {
    format!("`{}`", ident.replace('`', "``"))
}

fn qname(schema: &str, name: &str) -> String {
    format!("{}.{}", q(schema), q(name))
}

/// Abre una conexión.
///
/// Con el certificado VALIDÁNDOSE —lo de serie— se exige TLS y no hay reintento
/// en claro. Y eso es lo importante de todo este cambio: el reintento estaba
/// pensado para un MySQL local sin certificados, pero con validación encendida
/// habría anulado la validación entera. Un servidor cuyo certificado no
/// convence habría caído a texto plano, que es peor que lo que había antes:
/// antes al menos cifraba.
///
/// Confiando en cualquiera sí se reintenta en claro, que es como funcionaba
/// hasta ahora y es lo que hace falta para un MySQL local recién instalado.
async fn connect(cfg: &ConnectionConfig) -> DbResult<Conn> {
    let base = || {
        let db = (!cfg.database.is_empty()).then(|| cfg.database.clone());
        OptsBuilder::default()
            .ip_or_hostname(cfg.host.clone())
            .tcp_port(cfg.port)
            .user(Some(cfg.user.clone()))
            .pass(Some(cfg.password.clone()))
            .db_name(db)
    };
    let confia = cfg.tls.trusts_anything();
    let mut ssl =
        SslOpts::default().with_danger_accept_invalid_certs(confia).with_danger_skip_domain_validation(confia);
    if !cfg.ca_file.trim().is_empty() {
        ssl = ssl.with_root_certs(vec![std::path::PathBuf::from(cfg.ca_file.trim()).into()]);
    }
    let tls = base().ssl_opts(ssl);
    match Conn::new(Opts::from(tls)).await {
        Ok(conn) => Ok(conn),
        Err(e) => {
            if !confia {
                // Sin reintento: caer a texto plano aquí dejaría la conexión
                // sin cifrar justo cuando se pidió comprobar con quién se
                // habla. El error se reporta tal cual, que es lo que dice qué
                // pasa de verdad.
                return Err(e.into());
            }
            // Si falló por algo que no es el TLS (contraseña, host, permisos),
            // el segundo intento falla igual y es ESE error el que se reporta.
            Ok(Conn::new(Opts::from(base())).await?)
        }
    }
}

/// Prueba la conexión y devuelve la versión del servidor.
/// Lista las bases del servidor, sin las del sistema. En MySQL el esquema ES la
/// base de datos, así que esta lista es exactamente lo que se compara.
pub async fn list_databases(cfg: &ConnectionConfig) -> DbResult<Vec<String>> {
    use mysql_async::prelude::Queryable;
    let mut conn = connect(&ConnectionConfig { database: String::new(), ..cfg.clone() }).await?;
    let filas: Vec<String> = conn
        .query(
            "SELECT SCHEMA_NAME FROM information_schema.SCHEMATA \
             WHERE SCHEMA_NAME NOT IN ('information_schema','mysql','performance_schema','sys') \
             ORDER BY SCHEMA_NAME",
        )
        .await?;
    Ok(filas)
}

pub async fn test_connection(cfg: &ConnectionConfig) -> DbResult<String> {
    let mut conn = connect(cfg).await?;
    let version: String =
        conn.query_first("SELECT VERSION()").await?.unwrap_or_else(|| "(versión desconocida)".to_string());
    let sql = format!(
        "SELECT COUNT(*) FROM information_schema.TABLES \
         WHERE TABLE_TYPE = 'BASE TABLE' AND TABLE_SCHEMA NOT IN ({SYSTEM_SCHEMAS})"
    );
    let tables: i64 = conn.query_first(sql).await?.unwrap_or(0);
    conn.disconnect().await?;
    // La cadena de versión de MariaDB trae el sufijo "-MariaDB": lo dejamos tal
    // cual, porque es justo lo que distingue un motor del otro.
    Ok(format!("Conexión OK · MySQL {version} · {tables} tablas"))
}

// ─────────────────────────── Datos de las filas ─────────────────────────────

/// Un texto como literal SQL. En MySQL se escapa tambien la contrabarra, que
/// por defecto ahi SI es un escape (al reves que en los otros tres motores).
fn q_lit(v: &str) -> String {
    format!("'{}'", v.replace('\\', "\\\\").replace('\'', "''"))
}

/// Como entrecomillar cada tipo al escribir el INSERT.
fn mysql_kind(ty: &str) -> ColumnKind {
    let t = ty.to_lowercase();
    let base = t.split([' ', '(']).next().unwrap_or(&t);
    match base {
        // `tinyint(1)` es como MySQL escribe BOOLEAN: misma declaracion y
        // mismo almacenamiento, asi que se trata como booleano.
        "tinyint" if t.starts_with("tinyint(1)") => ColumnKind::Bool,
        "bool" | "boolean" => ColumnKind::Bool,
        "binary" | "varbinary" | "tinyblob" | "blob" | "mediumblob" | "longblob" => ColumnKind::Blob,
        "tinyint" | "smallint" | "mediumint" | "int" | "integer" | "bigint" | "decimal" | "dec" | "numeric"
        | "float" | "double" | "bit" => ColumnKind::Numeric,
        _ => ColumnKind::Text,
    }
}

/// Como pedirle a MySQL esa columna YA convertida a texto.
///
/// Misma idea que en los otros motores: convierte el servidor y el lector no
/// tiene que conocer ningun tipo. El binario va por `HEX`, que da el
/// hexadecimal PELADO —el prefijo lo pone despues el generador segun el
/// motor—; `CAST(... AS CHAR)` sobre un binario habria devuelto los bytes
/// crudos, que no son texto valido.
fn data_cast(col: &str, ty: &str) -> String {
    let qc = q(col);
    if matches!(mysql_kind(ty), ColumnKind::Blob) {
        format!("UPPER(HEX({qc})) AS {qc}")
    } else if ty.to_lowercase().starts_with("bit") {
        // BIT guarda bits, no texto, y `CAST(... AS CHAR)` devuelve los BYTES
        // crudos: `b'10101010'` es el byte 0xAA, que no es UTF-8 valido.
        // Contra servidores de verdad eso daba tres respuestas distintas para
        // el mismo dato —MySQL no podia convertirlo y la celda acababa en
        // NULL, MariaDB devolvia «?», y un bit que si cabia en ASCII salia
        // como un caracter de control—, asi que la misma tabla en los dos
        // motores se reportaba entera como diferente.
        //
        // `+ 0` lo pasa a su valor numerico, que es lo que un BIT significa y
        // lo que los dos motores escriben igual. Va antes del `else` y no
        // dentro de `mysql_kind` porque ahi `bit` ya cuenta como numerico;
        // lo que cambia es COMO se pide, no QUE es.
        format!("CAST({qc} + 0 AS CHAR) AS {qc}")
    } else {
        format!("CAST({qc} AS CHAR) AS {qc}")
    }
}

/// El SELECT que trae la tabla entera como texto.
fn data_select(schema: &str, table: &str, cols: &[(String, String)]) -> String {
    let lista = cols.iter().map(|(n, t)| data_cast(n, t)).collect::<Vec<_>>().join(", ");
    format!("SELECT {lista} FROM {}", qname(schema, table))
}

/// Lee las filas de una tabla para compararlas.
/// La forma de la tabla y los tipos que necesita el `SELECT`. Estaba dentro de
/// `read_table_data`; ahora hace falta también para decidir por qué camino va la
/// comparación y para recorrerla por páginas.
async fn lee_la_forma(
    conn: &mut Conn,
    esquema: &str,
    tabla: &str,
    qualified: &str,
) -> DbResult<(DataShape, Vec<(String, String)>)> {
    let meta_sql = format!(
        "SELECT COLUMN_NAME, COLUMN_TYPE, \
         CASE WHEN COLUMN_KEY = 'PRI' THEN ORDINAL_POSITION ELSE 0 END AS PK_ORDER \
         FROM information_schema.COLUMNS \
         WHERE TABLE_SCHEMA = {} AND TABLE_NAME = {} \
         ORDER BY ORDINAL_POSITION",
        q_lit(esquema),
        q_lit(tabla)
    );
    let meta: Vec<(String, String, i64)> = conn.query(meta_sql).await?;
    if meta.is_empty() {
        return Err(format!("La tabla «{qualified}» no existe o no tiene columnas.").into());
    }

    let mut columns = Vec::with_capacity(meta.len());
    let mut tipos: Vec<(String, String)> = Vec::with_capacity(meta.len());
    let mut pk_order: Vec<(i64, String)> = Vec::new();
    for (nombre, ty, pk) in meta {
        columns.push(DataColumn { name: nombre.clone(), kind: mysql_kind(&ty) });
        if pk > 0 {
            pk_order.push((pk, nombre.clone()));
        }
        tipos.push((nombre, ty));
    }
    pk_order.sort();
    let pk: Vec<String> = pk_order.into_iter().map(|(_, n)| n).collect();
    Ok((DataShape { table: qualified.to_string(), columns, pk }, tipos))
}

/// El corte de la página, escrito como lo entiende el motor.
///
/// Como literal sin decir de qué tipo es: MySQL lo convierte al de la columna y,
/// al convertir el LITERAL y no la columna, el índice sigue sirviendo. El
/// `EXPLAIN` pasa de `type: ALL, key: NULL` con `filesort` sobre un millón de
/// filas a `type: range, key: PRIMARY`.
///
/// Los blobs van aparte porque su texto es el hexadecimal que escribió `HEX()`, y
/// `UNHEX` es lo que lo deshace.
fn pk_cut(col_ty: &str, valor: &str) -> String {
    if matches!(mysql_kind(col_ty), ColumnKind::Blob) {
        format!("UNHEX({})", q_lit(valor))
    } else {
        q_lit(valor)
    }
}

/// Una página de filas, a partir de la última clave leída.
///
/// Los porqués están contados enteros en el lector de PostgreSQL: se ordena por
/// la COLUMNA y no por su texto, porque un orden por el texto no puede usar el
/// índice de la clave; la columna va CALIFICADA con un alias de tabla, porque un
/// `ORDER BY` sin calificar se resuelve contra la columna de salida, que es el
/// texto; y ya no se fuerza una intercalación binaria, porque el orden total lo
/// garantiza la propia clave primaria.
///
/// Lo propio de MySQL es que aquí se vio lo de la clave primaria sin lugar a
/// dudas: con la intercalación por defecto no deja ni INSERTAR 'COD1' y 'cod1' en
/// la misma clave, así que ese empate no puede existir; y cuando la columna se
/// declara binaria, las dos conviven y su propio orden las separa. En los dos
/// casos, ordenar por la clave con su intercalación es un orden total.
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
        cols.iter().find(|(n, _)| n == nombre).map(|(_, t)| t.clone()).unwrap_or_else(|| "char".to_string())
    };
    let cols_pk: Vec<String> = pk.iter().map(|n| format!("t.{}", q(n))).collect();

    let mut sql = format!("SELECT {lista} FROM {} AS t", qname(schema, table));
    if let Some(ultima) = after {
        let mut ramas: Vec<String> = Vec::with_capacity(cols_pk.len());
        for i in 0..cols_pk.len() {
            let mut partes: Vec<String> = Vec::with_capacity(i + 1);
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
pub async fn read_table_shape(cfg: &ConnectionConfig, qualified: &str) -> DbResult<(DataShape, i64)> {
    let (esquema, tabla) = match qualified.split_once('.') {
        Some((e, t)) => (e.to_string(), t.to_string()),
        None => (cfg.database.clone(), qualified.to_string()),
    };
    let mut conn = connect(cfg).await?;
    let (forma, _tipos) = lee_la_forma(&mut conn, &esquema, &tabla, qualified).await?;
    let n: i64 = conn.query_first(format!("SELECT COUNT(*) FROM {}", qname(&esquema, &tabla))).await?.unwrap_or(0);
    Ok((forma, n))
}

/// Recorre TODAS las filas de una tabla, página a página.
pub async fn for_each_row(
    cfg: &ConnectionConfig,
    qualified: &str,
    mut f: impl FnMut(&[Option<String>]),
) -> DbResult<DataShape> {
    let (esquema, tabla) = match qualified.split_once('.') {
        Some((e, t)) => (e.to_string(), t.to_string()),
        None => (cfg.database.clone(), qualified.to_string()),
    };
    let mut conn = connect(cfg).await?;
    let (forma, tipos) = lee_la_forma(&mut conn, &esquema, &tabla, qualified).await?;
    if forma.pk.is_empty() {
        return Ok(forma);
    }
    let pk_idx: Vec<usize> = forma.pk.iter().filter_map(|n| tipos.iter().position(|(c, _)| c == n)).collect();

    let mut ultima: Option<Vec<Option<String>>> = None;
    loop {
        let sql = page_select(&esquema, &tabla, &tipos, &forma.pk, ultima.as_deref(), DATA_PAGE_ROWS);
        let filas: Vec<mysql_async::Row> = conn.query(sql).await?;
        if filas.is_empty() {
            break;
        }
        let cuantas = filas.len();
        // Con qué cursor se pidió esta página, para saber luego si ha avanzado.
        let anterior = ultima.take();
        for mut r in filas {
            let mut fila = Vec::with_capacity(tipos.len());
            for (i, (nombre, _)) in tipos.iter().enumerate() {
                // El mismo cuidado que en la lectura entera: un error de
                // conversión se reporta y NO se convierte en NULL. La celda que
                // no se sabe leer, mostrada vacía, hace que las dos bases
                // parezcan iguales ahí.
                match r.take_opt::<Option<String>, usize>(i) {
                    Some(Ok(v)) => fila.push(v),
                    None => fila.push(None),
                    Some(Err(e)) => {
                        return Err(format!(
                            "No se pudo leer la columna «{nombre}» de «{qualified}» como texto ({e}). \
                             Schemir prefiere no comparar a decir que la celda está vacía."
                        )
                        .into())
                    }
                }
            }
            ultima = Some(pk_idx.iter().map(|&i| fila.get(i).cloned().flatten()).collect());
            f(&fila);
        }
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
    // En MySQL el «esquema» ES la base, asi que sin prefijo se usa la de la
    // conexion y no un nombre inventado.
    let (esquema, tabla) = match qualified.split_once('.') {
        Some((e, t)) => (e.to_string(), t.to_string()),
        None => (cfg.database.clone(), qualified.to_string()),
    };
    let mut conn = connect(cfg).await?;

    let (forma, tipos) = lee_la_forma(&mut conn, &esquema, &tabla, qualified).await?;
    let (columns, pk) = (forma.columns.clone(), forma.pk.clone());

    // Demasiado grande: no se compara, que seria parcial y peligroso.
    let n: i64 = conn.query_first(format!("SELECT COUNT(*) FROM {}", qname(&esquema, &tabla))).await?.unwrap_or(0);
    if n > DATA_ROW_CAP {
        return Ok(DataTable::too_big(qualified, columns, pk));
    }

    // Por `Row` y no directo a `Vec<Option<String>>`: el driver no sabe
    // convertir una fila entera de golpe, asi que se sacan los valores por
    // posicion. Ya vienen como texto desde el SELECT.
    //
    // Un error de conversion se reporta y NO se convierte en NULL. Antes se
    // tragaba con `.and_then(Result::ok).flatten()`, y eso en un comparador
    // de datos es de lo peor que puede pasar: la celda que no se sabe leer se
    // muestra vacia, las dos bases parecen iguales en esa columna, y si solo
    // falla un lado el script emite `SET col = NULL` encima de un dato bueno.
    // Negarse a comparar es recuperable; decir que esta vacio, no.
    let filas: Vec<mysql_async::Row> = conn.query(data_select(&esquema, &tabla, &tipos)).await?;
    let mut rows: Vec<Vec<Option<String>>> = Vec::with_capacity(filas.len());
    for mut r in filas {
        let mut fila = Vec::with_capacity(tipos.len());
        for (i, (nombre, _)) in tipos.iter().enumerate() {
            match r.take_opt::<Option<String>, usize>(i) {
                Some(Ok(v)) => fila.push(v),
                None => fila.push(None),
                Some(Err(e)) => {
                    return Err(format!(
                        "No se pudo leer la columna «{nombre}» de «{qualified}» como texto ({e}). \
                         Schemir prefiere no comparar a decir que la celda está vacía."
                    )
                    .into())
                }
            }
        }
        rows.push(fila);
    }
    Ok(DataTable { table: qualified.to_string(), columns, pk, rows, truncated: false })
}

/// Lee el esquema completo.
pub async fn read_schema(cfg: &ConnectionConfig) -> DbResult<Schema> {
    let mut conn = connect(cfg).await?;
    let tables = read_tables(&mut conn).await?;
    let views = read_views(&mut conn).await?;
    let (procedures, functions) = read_routines(&mut conn).await?;
    let foreign_keys = read_foreign_keys(&mut conn).await?;
    let indexes = read_indexes(&mut conn, &foreign_keys).await?;
    let checks = read_checks(&mut conn).await?;
    let triggers = read_triggers(&mut conn).await?;
    let grants = read_grants(&mut conn).await?;
    conn.disconnect().await?;
    Ok(Schema {
        engine_label: format!("MySQL · {}", cfg.database),
        tables,
        views,
        procedures,
        functions,
        foreign_keys,
        indexes,
        checks,
        triggers,
        // MySQL no tiene secuencias ni tipos del usuario. Vacío y no otra cosa:
        // fingir una secuencia con una tabla de un contador daría algo que se
        // parece y no se comporta igual bajo concurrencia, que es justo para lo
        // que sirve una secuencia.
        grants,
        sequences: Vec::new(),
        user_types: Vec::new(),
    })
}

/// Ejecuta el script contra la base, sentencia a sentencia.
///
/// (!) A diferencia de PostgreSQL, MySQL hace un *commit* implícito en cada DDL:
/// si una sentencia falla, las anteriores YA se aplicaron y no se revierten. Por
/// eso no se abre una transacción, que daría una falsa sensación de seguridad.
pub async fn apply_script(cfg: &ConnectionConfig, script: &str) -> DbResult<String> {
    let mut conn = connect(cfg).await?;
    let mut n = 0usize;
    for stmt in split_statements(script) {
        conn.query_drop(stmt.as_str()).await?;
        n += 1;
    }
    conn.disconnect().await?;
    Ok(format!("Cambios aplicados a MySQL ({n} sentencias)."))
}

/// Trocea el script en sentencias respetando las directivas `DELIMITER` que
/// MySQL necesita para los cuerpos con `;` dentro (procedimientos, funciones y
/// disparadores), que son directivas del cliente y no SQL que el servidor
/// entienda.
///
/// Corta donde el delimitador CIERRA un renglón, que es como lo escribe el
/// generador de Schemir y como lo escriben los clientes de MySQL. No analiza el
/// SQL, así que un `;` dentro de una cadena de texto no lo confunde mientras no
/// quede al final de la línea.
fn split_statements(script: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut delim = String::from(";");
    let mut buf = String::new();

    for line in script.lines() {
        let trimmed = line.trim();
        // ── Directiva DELIMITER: cambia el separador y no se envía al servidor ──
        let is_delim_directive = trimmed.get(..9).is_some_and(|h| h.eq_ignore_ascii_case("DELIMITER"))
            && trimmed[9..].starts_with(char::is_whitespace);
        if is_delim_directive {
            flush(&mut out, &mut buf);
            let rest = trimmed[9..].trim();
            if !rest.is_empty() {
                delim = rest.to_string();
            }
            continue;
        }

        match line.trim_end().strip_suffix(delim.as_str()) {
            Some(head) => {
                buf.push_str(head);
                flush(&mut out, &mut buf);
            }
            None => {
                buf.push_str(line);
                buf.push('\n');
            }
        }
    }
    flush(&mut out, &mut buf);
    out
}

/// Cierra la sentencia acumulada y la guarda si tiene SQL de verdad (los
/// bloques que son solo comentarios del script se descartan).
fn flush(out: &mut Vec<String>, buf: &mut String) {
    let stmt = buf.trim().to_string();
    buf.clear();
    let has_sql = stmt.lines().any(|l| !l.trim().is_empty() && !l.trim_start().starts_with("--"));
    if has_sql {
        out.push(stmt);
    }
}

// ───────────────────────────── Tablas y columnas ─────────────────────────────

/// `COLUMN_TYPE` (y no `DATA_TYPE`) porque es el que trae el tipo completo:
/// `varchar(50)`, `decimal(10,2)`, `int unsigned`…
/// `EXTRA` hace falta para saber si el valor por defecto es una expresión.
/// Los permisos de las tablas.
///
/// De `information_schema.TABLE_PRIVILEGES` y no de `SHOW GRANTS`: lo segundo
/// hay que pedirlo usuario por usuario, exige saber antes quienes son, y
/// devuelve texto que habria que volver a analizar. Aqui ya vienen en filas.
///
/// A cambio no salen los permisos de la BASE entera, solo los de cada tabla:
/// `information_schema` no los da en forma de filas por tabla. Es lo que se
/// puede leer sin pedirle al usuario permiso sobre la base `mysql`, y pedirselo
/// seria pedirle mucho para comparar dos esquemas.
const GRANT_SQL: &str = "\
SELECT GRANTEE, PRIVILEGE_TYPE, CONCAT(TABLE_SCHEMA, '.', TABLE_NAME) AS OBJ, IS_GRANTABLE \
FROM information_schema.TABLE_PRIVILEGES \
WHERE TABLE_SCHEMA NOT IN (SYSTEM_SCHEMAS) \
ORDER BY GRANTEE, OBJ, PRIVILEGE_TYPE";

async fn read_grants(conn: &mut Conn) -> DbResult<Vec<Grant>> {
    let filas: Vec<(String, String, String, String)> = match conn.query(expand(GRANT_SQL)).await {
        Ok(f) => f,
        // Sin permiso para leer el catalogo de permisos, la lista queda vacia:
        // plantarse aqui dejaria sin comparar una base entera por algo que el
        // usuario ni siquiera pidio mirar.
        Err(_) => return Ok(Vec::new()),
    };
    Ok(filas
        .into_iter()
        .map(|(quien, priv_, obj, grantable)| Grant {
            // Llega como `'app'@'%'`, que es como MySQL lo quiere escrito en el
            // GRANT: se deja tal cual, porque entrecomillarlo otra vez lo
            // romperia.
            grantee: quien,
            privilege: priv_,
            object: obj,
            object_type: "table".into(),
            with_grant: grantable.eq_ignore_ascii_case("YES"),
        })
        .collect())
}

const TABLES_SQL: &str = "\
SELECT c.TABLE_SCHEMA, c.TABLE_NAME, c.COLUMN_NAME, c.COLUMN_TYPE,
       c.IS_NULLABLE, c.COLUMN_DEFAULT, c.ORDINAL_POSITION,
       c.COLUMN_KEY, c.EXTRA, c.GENERATION_EXPRESSION
FROM information_schema.COLUMNS c
JOIN information_schema.TABLES t
  ON t.TABLE_SCHEMA = c.TABLE_SCHEMA AND t.TABLE_NAME = c.TABLE_NAME
WHERE t.TABLE_TYPE = 'BASE TABLE'
  AND c.TABLE_SCHEMA NOT IN (SYSTEM_SCHEMAS)
ORDER BY c.TABLE_SCHEMA, c.TABLE_NAME, c.ORDINAL_POSITION";

type ColumnRow = (String, String, String, String, String, Option<String>, i64, String, String, Option<String>);

async fn read_tables(conn: &mut Conn) -> DbResult<Vec<Table>> {
    let rows: Vec<ColumnRow> = conn.query(expand(TABLES_SQL)).await?;
    let mut order: Vec<String> = Vec::new();
    let mut map: BTreeMap<String, Table> = BTreeMap::new();

    for (schema, table, col, col_type, nullable, default, ordinal, key, extra, generada) in rows {
        let qn = format!("{schema}.{table}");
        if !map.contains_key(&qn) {
            order.push(qn.clone());
            map.insert(
                qn.clone(),
                Table {
                    schema: schema.clone(),
                    name: table.clone(),
                    columns: Vec::new(),
                    // En MySQL la clave primaria se llama SIEMPRE «PRIMARY»: el
                    // nombre no distingue nada, y el generador de script usa la
                    // forma anónima para este motor. Dejarlo en None evita que
                    // una comparación contra otro motor marque una diferencia
                    // que no existe.
                    pk_name: None,
                },
            );
        }
        if let Some(t) = map.get_mut(&qn) {
            // `EXTRA` trae «auto_increment» en las columnas que el motor rellena
            // solo. Ni el inicio ni el incremento se pueden leer por columna: el
            // primero es una opción de la tabla y el segundo una variable de
            // sesión, así que quedan en 1 (lo correcto para una tabla que nace
            // vacía en el destino).
            let identity = extra.to_ascii_lowercase().contains("auto_increment").then(Identity::simple);
            // `EXTRA` dice tambien si la columna se calcula, y de que forma:
            // «VIRTUAL GENERATED» se recalcula en cada lectura y «STORED
            // GENERATED» se guarda. La expresion viene aparte, en
            // `GENERATION_EXPRESSION`, y sin parentesis: se los pone el
            // generador.
            let ex = extra.to_ascii_uppercase();
            let computed = generada
                .filter(|g| !g.trim().is_empty())
                .filter(|_| ex.contains("GENERATED"))
                .map(|expr| Computed { expression: expr, persisted: ex.contains("STORED") });
            t.columns.push(Column {
                name: col,
                data_type: col_type.clone(),
                is_nullable: nullable.eq_ignore_ascii_case("YES"),
                default_value: default_literal(&default, &extra),
                ordinal: ordinal as i32,
                is_primary_key: key.eq_ignore_ascii_case("PRI"),
                identity,
                computed,
            });
        }
    }

    Ok(order.into_iter().filter_map(|k| map.remove(&k)).collect())
}

/// MySQL guarda el valor por defecto SIN comillas (`COLUMN_DEFAULT` de una
/// columna de texto con default `hola` vale literalmente `hola`), mientras que
/// el modelo espera una EXPRESIÓN que se pueda pegar tras `DEFAULT`. Así que hay
/// que devolverle las comillas, salvo cuando ya es una expresión:
///
/// * `EXTRA` contiene `DEFAULT_GENERATED` (MySQL 8 marca así los defaults por
///   expresión);
/// * es un número;
/// * es `NULL` o una función de fecha (`CURRENT_TIMESTAMP`, `now()`…), que es
///   como lo reportan MySQL 5.7 y MariaDB, sin marca en `EXTRA`.
fn default_literal(default: &Option<String>, extra: &str) -> Option<String> {
    let raw = default.as_deref()?;
    if extra.to_ascii_uppercase().contains("DEFAULT_GENERATED") {
        return Some(raw.to_string());
    }
    let t = raw.trim();
    if t.parse::<f64>().is_ok() {
        return Some(t.to_string());
    }
    let upper = t.to_ascii_uppercase();
    let is_expr = upper == "NULL"
        || upper.starts_with("CURRENT_TIMESTAMP")
        || upper.starts_with("CURRENT_DATE")
        || upper.starts_with("CURRENT_TIME")
        || upper.starts_with("NOW(")
        || upper.starts_with("UUID(");
    if is_expr {
        return Some(t.to_string());
    }
    Some(format!("'{}'", raw.replace('\'', "''")))
}

// ──────────────────────── Vistas, procedimientos, funciones ───────────────────

const VIEWS_SQL: &str = "\
SELECT TABLE_SCHEMA, TABLE_NAME, VIEW_DEFINITION
FROM information_schema.VIEWS
WHERE TABLE_SCHEMA NOT IN (SYSTEM_SCHEMAS)
ORDER BY TABLE_SCHEMA, TABLE_NAME";

async fn read_views(conn: &mut Conn) -> DbResult<Vec<Routine>> {
    let rows: Vec<(String, String, Option<String>)> = conn.query(expand(VIEWS_SQL)).await?;
    Ok(rows
        .into_iter()
        .map(|(schema, name, def)| {
            let body = def.unwrap_or_default();
            let definition = format!("CREATE OR REPLACE VIEW {} AS {body}", qname(&schema, &name));
            Routine { schema, name, kind: RoutineKind::View, definition, references: vec![] }
        })
        .collect())
}

const ROUTINES_SQL: &str = "\
SELECT ROUTINE_SCHEMA, ROUTINE_NAME, ROUTINE_TYPE, DTD_IDENTIFIER,
       IS_DETERMINISTIC, SQL_DATA_ACCESS, SECURITY_TYPE, ROUTINE_DEFINITION
FROM information_schema.ROUTINES
WHERE ROUTINE_SCHEMA NOT IN (SYSTEM_SCHEMAS)
ORDER BY ROUTINE_SCHEMA, ROUTINE_NAME";

/// Los parámetros van en su propia vista. `ORDINAL_POSITION = 0` es el valor de
/// retorno de una función, no un parámetro.
const PARAMS_SQL: &str = "\
SELECT SPECIFIC_SCHEMA, SPECIFIC_NAME, ORDINAL_POSITION, PARAMETER_MODE,
       PARAMETER_NAME, DTD_IDENTIFIER
FROM information_schema.PARAMETERS
WHERE SPECIFIC_SCHEMA NOT IN (SYSTEM_SCHEMAS) AND ORDINAL_POSITION > 0
ORDER BY SPECIFIC_SCHEMA, SPECIFIC_NAME, ORDINAL_POSITION";

type RoutineRow = (String, String, String, Option<String>, String, String, String, Option<String>);
type ParamRow = (String, String, i64, Option<String>, Option<String>, String);

/// Devuelve `(procedimientos, funciones)`.
///
/// `ROUTINE_DEFINITION` trae SOLO el cuerpo (sin el `CREATE` ni la lista de
/// parámetros), así que el encabezado se arma con `PARAMETERS` y con las
/// características que publica `ROUTINES`. Se hace así, y no con
/// `SHOW CREATE PROCEDURE`, para leer todo con dos consultas a
/// `information_schema` en vez de una por rutina.
async fn read_routines(conn: &mut Conn) -> DbResult<(Vec<Routine>, Vec<Routine>)> {
    let params: Vec<ParamRow> = conn.query(expand(PARAMS_SQL)).await?;
    // El modo se guarda APARTE del resto del parámetro, y no pegado al texto,
    // porque si lleva modo o no lo decide la RUTINA y aquí todavía no se sabe de
    // qué clase es cada una.
    let mut by_routine: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (schema, name, _ord, mode, pname, dtd) in params {
        let pname = pname.unwrap_or_default();
        by_routine
            .entry(format!("{schema}.{name}"))
            .or_default()
            .push((mode.unwrap_or_default(), format!("{} {dtd}", q(&pname))));
    }

    let rows: Vec<RoutineRow> = conn.query(expand(ROUTINES_SQL)).await?;
    let mut procedures = Vec::new();
    let mut functions = Vec::new();
    for (schema, name, rtype, returns, deterministic, data_access, security, body) in rows {
        let is_function = rtype.eq_ignore_ascii_case("FUNCTION");
        // Una FUNCIÓN no lleva modo en sus parámetros, y el catálogo lo da
        // igual: tanto MySQL 8.4 como MariaDB 11.8 publican `IN` en
        // `PARAMETER_MODE` también para ellas. Aquí se creía que venía vacío, y
        // por eso el `CREATE FUNCTION` rearmado salía con un `IN` delante de cada
        // parámetro y el motor lo rechazaba con un error de sintaxis: el script de
        // funciones no se había podido aplicar NUNCA. Se vio aplicándolo contra
        // un servidor; leyendo el texto generado parece correcto.
        //
        // Lo que manda es la clase de rutina, no lo que diga la columna.
        let args = by_routine
            .get(&format!("{schema}.{name}"))
            .map(|ps| {
                ps.iter()
                    .map(
                        |(modo, resto)| {
                            if is_function || modo.is_empty() {
                                resto.clone()
                            } else {
                                format!("{modo} {resto}")
                            }
                        },
                    )
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        let kw = if is_function { "FUNCTION" } else { "PROCEDURE" };

        let mut def = format!("CREATE {kw} {}({args})", qname(&schema, &name));
        if is_function {
            def.push_str(&format!("\nRETURNS {}", returns.unwrap_or_else(|| "varchar(255)".into())));
        }
        if !deterministic.eq_ignore_ascii_case("YES") {
            def.push_str("\nNOT DETERMINISTIC");
        } else {
            def.push_str("\nDETERMINISTIC");
        }
        if !data_access.is_empty() {
            def.push_str(&format!("\n{data_access}"));
        }
        if !security.is_empty() {
            def.push_str(&format!("\nSQL SECURITY {security}"));
        }
        def.push('\n');
        def.push_str(body.unwrap_or_default().trim());

        if is_function {
            functions.push(Routine {
                schema,
                name,
                kind: RoutineKind::ScalarFunction,
                definition: def,
                references: vec![],
            });
        } else {
            procedures.push(Routine {
                schema,
                name,
                kind: RoutineKind::Procedure,
                definition: def,
                references: vec![],
            });
        }
    }
    Ok((procedures, functions))
}

// ───────────────────────────── Claves foráneas ───────────────────────────────

const FK_SQL: &str = "\
SELECT k.CONSTRAINT_NAME, k.TABLE_SCHEMA, k.TABLE_NAME, k.COLUMN_NAME,
       k.REFERENCED_TABLE_SCHEMA, k.REFERENCED_TABLE_NAME, k.REFERENCED_COLUMN_NAME
FROM information_schema.KEY_COLUMN_USAGE k
JOIN information_schema.REFERENTIAL_CONSTRAINTS r
  ON r.CONSTRAINT_SCHEMA = k.CONSTRAINT_SCHEMA
 AND r.CONSTRAINT_NAME   = k.CONSTRAINT_NAME
 AND r.TABLE_NAME        = k.TABLE_NAME
WHERE k.REFERENCED_TABLE_NAME IS NOT NULL
  AND k.TABLE_SCHEMA NOT IN (SYSTEM_SCHEMAS)
ORDER BY k.CONSTRAINT_SCHEMA, k.CONSTRAINT_NAME, k.ORDINAL_POSITION";

type FkRow = (String, String, String, String, String, String, String);

async fn read_foreign_keys(conn: &mut Conn) -> DbResult<Vec<ForeignKey>> {
    let rows: Vec<FkRow> = conn.query(expand(FK_SQL)).await?;
    let mut order: Vec<String> = Vec::new();
    let mut map: BTreeMap<String, ForeignKey> = BTreeMap::new();
    for (name, from_schema, from_table, from_col, to_schema, to_table, to_col) in rows {
        // La clave lleva el ESQUEMA delante. En MySQL el nombre de una
        // restriccion solo es unico dentro de su base, y aqui se leen todas las
        // del servidor: dos bases con la misma foranea —una copia de desarrollo
        // al lado de la de produccion, por ejemplo— se fundian en una sola
        // entrada y las columnas de las dos se apilaban en la misma lista. El
        // resultado era `FOREIGN KEY (cliente_id, cliente_id) REFERENCES
        // cliente (id, id)`, que no es SQL valido, y una de las dos foraneas
        // desaparecia. Con una sola base no se ve nunca.
        let clave = format!("{from_schema}.{name}");
        if !map.contains_key(&clave) {
            order.push(clave.clone());
            map.insert(
                clave.clone(),
                ForeignKey {
                    // MySQL deriva el nombre automático de la tabla y un número
                    // (`pedidos_ibfk_1`): sale igual en las dos bases.
                    name: name.clone(),
                    system_named: false,
                    from_table: format!("{from_schema}.{from_table}"),
                    from_columns: Vec::new(),
                    to_table: format!("{to_schema}.{to_table}"),
                    to_columns: Vec::new(),
                },
            );
        }
        if let Some(fk) = map.get_mut(&clave) {
            fk.from_columns.push(from_col);
            fk.to_columns.push(to_col);
        }
    }
    Ok(order.into_iter().filter_map(|k| map.remove(&k)).collect())
}

// ────────────────────────────────── Índices ──────────────────────────────────

/// `NON_UNIQUE` es 0 en los índices únicos (ojo, está al revés de `is_unique`).
/// Se excluye `PRIMARY`, que es la clave primaria y ya viaja en las columnas.
/// `SEQ_IN_INDEX` da el orden de las columnas dentro del índice.
///
/// `COLUMN_NAME` viene en NULL en los índices por expresión (MySQL 8.0.13+).
/// Se deja una marca visible en vez de saltarse la columna, para que el índice
/// no parezca igual que otro cuando no lo es.
/// `COLUMN_NAME` viene en NULL en los índices por expresión (MySQL 8.0.13+), y
/// la expresión va en `EXPRESSION`, que se pide SOLO si el servidor la tiene.
///
/// MariaDB no tiene esa columna, y no es que vaya con retraso: allí los índices
/// por expresión no existen —se hace una columna virtual y se indexa esa—, así
/// que `COLUMN_NAME` nunca viene en NULL. Pedir `EXPRESSION` a secas rompería la
/// lectura entera contra MariaDB, igual que `attidentity` contra un PostgreSQL
/// 9.6: una columna que no existe no devuelve vacío, tumba la consulta.
///
/// Antes iba la marca `(expresión 1)` en lugar del nombre. Como marca se veía,
/// pero el modelo se quedaba con un nombre de columna inventado, y del generador
/// salía CREATE INDEX … (`(expresión 1)`): un identificador entrecomillado que no
/// existe y que el motor rechaza. Ahora va la expresión de verdad, entre
/// paréntesis, que es como la distingue el propio SQL.
fn index_sql(con_expresion: bool) -> String {
    let pieza = if con_expresion {
        "COALESCE(COLUMN_NAME, CONCAT('(', EXPRESSION, ')'))"
    } else {
        // La red por si acaso: aquí no debería venir ningún NULL.
        "COALESCE(COLUMN_NAME, CONCAT('(expresión ', SEQ_IN_INDEX, ')'))"
    };
    format!(
        "SELECT TABLE_SCHEMA, TABLE_NAME, INDEX_NAME, NON_UNIQUE,
       {pieza},
       -- 'D' es descendente, 'A' ascendente y NULL «sin ordenar» (HASH, por
       -- ejemplo), que aqui vale lo mismo que ascendente.
       (COLLATION = 'D'),
       -- Cuantos caracteres de la columna entran en el indice. NULL es la
       -- columna entera; un numero es `KEY (nombre(20))`, que hasta ahora se
       -- perdia al leer y volvia a salir como si cubriera la columna entera.
       SUB_PART
FROM information_schema.STATISTICS
WHERE INDEX_NAME <> 'PRIMARY'
  AND TABLE_SCHEMA NOT IN (SYSTEM_SCHEMAS)
ORDER BY TABLE_SCHEMA, TABLE_NAME, INDEX_NAME, SEQ_IN_INDEX"
    )
}

/// ¿Publica este servidor la expresión de un índice por expresión?
///
/// Se le pregunta al catálogo en vez de deducirlo de `VERSION()`, porque esa es
/// la pregunta de verdad: si la columna está, se usa. Ir por la versión obliga a
/// saber de antemano qué motores y qué números la tienen, y eso envejece mal.
async fn publica_expresiones(conn: &mut Conn) -> bool {
    let filas: Vec<mysql_async::Row> =
        conn.query("SHOW COLUMNS FROM information_schema.STATISTICS LIKE 'EXPRESSION'").await.unwrap_or_default();
    !filas.is_empty()
}

type IndexRow = (String, String, String, i64, String, Option<bool>, Option<u32>);

/// Lee los indices, QUITANDO los que el motor se hace solo.
///
/// MySQL crea un indice por cada clave foranea que no tenga ya uno que le
/// sirva, y le pone el nombre de la restriccion. El catalogo no los distingue
/// de los tuyos, asi que salian como indices del usuario: aparecian como
/// diferencia cuando una base tenia la foranea cubierta por un indice propio y
/// la otra no, y el script intentaba CREATE INDEX de algo que el motor pone
/// por su cuenta. Se reconocen por el nombre, que es como MySQL los bautiza.
async fn read_indexes(conn: &mut Conn, fks: &[ForeignKey]) -> DbResult<Vec<Index>> {
    let con_expresion = publica_expresiones(conn).await;
    let rows: Vec<IndexRow> = conn.query(expand(&index_sql(con_expresion))).await?;
    let de_foranea: std::collections::BTreeSet<String> =
        fks.iter().map(|k| format!("{}.{}", k.from_table, k.name)).collect();
    let mut order: Vec<String> = Vec::new();
    let mut map: BTreeMap<String, Index> = BTreeMap::new();
    for (schema, table, iname, non_unique, col, desc, sub) in rows {
        if de_foranea.contains(&format!("{schema}.{table}.{iname}")) {
            continue;
        }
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
                    is_unique: non_unique == 0,
                    // En MySQL una restriccion UNIQUE ES el indice unico: no
                    // son dos cosas que el catalogo distinga, y alli se suelta
                    // con DROP INDEX de todos modos. Marcarla como restriccion
                    // solo cambiaria la palabra del script sin cambiar nada.
                    is_constraint: false,
                    // MySQL no tiene ni INCLUDE ni indices parciales.
                    include: Vec::new(),
                    filter: None,
                    descending: Vec::new(),
                },
            );
        }
        if let Some(ix) = map.get_mut(&key) {
            ix.columns.push(col);
            ix.descending.push(desc.unwrap_or(false));
            ix.prefixes.push(sub);
        }
    }
    Ok(order.into_iter().filter_map(|k| map.remove(&k)).collect())
}

// ───────────────────────────── Restricciones CHECK ───────────────────────────

/// `CHECK_CONSTRAINTS` existe desde MySQL 8.0.16 y MariaDB 10.2. En MySQL no
/// trae la tabla, así que hay que cruzarla con `TABLE_CONSTRAINTS`.
///
/// `CHECK_CLAUSE` es SOLO la expresión (sin la palabra `CHECK`), igual que en
/// SQL Server: el generador de script la antepone al emitir el `ALTER`.
const CHECK_SQL: &str = "\
SELECT tc.CONSTRAINT_SCHEMA, tc.TABLE_NAME, cc.CONSTRAINT_NAME, cc.CHECK_CLAUSE
FROM information_schema.CHECK_CONSTRAINTS cc
JOIN information_schema.TABLE_CONSTRAINTS tc
  ON tc.CONSTRAINT_SCHEMA = cc.CONSTRAINT_SCHEMA
 AND tc.CONSTRAINT_NAME   = cc.CONSTRAINT_NAME
WHERE tc.CONSTRAINT_TYPE = 'CHECK'
  AND tc.CONSTRAINT_SCHEMA NOT IN (SYSTEM_SCHEMAS)
ORDER BY tc.CONSTRAINT_SCHEMA, tc.TABLE_NAME, cc.CONSTRAINT_NAME";

/// En un servidor anterior a MySQL 8.0.16 / MariaDB 10.2 la vista no existe y la
/// consulta falla: en ese caso se devuelve la lista vacía en vez de romper toda
/// la comparación (ese motor tampoco tiene restricciones CHECK que leer).
async fn read_checks(conn: &mut Conn) -> DbResult<Vec<CheckConstraint>> {
    let rows: Vec<(String, String, String, String)> = match conn.query(expand(CHECK_SQL)).await {
        Ok(rows) => rows,
        Err(_) => return Ok(Vec::new()),
    };
    Ok(rows
        .into_iter()
        .map(|(schema, table, name, definition)| CheckConstraint {
            name,
            system_named: false,
            table: format!("{schema}.{table}"),
            definition,
        })
        .collect())
}

// ──────────────────────────────── Disparadores ───────────────────────────────

const TRIGGER_SQL: &str = "\
SELECT TRIGGER_SCHEMA, TRIGGER_NAME, EVENT_OBJECT_SCHEMA, EVENT_OBJECT_TABLE,
       ACTION_TIMING, EVENT_MANIPULATION, ACTION_STATEMENT
FROM information_schema.TRIGGERS
WHERE TRIGGER_SCHEMA NOT IN (SYSTEM_SCHEMAS)
ORDER BY TRIGGER_SCHEMA, EVENT_OBJECT_TABLE, TRIGGER_NAME";

type TriggerRow = (String, String, String, String, String, String, String);

/// `information_schema.TRIGGERS` no guarda el `CREATE` completo, solo sus
/// piezas: se vuelve a armar aquí para que el generador de script lo pueda
/// emitir tal cual (envuelto en `DELIMITER`, porque el cuerpo lleva `;`).
async fn read_triggers(conn: &mut Conn) -> DbResult<Vec<Trigger>> {
    let rows: Vec<TriggerRow> = conn.query(expand(TRIGGER_SQL)).await?;
    Ok(rows
        .into_iter()
        .map(|(schema, name, tbl_schema, table, timing, event, body)| {
            let definition = format!(
                "CREATE TRIGGER {} {timing} {event} ON {} FOR EACH ROW\n{}",
                qname(&schema, &name),
                qname(&tbl_schema, &table),
                body.trim()
            );
            Trigger { schema, name, table: format!("{tbl_schema}.{table}"), definition }
        })
        .collect())
}

/// Sustituye el marcador `SYSTEM_SCHEMAS` por la lista real. Las consultas se
/// escriben con el marcador para que se lea de un vistazo qué se está filtrando.
fn expand(sql: &str) -> String {
    sql.replace("SYSTEM_SCHEMAS", SYSTEM_SCHEMAS)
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
        let cols = vec![("id".to_string(), "int".to_string()), ("nota".to_string(), "text".to_string())];
        let pk = vec!["id".to_string()];

        let primera = page_select("grande_a", "movimiento", &cols, &pk, None, 20_000);
        assert!(primera.contains("FROM `grande_a`.`movimiento` AS t"), "sin alias de tabla: {primera}");
        assert!(primera.ends_with("ORDER BY t.`id` LIMIT 20000"), "no ordena por la columna: {primera}");

        let v = vec![Some("1500000".to_string())];
        let luego = page_select("grande_a", "movimiento", &cols, &pk, Some(&v), 20_000);
        assert!(luego.contains("WHERE (t.`id` > '1500000')"), "el corte no es el que se espera: {luego}");
        assert!(!luego.contains("AS BINARY"), "sigue forzando la intercalacion: {luego}");
    }

    /// Una clave binaria vuelve de su hexadecimal con `UNHEX`.
    #[test]
    fn una_clave_binaria_se_deshace_del_hexadecimal() {
        assert_eq!(pk_cut("blob", "AB01"), "UNHEX('AB01')");
        assert_eq!(pk_cut("int", "42"), "'42'");
        // La barra invertida se dobla, que en MySQL escapa dentro de una cadena.
        assert_eq!(pk_cut("varchar(10)", "a\\b"), "'a\\\\b'");
    }
    use super::*;
    // ===================================================================
    // Pruebas CONTRA UN SERVIDOR DE VERDAD.
    //
    // Van marcadas `#[ignore]` porque necesitan un MySQL o un MariaDB
    // escuchando: `cargo test` normal no las toca. Se piden a propósito con
    // `cargo test -- --ignored`, y el servidor se dice por variables de
    // entorno, así que aquí no hay ninguna contraseña escrita.
    //
    //   SCHEMIR_MYSQL_HOST / _PORT / _USER / _PASS / _DB
    // ===================================================================

    fn cfg_del_entorno() -> Option<ConnectionConfig> {
        let host = std::env::var("SCHEMIR_MYSQL_HOST").ok()?;
        Some(ConnectionConfig {
            engine: crate::db::EngineKind::MySql,
            host,
            port: std::env::var("SCHEMIR_MYSQL_PORT").ok()?.parse().ok()?,
            database: std::env::var("SCHEMIR_MYSQL_DB").unwrap_or_default(),
            user: std::env::var("SCHEMIR_MYSQL_USER").unwrap_or_default(),
            password: std::env::var("SCHEMIR_MYSQL_PASS").unwrap_or_default(),
            windows_auth: false,
            // Un servidor local en un contenedor no trae certificado: se
            // confia, que es justamente el camino que admite texto plano.
            tls: crate::db::TlsMode::TrustServer,
            ca_file: String::new(),
            path: String::new(),
        })
    }

    const DIALECTO: schemir_core::Dialect = schemir_core::Dialect::MySql;

    /// Cada prueba pide su PROPIA base, y el nombre lo dice ella.
    ///
    /// No es manía de limpieza: `cargo test` corre las pruebas A LA VEZ, y con
    /// una sola base compartida la segunda tiraba la base —`prepara_escenario`
    /// empieza por `DROP DATABASE`— mientras la primera la estaba usando. Se
    /// veía como un rojo que cambiaba de prueba en cada pasada, que es la peor
    /// forma de verlo: parece cosa del motor y es cosa de las pruebas. Pedir
    /// `--test-threads=1` lo taparía, pero eso es una instrucción de uso que
    /// nadie recuerda; un nombre por prueba lo arregla de verdad.
    fn cfg_del_guardia(base: &str) -> Option<ConnectionConfig> {
        let mut c = cfg_del_entorno()?;
        // En MySQL el «esquema» ES la base.
        c.database = base.into();
        Some(c)
    }

    async fn cuenta_filas(cfg: &ConnectionConfig, tabla: &str) -> i64 {
        let mut conn = connect(cfg).await.expect("no se pudo conectar");
        conn.query_first::<i64, _>(format!("SELECT COUNT(*) FROM guardia.{tabla}"))
            .await
            .expect("no se pudo contar")
            .unwrap_or(-1)
    }

    // MySQL hace COMMIT implicito en cada DDL, asi que lo anterior NO se
    // revierte: `apply_script` manda las sentencias una a una y no hay
    // transaccion que deshacer. Queda fijado para que, si algun dia se envuelve
    // en una transaccion, esta prueba avise de que la promesa cambio.
    thread_local! { static REVIERTE_LO_ANTERIOR: Option<bool> = const { Some(false) }; }

    /// Inserta dando solo el nombre y devuelve el id que puso el motor.
    async fn inserta_sin_id(cfg: &ConnectionConfig, tabla: &str) -> i64 {
        let mut conn = connect(cfg).await.expect("no se pudo conectar");
        conn.query_drop(format!("INSERT INTO guardia.{tabla} (nombre) VALUES ('sin id')"))
            .await
            .expect("el INSERT sin id falló: la identidad no quedó puesta");
        conn.query_first::<i64, _>(format!("SELECT MAX(id) FROM guardia.{tabla}"))
            .await
            .expect("no se pudo leer el id")
            .unwrap_or(-1)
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
        let cfg = match cfg_del_guardia("guardia") {
            Some(c) => c,
            None => {
                println!("sin servidor: no se hace nada");
                return;
            }
        };
        prepara_escenario(&cfg).await;

        let destino = read_schema(&cfg).await.expect("no se pudo leer el esquema");
        let mut origen = destino.clone();
        let mut encontrada = false;
        // Se filtra TAMBIEN por esquema. `read_schema` trae todas las bases del
        // servidor, y las otras pruebas tienen su propia `sin_identidad` en la
        // suya: sin este filtro esta prueba le cambiaria la tabla a la vecina y
        // pediria un ALTER contra una base que no es la que esta probando.
        for t in origen.tables.iter_mut().filter(|t| t.name == "sin_identidad" && t.schema == cfg.database) {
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
            .find(|t| t.name == "sin_identidad" && t.schema == cfg.database)
            .expect("falta sin_identidad")
            .columns
            .iter()
            .find(|c| c.name == "id")
            .expect("falta id")
            .clone();
        assert!(id.identity.is_some(), "el DDL se aplicó pero la columna no quedó como identidad");

        // 2) Y, que es lo que de verdad importa, el motor numera solo.
        let n = inserta_sin_id(&cfg, "sin_identidad").await;
        assert!(n > 0, "la identidad no numera: el id salió {n}");
        println!("insertada sin dar el id → quedó id={n}");
    }

    /// Deja el escenario como lo necesitan las dos pruebas de abajo.
    ///
    /// Se rehace en cada pasada a proposito: en MySQL no hay vuelta atras, asi
    /// que una prueba que dependiera de una siembra hecha fuera solo valdria la
    /// primera vez. Que una prueba se pueda repetir no es un lujo; si no, lo
    /// que dice la segunda vez no significa nada.
    async fn prepara_escenario(cfg: &ConnectionConfig) {
        let b = q(&cfg.database);
        let mut sin_base = cfg.clone();
        sin_base.database = String::new();
        let mut conn = connect(&sin_base).await.expect("no se pudo conectar");
        for sql in [
            format!("DROP DATABASE IF EXISTS {b}"),
            format!("CREATE DATABASE {b}"),
            format!("CREATE TABLE {b}.con_filas (id INT NOT NULL PRIMARY KEY, sobra VARCHAR(60))"),
            format!("INSERT INTO {b}.con_filas VALUES (1, 'dato que no se puede perder')"),
            format!("CREATE TABLE {b}.antes (n INT)"),
            format!("CREATE TABLE {b}.sin_identidad (id INT NOT NULL PRIMARY KEY, nombre VARCHAR(40))"),
        ] {
            conn.query_drop(sql.as_str()).await.unwrap_or_else(|e| panic!("preparando «{sql}»: {e}"));
        }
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
        let cfg = match cfg_del_guardia("guardia_identidad") {
            Some(c) => c,
            None => {
                println!("sin servidor: no se hace nada");
                return;
            }
        };
        prepara_escenario(&cfg).await;

        // El destino es lo que hay en el servidor. El origen es lo que
        // queremos: `con_filas` sin `sobra`, y `antes` con una columna nueva
        // que no pone en riesgo nada.
        let destino = read_schema(&cfg).await.expect("no se pudo leer el esquema");
        let mut origen = destino.clone();
        // Igual que arriba: solo las tablas de la base de ESTA prueba.
        for t in origen.tables.iter_mut().filter(|t| t.schema == cfg.database) {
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
        // Y AQUI tambien por esquema. Sin esto la prueba buscaba la primera
        // tabla con ese nombre de todo el servidor, que puede ser la de la base
        // de la prueba de al lado: leia una `antes` donde nadie habia aplicado
        // nada y concluia que el motor habia revertido. Un rojo que no era del
        // motor sino de la busqueda.
        let tabla = |n: &str| {
            despues
                .tables
                .iter()
                .find(|t| t.name == n && t.schema == cfg.database)
                .unwrap_or_else(|| panic!("falta la tabla {n} en {}", cfg.database))
                .clone()
        };
        assert!(
            tabla("con_filas").columns.iter().any(|c| c.name == "sobra"),
            "el guardia no frenó el DROP: la columna con datos se perdió"
        );
        let filas = cuenta_filas(&cfg, "con_filas").await;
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

    /// Aplica la semilla del repositorio, para que la prueba de abajo no
    /// dependa de que alguien la haya corrido a mano.
    ///
    /// Se lee del archivo en vez de copiarla aqui para que haya UNA sola
    /// definicion del escenario: la que esta en `scripts/semillas/` y que el
    /// LEEME explica. Dos copias se separan, y la que se separa en silencio es
    /// siempre la que no estas mirando.
    async fn siembra_las_filas(cfg: &ConnectionConfig) {
        aplica_semilla(cfg, concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/semillas/mysql.sql")).await;
    }

    /// Siembra el escenario de SINCRONIZACIÓN: dos copias que se diferencian.
    async fn siembra_la_sincronizacion(cfg: &ConnectionConfig) {
        aplica_semilla(cfg, concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/semillas/mysql-sincro.sql")).await;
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
        let mut cfg = match cfg_del_entorno() {
            Some(c) => c,
            None => {
                println!("sin SCHEMIR_MYSQL_HOST: no se hace nada");
                return;
            }
        };
        siembra_la_sincronizacion(&cfg).await;
        // En MySQL el «esquema» ES la base, así que para aplicar en `sincro_b`
        // hay que entrar por ella.
        cfg.database = "sincro_b".into();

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

    /// Siembra el escenario de RUTINAS, que corre en los dos motores.
    async fn siembra_las_rutinas(cfg: &ConnectionConfig) {
        aplica_semilla(cfg, concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/semillas/mysql-rutinas.sql")).await;
    }

    /// Deja de un esquema leído SOLO la base que interesa.
    ///
    /// Hace falta porque `read_schema` lee TODAS las bases del servidor, y las
    /// pruebas corren a la vez: sin esto, comparar dos lecturas traería los
    /// cambios que otra prueba está haciendo en SU base y el script intentaría
    /// aplicarlos. Es la misma lección que costó cara en PostgreSQL, dicha aquí
    /// en una línea por prueba.
    fn solo(e: &schemir_core::Schema, base: &str) -> schemir_core::Schema {
        let mut s = e.clone();
        s.tables.retain(|t| t.schema == base);
        s.views.retain(|v| v.schema == base);
        s.procedures.retain(|r| r.schema == base);
        s.functions.retain(|r| r.schema == base);
        s.foreign_keys.retain(|f| f.from_table.starts_with(&format!("{base}.")));
        s.indexes.retain(|i| i.table.starts_with(&format!("{base}.")));
        s.checks.retain(|c| c.table.starts_with(&format!("{base}.")));
        s.triggers.retain(|t| t.schema == base);
        s.sequences.retain(|q| q.schema == base);
        s.user_types.retain(|u| u.schema == base);
        s
    }

    /// El `CREATE` de rutinas que Schemir REARMA, ¿lo acepta el motor?
    ///
    /// Las rutinas no se leen con `SHOW CREATE PROCEDURE` sino rearmando el
    /// encabezado desde `information_schema.ROUTINES` y `PARAMETERS`, para
    /// leerlas todas con dos consultas en vez de una por rutina. Eso quiere
    /// decir que el `CREATE` que Schemir escribe **no es el que dio el motor**:
    /// es uno que Schemir compone. Hasta ahora solo estaba comprobado que el
    /// texto se parecía al esperado, que es volver a mirar el freno sin pisarlo.
    ///
    /// Aquí se pisa: se tiran las rutinas, se le pide a Schemir el script que
    /// las repone, se APLICA, y después se las LLAMA para ver que hacen lo
    /// mismo. Que el motor acepte el texto no basta: un encabezado que pierda el
    /// `OUT` de un parámetro se aplica igual de bien y deja otra rutina.
    #[tokio::test]
    #[ignore]
    async fn el_create_de_rutinas_rearmado_lo_acepta_el_motor() {
        let mut cfg = match cfg_del_entorno() {
            Some(c) => c,
            None => {
                println!("sin SCHEMIR_MYSQL_HOST: no se hace nada");
                return;
            }
        };
        siembra_las_rutinas(&cfg).await;
        cfg.database = "rutinas".into();

        let antes = solo(&read_schema(&cfg).await.expect("no se pudo leer"), "rutinas");
        assert_eq!(
            antes.functions.len(),
            2,
            "faltan funciones: {:?}",
            antes.functions.iter().map(|r| &r.name).collect::<Vec<_>>()
        );
        assert_eq!(antes.procedures.len(), 1, "falta el procedimiento");
        for r in antes.functions.iter().chain(antes.procedures.iter()) {
            println!("--- {} ---\n{}", r.name, r.definition);
        }

        // Se tiran, y se comprueba que de verdad se fueron: si el DROP fallara
        // en silencio, el script no tendría nada que reponer y la prueba pasaría
        // sin haber probado nada.
        aplica(&cfg, "DROP FUNCTION rutinas.fn_con_igv").await;
        aplica(&cfg, "DROP FUNCTION rutinas.fn_cuantos").await;
        aplica(&cfg, "DROP PROCEDURE rutinas.sp_ajusta").await;
        let vacio = solo(&read_schema(&cfg).await.expect("no se pudo releer"), "rutinas");
        assert!(vacio.functions.is_empty() && vacio.procedures.is_empty(), "el DROP no se llevó las rutinas");

        let o = schemir_core::CompareOptions::default();
        let script = schemir_core::generate_sync_script_opts(&antes, &vacio, DIALECTO, &o);
        println!("--- script ---\n{}\n--------------", script.trim());
        apply_script(&cfg, &script)
            .await
            .unwrap_or_else(|e| panic!("el motor RECHAZÓ el CREATE rearmado: {e}\n{script}"));

        let despues = solo(&read_schema(&cfg).await.expect("no se pudo releer"), "rutinas");
        let nombres = |e: &schemir_core::Schema| {
            let mut v: Vec<String> = e.functions.iter().chain(e.procedures.iter()).map(|r| r.name.clone()).collect();
            v.sort();
            v
        };
        assert_eq!(nombres(&despues), nombres(&antes), "no volvieron las mismas rutinas");

        // Y lo que de verdad importa: que HAGAN lo mismo. Un encabezado que
        // pierda un parámetro o le cambie el modo se aplica sin quejarse.
        let r = uno(&cfg, "SELECT rutinas.fn_con_igv(100.00, 0.1800)").await;
        assert_eq!(r, "118.00", "la función repuesta calcula otra cosa: {r}");
        let n = uno(&cfg, "SELECT rutinas.fn_cuantos()").await;
        assert_eq!(n, "1", "la función sin parámetros repuesta da {n}");

        // El procedimiento, con sus tres modos. Si el rearmado perdiera el `OUT`
        // o el `INOUT`, esto falla al llamarlo.
        //
        // Las tres sentencias van en LA MISMA conexión: en MySQL una variable de
        // usuario (`@nom`) vive en la sesión, así que abrir una conexión por
        // sentencia las dejaba todas en nulo, y parecía que el procedimiento no
        // devolvía nada cuando lo que fallaba era la prueba.
        let salida = {
            let mut conn = connect(&cfg).await.expect("no se pudo conectar");
            for sql in ["SET @nom = NULL, @veces = 5", "CALL rutinas.sp_ajusta(1, @nom, @veces)"] {
                conn.query_drop(sql).await.unwrap_or_else(|e| panic!("falló «{sql}»: {e}"));
            }
            let v: Option<Option<String>> =
                conn.query_first("SELECT CONCAT(@nom, '/', @veces)").await.expect("no se pudo leer la salida");
            v.flatten().unwrap_or_else(|| "(nulo)".into())
        };
        assert_eq!(salida, "Ana/6", "el procedimiento repuesto no devuelve por OUT/INOUT: {salida}");
        println!("las tres rutinas repuestas hacen lo mismo que las de origen");
    }

    /// Una sentencia suelta contra el servidor.
    async fn aplica(cfg: &ConnectionConfig, sql: &str) {
        let mut conn = connect(cfg).await.expect("no se pudo conectar");
        conn.query_drop(sql).await.unwrap_or_else(|e| panic!("falló «{sql}»: {e}"));
    }

    /// Un solo valor, como texto.
    async fn uno(cfg: &ConnectionConfig, sql: &str) -> String {
        let mut conn = connect(cfg).await.expect("no se pudo conectar");
        let v: Option<Option<String>> = conn.query_first(sql).await.unwrap_or_else(|e| panic!("falló «{sql}»: {e}"));
        v.flatten().unwrap_or_else(|| "(nulo)".into())
    }

    /// Los índices por EXPRESIÓN: leerlos de verdad y volver a crearlos.
    ///
    /// Antes se leía una marca de relleno, `(expresión 1)`, en el sitio del
    /// nombre de columna. Como marca se veía —el índice no parecía igual que
    /// otro—, pero el modelo se quedaba con un nombre de columna INVENTADO, y lo
    /// que salía del generador era CREATE INDEX … (`(expresión 1)`): un
    /// identificador entrecomillado que no existe y que el motor rechaza. O sea
    /// que estos índices no se podían reproducir, y nada lo decía.
    ///
    /// Solo corre contra MySQL. En MariaDB no existen: allí se hace una columna
    /// virtual y se indexa esa, así que `information_schema.STATISTICS` ni
    /// siquiera tiene la columna `EXPRESSION`.
    #[tokio::test]
    #[ignore]
    async fn los_indices_por_expresion_se_leen_y_se_vuelven_a_crear() {
        let mut cfg = match cfg_del_entorno() {
            Some(c) => c,
            None => {
                println!("sin SCHEMIR_MYSQL_HOST: no se hace nada");
                return;
            }
        };
        // La misma pregunta que se hace el lector, y por lo mismo: si el
        // servidor no publica expresiones es que no las tiene.
        //
        // Se pregunta SIN base, y eso importa: es una pregunta sobre el SERVIDOR,
        // no sobre una base, y atarla a `SCHEMIR_MYSQL_DB` hacía que la prueba se
        // cayera con «Unknown database» en un servidor recién levantado, donde esa
        // base aún no existe porque la crea otra prueba. El rojo decía «no se pudo
        // conectar» y no tenía nada que ver con los índices por expresión.
        {
            let sin_base = ConnectionConfig { database: String::new(), ..cfg.clone() };
            let mut conn = connect(&sin_base).await.expect("no se pudo conectar");
            if !publica_expresiones(&mut conn).await {
                println!("este servidor no tiene índices por expresión (MariaDB): no se hace nada");
                return;
            }
        }
        // Su propia base, y no un añadido a la de las rutinas: las dos pruebas
        // corren a la vez y las dos semillas empiezan por `DROP DATABASE`, así
        // que compartirla era una tirándole el escenario a la otra. Pasó, y el
        // rojo caía AQUÍ aunque la culpa fuera de la de al lado: 10 pasadas
        // rojas de 10 en cuanto se corrieron juntas.
        aplica_semilla(&cfg, concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/semillas/mysql-indices-expresion.sql"))
            .await;
        cfg.database = "expresiones".into();

        let antes = solo(&read_schema(&cfg).await.expect("no se pudo leer"), "expresiones");
        let idx = |e: &schemir_core::Schema, n: &str| {
            e.indexes
                .iter()
                .find(|i| i.name == n)
                .unwrap_or_else(|| {
                    panic!("falta el índice {n}: {:?}", e.indexes.iter().map(|i| &i.name).collect::<Vec<_>>())
                })
                .clone()
        };

        // La expresión de verdad, no una marca.
        let minus = idx(&antes, "ix_minus");
        assert_eq!(minus.columns.len(), 1, "{minus:?}");
        assert!(
            minus.columns[0].to_lowercase().contains("lower"),
            "no se leyó la expresión, se leyó {:?}",
            minus.columns[0]
        );
        assert!(
            schemir_core::Index::es_expresion(&minus.columns[0]),
            "la expresión tiene que venir entre paréntesis: {:?}",
            minus.columns[0]
        );

        // Y el mixto: una columna de verdad Y una expresión en el mismo índice.
        // Aquí es donde una marca dejaba un índice que parecía otro.
        let mixto = idx(&antes, "ix_mixto");
        assert_eq!(mixto.columns.len(), 2, "{mixto:?}");
        assert_eq!(mixto.columns[0], "precio", "la columna normal del mixto");
        assert!(
            schemir_core::Index::es_expresion(&mixto.columns[1]),
            "la segunda pieza del mixto tenía que ser expresión: {mixto:?}"
        );
        println!("ix_minus = {:?}\nix_mixto = {:?}", minus.columns, mixto.columns);

        // Se tiran y se le pide a Schemir que los reponga.
        aplica(&cfg, "DROP INDEX ix_minus ON expresiones.cliente").await;
        aplica(&cfg, "DROP INDEX ix_mixto ON expresiones.cliente").await;
        let sin = solo(&read_schema(&cfg).await.expect("no se pudo releer"), "expresiones");
        assert_eq!(sin.indexes.len(), antes.indexes.len() - 2, "el DROP no se los llevó");

        let o = schemir_core::CompareOptions::default();
        let script = schemir_core::generate_sync_script_opts(&antes, &sin, DIALECTO, &o);
        println!("--- script ---\n{}\n--------------", script.trim());
        apply_script(&cfg, &script)
            .await
            .unwrap_or_else(|e| panic!("el motor RECHAZÓ el CREATE INDEX por expresión: {e}\n{script}"));

        // Y que lo repuesto sea LO MISMO, no algo parecido: la firma de la clave
        // compara pieza a pieza, con su orden y su prefijo.
        let despues = solo(&read_schema(&cfg).await.expect("no se pudo releer"), "expresiones");
        for n in ["ix_minus", "ix_mixto"] {
            assert_eq!(
                idx(&despues, n).key_signature(),
                idx(&antes, n).key_signature(),
                "el índice {n} volvió distinto"
            );
        }
        println!("los dos índices por expresión volvieron iguales");
    }

    /// Siembra el escenario de ESQUEMA, el que la prueba de abajo recorre.
    async fn siembra_la_tienda(cfg: &ConnectionConfig) {
        aplica_semilla(cfg, concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/semillas/mysql-tienda.sql")).await;
    }

    /// Aplica un archivo de `scripts/semillas/` contra el servidor.
    ///
    /// Se conecta SIN base: la semilla crea las suyas y hace `USE`, así que
    /// pedir una base de entrada obligaría a que ya existiera antes de
    /// crearla. Y va sentencia a sentencia por `split_statements`, que es el
    /// mismo troceo que usa `apply_script`, no el cliente `mysql`: así la
    /// prueba no depende de tener un cliente instalado ni de que el de la
    /// imagen use la codificación correcta.
    async fn aplica_semilla(cfg: &ConnectionConfig, ruta: &str) {
        let sql = std::fs::read_to_string(ruta).unwrap_or_else(|e| panic!("no se pudo leer {ruta}: {e}"));
        let mut sin_base = cfg.clone();
        sin_base.database = String::new();
        let mut conn = connect(&sin_base).await.expect("no se pudo conectar");
        for stmt in split_statements(&sql) {
            conn.query_drop(stmt.as_str())
                .await
                .unwrap_or_else(|e| panic!("sembrando «{}»: {e}", &stmt[..stmt.len().min(60)]));
        }
    }

    /// Lo que un servidor de verdad devuelve al leer FILAS.
    ///
    /// `prueba_a` y `prueba_b` son identicas a proposito: cualquier diferencia
    /// que salga aqui es un fallo de lectura, no un cambio de datos. Es la
    /// unica forma de pillar lo de BIT, que ninguna prueba de mesa veia porque
    /// todas parten de valores escritos a mano.
    #[tokio::test]
    #[ignore]
    async fn lee_las_filas_de_un_servidor_de_verdad() {
        let mut cfg = match cfg_del_entorno() {
            Some(c) => c,
            None => {
                println!("sin SCHEMIR_MYSQL_HOST: no se hace nada");
                return;
            }
        };
        siembra_las_filas(&cfg).await;
        cfg.database = "prueba_a".into();
        let a = read_table_data(&cfg, "prueba_a.tipos").await.expect("no se pudo leer A");
        cfg.database = "prueba_b".into();
        let b = read_table_data(&cfg, "prueba_b.tipos").await.expect("no se pudo leer B");

        let celda = |t: &schemir_core::DataTable, fila: usize, col: &str| -> Option<String> {
            let i = t.columns.iter().position(|c| c.name == col).unwrap_or_else(|| panic!("falta la columna {col}"));
            t.rows[fila].get(i).cloned().flatten()
        };

        // BIT: el valor numerico, no los bytes. `b'10101010'` son 170.
        // MySQL devolvia NULL aqui y MariaDB «?», cada uno lo suyo.
        assert_eq!(celda(&a, 0, "bits").as_deref(), Some("170"), "BIT mal leido");
        assert_eq!(celda(&a, 1, "bits").as_deref(), Some("1"), "BIT mal leido");
        assert_eq!(celda(&a, 2, "bits"), None, "un BIT nulo tiene que seguir siendo nulo");

        // El texto, con acentos y emoji, entero.
        let t = celda(&a, 0, "t").expect("sin texto");
        assert!(t.contains("líneas"), "acentos perdidos: {t:?}");
        assert!(t.contains('\u{1F600}'), "emoji perdido: {t:?}");
        assert!(t.contains('\n'), "salto de linea perdido: {t:?}");

        // Los binarios, en hexadecimal y en mayusculas.
        assert_eq!(celda(&a, 0, "dato").as_deref(), Some("DEADBEEF"));

        // Y lo que de verdad importa: dos tablas iguales salen iguales.
        let cmp = schemir_core::compare_table_data(&a, &b, DIALECTO);
        assert_eq!(
            (cmp.equal, cmp.different, cmp.only_in_left, cmp.only_in_right),
            (3, 0, 0, 0),
            "dos tablas identicas no salieron iguales: {cmp:?}"
        );
    }

    /// Sin servidor: como se PIDE un BIT, que es lo que estaba mal.
    #[test]
    fn un_bit_se_pide_como_numero_y_no_como_texto() {
        assert_eq!(data_cast("b", "bit(8)"), "CAST(`b` + 0 AS CHAR) AS `b`");
        // Los demas no cambian.
        assert_eq!(data_cast("n", "int"), "CAST(`n` AS CHAR) AS `n`");
        assert_eq!(data_cast("f", "blob"), "UPPER(HEX(`f`)) AS `f`");
    }

    #[tokio::test]
    #[ignore]
    async fn lee_de_un_servidor_de_verdad_lo_que_dice_que_lee() {
        let mut cfg = match cfg_del_entorno() {
            Some(c) => c,
            None => {
                println!("sin SCHEMIR_MYSQL_HOST: no se hace nada");
                return;
            }
        };
        // El escenario se siembra aquí, en cada pasada.
        //
        // Antes se sembraba a mano y nunca entró al repositorio, así que esta
        // prueba solo corría en la máquina donde se escribió —y una prueba que
        // solo corre en un sitio no es una prueba, es un recuerdo—. Peor: contra
        // un servidor limpio no se saltaba, FALLABA, y un rojo que no es un
        // fallo del programa es el que enseña a no mirar los rojos.
        //
        // La semilla rehace las dos bases desde cero (`DROP DATABASE IF
        // EXISTS`) en vez de crearlas si faltan. Cuesta un segundo y ahorra el
        // problema que ya dieron las pruebas del guardia: en MySQL un DDL no se
        // deshace, así que un escenario a medio aplicar se queda a medias para
        // siempre y la segunda pasada encuentra algo distinto de lo que espera.
        siembra_la_tienda(&cfg).await;
        // Y la base se dice aquí, no por `SCHEMIR_MYSQL_DB`: la prueba recorre
        // un escenario propio y no tiene sentido que dependa de que quien la
        // lanza acierte con la variable. `read_schema` lee todas las bases del
        // servidor de todas formas; esta solo es por dónde entra.
        cfg.database = "tienda".into();
        let e = read_schema(&cfg).await.expect("no se pudo leer el esquema");
        let tabla = |q: &str| {
            e.tables.iter().find(|t| t.qualified_name() == q).unwrap_or_else(|| panic!("falta la tabla {q}")).clone()
        };
        let col = |t: &Table, n: &str| {
            t.columns.iter().find(|c| c.name == n).unwrap_or_else(|| panic!("falta la columna {n}")).clone()
        };

        // --- AUTO_INCREMENT: se lee como identidad -----------------------
        let cliente = tabla("tienda.cliente");
        let id = col(&cliente, "id");
        let ident = id.identity.expect("`id` es AUTO_INCREMENT y no se leyó como identidad");
        assert_eq!((ident.seed, ident.increment), (1, 1));

        // --- Clave primaria compuesta ------------------------------------
        let linea = tabla("tienda.linea");
        let pk: Vec<&str> = linea.columns.iter().filter(|c| c.is_primary_key).map(|c| c.name.as_str()).collect();
        assert_eq!(pk, vec!["pedido_id", "linea_no"], "la PK compuesta de `linea`");

        // --- Columna generada --------------------------------------------
        let pedido = tabla("tienda.pedido");
        let calc = col(&pedido, "total_con_iva").computed.expect("`total_con_iva` es generada");
        assert!(calc.persisted, "se declaró STORED, así que es persistida");
        assert!(calc.expression.contains("1.21"), "la expresión: {}", calc.expression);

        // --- Una foránea de una columna es de UNA columna ----------------
        //
        // Esta aserción parece de perogrullo y no lo es: el mapa de foráneas
        // se indexaba solo por el nombre de la restricción, y como aquí se leen
        // todas las bases del servidor, `tienda.fk_pedido_cliente` y
        // `tienda_dst.fk_pedido_cliente` caían en la misma entrada y apilaban
        // sus columnas. Salía `(cliente_id, cliente_id)` y una de las dos
        // foráneas se perdía. Con una sola base no se ve.
        let fk = |q: &str, n: &str| {
            e.foreign_keys
                .iter()
                .find(|k| k.from_table == q && k.name == n)
                .unwrap_or_else(|| panic!("falta la foránea {n} en {q}"))
                .clone()
        };
        let pc = fk("tienda.pedido", "fk_pedido_cliente");
        assert_eq!(pc.from_columns, vec!["cliente_id"]);
        assert_eq!(pc.to_columns, vec!["id"]);
        assert_eq!(pc.to_table, "tienda.cliente");
        // Y la del otro esquema sigue existiendo, aparte.
        let pc2 = fk("tienda_dst.pedido", "fk_pedido_cliente");
        assert_eq!(pc2.to_table, "tienda_dst.cliente");

        // --- Y una compuesta sigue siendo de dos, y en orden --------------
        let ce = fk("tienda.envio", "fk_envio_linea");
        assert_eq!(ce.from_columns, vec!["pedido_id", "linea_no"]);
        assert_eq!(ce.to_columns, vec!["pedido_id", "linea_no"]);

        // --- Índice descendente ------------------------------------------
        // El ROADMAP lo daba por sin ver fuera de SQLite. El motor lo devuelve.
        let ix = e
            .indexes
            .iter()
            .find(|i| i.name == "ix_pedido_cliente_fecha" && i.table == "tienda.pedido")
            .expect("falta el índice");
        assert_eq!(ix.columns, vec!["cliente_id", "fecha"]);
        assert_eq!(ix.descending, vec![false, true], "`fecha DESC` tiene que llegar marcada");

        // --- El prefijo de un indice sobrevive a la lectura ---------------
        // `ix_cliente_nombre (nombre(20))` indexa veinte caracteres, no la
        // columna. Se perdia al leer, asi que el script lo recreaba entero
        // —otro indice— y dos esquemas que solo se diferenciaban en el
        // prefijo salian iguales.
        let pre = e
            .indexes
            .iter()
            .find(|i| i.name == "ix_cliente_nombre" && i.table == "tienda.cliente")
            .expect("falta el indice por prefijo");
        assert_eq!(pre.prefixes, vec![Some(20)], "el prefijo tiene que llegar");
        assert_eq!(pre.key_signature(), "nombre(20)", "y tiene que entrar en la firma que se compara");

        // --- El indice que se hace MySQL solo no cuenta como tuyo ----------
        // El motor crea uno por cada foranea sin indice que le sirva y le pone
        // el nombre de la restriccion. Salia como indice del usuario: una base
        // con la foranea cubierta por un indice propio y otra sin cubrir daban
        // diferencia, y el script hacia CREATE INDEX de lo que el motor pone
        // por su cuenta. En `tienda` no aparece porque ix_pedido_cliente_fecha
        // ya le sirve; en `tienda_dst`, que no lo tiene, el motor lo crea.
        assert!(
            !e.indexes.iter().any(|i| i.name == "fk_pedido_cliente"),
            "el indice implicito de la foranea no debe salir: {:?}",
            e.indexes.iter().map(|i| format!("{}.{}", i.table, i.name)).collect::<Vec<_>>()
        );

        // --- CHECK, disparador y rutinas ----------------------------------
        assert!(e.checks.iter().any(|c| c.name == "ck_cliente_saldo" && c.table == "tienda.cliente"));
        assert!(e.triggers.iter().any(|t| t.name == "tr_linea_antes_insertar" && t.table == "tienda.linea"));
        let sp = e.procedures.iter().find(|p| p.name == "sp_total_cliente").expect("falta el procedimiento");
        // Se rearma desde ROUTINES + PARAMETERS, no desde SHOW CREATE: lo que
        // hay que ver es que los parámetros salgan con su modo y su tipo.
        assert!(sp.definition.contains("IN `p_cliente` int"), "{}", sp.definition);
        assert!(sp.definition.contains("OUT `p_total` decimal(14,2)"), "{}", sp.definition);
        let fn_iva = e.functions.iter().find(|f| f.name == "fn_iva" && f.schema == "tienda").expect("falta la función");
        assert!(fn_iva.definition.contains("RETURNS decimal(12,2)"), "{}", fn_iva.definition);
    }
    #[test]
    fn el_select_de_datos_pide_el_texto_al_motor() {
        let cols = vec![
            ("id".to_string(), "int".to_string()),
            ("nombre".to_string(), "varchar(80)".to_string()),
            ("alta".to_string(), "datetime".to_string()),
            ("foto".to_string(), "varbinary(255)".to_string()),
        ];
        let sql = data_select("tienda", "cliente", &cols);
        assert!(sql.contains("CAST(`id` AS CHAR) AS `id`"), "{sql}");
        assert!(sql.contains("CAST(`alta` AS CHAR) AS `alta`"), "{sql}");
        // El binario por HEX: un CAST AS CHAR habria devuelto los bytes
        // crudos, que no son texto valido. Y PELADO, sin `0x`: el prefijo lo
        // pone luego el generador segun el motor.
        assert!(sql.contains("UPPER(HEX(`foto`)) AS `foto`"), "{sql}");
        assert!(!sql.contains("0x"), "{sql}");
        assert!(sql.ends_with("FROM `tienda`.`cliente`"), "{sql}");
    }

    #[test]
    fn el_tipo_dice_como_se_entrecomilla_al_escribir_el_insert() {
        // `tinyint(1)` es como MySQL escribe BOOLEAN.
        assert!(matches!(mysql_kind("tinyint(1)"), ColumnKind::Bool));
        // Pero `tinyint(3)` es un numero y no un booleano.
        assert!(matches!(mysql_kind("tinyint(3)"), ColumnKind::Numeric));
        assert!(matches!(mysql_kind("int unsigned"), ColumnKind::Numeric));
        assert!(matches!(mysql_kind("decimal(10,2)"), ColumnKind::Numeric));
        assert!(matches!(mysql_kind("varbinary(16)"), ColumnKind::Blob));
        assert!(matches!(mysql_kind("longblob"), ColumnKind::Blob));
        assert!(matches!(mysql_kind("varchar(80)"), ColumnKind::Text));
        assert!(matches!(mysql_kind("json"), ColumnKind::Text));
    }

    /// En MySQL la contrabarra ES un escape dentro de una cadena, al reves que
    /// en los otros tres motores. Escapar solo la comilla no bastaria.
    #[test]
    fn el_literal_escapa_tambien_la_contrabarra() {
        assert_eq!(q_lit("tienda"), "'tienda'");
        assert_eq!(q_lit("O'Brien"), "'O''Brien'");
        assert_eq!(q_lit("c:\\tmp"), "'c:\\\\tmp'");
        // Sin escapar la contrabarra, esta cadena cerraria la comilla.
        assert_eq!(q_lit("x\\'; DROP TABLE y --"), "'x\\\\''; DROP TABLE y --'");
    }

    #[test]
    fn entrecomilla_y_escapa_el_acento_grave() {
        assert_eq!(q("clientes"), "`clientes`");
        assert_eq!(q("ra`ro"), "`ra``ro`");
        assert_eq!(qname("tienda", "clientes"), "`tienda`.`clientes`");
    }

    #[test]
    fn el_marcador_de_esquemas_del_sistema_se_expande() {
        let sql = expand("WHERE TABLE_SCHEMA NOT IN (SYSTEM_SCHEMAS)");
        assert!(sql.contains("'mysql'"), "{sql}");
        assert!(sql.contains("'performance_schema'"), "{sql}");
        assert!(!sql.contains("SYSTEM_SCHEMAS"), "{sql}");
    }

    #[test]
    fn el_default_de_texto_recupera_sus_comillas() {
        assert_eq!(default_literal(&Some("hola".into()), ""), Some("'hola'".into()));
        assert_eq!(default_literal(&Some("d'Arc".into()), ""), Some("'d''Arc'".into()));
    }

    #[test]
    fn el_default_numerico_o_de_expresion_va_tal_cual() {
        assert_eq!(default_literal(&Some("0".into()), ""), Some("0".into()));
        assert_eq!(default_literal(&Some("-1.5".into()), ""), Some("-1.5".into()));
        assert_eq!(default_literal(&Some("CURRENT_TIMESTAMP".into()), ""), Some("CURRENT_TIMESTAMP".into()));
        // MySQL 8 marca así los defaults por expresión.
        assert_eq!(default_literal(&Some("(1 + 1)".into()), "DEFAULT_GENERATED"), Some("(1 + 1)".into()));
    }

    #[test]
    fn sin_default_no_hay_literal() {
        assert_eq!(default_literal(&None, ""), None);
    }

    #[test]
    fn trocea_por_punto_y_coma() {
        let s = split_statements("CREATE TABLE a (id int);\nDROP TABLE b;\n");
        assert_eq!(s, vec!["CREATE TABLE a (id int)", "DROP TABLE b"]);
    }

    #[test]
    fn respeta_la_directiva_delimiter() {
        let script = "\
DELIMITER $$
CREATE PROCEDURE sp() BEGIN
  SELECT 1;
END$$
DELIMITER ;
DROP TABLE t;
";
        let s = split_statements(script);
        assert_eq!(s.len(), 2, "{s:?}");
        assert!(s[0].starts_with("CREATE PROCEDURE sp() BEGIN"), "{s:?}");
        // El `;` interno del cuerpo NO parte la sentencia.
        assert!(s[0].contains("SELECT 1;"), "{s:?}");
        assert_eq!(s[1], "DROP TABLE t");
    }

    #[test]
    fn descarta_los_bloques_de_solo_comentarios() {
        // Un script sin SQL (solo el encabezado de Schemir, o el comentario que
        // deja cuando no hay nada que sincronizar) no manda nada al servidor.
        let solo_comentarios = "-- Script generado por Schemir\n-- Sin diferencias.\n";
        assert!(split_statements(solo_comentarios).is_empty());
    }

    #[test]
    fn los_comentarios_viajan_con_su_sentencia() {
        // Los comentarios que preceden a una sentencia quedan dentro de ella;
        // MySQL los acepta y así el que lea el log ve de qué sección venía.
        let script = "-- ─── Tablas eliminadas ───\nDROP TABLE t;\n";
        let s = split_statements(script);
        assert_eq!(s.len(), 1, "{s:?}");
        assert!(s[0].ends_with("DROP TABLE t"), "{s:?}");
    }
}
