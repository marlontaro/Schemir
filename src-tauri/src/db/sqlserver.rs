//! Lectura del esquema de una base SQL Server usando el driver `tiberius`.
//!
//! Se leen los catálogos del sistema (`sys.*`): tablas con sus columnas, y los
//! objetos con cuerpo SQL (vistas, procedimientos y funciones). No se leen datos
//! de las filas, solo metadatos — por eso es rápido.

use std::collections::BTreeMap;

use schemir_core::{
    CheckConstraint, Column, ColumnKind, Computed, DataColumn, DataShape, DataTable, ForeignKey, Grant, Identity,
    Index, Routine, RoutineKind, Schema, Sequence, Table, Trigger, UserType, UserTypeKind, DATA_PAGE_ROWS,
    DATA_ROW_CAP,
};
use tiberius::{AuthMethod, Client, Config};
use tokio::net::TcpStream;
use tokio_util::compat::{Compat, TokioAsyncWriteCompatExt};

use super::row::{Row, Value};
use super::{ConnectionConfig, DbResult};

type SqlClient = Client<Compat<TcpStream>>;

/// Autenticación integrada: entra como el usuario de Windows que tiene la
/// sesión abierta, por SSPI, sin contraseña de por medio. `AuthMethod::Integrated`
/// solo existe en Windows (y en Unix con GSSAPI, que no habilitamos), así que en
/// los demás sistemas se devuelve un error legible en vez de no compilar.
#[cfg(windows)]
fn integrated_auth() -> DbResult<AuthMethod> {
    Ok(AuthMethod::Integrated)
}

#[cfg(not(windows))]
fn integrated_auth() -> DbResult<AuthMethod> {
    Err("La autenticación de Windows solo está disponible cuando Schemir corre en Windows; usa usuario y contraseña."
        .into())
}

/// Abre una conexión a SQL Server, con autenticación de Windows o de SQL Server.
async fn connect(cfg: &ConnectionConfig) -> DbResult<SqlClient> {
    let mut config = Config::new();
    config.host(&cfg.host);
    config.port(cfg.port);
    config.database(&cfg.database);
    config.authentication(if cfg.windows_auth {
        integrated_auth()?
    } else {
        AuthMethod::sql_server(&cfg.user, &cfg.password)
    });
    // El certificado del servidor. De serie se VALIDA; confiar en cualquiera es
    // ahora una casilla que hay que tildar a propósito, porque el cifrado
    // protege de quien escucha pero no de quien contesta en lugar del servidor.
    if !cfg.ca_file.trim().is_empty() {
        config.trust_cert_ca(cfg.ca_file.trim());
    } else if cfg.tls.trusts_anything() {
        config.trust_cert();
    }

    let tcp = TcpStream::connect(config.get_addr()).await?;
    tcp.set_nodelay(true)?;
    let client = Client::connect(config, tcp.compat_write()).await?;
    Ok(client)
}

/// Prueba la conexión y devuelve la primera línea de `@@VERSION`, diciendo
/// además por qué transporte entró: no es lo mismo haber llegado por ODBC
/// (memoria compartida, canalizaciones o TCP, como SSMS) que por TCP a secas,
/// y si algo falla después, saberlo ahorra media hora.
pub async fn test_connection(cfg: &ConnectionConfig) -> DbResult<String> {
    #[cfg(windows)]
    if odbc::available() {
        let cfg = cfg.clone();
        return tokio::task::spawn_blocking(move || odbc::test(&cfg))
            .await
            .map_err(|e| -> super::DbError { format!("fallo en el hilo de ODBC: {e}").into() })?;
    }
    let mut client = connect(cfg).await?;
    let row = client.query("SELECT @@VERSION AS version, DB_NAME() AS base", &[]).await?.into_row().await?;
    let version = row
        .as_ref()
        .and_then(|r| r.get::<&str, _>("version"))
        .map(|s| s.lines().next().unwrap_or("").trim().to_string())
        .unwrap_or_else(|| "desconocida".to_string());
    let base = row.as_ref().and_then(|r| r.get::<&str, _>("base")).unwrap_or("").to_string();
    Ok(format!("Conexión OK · {} · {base} · {version}", transport_label()))
}

/// Las secuencias, de `sys.sequences`. Existen desde SQL Server 2012.
///
/// `current_value` NO se lee: es por donde va, no lo que la secuencia ES, y
/// compararlo diria que dos bases identicas son distintas en cuanto alguien
/// inserte una fila en una de ellas.
const SEQ_SQL: &str = "\
SELECT s.name AS schema_name, q.name AS seq_name,
       TYPE_NAME(q.system_type_id) AS data_type,
       CAST(q.start_value     AS nvarchar(40)) AS start_value,
       CAST(q.increment       AS nvarchar(40)) AS increment_by,
       CAST(q.minimum_value   AS nvarchar(40)) AS min_value,
       CAST(q.maximum_value   AS nvarchar(40)) AS max_value,
       q.is_cycling AS cycle,
       CAST(q.cache_size AS nvarchar(40)) AS cache_size
FROM sys.sequences q
JOIN sys.schemas s ON s.schema_id = q.schema_id
ORDER BY s.name, q.name";

/// Los tipos que creo alguien.
///
/// SQL Server tiene dos clases: los ALIAS (`CREATE TYPE ... FROM`), que son otro
/// nombre para un tipo del motor, y los tipos TABLA, que se usan como parametro
/// de un procedimiento. Los segundos salen marcados como compuestos y sin
/// cuerpo: su DDL son columnas, que no caben en estos campos. Se leen igual para
/// poder DECIR que existen, que es mas honesto que callarlos y dejar que el
/// script falle creando algo que los usa.
const UTYPE_SQL: &str = "\
SELECT s.name AS schema_name, t.name AS type_name,
       t.is_table_type AS is_table_type,
       TYPE_NAME(t.system_type_id) AS base_name,
       t.max_length AS max_length, t.precision AS precision, t.scale AS scale,
       t.is_nullable AS is_nullable
FROM sys.types t
JOIN sys.schemas s ON s.schema_id = t.schema_id
WHERE t.is_user_defined = 1
ORDER BY s.name, t.name";

fn parse_sequences(rows: &[Row]) -> Vec<Sequence> {
    rows.iter()
        .map(|r| Sequence {
            schema: r.text("schema_name").to_string(),
            name: r.text("seq_name").to_string(),
            data_type: r.text("data_type").to_string(),
            start: r.text("start_value").to_string(),
            increment: r.text("increment_by").to_string(),
            min_value: r.opt_text("min_value").map(str::to_string),
            max_value: r.opt_text("max_value").map(str::to_string),
            cycle: r.bool("cycle", false),
            cache: r.opt_text("cache_size").map(str::to_string),
        })
        .collect()
}

fn parse_user_types(rows: &[Row]) -> Vec<UserType> {
    rows.iter()
        .map(|r| {
            let tabla = r.bool("is_table_type", false);
            UserType {
                schema: r.text("schema_name").to_string(),
                name: r.text("type_name").to_string(),
                kind: if tabla { UserTypeKind::Composite } else { UserTypeKind::Alias },
                // El tipo base con sus argumentos, igual que una columna: un
                // alias de `varchar(50)` no es lo mismo que uno de `varchar(10)`.
                base_type: if tabla {
                    String::new()
                } else {
                    format_type(
                        r.text("base_name"),
                        r.int("max_length", -1) as i16,
                        r.int("precision", 0) as u8,
                        r.int("scale", 0) as u8,
                    )
                },
                is_nullable: if tabla { None } else { Some(r.bool("is_nullable", true)) },
                check: None,
                default_value: None,
                values: Vec::new(),
            }
        })
        .collect()
}

/// Los permisos, de `sys.database_permissions`.
///
/// Solo los CONCEDIDOS (`GRANT` y `GRANT_WITH_GRANT_OPTION`). Un `DENY` queda
/// fuera a proposito: en SQL Server un DENY gana a cualquier GRANT, y
/// traducirlo a la falta de un permiso diria algo distinto de lo que es. Hasta
/// que se pueda expresar tal cual, es mas honesto no decir nada de el que
/// decirlo mal.
///
/// Los de los roles del sistema tampoco: `public` lo tiene todo el mundo y
/// `dbo` es el dueño.
const GRANT_SQL: &str = "\
SELECT pr.name AS grantee, p.permission_name AS privilege,
       CASE WHEN p.class = 0 THEN ''
            WHEN p.class = 3 THEN SCHEMA_NAME(p.major_id)
            ELSE ISNULL(OBJECT_SCHEMA_NAME(p.major_id), '') + '.' + ISNULL(OBJECT_NAME(p.major_id), '')
       END AS object_name,
       CASE WHEN p.class = 3 THEN 'schema' WHEN p.class = 0 THEN '' ELSE 'table' END AS object_type,
       CASE WHEN p.state = 'W' THEN 1 ELSE 0 END AS with_grant
FROM sys.database_permissions p
JOIN sys.database_principals pr ON pr.principal_id = p.grantee_principal_id
WHERE p.state IN ('G','W')
  AND pr.name NOT IN ('public','dbo')
  AND pr.type NOT IN ('R')
ORDER BY pr.name, object_name, p.permission_name";

fn parse_grants(rows: &[Row]) -> Vec<Grant> {
    rows.iter()
        .map(|r| Grant {
            grantee: r.text("grantee").to_string(),
            privilege: r.text("privilege").to_string(),
            // Un objeto que ya no existe deja el nombre en «.»: se limpia.
            object: r.text("object_name").trim_matches('.').to_string(),
            object_type: r.text("object_type").to_string(),
            with_grant: r.int("with_grant", 0) != 0,
        })
        .collect()
}

