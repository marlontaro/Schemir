//! Capa de acceso a datos: cada motor lee su base y la traduce al modelo común
//! de `schemir-core`. Aquí viven la configuración de conexión y el despacho
//! según el motor elegido.

pub mod mysql;
pub mod row;
pub mod postgres;
pub mod sqlite;
pub mod sqlserver;

use schemir_core::{DataComparison, DataShape, DataStreamCompare, DataTable, Dialect, Schema};
use serde::{Deserialize, Serialize};

/// Error genérico de la capa de datos.
pub type DbError = Box<dyn std::error::Error + Send + Sync>;
pub type DbResult<T> = Result<T, DbError>;

/// Motor elegido por el usuario para una conexión.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EngineKind {
    SqlServer,
    Sqlite,
    Postgres,
    /// MySQL y MariaDB (mismo protocolo, mismo lector).
    MySql,
}

/// Qué se hace con el certificado del servidor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TlsMode {
    /// Se valida: la cadena tiene que llegar a una CA de confianza y el nombre
    /// tiene que ser el del servidor al que se llamó. Es lo que viene de serie,
    /// también para una conexión guardada antes de que esto existiera.
    ///
    /// De serie y no al revés a sabiendas de que esto hace fallar una conexión
    /// a un servidor con certificado autofirmado, que es lo normal en un SQL
    /// Server recién instalado. Es molesto y es correcto: una conexión que falla
    /// y dice por qué se arregla tildando una casilla; una que confía en
    /// cualquiera no se nota nunca, y es la que hay que dejar de tener por
    /// omisión. El mensaje de error dice qué tildar.
    #[default]
    Verify,
    /// Se acepta cualquiera. Cifra, pero no comprueba con quién se habla.
    TrustServer,
}

impl TlsMode {
    pub fn trusts_anything(self) -> bool {
        matches!(self, TlsMode::TrustServer)
    }
}

/// Datos de conexión que llegan desde la interfaz. Es un único objeto "plano"
/// con todos los campos posibles; según `engine` se usan unos u otros.
#[derive(Debug, Clone, Deserialize)]
pub struct ConnectionConfig {
    pub engine: EngineKind,

    // --- SQL Server / PostgreSQL / MySQL (motores con servidor) ---
    #[serde(default)]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default)]
    pub database: String,
    #[serde(default)]
    pub user: String,
    #[serde(default)]
    pub password: String,
    /// Autenticación integrada de Windows. Schemir entra como el usuario que
    /// tiene la sesión abierta y `user` / `password` se ignoran: no hay ninguna
    /// contraseña que escribir ni que guardar. Es como se conecta SSDT por
    /// defecto. Solo SQL Server, y solo cuando Schemir corre en Windows.
    #[serde(default)]
    pub windows_auth: bool,

    /// Qué se hace con el certificado que presenta el servidor.
    ///
    /// Hasta ahora se confiaba en cualquiera, lo que deja la conexión abierta a
    /// que alguien se ponga en medio: el cifrado protege de quien escucha, pero
    /// no de quien contesta en lugar del servidor. Validar es lo que distingue
    /// las dos cosas.
    #[serde(default)]
    pub tls: TlsMode,
    /// Ruta a un certificado de CA en PEM, para un servidor con su propia
    /// autoridad.
    ///
    /// Es lo que convierte «validar» en algo que se puede usar de verdad en una
    /// empresa: una base detrás de una CA interna no la valida el almacén del
    /// sistema, y sin esto la única salida sería confiar a ciegas.
    #[serde(default)]
    pub ca_file: String,

    // --- SQLite ---
    /// Ruta al archivo .db / .sqlite.
    #[serde(default)]
    pub path: String,
}

fn default_port() -> u16 {
    1433
}

/// Añade al error la pista de qué hacer cuando el certificado no convence.
///
/// Es la mitad de este cambio, no un adorno. Validar de serie hace fallar una
/// conexión a un servidor con certificado autofirmado, que es lo normal en un
/// SQL Server recién instalado; sin esta pista, el usuario ve un error de TLS
/// que no dice qué hacer y lo razonable sería pensar que Schemir se rompió. Con
/// ella se arregla tildando una casilla y sabiendo lo que la casilla significa,
/// que es justo la diferencia entre elegir confiar y confiar sin enterarse.
fn tls_hint(cfg: &ConnectionConfig, e: String) -> String {
    if cfg.tls.trusts_anything() {
        return e;
    }
    let b = e.to_lowercase();
    // Lo que dicen los tres drivers cuando el certificado no les convence. No
    // hay un tipo de error común entre ellos, así que se mira el texto: es
    // burdo, pero fallar aquí solo deja el error sin pista, no lo estropea.
    let es_cert = ["certificate", "certificado", "self-signed", "self signed", "unknown ca",
                   "hostname", "not trusted", "tls", "ssl", "verify failed", "verificar"]
        .iter()
        .any(|p| b.contains(p));
    if !es_cert {
        return e;
    }
    format!(
        "{e}\n\nSchemir comprueba el certificado del servidor. Si es autofirmado —lo \
         normal en un servidor recién instalado—, tilda «Confiar en cualquier certificado \
         del servidor» en la tarjeta de conexión, sabiendo que entonces seguirá cifrando \
         pero ya no comprobará con quién habla. Si el servidor usa una CA propia de la \
         empresa, mejor indica su certificado en «Certificado de CA (PEM)»: así se sigue \
         comprobando."
    )
}

