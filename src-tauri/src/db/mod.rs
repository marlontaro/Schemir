//! Capa de acceso a datos: cada motor lee su base y la traduce al modelo común
//! de `schemir-core`. Aquí viven la configuración de conexión y el despacho
//! según el motor elegido.

pub mod mysql;
pub mod row;
pub mod postgres;
pub mod sqlite;
pub mod sqlserver;

use schemir_core::{DataTable, Schema};
use serde::Deserialize;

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

    // --- SQLite ---
    /// Ruta al archivo .db / .sqlite.
    #[serde(default)]
    pub path: String,
}

fn default_port() -> u16 {
    1433
}

/// Lee el esquema completo del motor correspondiente.
pub async fn read_schema(cfg: &ConnectionConfig) -> Result<Schema, String> {
    match cfg.engine {
        EngineKind::SqlServer => sqlserver::read_schema(cfg).await.map_err(|e| e.to_string()),
        EngineKind::Postgres => postgres::read_schema(cfg).await.map_err(|e| e.to_string()),
        EngineKind::MySql => mysql::read_schema(cfg).await.map_err(|e| e.to_string()),
        EngineKind::Sqlite => run_blocking(cfg.path.clone(), sqlite::read_schema).await,
    }
}

/// Lista las bases de datos del servidor, para poder ELEGIR una en vez de
/// escribirla de memoria. En SQLite no aplica: ahí la base es un archivo.
pub async fn list_databases(cfg: &ConnectionConfig) -> Result<Vec<String>, String> {
    match cfg.engine {
        EngineKind::SqlServer => sqlserver::list_databases(cfg).await.map_err(|e| e.to_string()),
        EngineKind::Postgres => postgres::list_databases(cfg).await.map_err(|e| e.to_string()),
        EngineKind::MySql => mysql::list_databases(cfg).await.map_err(|e| e.to_string()),
        EngineKind::Sqlite => Ok(Vec::new()),
    }
}

/// Prueba la conexión y devuelve un mensaje legible.
pub async fn test_connection(cfg: &ConnectionConfig) -> Result<String, String> {
    match cfg.engine {
        EngineKind::SqlServer => sqlserver::test_connection(cfg).await.map_err(|e| e.to_string()),
        EngineKind::Postgres => postgres::test_connection(cfg).await.map_err(|e| e.to_string()),
        EngineKind::MySql => mysql::test_connection(cfg).await.map_err(|e| e.to_string()),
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
                .map_err(|e| e.to_string())
        }
        EngineKind::SqlServer => sqlserver::read_table_data(cfg, table)
            .await
            .map_err(|e| e.to_string()),
        EngineKind::Postgres => postgres::read_table_data(cfg, table)
            .await
            .map_err(|e| e.to_string()),
        EngineKind::MySql => mysql::read_table_data(cfg, table)
            .await
            .map_err(|e| e.to_string()),
    }
}

/// Ejecuta un script SQL contra la base indicada (aplica la migración).
pub async fn apply_script(cfg: &ConnectionConfig, script: &str) -> Result<String, String> {
    match cfg.engine {
        EngineKind::SqlServer => sqlserver::apply_script(cfg, script).await.map_err(|e| e.to_string()),
        EngineKind::Postgres => postgres::apply_script(cfg, script).await.map_err(|e| e.to_string()),
        EngineKind::MySql => mysql::apply_script(cfg, script).await.map_err(|e| e.to_string()),
        EngineKind::Sqlite => {
            let (path, script) = (cfg.path.clone(), script.to_string());
            tokio::task::spawn_blocking(move || sqlite::apply_script(&path, &script))
                .await
                .map_err(|e| format!("fallo en el hilo de SQLite: {e}"))?
                .map_err(|e| e.to_string())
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
        .map_err(|e| e.to_string())
}