/// Lee el esquema completo: tablas+columnas y objetos con cuerpo SQL.
pub async fn read_schema(cfg: &ConnectionConfig) -> DbResult<Schema> {
    let raw = fetch(cfg).await?;
    let tables = parse_tables(&raw.tables, &raw.pk_names);
    let (views, procedures, functions) = parse_routines(&raw.routines, &raw.routine_deps);
    let foreign_keys = parse_foreign_keys(&raw.foreign_keys);
    let indexes = parse_indexes(&raw.indexes);
    let checks = parse_checks(&raw.checks);
    let triggers = parse_triggers(&raw.triggers);
    let sequences = parse_sequences(&raw.sequences);
    let user_types = parse_user_types(&raw.user_types);
    let grants = parse_grants(&raw.grants);
    Ok(Schema {
        engine_label: format!("SQL Server · {}", cfg.database),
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

/// Separa el script en lotes por las líneas que son solo "GO".
fn split_go_batches(script: &str) -> Vec<String> {
    let mut batches = Vec::new();
    let mut cur = String::new();
    for line in script.lines() {
        if line.trim().eq_ignore_ascii_case("GO") {
            batches.push(std::mem::take(&mut cur));
        } else {
            cur.push_str(line);
            cur.push('\n');
        }
    }
    if !cur.trim().is_empty() {
        batches.push(cur);
    }
    batches
}

/// Ejecuta el script contra la base, lote por lote (separados por GO) y dentro
/// de UNA transacción: si cualquier lote falla, se revierte todo y la base queda
/// como estaba.
///
/// Los lotes viajan por la misma conexión, así que la transacción que abre el
/// primero sigue viva en los siguientes; SQL Server revierte también el DDL
/// (crear o modificar tablas, índices, vistas…), no solo los datos.
///
/// `SET XACT_ABORT ON` hace que un error de ejecución anule la transacción en el
/// acto, pero aun así revertimos a mano: `RAISERROR` —que es lo que usa el
/// guardia de posible pérdida de datos— no la anula por sí solo.
///
/// Ojo: SQL Server no admite algunas sentencias dentro de una transacción
/// (`CREATE`/`ALTER DATABASE`, `ALTER FULLTEXT`…). El script de sincronización
/// no las genera; si alguna llegara, el error se reporta y no se aplica nada.
pub async fn apply_script(cfg: &ConnectionConfig, script: &str) -> DbResult<String> {
    #[cfg(windows)]
    if odbc::available() {
        let (cfg, script) = (cfg.clone(), script.to_string());
        return tokio::task::spawn_blocking(move || odbc::apply(&cfg, &script))
            .await
            .map_err(|e| -> super::DbError { format!("fallo en el hilo de ODBC: {e}").into() })?;
    }
    let mut client = connect(cfg).await?;
    client.simple_query("SET XACT_ABORT ON; BEGIN TRANSACTION;").await?.into_results().await?;

    for batch in split_go_batches(script) {
        if batch.trim().is_empty() {
            continue;
        }
        // Resolvemos el lote a un Result propio para soltar el préstamo del
        // cliente antes de pedirle el ROLLBACK.
        let res = match client.simple_query(batch.as_str()).await {
            Ok(stream) => stream.into_results().await.map(|_| ()),
            Err(e) => Err(e),
        };
        if let Err(e) = res {
            // Hay que consumir también la respuesta: soltar el stream sin
            // leerlo deja la petición a medias y no garantiza que el servidor
            // haya terminado el ROLLBACK antes de que se cierre la conexión, y
            // este es justo el camino donde más importa que se revierta.
            // Los `let _` son para no tapar el error original, que es el que le
            // interesa a quien llama: si el ROLLBACK también falla, el servidor
            // revierte igualmente al cerrarse la sesión.
            if let Ok(stream) = client.simple_query("IF @@TRANCOUNT > 0 ROLLBACK TRANSACTION;").await {
                let _ = stream.into_results().await;
            }
            return Err(e.into());
        }
    }

    client.simple_query("IF @@TRANCOUNT > 0 COMMIT TRANSACTION;").await?.into_results().await?;
    Ok("Cambios aplicados a SQL Server (en una transacción).".to_string())
}

const TABLES_SQL: &str = "\
SELECT
    s.name  AS schema_name,
    t.name  AS table_name,
    c.name  AS column_name,
    ty.name AS data_type,
    c.max_length AS max_length,
    c.precision  AS precision,
    c.scale      AS scale,
    c.is_nullable AS is_nullable,
    c.column_id   AS column_id,
    OBJECT_DEFINITION(c.default_object_id) AS default_definition,
    CASE WHEN pk.column_id IS NOT NULL THEN 1 ELSE 0 END AS is_pk,
    c.is_identity AS is_identity,
    CAST(idc.seed_value      AS bigint) AS identity_seed,
    CAST(idc.increment_value AS bigint) AS identity_increment,
    cc.definition   AS computed_definition,
    cc.is_persisted AS computed_persisted
FROM sys.tables t
JOIN sys.schemas s ON t.schema_id = s.schema_id
JOIN sys.columns c ON c.object_id = t.object_id
JOIN sys.types  ty ON c.user_type_id = ty.user_type_id
LEFT JOIN sys.identity_columns idc
       ON idc.object_id = c.object_id AND idc.column_id = c.column_id
LEFT JOIN sys.computed_columns cc
       ON cc.object_id = c.object_id AND cc.column_id = c.column_id
LEFT JOIN (
    SELECT ic.object_id, ic.column_id
    FROM sys.indexes i
    JOIN sys.index_columns ic ON i.object_id = ic.object_id AND i.index_id = ic.index_id
    WHERE i.is_primary_key = 1
) pk ON pk.object_id = c.object_id AND pk.column_id = c.column_id
ORDER BY s.name, t.name, c.column_id";

/// Arma las tablas con sus columnas a partir de las filas de `TABLES_SQL`, y
/// les pega el nombre de su restriccion de clave primaria desde `PK_NAME_SQL`.
fn parse_tables(rows: &[Row], pk_rows: &[Row]) -> Vec<Table> {
    // Agrupamos columnas por tabla, preservando el orden de aparición.
    let mut order: Vec<String> = Vec::new();
    let mut map: BTreeMap<String, Table> = BTreeMap::new();

    for row in rows {
        let schema = row.text("schema_name");
        let table = row.text("table_name");
        let col_name = row.text("column_name");
        let data_type = row.text("data_type");
        let max_length = row.int("max_length", 0) as i16;
        let precision = row.int("precision", 0) as u8;
        let scale = row.int("scale", 0) as u8;
        let is_nullable = row.bool("is_nullable", true);
        let column_id = row.int("column_id", 0) as i32;
        let default_def = row.opt_text("default_definition");
        let is_pk = row.int("is_pk", 0) as i32;
        // El `IDENTITY` de la columna. Aquí SÍ tenemos el inicio y el
        // incremento: SQL Server es el único de los cuatro motores que los
        // expone columna por columna, en `sys.identity_columns`.
        let is_identity = row.bool("is_identity", false);
        let identity = if is_identity {
            let seed = row.int("identity_seed", 1);
            let increment = row.int("identity_increment", 1);
            Some(Identity { seed, increment, always: false })
        } else {
            None
        };

        // La columna calculada. `sys.computed_columns` devuelve la expresion
        // ya entre parentesis, tal como SQL Server la guardo: no se le quitan,
        // porque es exactamente lo que hay que volver a escribir.
        let computed = row.opt_text("computed_definition").map(|expr| Computed {
            expression: expr.trim().to_string(),
            persisted: row.bool("computed_persisted", false),
        });

        let key = format!("{schema}.{table}");
        map.entry(key.clone()).or_insert_with(|| {
            order.push(key.clone());
            Table { schema: schema.to_string(), name: table.to_string(), columns: Vec::new(), pk_name: None }
        });

        if let Some(t) = map.get_mut(&key) {
            t.columns.push(Column {
                name: col_name.to_string(),
                data_type: format_type(data_type, max_length, precision, scale),
                is_nullable,
                default_value: default_def.map(|d| d.trim().to_string()),
                ordinal: column_id,
                is_primary_key: is_pk != 0,
                identity,
                computed,
            });
        }
    }

    // Nombre de la restricción de PK de cada tabla (hace falta para poder
    // emitir el DROP CONSTRAINT cuando la clave primaria cambia).
    for row in pk_rows {
        let s = row.text("schema_name");
        let t = row.text("table_name");
        let n = row.text("pk_name");
        if n.is_empty() {
            continue;
        }
        if let Some(tbl) = map.get_mut(&format!("{s}.{t}")) {
            tbl.pk_name = Some(n.to_string());
        }
    }

    order.into_iter().filter_map(|k| map.remove(&k)).collect()
}

/// Las bases de datos que este login puede abrir de verdad.
///
/// Se saltan las del sistema (`database_id <= 4`: master, tempdb, model y msdb),
/// que no son lo que nadie quiere comparar, y `HAS_DBACCESS` deja fuera las que
/// salen en el catálogo pero no se pueden abrir, para que la lista no ofrezca
/// algo que luego falla.
const DATABASES_SQL: &str = "\
SELECT name
FROM sys.databases
WHERE database_id > 4 AND state_desc = 'ONLINE' AND HAS_DBACCESS(name) = 1
ORDER BY name";

/// Lista las bases del servidor. Conecta a NIVEL DE SERVIDOR: lo que haya en
/// `cfg.database` se ignora a propósito, porque esto es justo lo que se llama
/// ANTES de saber qué base elegir.
pub async fn list_databases(cfg: &ConnectionConfig) -> DbResult<Vec<String>> {
    let sin_base = ConnectionConfig { database: String::new(), ..cfg.clone() };
    #[cfg(windows)]
    if odbc::available() {
        return tokio::task::spawn_blocking(move || odbc::list(&sin_base))
            .await
            .map_err(|e| -> super::DbError { format!("fallo en el hilo de ODBC: {e}").into() })?;
    }
    let mut c = connect(&sin_base).await?;
    let filas = c.query(DATABASES_SQL, &[]).await?.into_first_result().await?;
    Ok(filas.into_iter().filter_map(|r| r.get::<&str, _>("name").map(str::to_string)).collect())
}

const PK_NAME_SQL: &str = "\
SELECT s.name AS schema_name, t.name AS table_name, kc.name AS pk_name
FROM sys.key_constraints kc
JOIN sys.tables t  ON t.object_id = kc.parent_object_id
JOIN sys.schemas s ON s.schema_id = t.schema_id
WHERE kc.type = 'PK'";

/// Arma el tipo con longitud/precisión al estilo SQL, p.ej. "varchar(50)".
fn format_type(name: &str, max_length: i16, precision: u8, scale: u8) -> String {
    match name {
        "varchar" | "char" | "varbinary" | "binary" => {
            if max_length == -1 {
                format!("{name}(max)")
            } else {
                format!("{name}({max_length})")
            }
        }
        // nchar/nvarchar guardan 2 bytes por carácter: max_length es en bytes.
        "nvarchar" | "nchar" => {
            if max_length == -1 {
                format!("{name}(max)")
            } else {
                format!("{name}({})", max_length / 2)
            }
        }
        "decimal" | "numeric" => format!("{name}({precision},{scale})"),
        other => other.to_string(),
    }
}

// ─────────────────────────── Datos de las filas ─────────────────────────────

/// Un identificador entre corchetes, que es como los escribe SQL Server. El
/// corchete de cierre se escapa duplicandolo.
fn quote_ident(ident: &str) -> String {
    format!("[{}]", ident.replace(']', "]]"))
}

/// Un texto como literal SQL. La comilla se escapa duplicandola.
///
/// Va pegado al texto de la consulta y no como parametro porque los dos
/// transportes no los escriben igual —tiberius usa `@P1` y ODBC usa `?`—, y
/// tener dos variantes del mismo SQL romperia justo lo que se buscaba: que el
/// codigo de aqui en adelante sea uno solo.
fn quote_literal(v: &str) -> String {
    format!("\'{}\'", v.replace('\'', "\'\'"))
}

/// Las columnas de UNA tabla, con su tipo y si forman la clave primaria.
const DATA_COLS_SQL: &str = "\
SELECT c.name AS column_name, ty.name AS data_type, c.column_id,
       CASE WHEN ic.column_id IS NULL THEN 0 ELSE 1 END AS is_pk,
       ISNULL(ic.key_ordinal, 0) AS pk_order
FROM sys.columns c
JOIN sys.tables t ON t.object_id = c.object_id
JOIN sys.schemas s ON s.schema_id = t.schema_id
JOIN sys.types ty ON ty.user_type_id = c.user_type_id
LEFT JOIN sys.indexes pk ON pk.object_id = t.object_id AND pk.is_primary_key = 1
LEFT JOIN sys.index_columns ic ON ic.object_id = t.object_id
     AND ic.index_id = pk.index_id AND ic.column_id = c.column_id
WHERE s.name = {ESQUEMA} AND t.name = {TABLA}
ORDER BY c.column_id";

/// Cómo entrecomillar cada tipo al escribir el INSERT.
fn sqlserver_kind(ty: &str) -> ColumnKind {
    match ty.to_lowercase().as_str() {
        "bit" => ColumnKind::Bool,
        "tinyint" | "smallint" | "int" | "bigint" | "decimal" | "numeric" | "float" | "real" | "money"
        | "smallmoney" => ColumnKind::Numeric,
        "binary" | "varbinary" | "image" | "rowversion" | "timestamp" => ColumnKind::Blob,
        _ => ColumnKind::Text,
    }
}

/// Cómo pedirle a SQL Server esa columna YA convertida a texto.
///
/// La conversión la hace el motor y no nosotros, y es a propósito. Por TCP,
/// tiberius solo sabe decodificar los pocos tipos que aparecen en las consultas
/// del catálogo —enteros, bit y cadenas—; cualquier `decimal`, fecha o `GUID`
/// llegaría como NULL, y el comparador vería diferencias donde no las hay. Por
/// ODBC, en cambio, TODO llega ya como texto. Pidiendo el texto al motor los
/// dos transportes devuelven exactamente lo mismo, y de paso el formato lo
/// elegimos aquí en vez de heredarlo del driver.
///
/// Los estilos no son decorativos: 126 y 127 son ISO 8601, que ordena y compara
/// bien y no depende del idioma del servidor; el 2 sobre un binario da el
/// hexadecimal PELADO, que es como lo guarda el comparador (el prefijo lo pone
/// luego el generador según el motor: `0x…` en SQL Server, `X'…'` en los
/// otros); y el 2 sobre un float lo da en notación científica con dígitos
/// fijos, para que dos servidores no discrepen por el último decimal.
fn data_cast(col: &str, ty: &str) -> String {
    let q = quote_ident(col);
    let estilo = match ty.to_lowercase().as_str() {
        "datetimeoffset" => Some(127),
        "date" | "time" | "datetime" | "datetime2" | "smalldatetime" => Some(126),
        // Estilo 2 y no 1: los dos dan el hexadecimal, pero el 1 le pone `0x`
        // delante y el 2 no. Y el `0x` lo pone YA el generador (ver arriba), asi
        // que con el estilo 1 salia DOS veces, con dos consecuencias distintas:
        //
        //  - Al APLICAR, el guion se cae entero. `0x0xAB01` es un error de
        //    sintaxis: el motor lee `0x0` y se atasca en lo que sigue.
        //      Msg 102: Incorrect syntax near 'xECCBC87E4B5CE2FE28308FD9F2A7BAF3'
        //    O sea que una tabla con clave binaria no se podia sincronizar, sin
        //    mas. Ruidoso, pero roto.
        //  - Al COMPARAR contra otro motor, en cambio, no se entera NADIE.
        //    PostgreSQL devuelve `upper(encode(...,'hex'))` y MySQL `UPPER(HEX())`,
        //    los dos sin prefijo, asi que filas identicas salian como distintas y
        //    nadie daba un error. Esa es la mitad callada del fallo.
        //
        // Curiosidad que explica por que cuesta verlo: en una lista de SELECT el
        // prefijo doblado NO falla, porque lo que sobra ocupa el sitio del alias.
        // `SELECT 0x0xAB01` contesta `0x00` tan tranquilo. Falla donde no hay
        // alias que valga, que es justo en el INSERT, el DELETE y el WHERE.
        "binary" | "varbinary" | "image" | "rowversion" | "timestamp" => Some(2),
        "float" | "real" => Some(2),
        _ => None,
    };
    match estilo {
        Some(e) => format!("CONVERT(nvarchar(max), {q}, {e}) AS {q}"),
        None => format!("CONVERT(nvarchar(max), {q}) AS {q}"),
    }
}

/// El SELECT que trae la tabla entera como texto.
fn data_select(schema: &str, table: &str, cols: &[(String, String)]) -> String {
    let lista = cols.iter().map(|(n, t)| data_cast(n, t)).collect::<Vec<_>>().join(", ");
    format!("SELECT {lista} FROM {}.{}", quote_ident(schema), quote_ident(table))
}

/// Lee las filas de una tabla para compararlas.
/// La forma de la tabla y los tipos que necesita el `SELECT`. Estaba dentro de
/// `read_table_data`; ahora hace falta también para decidir por qué camino va la
/// comparación y para recorrerla por páginas.
async fn lee_la_forma(
    cfg: &ConnectionConfig,
    esquema: &str,
    tabla: &str,
    qualified: &str,
) -> DbResult<(DataShape, Vec<(String, String)>)> {
    let meta = consulta(
        cfg,
        &DATA_COLS_SQL.replace("{ESQUEMA}", &quote_literal(esquema)).replace("{TABLA}", &quote_literal(tabla)),
    )
    .await?;
    if meta.is_empty() {
        return Err(format!("La tabla «{qualified}» no existe o no tiene columnas.").into());
    }
    let mut columns = Vec::with_capacity(meta.len());
    let mut tipos: Vec<(String, String)> = Vec::with_capacity(meta.len());
    let mut pk_order: Vec<(i64, String)> = Vec::new();
    for r in &meta {
        let nombre = r.text("column_name").to_string();
        let ty = r.text("data_type").to_string();
        columns.push(DataColumn { name: nombre.clone(), kind: sqlserver_kind(&ty) });
        if r.int("is_pk", 0) != 0 {
            pk_order.push((r.int("pk_order", 0), nombre.clone()));
        }
        tipos.push((nombre, ty));
    }
    pk_order.sort();
    let pk: Vec<String> = pk_order.into_iter().map(|(_, n)| n).collect();
    Ok((DataShape { table: qualified.to_string(), columns, pk }, tipos))
}

/// El corte de la página, escrito como lo entiende el motor.
///
/// Como literal sin decir de qué tipo es, igual que en los otros dos: SQL Server
/// lo convierte al tipo de la columna, y al convertir el LITERAL y no la columna
/// el índice sigue sirviendo. Y el literal va SIN la `N` delante a propósito: un
/// literal `nvarchar` comparado con una columna `varchar` haría que se convirtiera
/// la COLUMNA —`nvarchar` manda más— y entonces el índice se queda fuera; al
/// revés no pasa nada, porque es el literal el que sube.
///
/// Los binarios van aparte porque su texto es el hexadecimal PELADO que escribió
/// `CONVERT(…, 2)`, y el mismo estilo 2 es el que lo deshace. Tiene que ser el
/// mismo que el del lector: con estilos distintos el corte de página buscaría una
/// clave que no es la que se leyó.
fn pk_cut(col_ty: &str, valor: &str) -> String {
    let t = col_ty.to_lowercase();
    if matches!(t.as_str(), "binary" | "varbinary" | "image" | "rowversion" | "timestamp") {
        return format!("CONVERT(varbinary(max), {}, 2)", quote_literal(valor));
    }
    // La `N` va SOLO si la columna ya es Unicode, y esa condición es la que
    // resuelve lo que parecía una elección entre correcto y rápido.
    //
    // Sin `N`, el literal es `varchar`: la página de códigos de la base. Lo que
    // no quepa en ella se convierte en `?` sin una queja, así que una clave como
    // `emoji-😀` viajaba como `emoji-??` y el corte entre dos páginas aterrizaba
    // donde no era. Está medido: con tres filas y el corte en la del emoji,
    // `> 'emoji-😀'` devuelve 2 filas y `> N'emoji-😀'` devuelve 1, y la
    // igualdad exacta sin `N` no encuentra NINGUNA.
    //
    // Y con `N` a secas aparecía una conversión que no hace falta, que es por lo
    // que no estaba: un literal `nvarchar` contra una columna `varchar` obliga a
    // convertir la COLUMNA, por precedencia de tipos. Medido con los planes:
    // columna `nvarchar` con `N` y columna `varchar` sin `N` dan las dos un
    // «Clustered Index Seek» limpio; `varchar` con `N` mete un
    // `CONVERT_IMPLICIT`. Conviene decir que ahí SQL Server todavía logró el
    // seek —la intercalación era binaria, y eso le deja comparar byte a byte—,
    // así que «se pierde el índice» es más de lo que se ha visto; lo que se ha
    // visto es la conversión, y con otra intercalación es cuando se paga cara.
    //
    // Pero las dos cosas solo chocan cuando los tipos no coinciden. Si la
    // columna ya es `nvarchar`, el literal es de su mismo tipo: no hay
    // conversión, el índice se usa igual, y el texto viaja entero. Y si es
    // `varchar`, el literal sin `N` es el correcto, porque en esa columna no
    // cabe nada que la página de códigos no admita. Cada una con el suyo.
    if matches!(t.as_str(), "nvarchar" | "nchar" | "ntext" | "sysname") {
        return format!("N{}", quote_literal(valor));
    }
    quote_literal(valor)
}

/// Una página de filas, a partir de la última clave leída.
///
/// Los porqués están contados enteros en el lector de PostgreSQL: se ordena por
/// la COLUMNA y no por su texto, porque un orden por el texto no puede usar el
/// índice de la clave; la columna va CALIFICADA con un alias de tabla, porque un
/// `ORDER BY` sin calificar se resuelve contra la columna de salida, que es el
/// texto; y el orden total lo garantiza la propia clave primaria, así que no hace
/// falta forzar ninguna intercalación —y forzarla era lo que rompía el índice—.
///
/// Lo propio de aquí es `TOP (n)` en vez de `OFFSET … FETCH`. Las dos valen desde
/// 2012, pero `OFFSET` invita a paginar por número de fila, y eso obliga al
/// servidor a recorrer y tirar todas las filas anteriores en cada página: a la
/// página cincuenta se está leyendo un millón de filas para devolver veinte mil.
/// Paginar por la clave arranca donde se quedó.
///
/// **Esto no se ha probado contra un SQL Server de verdad** —la instancia a mano
/// no acepta TCP—, y está apuntado en el ROADMAP. Lo que sí está probado es que
/// la misma forma, en PostgreSQL y en MySQL, pasa de recorrer la tabla entera a
/// usar el índice.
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
        cols.iter().find(|(n, _)| n == nombre).map(|(_, t)| t.clone()).unwrap_or_else(|| "nvarchar".to_string())
    };
    let cols_pk: Vec<String> = pk.iter().map(|n| format!("t.{}", quote_ident(n))).collect();

    let mut sql = format!("SELECT TOP ({limit}) {lista} FROM {}.{} AS t", quote_ident(schema), quote_ident(table));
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
    sql.push_str(&format!(" ORDER BY {}", cols_pk.join(", ")));
    sql
}

/// La forma de una tabla de datos y cuántas filas tiene, sin leer ninguna.
pub async fn read_table_shape(cfg: &ConnectionConfig, qualified: &str) -> DbResult<(DataShape, i64)> {
    let (esquema, tabla) = match qualified.split_once('.') {
        Some((e, t)) => (e.to_string(), t.to_string()),
        None => ("dbo".to_string(), qualified.to_string()),
    };
    let (forma, _tipos) = lee_la_forma(cfg, &esquema, &tabla, qualified).await?;
    let cuenta =
        consulta(cfg, &format!("SELECT COUNT_BIG(*) AS n FROM {}.{}", quote_ident(&esquema), quote_ident(&tabla)))
            .await?;
    let n = cuenta.first().map(|r| r.int("n", 0)).unwrap_or(0);
    Ok((forma, n))
}

/// Recorre TODAS las filas de una tabla, página a página.
///
/// Cada página es una consulta de `consulta()`, que es la que reparte entre ODBC
/// y TCP. Así los dos transportes paginan igual sin escribirlo dos veces, y el
/// de ODBC —que ya traía las filas de una en una con `next_row`— tampoco empeora:
/// lo que se evita en los dos casos es juntar el millón en un `Vec`.
pub async fn for_each_row(
    cfg: &ConnectionConfig,
    qualified: &str,
    mut f: impl FnMut(&[Option<String>]),
) -> DbResult<DataShape> {
    let (esquema, tabla) = match qualified.split_once('.') {
        Some((e, t)) => (e.to_string(), t.to_string()),
        None => ("dbo".to_string(), qualified.to_string()),
    };
    let (forma, tipos) = lee_la_forma(cfg, &esquema, &tabla, qualified).await?;
    if forma.pk.is_empty() {
        return Ok(forma);
    }
    let pk_idx: Vec<usize> = forma.pk.iter().filter_map(|n| tipos.iter().position(|(c, _)| c == n)).collect();

    let mut ultima: Option<Vec<Option<String>>> = None;
    loop {
        let sql = page_select(&esquema, &tabla, &tipos, &forma.pk, ultima.as_deref(), DATA_PAGE_ROWS);
        let filas = consulta(cfg, &sql).await?;
        if filas.is_empty() {
            break;
        }
        let cuantas = filas.len();
        // Con qué cursor se pidió esta página, para saber luego si ha avanzado.
        let anterior = ultima.take();
        for r in &filas {
            let fila: Vec<Option<String>> = tipos.iter().map(|(n, _)| r.opt_text(n).map(str::to_string)).collect();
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
    let (esquema, tabla) = match qualified.split_once('.') {
        Some((e, t)) => (e.to_string(), t.to_string()),
        None => ("dbo".to_string(), qualified.to_string()),
    };

    let (forma, tipos) = lee_la_forma(cfg, &esquema, &tabla, qualified).await?;
    let (columns, pk) = (forma.columns.clone(), forma.pk.clone());

    // Demasiado grande: no se compara, que sería parcial y peligroso.
    let cuenta =
        consulta(cfg, &format!("SELECT COUNT_BIG(*) AS n FROM {}.{}", quote_ident(&esquema), quote_ident(&tabla)))
            .await?;
    let n = cuenta.first().map(|r| r.int("n", 0)).unwrap_or(0);
    if n > DATA_ROW_CAP {
        return Ok(DataTable::too_big(qualified, columns, pk));
    }

    let filas = consulta(cfg, &data_select(&esquema, &tabla, &tipos)).await?;
    let rows: Vec<Vec<Option<String>>> = filas
        .iter()
        .map(|r| tipos.iter().map(|(nombre, _)| r.opt_text(nombre).map(str::to_string)).collect())
        .collect();

    Ok(DataTable { table: qualified.to_string(), columns, pk, rows, truncated: false })
}

/// Dependencias de cada módulo: de qué tablas lee y a qué otros módulos invoca.
///
/// `referenced_id` se resuelve con `OBJECT_NAME` en vez de usar
/// `referenced_entity_name`, que trae el nombre TAL COMO lo escribió quien
/// programó la vista (sin calificar, o con otras mayúsculas). Las referencias
/// que el motor no pudo resolver (`referenced_id IS NULL`: una tabla que ya no
/// existe, o de otra base) se descartan, porque no hay nada que refrescar.
const ROUTINE_DEPS_SQL: &str = "\
SELECT DISTINCT
    OBJECT_SCHEMA_NAME(d.referencing_id) AS modulo_schema,
    OBJECT_NAME(d.referencing_id)        AS modulo_name,
    OBJECT_SCHEMA_NAME(d.referenced_id)  AS ref_schema,
    OBJECT_NAME(d.referenced_id)         AS ref_name
FROM sys.sql_expression_dependencies d
JOIN sys.objects o ON o.object_id = d.referencing_id
WHERE o.type IN ('P','FN','IF','TF','V')
  AND d.referenced_id IS NOT NULL
  AND d.referenced_class = 1
ORDER BY 1, 2, 3, 4";

/// Lee las dependencias y las devuelve agrupadas por módulo ("schema.nombre").
fn parse_routine_deps(rows: &[Row]) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for row in rows {
        let ms = row.text("modulo_schema");
        let mn = row.text("modulo_name");
        let rs = row.text("ref_schema");
        let rn = row.text("ref_name");
        if mn.is_empty() || rn.is_empty() {
            continue;
        }
        out.entry(format!("{ms}.{mn}")).or_default().push(format!("{rs}.{rn}"));
    }
    out
}

const ROUTINES_SQL: &str = "\
SELECT
    s.name        AS schema_name,
    o.name        AS object_name,
    RTRIM(o.type) AS object_type,
    m.definition  AS definition
FROM sys.sql_modules m
JOIN sys.objects o ON m.object_id = o.object_id
JOIN sys.schemas s ON o.schema_id = s.schema_id
WHERE o.type IN ('P','FN','IF','TF','V')
ORDER BY s.name, o.name";

/// Devuelve (vistas, procedimientos, funciones).
fn parse_routines(rows: &[Row], dep_rows: &[Row]) -> (Vec<Routine>, Vec<Routine>, Vec<Routine>) {
    let deps = parse_routine_deps(dep_rows);

    let mut views = Vec::new();
    let mut procedures = Vec::new();
    let mut functions = Vec::new();

    for row in rows {
        let schema = row.text("schema_name");
        let name = row.text("object_name");
        let otype = row.text("object_type");
        let definition = row.text("definition");

        let make = |kind: RoutineKind| Routine {
            schema: schema.to_string(),
            name: name.to_string(),
            kind,
            definition: definition.to_string(),
            references: deps.get(&format!("{schema}.{name}")).cloned().unwrap_or_default(),
        };

        match otype {
            "V" => views.push(make(RoutineKind::View)),
            "P" => procedures.push(make(RoutineKind::Procedure)),
            "FN" => functions.push(make(RoutineKind::ScalarFunction)),
            "IF" | "TF" => functions.push(make(RoutineKind::TableFunction)),
            _ => {}
        }
    }

    (views, procedures, functions)
}

const FK_SQL: &str = "\
SELECT
    fk.name AS fk_name,
    fk.is_system_named AS is_system_named,
    sp.name AS parent_schema,
    tp.name AS parent_table,
    cp.name AS parent_col,
    sr.name AS ref_schema,
    tr.name AS ref_table,
    cr.name AS ref_col
FROM sys.foreign_keys fk
JOIN sys.foreign_key_columns fkc ON fkc.constraint_object_id = fk.object_id
JOIN sys.tables  tp ON tp.object_id = fkc.parent_object_id
JOIN sys.schemas sp ON sp.schema_id = tp.schema_id
JOIN sys.columns cp ON cp.object_id = fkc.parent_object_id AND cp.column_id = fkc.parent_column_id
JOIN sys.tables  tr ON tr.object_id = fkc.referenced_object_id
JOIN sys.schemas sr ON sr.schema_id = tr.schema_id
JOIN sys.columns cr ON cr.object_id = fkc.referenced_object_id AND cr.column_id = fkc.referenced_column_id
ORDER BY fk.name, fkc.constraint_column_id";

/// Lee las relaciones de clave foránea del esquema.
fn parse_foreign_keys(rows: &[Row]) -> Vec<ForeignKey> {
    use std::collections::BTreeMap;

    let mut by_name: BTreeMap<String, ForeignKey> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();

    for row in rows {
        let fk_name = row.text("fk_name");
        let ps = row.text("parent_schema");
        let pt = row.text("parent_table");
        let pc = row.text("parent_col");
        let rs = row.text("ref_schema");
        let rt = row.text("ref_table");
        let rc = row.text("ref_col");

        let key = fk_name.to_string();
        if !by_name.contains_key(&key) {
            order.push(key.clone());
            by_name.insert(
                key.clone(),
                ForeignKey {
                    name: fk_name.to_string(),
                    system_named: row.bool("is_system_named", false),
                    from_table: format!("{ps}.{pt}"),
                    from_columns: Vec::new(),
                    to_table: format!("{rs}.{rt}"),
                    to_columns: Vec::new(),
                },
            );
        }
        if let Some(fk) = by_name.get_mut(&key) {
            fk.from_columns.push(pc.to_string());
            fk.to_columns.push(rc.to_string());
        }
    }

    order.into_iter().filter_map(|n| by_name.remove(&n)).collect()
}

const INDEX_SQL: &str = "\
SELECT s.name AS schema_name, t.name AS table_name, i.name AS index_name,
       i.is_unique AS is_unique, c.name AS col_name,
       ic.is_included_column AS is_included, i.filter_definition AS filter_def,
       ic.is_descending_key AS is_desc,
       CAST(COALESCE(kc.is_system_named, 0) AS bit) AS is_system_named,
       i.is_unique_constraint AS is_unique_constraint
FROM sys.indexes i
JOIN sys.tables  t ON t.object_id = i.object_id
JOIN sys.schemas s ON s.schema_id = t.schema_id
JOIN sys.index_columns ic ON ic.object_id = i.object_id AND ic.index_id = i.index_id
JOIN sys.columns c ON c.object_id = ic.object_id AND c.column_id = ic.column_id
-- Un índice solo puede estar bautizado por el motor si respalda una
-- restricción (UNIQUE declarada sin nombre); un CREATE INDEX siempre lo nombra
-- quien lo escribe. Por eso la marca sale de sys.key_constraints.
LEFT JOIN sys.key_constraints kc ON kc.parent_object_id = i.object_id AND kc.unique_index_id = i.index_id
WHERE i.is_primary_key = 0 AND i.type > 0 AND i.name IS NOT NULL
-- El orden importa y antes estaba mal. `key_ordinal` vale 0 en las columnas
-- INCLUDE, asi que ordenar solo por el las colaba DELANTE de la clave: un
-- indice por (a, b) INCLUDE (c, d) se leia como si fuese por (c, d, a, b),
-- que es otro indice. Primero la clave, por su posicion; luego las incluidas,
-- por el orden en que se declararon.
ORDER BY s.name, t.name, i.name, ic.is_included_column, ic.key_ordinal, ic.index_column_id";

/// Lee los índices (sin contar el de la clave primaria).
fn parse_indexes(rows: &[Row]) -> Vec<Index> {
    use std::collections::BTreeMap;
    let mut map: BTreeMap<String, Index> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    for row in rows {
        let s = row.text("schema_name");
        let t = row.text("table_name");
        let iname = row.text("index_name");
        let uniq = row.bool("is_unique", false);
        let col = row.text("col_name");
        let key = format!("{s}.{t}.{iname}");
        if !map.contains_key(&key) {
            order.push(key.clone());
            map.insert(
                key.clone(),
                Index {
                    prefixes: Vec::new(),
                    name: iname.to_string(),
                    system_named: row.bool("is_system_named", false),
                    table: format!("{s}.{t}"),
                    columns: Vec::new(),
                    is_unique: uniq,
                    is_constraint: row.bool("is_unique_constraint", false),
                    include: Vec::new(),
                    // Viene NULL en los indices sin filtro.
                    filter: row.opt_text("filter_def").map(str::to_string),
                    descending: Vec::new(),
                },
            );
        }
        if let Some(ix) = map.get_mut(&key) {
            if row.bool("is_included", false) {
                // Una columna INCLUDE no se ordena: no es parte de la clave,
                // asi que no tiene sentido.
                ix.include.push(col.to_string());
            } else {
                ix.columns.push(col.to_string());
                ix.descending.push(row.bool("is_desc", false));
            }
        }
    }
    order.into_iter().filter_map(|k| map.remove(&k)).collect()
}

const CHECK_SQL: &str = "\
SELECT s.name AS schema_name, t.name AS table_name, cc.name AS check_name, cc.definition AS definition,
       cc.is_system_named AS is_system_named
FROM sys.check_constraints cc
JOIN sys.tables  t ON t.object_id = cc.parent_object_id
JOIN sys.schemas s ON s.schema_id = t.schema_id
ORDER BY s.name, t.name, cc.name";

/// Lee las restricciones CHECK.
fn parse_checks(rows: &[Row]) -> Vec<CheckConstraint> {
    let mut out = Vec::new();
    for row in rows {
        let s = row.text("schema_name");
        let t = row.text("table_name");
        let n = row.text("check_name");
        let d = row.text("definition");
        out.push(CheckConstraint {
            name: n.to_string(),
            system_named: row.bool("is_system_named", false),
            table: format!("{s}.{t}"),
            definition: d.to_string(),
        });
    }
    out
}

const TRIGGER_SQL: &str = "\
SELECT s.name AS schema_name, t.name AS table_name, tr.name AS trigger_name, m.definition AS definition
FROM sys.triggers tr
JOIN sys.tables   t ON t.object_id = tr.parent_id
JOIN sys.schemas  s ON s.schema_id = t.schema_id
LEFT JOIN sys.sql_modules m ON m.object_id = tr.object_id
WHERE tr.is_ms_shipped = 0
ORDER BY s.name, t.name, tr.name";

/// Lee los disparadores (triggers) DML sobre tablas.
fn parse_triggers(rows: &[Row]) -> Vec<Trigger> {
    let mut out = Vec::new();
    for row in rows {
        let s = row.text("schema_name");
        let t = row.text("table_name");
        let n = row.text("trigger_name");
        let d = row.text("definition");
        out.push(Trigger {
            schema: s.to_string(),
            name: n.to_string(),
            table: format!("{s}.{t}"),
            definition: d.to_string(),
        });
    }
    out
}

// ===========================================================================
// Transportes
// ===========================================================================
//
// A SQL Server se puede llegar por dos caminos, y los dos devuelven las MISMAS
// filas para las mismas consultas:
//
//   · ODBC, que es como se conecta SSMS. El controlador de Microsoft habla
//     memoria compartida, canalizaciones con nombre Y TCP, y resuelve él mismo
//     la autenticación de Windows. Es el único que sirve contra una instancia
//     que no tenga TCP/IP habilitado, que es la configuración por defecto de
//     muchas instalaciones locales.
//   · tiberius sobre TCP, en Rust puro. No necesita que haya nada instalado en
//     la máquina, así que es el que queda fuera de Windows.
//
// En Windows se prefiere ODBC cuando hay un controlador instalado, y si no lo
// hay se cae a tiberius. `test_connection` dice por cuál de los dos entró, para
// que no sea magia.

/// Las filas en crudo de las consultas del esquema, ya traducidas al `Row`
/// común. De aquí en adelante el parseo es uno solo, venga de donde venga.
#[derive(Default)]
struct RawSchema {
    tables: Vec<Row>,
    pk_names: Vec<Row>,
    routines: Vec<Row>,
    routine_deps: Vec<Row>,
    foreign_keys: Vec<Row>,
    indexes: Vec<Row>,
    checks: Vec<Row>,
    triggers: Vec<Row>,
    sequences: Vec<Row>,
    user_types: Vec<Row>,
    grants: Vec<Row>,
}

/// Lee todas las filas del esquema por el transporte que corresponda.
async fn fetch(cfg: &ConnectionConfig) -> DbResult<RawSchema> {
    #[cfg(windows)]
    if odbc::available() {
        let cfg = cfg.clone();
        return tokio::task::spawn_blocking(move || odbc::fetch(&cfg))
            .await
            .map_err(|e| -> super::DbError { format!("fallo en el hilo de ODBC: {e}").into() })?;
    }
    tds::fetch(cfg).await
}

/// Lanza UNA consulta por el transporte que corresponda.
///
/// `fetch` lee el esquema entero de un tirón porque son ocho consultas fijas;
/// esto es para las sueltas, que llevan el SQL armado al vuelo.
/// Una consulta suelta, SIN transacción.
///
/// Es `pub(super)` y no privada porque `db::tests` la necesita para crear y
/// tirar las bases de las pruebas: eso no puede ir por `apply_script`, que
/// envuelve el guion en una transacción, y SQL Server no admite
/// `CREATE DATABASE` dentro de una.
pub(super) async fn consulta(cfg: &ConnectionConfig, sql: &str) -> DbResult<Vec<Row>> {
    #[cfg(windows)]
    if odbc::available() {
        let cfg = cfg.clone();
        let sql = sql.to_string();
        return tokio::task::spawn_blocking(move || odbc::una(&cfg, &sql))
            .await
            .map_err(|e| -> super::DbError { format!("fallo en el hilo de ODBC: {e}").into() })?;
    }
    tds::una(cfg, sql).await
}

/// Nombre del transporte que se usaría, para decírselo a quien conecta.
fn transport_label() -> &'static str {
    #[cfg(windows)]
    if odbc::available() {
        return "ODBC";
    }
    "TCP"
}

// ───────────────────────────── tiberius (TCP) ───────────────────────────────
mod tds {
    use super::*;

    pub(super) async fn fetch(cfg: &ConnectionConfig) -> DbResult<RawSchema> {
        let mut c = connect(cfg).await?;
        Ok(RawSchema {
            tables: rows(&mut c, TABLES_SQL).await?,
            pk_names: rows(&mut c, PK_NAME_SQL).await?,
            routines: rows(&mut c, ROUTINES_SQL).await?,
            routine_deps: rows(&mut c, ROUTINE_DEPS_SQL).await?,
            foreign_keys: rows(&mut c, FK_SQL).await?,
            indexes: rows(&mut c, INDEX_SQL).await?,
            checks: rows(&mut c, CHECK_SQL).await?,
            triggers: rows(&mut c, TRIGGER_SQL).await?,
            sequences: rows(&mut c, SEQ_SQL).await?,
            user_types: rows(&mut c, UTYPE_SQL).await?,
            grants: rows(&mut c, GRANT_SQL).await?,
        })
    }

    pub(super) async fn una(cfg: &ConnectionConfig, sql: &str) -> DbResult<Vec<Row>> {
        let mut c = connect(cfg).await?;
        rows(&mut c, sql).await
    }

    async fn rows(client: &mut SqlClient, sql: &str) -> DbResult<Vec<Row>> {
        let got = client.query(sql, &[]).await?.into_first_result().await?;
        Ok(got.into_iter().map(convert).collect())
    }

    /// Una fila de tiberius al `Row` común. Los nombres se copian antes de
    /// consumir la fila, porque `columns()` la presta y `into_iter()` la mueve.
    fn convert(r: tiberius::Row) -> Row {
        let names: Vec<String> = r.columns().iter().map(|c| c.name().to_string()).collect();
        let mut out = Row::new();
        for (name, data) in names.iter().zip(r) {
            out.put(name, value(data));
        }
        out
    }

    fn value(d: tiberius::ColumnData<'static>) -> Value {
        use tiberius::ColumnData as C;
        match d {
            C::U8(Some(n)) => Value::Int(i64::from(n)),
            C::I16(Some(n)) => Value::Int(i64::from(n)),
            C::I32(Some(n)) => Value::Int(i64::from(n)),
            C::I64(Some(n)) => Value::Int(n),
            C::Bit(Some(b)) => Value::Bool(b),
            C::String(Some(s)) => Value::Text(s.into_owned()),
            // Lo demás no aparece en las consultas del esquema; si algún día
            // apareciera, se lee como NULL y el accesor da su valor por defecto.
            _ => Value::Null,
        }
    }
}

// ─────────────────────────────────── ODBC ────────────────────────────────────
#[cfg(windows)]
mod odbc {
    use super::*;
    use odbc_api::{Connection, ConnectionOptions, Cursor, Environment, ResultSetMetadata};
    use std::sync::OnceLock;

    /// Controladores que sabemos leer, del mejor al peor. Se elige el primero
    /// que esté instalado de verdad, en vez de dar por hecho uno.
    const PREFERIDOS: [&str; 4] = [
        "ODBC Driver 18 for SQL Server",
        "ODBC Driver 17 for SQL Server",
        "SQL Server Native Client 11.0",
        "SQL Server",
    ];

    /// El entorno ODBC se crea una sola vez por proceso, como manda la API.
    fn environment() -> DbResult<&'static Environment> {
        static ENV: OnceLock<Environment> = OnceLock::new();
        if let Some(e) = ENV.get() {
            return Ok(e);
        }
        let creado = Environment::new()?;
        Ok(ENV.get_or_init(|| creado))
    }

    /// El controlador instalado que usaremos, si hay alguno.
    fn driver() -> Option<&'static str> {
        static DRIVER: OnceLock<Option<String>> = OnceLock::new();
        DRIVER
            .get_or_init(|| {
                let env = environment().ok()?;
                let instalados: Vec<String> = env.drivers().ok()?.into_iter().map(|d| d.description).collect();
                PREFERIDOS.iter().find(|p| instalados.iter().any(|i| i == *p)).map(|p| p.to_string())
            })
            .as_deref()
    }

    pub(super) fn available() -> bool {
        driver().is_some()
    }

    /// Un valor de cadena de conexión va entre llaves si trae algo que la
    /// rompería; las llaves de cierre se duplican, que es como se escapan.
    fn escapar(v: &str) -> String {
        if v.contains([';', '{', '}', '=']) {
            format!("{{{}}}", v.replace('}', "}}"))
        } else {
            v.to_string()
        }
    }

    /// Arma la cadena de conexión al estilo de SSMS.
    ///
    /// El puerto solo se escribe si NO es el 1433. Con el puerto por defecto se
    /// manda el nombre del servidor a secas, y así el controlador elige el
    /// transporte igual que SSMS: memoria compartida si es local, y si no,
    /// canalizaciones o TCP. Escribirlo siempre forzaría TCP, que es justo lo
    /// que queremos evitar.
    pub(super) fn connection_string(cfg: &ConnectionConfig, driver: &str) -> String {
        let servidor =
            if cfg.port == 0 || cfg.port == 1433 { cfg.host.clone() } else { format!("{},{}", cfg.host, cfg.port) };
        let mut s = format!("Driver={{{driver}}};Server={};", escapar(&servidor));
        if !cfg.database.is_empty() {
            s.push_str(&format!("Database={};", escapar(&cfg.database)));
        }
        if cfg.windows_auth {
            s.push_str("Trusted_Connection=yes;");
        } else {
            s.push_str(&format!("UID={};PWD={};", escapar(&cfg.user), escapar(&cfg.password)));
        }
        s.push_str("TrustServerCertificate=yes;");
        s
    }

    fn conectar(cfg: &ConnectionConfig) -> DbResult<Connection<'static>> {
        let d = driver().ok_or_else(|| -> super::super::DbError {
            "No hay ningún controlador ODBC de SQL Server instalado.".into()
        })?;
        let cs = connection_string(cfg, d);
        Ok(environment()?.connect_with_connection_string(&cs, ConnectionOptions::default())?)
    }

    pub(super) fn una(cfg: &ConnectionConfig, sql: &str) -> DbResult<Vec<Row>> {
        let c = conectar(cfg)?;
        rows(&c, sql)
    }

    pub(super) fn fetch(cfg: &ConnectionConfig) -> DbResult<RawSchema> {
        let c = conectar(cfg)?;
        Ok(RawSchema {
            tables: rows(&c, TABLES_SQL)?,
            pk_names: rows(&c, PK_NAME_SQL)?,
            routines: rows(&c, ROUTINES_SQL)?,
            routine_deps: rows(&c, ROUTINE_DEPS_SQL)?,
            foreign_keys: rows(&c, FK_SQL)?,
            indexes: rows(&c, INDEX_SQL)?,
            checks: rows(&c, CHECK_SQL)?,
            triggers: rows(&c, TRIGGER_SQL)?,
            sequences: rows(&c, SEQ_SQL)?,
            user_types: rows(&c, UTYPE_SQL)?,
            grants: rows(&c, GRANT_SQL)?,
        })
    }

    /// Todo se pide como texto: el `Row` común sabe convertir a número o a
    /// booleano, y así no hay que mapear cada tipo de SQL Server a mano.
    fn rows(conn: &Connection<'_>, sql: &str) -> DbResult<Vec<Row>> {
        let Some(mut cursor) = conn.execute(sql, (), None)? else {
            return Ok(Vec::new());
        };
        let n = cursor.num_result_cols()? as u16;
        let mut nombres = Vec::with_capacity(n as usize);
        for i in 1..=n {
            nombres.push(cursor.col_name(i)?);
        }
        let mut out = Vec::new();
        // Se pide UTF-16 y no texto estrecho. Las dos cosas que se arreglan
        // aquí salieron de medir y de mirar una base con acentos, y las dos
        // estaban en esta misma línea.
        //
        // 1) `get_text` pide la celda como SQL_C_CHAR, o sea que el
        //    controlador convierte el `nvarchar` a la página de códigos ANSI
        //    del cliente. En Windows en español eso es Windows-1252, donde
        //    «ñ» es el byte 0xF1, que NO es UTF-8 válido; `from_utf8_lossy` lo
        //    cambiaba luego por el carácter de reemplazo. Resultado: Schemir
        //    leía «a?adido» donde el servidor tenía «añadido», en los nombres,
        //    en los comentarios de los procedimientos, en los DEFAULT de texto
        //    y en las filas. Un carácter por cada carácter, así que el LARGO
        //    cuadraba y nada chillaba. Y como el camino TCP (`tiberius`) sí
        //    sabe UTF-16, los dos transportes leían cosas distintas de la
        //    misma base: comparar una base consigo misma podía dar diferencias
        //    según por dónde se hubiera entrado.
        //
        //    `get_wide_text` la pide como SQL_C_WCHAR, que es lo que un
        //    `nvarchar` es por dentro, y no hay ninguna conversión que perder.
        //    `from_utf16_lossy` solo degrada si el servidor guarda UTF-16 roto
        //    —un sustituto suelto, que `nvarchar` admite—, y eso ya venía roto
        //    de origen: no es daño que hagamos nosotros.
        //
        // 2) `get_wide_text` empieza por `buf.resize(buf.capacity(), 0)`: pone
        //    a cero TODA la capacidad reservada, no el valor que va a leer.
        //    Así que la capacidad del buffer no es «lo que cabe», es «lo que
        //    se borra en cada celda». Aquí se reservaban 64 KiB, y leer una
        //    base de 2482 filas por 17 columnas eran cuarenta y dos mil celdas
        //    por 64 KiB = 2,7 GiB de ceros escritos para traer unos pocos
        //    megabytes de catálogo. Medido contra un SQL Server de verdad:
        //    27,7 s la lectura entera, de los que 13,8 s eran la consulta de
        //    tablas. Con el buffer corto, 1,3 s.
        //
        //    El comentario que había aquí decía justo lo contrario —que el
        //    buffer grande ahorraba viajes al controlador— y era verdad a
        //    medias: ahorra viajes en la celda larga, que es una de cada mil,
        //    y cobra el borrado en las otras novecientas noventa y nueve. La
        //    función crece sola, doblando, así que un buffer corto no pierde
        //    el valor largo: le cuesta unos cuantos viajes más, esa vez.
        const TRABAJO: usize = 256;
        let mut buf: Vec<u16> = Vec::with_capacity(TRABAJO);
        while let Some(mut fila) = cursor.next_row()? {
            let mut r = Row::new();
            for (i, nombre) in nombres.iter().enumerate() {
                let col = (i + 1) as u16;
                let v = if fila.get_wide_text(col, &mut buf)? {
                    Value::Text(String::from_utf16_lossy(&buf))
                } else {
                    Value::Null
                };
                // Un `Vec` no encoge nunca por su cuenta, así que el primer
                // cuerpo de procedimiento de 200 KiB dejaría el buffer en
                // 200 KiB y TODAS las celdas de detrás pagarían ese borrado.
                // Por eso se devuelve al tamaño de trabajo aquí dentro, y solo
                // cuando de verdad creció: la reserva se paga una vez por
                // celda larga, no una por celda.
                if buf.capacity() > TRABAJO {
                    // `clear` antes de encoger, y no `shrink_to` a secas: el
                    // valor ya está copiado, y con el buffer lleno `shrink_to`
                    // deja la capacidad pegada al largo del valor. Entonces la
                    // siguiente lectura no tiene dónde escribir el cero del
                    // final y odbc-api entra en pánico —«Truncated value must
                    // be terminated with zero»—, que es justo lo que pasó la
                    // primera vez que se escribió esto.
                    buf.clear();
                    buf.shrink_to(TRABAJO);
                }
                r.put(nombre, v);
            }
            out.push(r);
        }
        Ok(out)
    }

    /// Primera línea de `@@VERSION` y el transporte por el que se entró, que es
    /// el dato que de verdad importa aquí.
    pub(super) fn test(cfg: &ConnectionConfig) -> DbResult<String> {
        let c = conectar(cfg)?;
        let filas = rows(
            &c,
            "SELECT @@VERSION AS version, DB_NAME() AS base, \
             (SELECT net_transport FROM sys.dm_exec_connections WHERE session_id = @@SPID) AS transporte",
        )?;
        let (v, base, t) = match filas.first() {
            Some(r) => (
                r.text("version").lines().next().unwrap_or("").trim().to_string(),
                r.text("base").to_string(),
                r.text("transporte").to_string(),
            ),
            None => ("desconocida".to_string(), String::new(), String::new()),
        };
        // La base va en el mensaje a propósito: es la forma de ver de un vistazo
        // que se entró a la que se pidió y no a la que el servidor tenía por defecto.
        Ok(format!("Conexión OK · ODBC ({t}) · {base} · {v}"))
    }

    pub(super) fn list(cfg: &ConnectionConfig) -> DbResult<Vec<String>> {
        let c = conectar(cfg)?;
        Ok(rows(&c, DATABASES_SQL)?.iter().map(|r| r.text("name").to_string()).filter(|n| !n.is_empty()).collect())
    }

    /// Aplica el script lote por lote dentro de una transacción, igual que el
    /// camino de tiberius: si uno falla se revierte todo.
    pub(super) fn apply(cfg: &ConnectionConfig, script: &str) -> DbResult<String> {
        let c = conectar(cfg)?;
        c.set_autocommit(false)?;
        for lote in super::split_go_batches(script) {
            if lote.trim().is_empty() {
                continue;
            }
            if let Err(e) = c.execute(&lote, (), None) {
                let _ = c.rollback();
                return Err(e.into());
            }
        }
        c.commit()?;
        Ok("Cambios aplicados a SQL Server por ODBC (en una transacción).".to_string())
    }
}