/// Lee el esquema completo del motor correspondiente.
pub async fn read_schema(cfg: &ConnectionConfig) -> Result<Schema, String> {
    match cfg.engine {
        EngineKind::SqlServer => sqlserver::read_schema(cfg).await.map_err(|e| tls_hint(cfg, e.to_string())),
        EngineKind::Postgres => postgres::read_schema(cfg).await.map_err(|e| tls_hint(cfg, e.to_string())),
        EngineKind::MySql => mysql::read_schema(cfg).await.map_err(|e| tls_hint(cfg, e.to_string())),
        EngineKind::Sqlite => run_blocking(cfg.path.clone(), sqlite::read_schema).await,
    }
}

/// Lista las bases de datos del servidor, para poder ELEGIR una en vez de
/// escribirla de memoria. En SQLite no aplica: ahí la base es un archivo.
pub async fn list_databases(cfg: &ConnectionConfig) -> Result<Vec<String>, String> {
    match cfg.engine {
        EngineKind::SqlServer => sqlserver::list_databases(cfg).await.map_err(|e| tls_hint(cfg, e.to_string())),
        EngineKind::Postgres => postgres::list_databases(cfg).await.map_err(|e| tls_hint(cfg, e.to_string())),
        EngineKind::MySql => mysql::list_databases(cfg).await.map_err(|e| tls_hint(cfg, e.to_string())),
        EngineKind::Sqlite => Ok(Vec::new()),
    }
}

/// Prueba la conexión y devuelve un mensaje legible.
pub async fn test_connection(cfg: &ConnectionConfig) -> Result<String, String> {
    match cfg.engine {
        EngineKind::SqlServer => sqlserver::test_connection(cfg).await.map_err(|e| tls_hint(cfg, e.to_string())),
        EngineKind::Postgres => postgres::test_connection(cfg).await.map_err(|e| tls_hint(cfg, e.to_string())),
        EngineKind::MySql => mysql::test_connection(cfg).await.map_err(|e| tls_hint(cfg, e.to_string())),
        EngineKind::Sqlite => run_blocking(cfg.path.clone(), sqlite::test_connection).await,
    }
}

/// Lee los datos de UNA tabla para comparar filas.
///
/// Los cuatro motores, y los cuatro con la misma idea: **la conversion a texto
/// la hace el servidor**, no el lector. Cada driver decodifica un juego de
/// tipos distinto y ninguno los cubre todos; pidiendo el valor ya en texto, el
/// lector no tiene que conocer ninguno, y dos lectores distintos devuelven lo
/// mismo para la misma fila. El binario viaja en hexadecimal pelado, que es la
/// forma que guarda el comparador: el prefijo lo pone luego el generador segun
/// el motor.
pub async fn read_table_data(cfg: &ConnectionConfig, table: &str) -> Result<DataTable, String> {
    match cfg.engine {
        EngineKind::Sqlite => {
            let (path, table) = (cfg.path.clone(), table.to_string());
            tokio::task::spawn_blocking(move || sqlite::read_table_data(&path, &table))
                .await
                .map_err(|e| format!("fallo en el hilo de SQLite: {e}"))?
                .map_err(|e| tls_hint(cfg, e.to_string()))
        }
        EngineKind::SqlServer => sqlserver::read_table_data(cfg, table)
            .await
            .map_err(|e| tls_hint(cfg, e.to_string())),
        EngineKind::Postgres => postgres::read_table_data(cfg, table)
            .await
            .map_err(|e| tls_hint(cfg, e.to_string())),
        EngineKind::MySql => mysql::read_table_data(cfg, table)
            .await
            .map_err(|e| tls_hint(cfg, e.to_string())),
    }
}

/// La forma de una tabla de datos y cuántas filas tiene, sin leer ninguna.
///
/// Es lo que decide por qué camino va la comparación, y se pregunta antes de
/// leer nada: un `COUNT(*)` cuesta lo que cuesta, pero muchísimo menos que leer
/// un millón de filas para descubrir después que no caben.
pub async fn read_table_shape(cfg: &ConnectionConfig, table: &str) -> Result<(DataShape, i64), String> {
    match cfg.engine {
        EngineKind::Sqlite => {
            let (path, table) = (cfg.path.clone(), table.to_string());
            tokio::task::spawn_blocking(move || sqlite::read_table_shape(&path, &table))
                .await
                .map_err(|e| format!("fallo en el hilo de SQLite: {e}"))?
                .map_err(|e| tls_hint(cfg, e.to_string()))
        }
        EngineKind::SqlServer => sqlserver::read_table_shape(cfg, table).await.map_err(|e| tls_hint(cfg, e.to_string())),
        EngineKind::Postgres => postgres::read_table_shape(cfg, table).await.map_err(|e| tls_hint(cfg, e.to_string())),
        EngineKind::MySql => mysql::read_table_shape(cfg, table).await.map_err(|e| tls_hint(cfg, e.to_string())),
    }
}