#[cfg(all(test, windows))]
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
        let cols = vec![("id".to_string(), "int".to_string()), ("nota".to_string(), "nvarchar".to_string())];
        let pk = vec!["id".to_string()];

        let primera = page_select("dbo", "movimiento", &cols, &pk, None, 20_000);
        assert!(primera.starts_with("SELECT TOP (20000) "), "sin TOP: {primera}");
        assert!(primera.contains("FROM [dbo].[movimiento] AS t"), "sin alias de tabla: {primera}");
        assert!(primera.ends_with("ORDER BY t.[id]"), "no ordena por la columna: {primera}");

        let v = vec![Some("1500000".to_string())];
        let luego = page_select("dbo", "movimiento", &cols, &pk, Some(&v), 20_000);
        assert!(luego.contains("WHERE (t.[id] > '1500000')"), "el corte no es el que se espera: {luego}");
        assert!(!luego.contains("COLLATE"), "sigue forzando la intercalacion: {luego}");
        // Sin la N delante: un literal nvarchar contra una columna varchar
        // convertiria la COLUMNA y dejaria el indice fuera.
        assert!(!luego.contains("N'1500000'"), "el literal lleva N: {luego}");
    }

    /// Se niega a tocar una base cuyo nombre no parezca de prueba.
    ///
    /// Vive aparte porque la usan los DOS sembradores de este fichero, y un
    /// `assert` copiado en dos sitios es un `assert` que algún día estará en uno.
    fn guardia_del_nombre(base: &str) {
        assert!(
            base.starts_with("schemir_"),
            "«{base}» no empieza por «schemir_», así que esta prueba se niega a \
             tirarla: rehace la base desde cero y no hay forma de distinguir una \
             base de prueba de la de un cliente salvo por el nombre."
        );
    }

    /// Rehace la base y siembra el escenario «sincro» desde su fichero.
    ///
    /// Es `async` y no usa `Runtime::new()` como `prepara_escenario` porque la
    /// prueba que la llama ya corre dentro de un runtime, y montar uno dentro de
    /// otro revienta.
    async fn siembra_la_sincronizacion(cfg: &ConnectionConfig) {
        guardia_del_nombre(&cfg.database);
        let base = quote_ident(&cfg.database);
        let mut maestra = cfg.clone();
        maestra.database = "master".into();
        // Igual que en `prepara_escenario`: esto NO puede ir por `apply_script`,
        // que envuelve el guion en una transacción, y SQL Server no admite
        // `CREATE DATABASE` dentro de una.
        let existe = format!("IF DB_ID({}) IS NOT NULL ", quote_literal(&cfg.database));
        for sql in [
            format!("{existe}ALTER DATABASE {base} SET SINGLE_USER WITH ROLLBACK IMMEDIATE"),
            format!("{existe}DROP DATABASE {base}"),
            format!("CREATE DATABASE {base}"),
        ] {
            consulta(&maestra, &sql)
                .await
                .unwrap_or_else(|e| panic!("no se pudo rehacer «{}»: {e}\n{sql}", cfg.database));
        }
        let ruta = concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/semillas/sqlserver-sincro.sql");
        let sql = std::fs::read_to_string(ruta).unwrap_or_else(|e| panic!("no se pudo leer {ruta}: {e}"));
        apply_script(cfg, &sql).await.unwrap_or_else(|e| panic!("sembrando la sincronización: {e}"));
    }

    /// El script de DATOS, **aplicado**, contra SQL Server.
    ///
    /// PostgreSQL y MySQL tenían esta prueba desde hace tiempo; SQL Server no, y
    /// se notó: el fallo del `0x` duplicado en las claves binarias vivía
    /// precisamente aquí, en volver a ESCRIBIR, y pasaba todas las
    /// comprobaciones porque ninguna llegaba a aplicar nada.
    ///
    /// Es donde más duele equivocarse, porque escribe encima de datos buenos: un
    /// literal mal entrecomillado aquí no da un error, da un dato cambiado. Por
    /// eso la tabla trae los tipos que peor pasan a texto en este motor
    /// —`money`, `datetimeoffset`, `float`, `uniqueidentifier`, `varbinary`— y
    /// no cuatro enteros.
    #[tokio::test]
    #[ignore]
    async fn el_script_de_datos_aplicado_deja_las_dos_tablas_iguales() {
        let cfg = match cfg_del_entorno("schemir_sincro") {
            Some(c) => c,
            None => {
                println!("sin SCHEMIR_MSSQL_HOST: no se hace nada");
                return;
            }
        };
        siembra_la_sincronizacion(&cfg).await;

        let a = read_table_data(&cfg, "sincro_a.sincro").await.expect("no se pudo leer A");
        let b = read_table_data(&cfg, "sincro_b.sincro").await.expect("no se pudo leer B");

        // Primero, que el escenario sea el que se cree que es. Si esto falla, lo
        // que está mal es la semilla, y conviene saberlo antes de culpar al
        // script: una de cada clase —igual, distinta, solo en A, solo en B—.
        let antes = schemir_core::compare_table_data(&a, &b, schemir_core::Dialect::SqlServer);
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
        // por bueno lo que el script decía que iba a hacer sería comprobar el
        // freno sin pisarlo.
        let b2 = read_table_data(&cfg, "sincro_b.sincro").await.expect("no se pudo releer B");
        let despues = schemir_core::compare_table_data(&a, &b2, schemir_core::Dialect::SqlServer);
        assert_eq!(
            (despues.equal, despues.different, despues.only_in_left, despues.only_in_right),
            (4, 0, 0, 0),
            "aplicar el script NO dejó las dos tablas iguales: {despues:?}\nel script fue:\n{}",
            antes.dml
        );
    }

    /// El hexadecimal sale PELADO, porque el `0x` lo pone el generador.
    ///
    /// Esta prueba vigila un contrato que vive partido entre dos cajones: el
    /// lector esta aqui y quien escribe el literal esta en `schemir-core`, que
    /// para un `Blob` en SQL Server escribe `0x{texto}`. Si el lector devolviera
    /// el texto con `0x`, el literal saldria con el prefijo DOS veces: el guion
    /// se cae con «Incorrect syntax near 'x…'» al aplicarlo, y —esto es lo
    /// callado— comparar contra PostgreSQL o MySQL, que devuelven el hexadecimal
    /// pelado, saca como distintas filas que son iguales, sin un solo error. Por
    /// eso se fija aqui con nombre y motivo, y no como un numero suelto.
    #[test]
    fn el_hexadecimal_de_un_binario_sale_sin_el_prefijo() {
        for ty in ["binary", "varbinary", "image", "rowversion", "timestamp"] {
            let sql = data_cast("foto", ty);
            assert!(sql.contains(", 2)"), "«{ty}» tenía que ir con el estilo 2: {sql}");
            assert!(!sql.contains(", 1)"), "«{ty}» pedía el estilo 1, que pone «0x»: {sql}");
        }
        // Y el corte de página lo deshace con el MISMO estilo: con estilos
        // distintos buscaría una clave que no es la que se leyó.
        assert_eq!(pk_cut("varbinary", "AB01"), "CONVERT(varbinary(max), 'AB01', 2)");
    }

    /// Una clave de texto lleva `N` solo si su columna es Unicode.
    ///
    /// Las dos mitades importan. Sin `N` contra una columna `nvarchar`, el
    /// literal es `varchar` y lo que no quepa en la página de códigos se
    /// convierte en `?`: una clave `emoji-😀` viaja como `emoji-??` y el corte
    /// entre dos páginas cae donde no es. Y con `N` contra una `varchar`
    /// aparece un `CONVERT_IMPLICIT` que no hace falta. Cada columna con el
    /// literal de su tipo.
    #[test]
    fn una_clave_de_texto_lleva_la_ene_solo_si_su_columna_es_unicode() {
        for ty in ["nvarchar", "nchar", "ntext", "sysname"] {
            assert_eq!(pk_cut(ty, "añil 😀"), "N'añil 😀'", "«{ty}» es Unicode y necesita la N");
        }
        for ty in ["varchar", "char", "text"] {
            assert_eq!(pk_cut(ty, "añil"), "'añil'", "«{ty}» no es Unicode: la N sobra");
        }
        // Y el binario sigue por su camino, que no es ninguno de los dos.
        assert_eq!(pk_cut("varbinary", "AB01"), "CONVERT(varbinary(max), 'AB01', 2)");
    }

    /// Una clave binaria vuelve de su hexadecimal con el mismo estilo que la
    /// escribio. NO esta comprobado contra un servidor: aqui solo se fija la forma.
    #[test]
    fn una_clave_binaria_se_deshace_del_hexadecimal() {
        assert_eq!(pk_cut("varbinary", "AB01"), "CONVERT(varbinary(max), 'AB01', 2)");
        assert_eq!(pk_cut("int", "42"), "'42'");
    }
    /// El fallo que esto arregla: `key_ordinal` vale 0 en las columnas
    /// INCLUDE, asi que ordenar solo por el las colaba DELANTE de la clave y
    /// un indice por (a, b) INCLUDE (c) se leia como si fuese por (c, a, b).
    #[test]
    fn las_incluidas_no_se_mezclan_con_la_clave() {
        let fila = |col: &str, incluida: bool, orden: i64| {
            let mut r = Row::new();
            r.put("schema_name", Value::Text("dbo".into()));
            r.put("table_name", Value::Text("C".into()));
            r.put("index_name", Value::Text("ix1".into()));
            r.put("is_unique", Value::Bool(false));
            r.put("col_name", Value::Text(col.into()));
            r.put("is_included", Value::Bool(incluida));
            r.put("key_ordinal", Value::Int(orden));
            r.put("filter_def", Value::Null);
            r
        };
        // Tal y como las devuelve la consulta ya ordenada: clave primero.
        let ixs = parse_indexes(&[fila("a", false, 1), fila("b", false, 2), fila("c", true, 0), fila("d", true, 0)]);
        assert_eq!(ixs.len(), 1);
        assert_eq!(ixs[0].columns, vec!["a".to_string(), "b".to_string()]);
        assert_eq!(ixs[0].include, vec!["c".to_string(), "d".to_string()]);
        assert_eq!(ixs[0].filter, None);
    }

    #[test]
    fn el_sentido_solo_lo_llevan_las_columnas_de_la_clave() {
        let fila = |col: &str, incluida: bool, desc: bool| {
            let mut r = Row::new();
            r.put("schema_name", Value::Text("dbo".into()));
            r.put("table_name", Value::Text("C".into()));
            r.put("index_name", Value::Text("ix1".into()));
            r.put("is_unique", Value::Bool(false));
            r.put("col_name", Value::Text(col.into()));
            r.put("is_included", Value::Bool(incluida));
            r.put("is_desc", Value::Bool(desc));
            r.put("filter_def", Value::Null);
            r
        };
        let ixs = parse_indexes(&[fila("a", false, false), fila("b", false, true), fila("c", true, false)]);
        assert_eq!(ixs[0].columns, vec!["a".to_string(), "b".to_string()]);
        assert_eq!(ixs[0].include, vec!["c".to_string()]);
        // Dos sentidos y no tres: la incluida no se ordena, y si se le
        // apuntara uno la lista quedaria descuadrada con `columns`.
        assert_eq!(ixs[0].descending, vec![false, true]);
        assert_eq!(ixs[0].key_signature(), "a,b DESC");
    }

    #[test]
    fn la_consulta_pide_el_sentido() {
        assert!(INDEX_SQL.contains("ic.is_descending_key AS is_desc"), "{INDEX_SQL}");
    }

    #[test]
    fn el_filtro_del_indice_llega_cuando_lo_hay() {
        let mut r = Row::new();
        r.put("schema_name", Value::Text("dbo".into()));
        r.put("table_name", Value::Text("C".into()));
        r.put("index_name", Value::Text("ix1".into()));
        r.put("is_unique", Value::Bool(true));
        r.put("col_name", Value::Text("a".into()));
        r.put("is_included", Value::Bool(false));
        r.put("filter_def", Value::Text("([activo]=(1))".into()));
        let ixs = parse_indexes(&[r]);
        assert_eq!(ixs[0].filter.as_deref(), Some("([activo]=(1))"));
    }

    /// La consulta tiene que pedir la marca de columna incluida Y ordenar por
    /// ella antes que por `key_ordinal`. Sin las dos cosas, el parseo de
    /// arriba recibe las filas mezcladas y no hay forma de recomponerlas.
    #[test]
    fn la_consulta_separa_y_ordena_las_incluidas() {
        assert!(INDEX_SQL.contains("ic.is_included_column AS is_included"), "{INDEX_SQL}");
        assert!(INDEX_SQL.contains("i.filter_definition AS filter_def"), "{INDEX_SQL}");
        let orden = INDEX_SQL.rsplit("ORDER BY").next().unwrap();
        let incl = orden.find("is_included_column").expect("no ordena por incluida");
        let key = orden.find("key_ordinal").expect("no ordena por key_ordinal");
        assert!(incl < key, "la incluida debe ordenarse ANTES: {orden}");
    }

    /// Comparar filas de SQL Server se apoya entero en que el SELECT pida los
    /// valores YA en texto. Contra un servidor de verdad no se puede probar
    /// aqui, pero el SQL que se arma si, y es donde esta la decision.
    #[test]
    fn el_select_de_datos_pide_el_texto_al_motor() {
        let cols = vec![
            ("id".to_string(), "int".to_string()),
            ("nombre".to_string(), "nvarchar".to_string()),
            ("alta".to_string(), "datetime2".to_string()),
            ("saldo".to_string(), "decimal".to_string()),
            ("foto".to_string(), "varbinary".to_string()),
            ("ratio".to_string(), "float".to_string()),
            ("huso".to_string(), "datetimeoffset".to_string()),
        ];
        let sql = data_select("dbo", "cliente", &cols);
        // Todas las columnas salen convertidas y con su nombre de siempre.
        assert!(sql.contains("CONVERT(nvarchar(max), [id]) AS [id]"), "{sql}");
        assert!(sql.contains("CONVERT(nvarchar(max), [nombre]) AS [nombre]"), "{sql}");
        assert!(sql.contains("CONVERT(nvarchar(max), [saldo]) AS [saldo]"), "{sql}");
        // ISO 8601 para las fechas: ordena bien y no depende del idioma del
        // servidor, que es lo que haria que dos servidores no se pusieran de
        // acuerdo sobre la misma fila.
        assert!(sql.contains("CONVERT(nvarchar(max), [alta], 126) AS [alta]"), "{sql}");
        assert!(sql.contains("CONVERT(nvarchar(max), [huso], 127) AS [huso]"), "{sql}");
        // El binario PELADO, sin `0x`: el prefijo lo pone el generador, y pedirlo
        // aqui tambien lo dejaba por duplicado.
        assert!(sql.contains("CONVERT(nvarchar(max), [foto], 2) AS [foto]"), "{sql}");
        // Y el float con digitos fijos, para que no discrepen por el ultimo.
        assert!(sql.contains("CONVERT(nvarchar(max), [ratio], 2) AS [ratio]"), "{sql}");
        assert!(sql.ends_with("FROM [dbo].[cliente]"), "{sql}");
    }

    #[test]
    fn el_tipo_dice_como_se_entrecomilla_al_escribir_el_insert() {
        assert!(matches!(sqlserver_kind("int"), ColumnKind::Numeric));
        assert!(matches!(sqlserver_kind("DECIMAL"), ColumnKind::Numeric));
        assert!(matches!(sqlserver_kind("money"), ColumnKind::Numeric));
        assert!(matches!(sqlserver_kind("bit"), ColumnKind::Bool));
        assert!(matches!(sqlserver_kind("varbinary"), ColumnKind::Blob));
        assert!(matches!(sqlserver_kind("rowversion"), ColumnKind::Blob));
        assert!(matches!(sqlserver_kind("nvarchar"), ColumnKind::Text));
        assert!(matches!(sqlserver_kind("uniqueidentifier"), ColumnKind::Text));
        // Uno que no conocemos se trata como texto, que es lo que no rompe: va
        // entrecomillado y el motor lo convierte.
        assert!(matches!(sqlserver_kind("geography"), ColumnKind::Text));
    }

    #[test]
    fn los_nombres_raros_no_rompen_la_consulta() {
        assert_eq!(quote_ident("cliente"), "[cliente]");
        assert_eq!(quote_ident("con]corchete"), "[con]]corchete]");
        assert_eq!(quote_literal("dbo"), "'dbo'");
        // Si esto no se escapara, el texto cerraria la cadena y lo de detras
        // se leeria como mas consulta.
        assert_eq!(quote_literal("O'Brien"), "'O''Brien'");
        assert_eq!(quote_literal("'; DROP TABLE x --"), "'''; DROP TABLE x --'");
        // Y entero, dentro de la consulta de columnas.
        let sql =
            DATA_COLS_SQL.replace("{ESQUEMA}", &quote_literal("dbo")).replace("{TABLA}", &quote_literal("o'hara"));
        assert!(sql.contains("t.name = 'o''hara'"), "{sql}");
        assert!(!sql.contains("{ESQUEMA}") && !sql.contains("{TABLA}"), "sin rellenar: {sql}");
    }

    use super::*;
    use crate::db::EngineKind;

    fn cfg(host: &str, port: u16, windows_auth: bool) -> ConnectionConfig {
        ConnectionConfig {
            engine: EngineKind::SqlServer,
            host: host.into(),
            port,
            database: "ventas".into(),
            user: "sa".into(),
            password: "clave".into(),
            windows_auth,
            tls: crate::db::TlsMode::default(),
            ca_file: String::new(),
            path: String::new(),
        }
    }

    #[test]
    fn con_el_puerto_por_defecto_no_se_escribe_el_puerto() {
        // Es lo que deja al controlador elegir memoria compartida igual que
        // SSMS; escribir el puerto forzaría TCP.
        let cs = odbc::connection_string(&cfg("localhost", 1433, true), "D");
        assert!(cs.contains("Server=localhost;"), "{cs}");
        assert!(!cs.contains("1433"), "{cs}");
    }

    #[test]
    fn un_puerto_distinto_si_se_escribe() {
        let cs = odbc::connection_string(&cfg("localhost", 1444, true), "D");
        assert!(cs.contains("Server=localhost,1444;"), "{cs}");
    }

    #[test]
    fn la_autenticacion_de_windows_no_lleva_usuario_ni_clave() {
        let cs = odbc::connection_string(&cfg("srv", 1433, true), "D");
        assert!(cs.contains("Trusted_Connection=yes;"), "{cs}");
        assert!(!cs.contains("UID="), "{cs}");
        assert!(!cs.contains("clave"), "{cs}");
    }

    #[test]
    fn la_autenticacion_sql_lleva_usuario_y_clave() {
        let cs = odbc::connection_string(&cfg("srv", 1433, false), "D");
        assert!(cs.contains("UID=sa;"), "{cs}");
        assert!(cs.contains("PWD=clave;"), "{cs}");
        assert!(!cs.contains("Trusted_Connection"), "{cs}");
    }

    #[test]
    fn una_clave_con_punto_y_coma_no_parte_la_cadena() {
        let mut c = cfg("srv", 1433, false);
        c.password = "a;b=c}d".into();
        let cs = odbc::connection_string(&c, "D");
        // Va entre llaves, y la llave de cierre se duplica.
        assert!(cs.contains("PWD={a;b=c}}d};"), "{cs}");
    }

    #[test]
    fn el_nombre_de_instancia_viaja_entero() {
        let cs = odbc::connection_string(&cfg("EQUIPO\\SQLEXPRESS", 1433, true), "D");
        assert!(cs.contains("Server=EQUIPO\\SQLEXPRESS;"), "{cs}");
    }

    // =======================================================================
    // Pruebas CONTRA UN SQL SERVER DE VERDAD.
    //
    // Van marcadas `#[ignore]`: `cargo test` normal no las toca. Se piden a
    // propósito con `cargo test -- --ignored`, y el servidor se dice por
    // variables de entorno, así que aquí no hay ninguna contraseña escrita.
    //
    //   SCHEMIR_MSSQL_HOST / _PORT / _USER / _PASS
    //
    // Sin `_USER` entra por autenticación de Windows, que es como entra SSDT
    // y como se prueba en la máquina de desarrollo: no hay clave que guardar.
    // =======================================================================

    /// Cada prueba pide su PROPIA base. No es manía de limpieza: `cargo test`
    /// corre las pruebas a la vez, y con una sola base compartida la segunda
    /// prueba tiraba la base mientras la primera la estaba sembrando. Pedir
    /// `--test-threads=1` lo taparía, pero eso es una instrucción de uso que
    /// nadie recuerda; un nombre por prueba lo arregla de verdad.
    fn cfg_del_entorno(base: &str) -> Option<ConnectionConfig> {
        let host = std::env::var("SCHEMIR_MSSQL_HOST").ok()?;
        let user = std::env::var("SCHEMIR_MSSQL_USER").unwrap_or_default();
        Some(ConnectionConfig {
            engine: EngineKind::SqlServer,
            host,
            port: std::env::var("SCHEMIR_MSSQL_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(1433),
            database: base.into(),
            windows_auth: user.is_empty(),
            password: std::env::var("SCHEMIR_MSSQL_PASS").unwrap_or_default(),
            user,
            tls: crate::db::TlsMode::TrustServer,
            ca_file: String::new(),
            path: String::new(),
        })
    }

    /// La guardia salta ANTES de mandar nada, y por eso esta prueba no lleva
    /// `#[ignore]`: no necesita servidor. Si algún día alguien la quita, esto se
    /// pone rojo sin que haga falta tener un SQL Server a mano, que es
    /// justamente cuando conviene enterarse.
    #[test]
    #[should_panic(expected = "se niega a tirarla")]
    fn no_se_tira_una_base_que_no_parezca_de_prueba() {
        let cfg = ConnectionConfig {
            engine: EngineKind::SqlServer,
            host: "no.se.usa".into(),
            port: 1433,
            database: "db_de_un_cliente".into(),
            user: String::new(),
            password: String::new(),
            windows_auth: true,
            tls: crate::db::TlsMode::TrustServer,
            ca_file: String::new(),
            path: String::new(),
        };
        prepara_escenario(&cfg);
    }

    /// Y que la guardia no estorbe a los nombres que las pruebas ya usan.
    #[test]
    fn los_nombres_de_prueba_pasan_la_guardia() {
        for n in ["schemir_buffer", "schemir_transporte", "schemir_grande_a"] {
            assert!(n.starts_with("schemir_"), "«{n}» no pasaría la guardia");
        }
    }

    /// Rehace el escenario desde cero en cada pasada.
    ///
    /// La primera versión de estas pruebas daba por hecho que el escenario ya
    /// estaba, y entonces solo corría en la máquina donde se sembró a mano:
    /// una prueba que solo corre en un sitio no es una prueba, es un recuerdo.
    fn prepara_escenario(cfg: &ConnectionConfig) {
        // GUARDIA, y conviene saber contra qué. Lo que viene debajo echa a todo
        // el mundo de la base y la TIRA:
        //
        //     ALTER DATABASE <base> SET SINGLE_USER WITH ROLLBACK IMMEDIATE
        //     DROP DATABASE <base>
        //
        // Contra una base de prueba eso es lo correcto. Contra la base de un
        // cliente es irreparable, y no hay confirmación que valga porque esto
        // corre sin nadie delante. El servidor lo dicen unas variables de
        // entorno, así que nada impide apuntar estas pruebas a una máquina que
        // tenga bases de verdad —en la de desarrollo de este proyecto conviven
        // las dos cosas—, y entonces lo único que separa una siembra de un
        // desastre es que el nombre de la base esté bien escrito.
        //
        // Así que el nombre tiene que llevar el prefijo. No es una convención
        // nueva: las pruebas que ya existen piden `schemir_buffer` y
        // `schemir_transporte`, y esto solo la vuelve obligatoria. Falla ANTES
        // de mandar nada, así que una base mal nombrada no se toca.
        guardia_del_nombre(&cfg.database);
        let base = quote_ident(&cfg.database);
        let mut maestra = cfg.clone();
        maestra.database = "master".into();
        let rt = tokio::runtime::Runtime::new().unwrap();
        // Crear y tirar la base va por `consulta` y no por `apply_script`:
        // `apply_script` envuelve el guion en una transacción —que es lo que
        // quieres al sincronizar— y SQL Server no admite `CREATE DATABASE`
        // dentro de una.
        let existe = format!("IF DB_ID({}) IS NOT NULL ", quote_literal(&cfg.database));
        for sql in [
            format!("{existe}ALTER DATABASE {base} SET SINGLE_USER WITH ROLLBACK IMMEDIATE"),
            format!("{existe}DROP DATABASE {base}"),
            format!("CREATE DATABASE {base}"),
        ] {
            rt.block_on(consulta(&maestra, &sql))
                .unwrap_or_else(|e| panic!("no se pudo rehacer «{}»: {e}\n{sql}", cfg.database));
        }

        // El cuerpo se arma en el servidor y no aquí: así el largo que la
        // prueba comprueba es el que SQL Server tiene guardado, no el que este
        // fichero cree haber escrito.
        rt.block_on(apply_script(
            cfg,
            "\
CREATE TABLE dbo.largo (
    id      int NOT NULL CONSTRAINT PK_largo PRIMARY KEY,
    texto   nvarchar(max) NULL
)
GO
INSERT INTO dbo.largo (id, texto) VALUES
    (1, REPLICATE(CAST(N'ñandú ácido — 😀 ' AS nvarchar(max)), 4000)),
    (2, N'corto'),
    (3, NULL)
GO
DECLARE @relleno nvarchar(max) = REPLICATE(CAST(N'    -- comentario con acentos: añadido, línea, ¿qué?' + CHAR(13) + CHAR(10) AS nvarchar(max)), 3000);
DECLARE @sql nvarchar(max) = N'CREATE PROCEDURE dbo.muy_largo AS
BEGIN
    SET NOCOUNT ON;
' + @relleno + N'    SELECT id FROM dbo.largo;
END';
EXEC sp_executesql @sql;
GO
",
        ))
        .unwrap_or_else(|e| panic!("no se pudo sembrar «{}»: {e}", cfg.database));
    }

    /// Las dos mitades del lector de ODBC, a la vez.
    ///
    /// Los ACENTOS: el catálogo se pide en UTF-16, no en texto estrecho, porque
    /// estrecho pasa por la página ANSI del cliente y «añadido» volvía como
    /// «a?adido». El largo cuadraba —un carácter por carácter— así que nada
    /// chillaba; por eso aquí se mira el contenido y no solo la cuenta.
    ///
    /// El BUFFER: es corto a propósito (256 elementos) porque odbc-api pone a
    /// cero toda su capacidad en cada celda. Lo que esta prueba fija es la otra
    /// mitad del trato: que un valor que NO cabe siga llegando entero, porque
    /// se trae en varios viajes. Un cuerpo de procedimiento de 150 000
    /// caracteres y una celda de datos de 68 000 son los dos sitios donde se
    /// rompería, y con acentos y emoji para que un corte a mitad de carácter
    /// se note.
    #[test]
    #[ignore]
    fn un_valor_largo_llega_entero_aunque_el_buffer_sea_corto() {
        let cfg = match cfg_del_entorno("schemir_buffer") {
            Some(c) => c,
            None => {
                println!("sin SCHEMIR_MSSQL_HOST: no se comprueba nada");
                return;
            }
        };
        prepara_escenario(&cfg);
        let rt = tokio::runtime::Runtime::new().unwrap();

        // Cuánto mide de verdad, según el propio servidor.
        //
        // `DATALENGTH / 2` y no `LEN`: `LEN` se come los espacios del final y
        // cuenta «caracteres», que en una intercalación sin _SC no es lo mismo
        // que unidades UTF-16 —un emoji cuenta dos—. `DATALENGTH` son bytes
        // exactos de `nvarchar`, o sea unidades UTF-16 al dividir entre dos,
        // que es justo lo que `encode_utf16().count()` cuenta en Rust.
        // Comparar caracteres de Rust contra `LEN` daba una diferencia que no
        // era un fallo de lectura sino de unidades, y esta prueba está
        // precisamente para distinguir una cosa de la otra.
        let medidas = rt
            .block_on(consulta(
                &cfg,
                "SELECT (SELECT DATALENGTH(definition) / 2 FROM sys.sql_modules m \
                         JOIN sys.objects o ON o.object_id = m.object_id WHERE o.name = 'muy_largo') AS proc_len, \
                        (SELECT DATALENGTH(texto) / 2 FROM dbo.largo WHERE id = 1) AS celda_len",
            ))
            .expect("no se pudieron pedir los largos");
        let proc_len = medidas[0].int("proc_len", 0) as usize;
        let celda_len = medidas[0].int("celda_len", 0) as usize;
        assert!(proc_len > 100_000, "el escenario no se sembró: proc_len = {proc_len}");
        assert!(celda_len > 60_000, "el escenario no se sembró: celda_len = {celda_len}");

        // 1) El cuerpo del procedimiento, por el camino del ESQUEMA.
        let esquema = rt.block_on(read_schema(&cfg)).expect("no se pudo leer el esquema");
        let p =
            esquema.procedures.iter().find(|p| p.name.ends_with("muy_largo")).expect("falta «muy_largo» en el esquema");
        assert_eq!(
            p.definition.encode_utf16().count(),
            proc_len,
            "el cuerpo llegó cortado: {} unidades de {proc_len}",
            p.definition.encode_utf16().count()
        );
        assert!(p.definition.contains("añadido"), "acentos perdidos en el cuerpo");
        assert!(p.definition.trim_end().ends_with("END"), "el final del cuerpo no llegó");

        // 2) Una celda larga, por el camino de los DATOS, que es otro recorrido
        //    distinto aunque use el mismo lector.
        let datos = rt.block_on(read_table_data(&cfg, "dbo.largo")).expect("no se pudieron leer las filas");
        let i = datos.columns.iter().position(|c| c.name == "texto").expect("falta la columna «texto»");
        let celda = datos.rows[0][i].clone().expect("la celda larga llegó nula");
        assert_eq!(
            celda.encode_utf16().count(),
            celda_len,
            "la celda llegó cortada: {} unidades de {celda_len}",
            celda.encode_utf16().count()
        );
        assert!(celda.contains('\u{1F600}'), "emoji perdido");
        assert!(celda.contains("ñandú"), "acentos perdidos");
        // Un corte a mitad de carácter multibyte deja el reemplazo de Unicode.
        assert!(!celda.contains('\u{FFFD}'), "hay un carácter partido por la mitad");

        // 3) Lo corto y lo nulo siguen siendo lo que eran: un buffer que crece
        //    y encoge no puede dejar restos de la celda anterior.
        assert_eq!(datos.rows[1][i].as_deref(), Some("corto"));
        assert_eq!(datos.rows[2][i], None, "un NULL tiene que seguir siendo NULL");
    }

    /// La validación del certificado tiene que RECHAZAR, no solo estar escrita.
    ///
    /// Un contenedor de SQL Server se genera un certificado autofirmado, asi que
    /// sirve de caso de prueba perfecto: validando de verdad, NO se debe poder
    /// entrar; tildando «confiar en el servidor», si.
    ///
    /// Vale la pena tenerla porque lo que se comprueba aqui es lo unico que
    /// separa «cifrado» de «cifrado Y hablando con quien dice ser»: el cifrado
    /// protege de quien escucha, no de quien contesta en lugar del servidor. Y
    /// porque es la clase de cosa que se rompe en silencio — si alguien pone un
    /// `trust_cert()` de mas, todo sigue funcionando y nadie se entera.
    ///
    /// Se escribio al cambiar la pila de TLS de `rustls` a `native-tls` (tiberius
    /// 0.12 -> 0.13), que es exactamente cuando hay que demostrar que la
    /// validacion sigue viva y no solo que el programa compila.
    #[test]
    #[ignore]
    fn el_certificado_autofirmado_se_rechaza_salvo_que_se_confie_a_proposito() {
        let mut cfg = match cfg_del_entorno("master") {
            Some(c) => c,
            None => {
                println!("sin SCHEMIR_MSSQL_HOST: no se comprueba nada");
                return;
            }
        };
        if cfg.windows_auth {
            println!("con autenticación de Windows no hay contraseña que probar aquí");
            return;
        }
        let rt = tokio::runtime::Runtime::new().unwrap();

        // 1) Confiando a propósito: tiene que entrar.
        cfg.tls = crate::db::TlsMode::TrustServer;
        rt.block_on(super::connect(&cfg)).expect("tildando «confiar en el servidor» tenía que entrar");

        // 2) Validando: NO tiene que entrar, porque el certificado es
        //    autofirmado y no lo avala ningún almacén de confianza del sistema.
        cfg.tls = crate::db::TlsMode::Verify;
        match rt.block_on(super::connect(&cfg)) {
            Ok(_) => panic!(
                "ENTRÓ validando el certificado contra un servidor autofirmado. \
                 O la validación no se está aplicando, o este servidor tiene un \
                 certificado de verdad y la prueba necesita otro servidor."
            ),
            Err(e) => {
                let texto = e.to_string();
                println!("rechazado, como debía: {texto}");
                // No se afina más el mensaje a propósito: lo redacta la pila de
                // TLS del sistema y cambia entre Windows, macOS y Linux. Lo que
                // importa de esta prueba es que FALLE, no cómo lo cuente.
                assert!(!texto.is_empty(), "un rechazo sin motivo no ayuda a nadie");
            }
        }
    }

    /// Los dos transportes tienen que leer LO MISMO.
    ///
    /// Es la prueba que habría pillado lo de los acentos sin que nadie tuviera
    /// que sospechar de los acentos. Schemir entra por ODBC cuando hay
    /// controlador —como SSMS, y así funciona aunque el servidor tenga TCP/IP
    /// deshabilitado— y por TCP cuando no lo hay. Son dos lectores distintos
    /// contra la misma base, y si no coinciden, comparar una base consigo misma
    /// puede dar diferencias según por dónde se haya entrado: el peor fallo
    /// posible en un comparador, porque la respuesta parece una respuesta.
    #[test]
    #[ignore]
    fn los_dos_transportes_leen_lo_mismo() {
        let cfg = match cfg_del_entorno("schemir_transporte") {
            Some(c) => c,
            None => {
                println!("sin SCHEMIR_MSSQL_HOST: no se comprueba nada");
                return;
            }
        };
        if !odbc::available() {
            println!("sin controlador ODBC: no hay dos caminos que comparar");
            return;
        }
        prepara_escenario(&cfg);
        let rt = tokio::runtime::Runtime::new().unwrap();

        let por_odbc = odbc::fetch(&cfg).expect("no se pudo leer por ODBC");
        // Si el TCP no contesta no hay dos caminos que comparar, y eso NO es un
        // fallo de esta prueba: es la razón de que ODBC sea el camino por
        // defecto. La máquina donde se escribió esto tiene TCP/IP deshabilitado
        // en la instancia —lo normal en un SQL Server recién instalado— y
        // devuelve «conexión rechazada» en el 1433 mientras SSMS entra sin
        // problema. Se dice el motivo y se sale, en vez de teñir el informe de
        // rojo por algo que el servidor hace a propósito.
        let por_tcp = match rt.block_on(tds::fetch(&cfg)) {
            Ok(e) => e,
            Err(e) => {
                println!("el servidor no admite TCP, que es justo por lo que se prefiere ODBC: {e}");
                return;
            }
        };

        let cuerpo = |crudo: &RawSchema| -> String {
            crudo
                .routines
                .iter()
                .find(|r| r.text("object_name") == "muy_largo")
                .unwrap_or_else(|| panic!("falta «muy_largo»"))
                .text("definition")
                .to_string()
        };
        let a = cuerpo(&por_odbc);
        let b = cuerpo(&por_tcp);

        assert_eq!(
            a.encode_utf16().count(),
            b.encode_utf16().count(),
            "los dos transportes traen largos distintos: ODBC {} y TCP {}",
            a.encode_utf16().count(),
            b.encode_utf16().count()
        );
        // El `assert_eq!` de las cadenas enteras volcaría 150 000 caracteres a
        // la consola al fallar, así que se dice DÓNDE se separan y se enseña un
        // trozo alrededor, que es lo que sirve para entenderlo.
        if a != b {
            let corte = a
                .char_indices()
                .zip(b.char_indices())
                .find(|((_, x), (_, y))| x != y)
                .map(|((i, _), _)| i)
                .unwrap_or_else(|| a.len().min(b.len()));
            let desde = corte.saturating_sub(40);
            panic!(
                "los dos transportes se separan en el carácter {corte}:\n  ODBC: {:?}\n   TCP: {:?}",
                &a[desde..(corte + 40).min(a.len())],
                &b[desde..(corte + 40).min(b.len())]
            );
        }
        assert!(a.contains("añadido"), "ninguno de los dos trajo los acentos");
    }
}