/// Mete en el comparador todas las filas de un lado, sin tenerlas a la vez.
///
/// El comparador entra y sale por VALOR, y no por referencia, por culpa de
/// SQLite: su lector es síncrono y tiene que correr en un hilo aparte para no
/// bloquear la interfaz, y a un hilo aparte no se le presta un préstamo. Pasarlo
/// de ida y vuelta vale para los cuatro motores y evita el otro arreglo —mandar
/// las filas por un canal—, que sería una cola más que mantener.
async fn mete_un_lado(
    mut cmp: DataStreamCompare,
    cfg: &ConnectionConfig,
    table: &str,
    izquierdo: bool,
) -> Result<DataStreamCompare, String> {
    match cfg.engine {
        EngineKind::Sqlite => {
            let (path, tabla) = (cfg.path.clone(), table.to_string());
            let cmp = tokio::task::spawn_blocking(move || {
                let r = sqlite::for_each_row(&path, &tabla, |fila| {
                    if izquierdo {
                        cmp.feed_left(fila)
                    } else {
                        cmp.feed_right(fila)
                    }
                });
                r.map(|_| cmp)
            })
            .await
            .map_err(|e| format!("fallo en el hilo de SQLite: {e}"))?
            .map_err(|e| tls_hint(cfg, e.to_string()))?;
            Ok(cmp)
        }
        EngineKind::SqlServer => {
            sqlserver::for_each_row(cfg, table, |fila| {
                if izquierdo { cmp.feed_left(fila) } else { cmp.feed_right(fila) }
            })
            .await
            .map_err(|e| tls_hint(cfg, e.to_string()))?;
            Ok(cmp)
        }
        EngineKind::Postgres => {
            postgres::for_each_row(cfg, table, |fila| {
                if izquierdo { cmp.feed_left(fila) } else { cmp.feed_right(fila) }
            })
            .await
            .map_err(|e| tls_hint(cfg, e.to_string()))?;
            Ok(cmp)
        }
        EngineKind::MySql => {
            mysql::for_each_row(cfg, table, |fila| {
                if izquierdo { cmp.feed_left(fila) } else { cmp.feed_right(fila) }
            })
            .await
            .map_err(|e| tls_hint(cfg, e.to_string()))?;
            Ok(cmp)
        }
    }
}

/// Compara los datos de una tabla leyéndola POR PASADAS, para cuando no cabe.
///
/// Primero el lado derecho entero —del que solo se queda la clave y un resumen—
/// y después el izquierdo. El orden no es casual y está contado en
/// `DataStreamCompare`.
pub async fn compare_table_data_paged(
    left: &ConnectionConfig,
    right: &ConnectionConfig,
    table: &str,
    left_shape: DataShape,
    right_shape: DataShape,
    d: Dialect,
) -> Result<DataComparison, String> {
    let cmp = DataStreamCompare::new(left_shape, right_shape, d)?;
    let cmp = mete_un_lado(cmp, right, table, false).await.map_err(|e| format!("DESTINO: {e}"))?;
    let cmp = mete_un_lado(cmp, left, table, true).await.map_err(|e| format!("ORIGEN: {e}"))?;
    Ok(cmp.finish())
}

/// Ejecuta un script SQL contra la base indicada (aplica la migración).
pub async fn apply_script(cfg: &ConnectionConfig, script: &str) -> Result<String, String> {
    match cfg.engine {
        EngineKind::SqlServer => sqlserver::apply_script(cfg, script).await.map_err(|e| tls_hint(cfg, e.to_string())),
        EngineKind::Postgres => postgres::apply_script(cfg, script).await.map_err(|e| tls_hint(cfg, e.to_string())),
        EngineKind::MySql => mysql::apply_script(cfg, script).await.map_err(|e| tls_hint(cfg, e.to_string())),
        EngineKind::Sqlite => {
            let (path, script) = (cfg.path.clone(), script.to_string());
            tokio::task::spawn_blocking(move || sqlite::apply_script(&path, &script))
                .await
                .map_err(|e| format!("fallo en el hilo de SQLite: {e}"))?
                .map_err(|e| tls_hint(cfg, e.to_string()))
        }
    }
}

/// rusqlite es síncrono: lo ejecutamos en un hilo aparte (`spawn_blocking`) para
/// no bloquear el runtime asíncrono de Tauri.
async fn run_blocking<T, F>(path: String, f: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(&str) -> DbResult<T> + Send + 'static,
{
    tokio::task::spawn_blocking(move || f(path.as_str()))
        .await
        .map_err(|e| format!("fallo en el hilo de SQLite: {e}"))?
        // Sin pista de TLS: SQLite no tiene servidor, la base es un archivo.
        .map_err(|e| e.to_string())
}
