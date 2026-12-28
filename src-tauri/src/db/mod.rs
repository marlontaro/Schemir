//! Capa de acceso a datos: cada motor lee su base y la traduce al modelo común
//! de `schemir-core`. Aquí viven la configuración de conexión y el despacho
//! según el motor elegido.

pub mod mysql;
pub mod postgres;
pub mod row;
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
    let es_cert = [
        "certificate",
        "certificado",
        "self-signed",
        "self signed",
        "unknown ca",
        "hostname",
        "not trusted",
        "tls",
        "ssl",
        "verify failed",
        "verificar",
    ]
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
        EngineKind::SqlServer => sqlserver::read_table_data(cfg, table).await.map_err(|e| tls_hint(cfg, e.to_string())),
        EngineKind::Postgres => postgres::read_table_data(cfg, table).await.map_err(|e| tls_hint(cfg, e.to_string())),
        EngineKind::MySql => mysql::read_table_data(cfg, table).await.map_err(|e| tls_hint(cfg, e.to_string())),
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
        EngineKind::SqlServer => {
            sqlserver::read_table_shape(cfg, table).await.map_err(|e| tls_hint(cfg, e.to_string()))
        }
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
/// Comprueba que el cursor de la paginación haya AVANZADO.
///
/// Las tres pasadas piden cada página con `WHERE clave > <último de la anterior>`.
/// Si una página vuelve a terminar en el MISMO sitio por el que se pidió, la
/// siguiente vuelta mandaría exactamente la misma consulta: no es que cuente mal,
/// es que no para nunca.
///
/// **Y eso ha pasado de verdad.** Está medido contra un servidor, con una tabla de
/// 150 000 filas cuya clave llevaba un emoji y el literal del corte se escribía
/// sin el prefijo `N`:
///
/// | consulta | filas |
/// |---|---|
/// | `> N'clave-😀-ñ-020000'` | 130 000, que es lo correcto |
/// | `> 'clave-😀-ñ-020000'`  | **150 000, la tabla entera** |
///
/// El literal llegaba como `clave-??-ñ-020000` y ordenaba por DEBAJO de todas las
/// claves, así que cada página devolvía la tabla desde el principio y la
/// comparación se quedaba dando vueltas. El fallo que lo causaba ya está
/// arreglado; esto está aquí porque la familia no: cualquier cosa que haga que el
/// literal del corte no viaje igual que el dato —otra intercalación, otro tipo
/// raro, otro motor— vuelve a dejar el cursor quieto.
///
/// Se prefiere un error a un cuelgue por una razón práctica: un fallo que para y
/// dice qué pasa se arregla; uno que cuelga se queda esperando, y en CI consume el
/// tiempo entero del trabajo sin decir nada.
fn cursor_atascado(
    anterior: &Option<Vec<Option<String>>>,
    ahora: &Option<Vec<Option<String>>>,
    tabla: &str,
) -> DbResult<()> {
    // `anterior.is_some()` deja pasar la primera vuelta, donde todavía no hay
    // cursor con el que comparar.
    if anterior.is_some() && anterior == ahora {
        return Err(format!(
            "La lectura por pasadas de «{tabla}» no avanza: una página ha vuelto a \
             terminar en el mismo sitio por el que se pidió, así que la siguiente \
             pediría lo mismo y esto no pararía nunca. Es un fallo de Schemir, no \
             de la base: pasa cuando el literal que marca el corte entre páginas no \
             viaja igual que el dato que compara. Se corta aquí a propósito, porque \
             un error que se puede leer vale más que un cuelgue."
        )
        .into());
    }
    Ok(())
}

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
            sqlserver::for_each_row(
                cfg,
                table,
                |fila| {
                    if izquierdo {
                        cmp.feed_left(fila)
                    } else {
                        cmp.feed_right(fila)
                    }
                },
            )
            .await
            .map_err(|e| tls_hint(cfg, e.to_string()))?;
            Ok(cmp)
        }
        EngineKind::Postgres => {
            postgres::for_each_row(
                cfg,
                table,
                |fila| {
                    if izquierdo {
                        cmp.feed_left(fila)
                    } else {
                        cmp.feed_right(fila)
                    }
                },
            )
            .await
            .map_err(|e| tls_hint(cfg, e.to_string()))?;
            Ok(cmp)
        }
        EngineKind::MySql => {
            mysql::for_each_row(cfg, table, |fila| if izquierdo { cmp.feed_left(fila) } else { cmp.feed_right(fila) })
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

#[cfg(test)]
mod tests {
    use super::*;

    /// La guardia del cursor: deja pasar lo que avanza y corta lo que no.
    #[test]
    fn un_cursor_que_no_avanza_se_corta_en_vez_de_colgarse() {
        let clave = |v: &str| Some(vec![Some(v.to_string())]);

        // La primera vuelta no tiene cursor anterior: tiene que pasar.
        assert!(cursor_atascado(&None, &clave("a"), "t").is_ok());
        // Avanza: pasa.
        assert!(cursor_atascado(&clave("a"), &clave("b"), "t").is_ok());
        // No avanza: corta, y el mensaje tiene que nombrar la tabla para que se
        // pueda saber dónde mirar.
        let e = cursor_atascado(&clave("a"), &clave("a"), "dbo.clave_unicode")
            .expect_err("un cursor quieto tiene que cortar");
        let msg = e.to_string();
        assert!(msg.contains("dbo.clave_unicode"), "el error no dice qué tabla: {msg}");
        assert!(msg.contains("no avanza"), "el error no dice qué pasa: {msg}");

        // Una clave de varias columnas, que es como son casi todas las de verdad.
        let compuesta = |a: &str, b: &str| Some(vec![Some(a.to_string()), Some(b.to_string())]);
        assert!(cursor_atascado(&compuesta("a", "1"), &compuesta("a", "2"), "t").is_ok());
        assert!(cursor_atascado(&compuesta("a", "1"), &compuesta("a", "1"), "t").is_err());

        // Y con NULL dentro, que SQLite sí permite en una clave: lo que importa es
        // que sea el MISMO cursor, no que el valor sea bonito.
        let con_nulo = || Some(vec![Some("a".to_string()), None]);
        assert!(cursor_atascado(&con_nulo(), &con_nulo(), "t").is_err());
    }

    /// Dos configuraciones contra el MISMO servidor y bases distintas.
    ///
    /// Es el escenario real más barato de montar: comparar dos bases del mismo
    /// motor. Lo que se quiere probar aquí no es la conexión —eso ya está
    /// probado— sino el recorrido por páginas, y para eso da igual que los dos
    /// lados vivan en el mismo sitio.
    fn dos_bases(prefijo: &str, engine: EngineKind, a: &str, b: &str) -> Option<(ConnectionConfig, ConnectionConfig)> {
        let host = std::env::var(format!("{prefijo}_HOST")).ok()?;
        let port: u16 = std::env::var(format!("{prefijo}_PORT")).ok()?.parse().ok()?;
        let uno = |db: &str| ConnectionConfig {
            engine,
            host: host.clone(),
            port,
            database: db.to_string(),
            user: std::env::var(format!("{prefijo}_USER")).unwrap_or_default(),
            password: std::env::var(format!("{prefijo}_PASS")).unwrap_or_default(),
            windows_auth: false,
            tls: TlsMode::TrustServer,
            ca_file: String::new(),
            path: String::new(),
        };
        Some((uno(a), uno(b)))
    }

    /// Dos ficheros de SQLite, que es lo que en SQLite son «dos bases».
    ///
    /// No hay servidor, ni variables de entorno, ni `CREATE DATABASE`: una base
    /// de SQLite es un fichero. Por eso esto devuelve las dos configuraciones
    /// directamente y no un `Option` como `dos_bases`: no hay nada que pueda
    /// faltar, así que esta parte de la prueba no se salta nunca.
    fn dos_ficheros_sqlite(a: &str, b: &str) -> (ConnectionConfig, ConnectionConfig) {
        let uno = |nombre: &str| {
            // GUARDIA, la hermana de la de `siembra` y por lo mismo: aquí debajo
            // se BORRA el fichero para rehacerlo desde cero. En los servidores lo
            // único que separa una siembra de un desastre es el nombre de la
            // base; aquí, el del fichero.
            assert!(
                nombre.starts_with("schemir_"),
                "«{nombre}» no empieza por «schemir_», así que esta prueba se niega a \
                 borrarlo: lo rehace desde cero y no hay forma de distinguir un \
                 fichero de prueba de la base de un cliente salvo por el nombre."
            );
            ConnectionConfig {
                engine: EngineKind::Sqlite,
                host: String::new(),
                port: 0,
                database: String::new(),
                user: String::new(),
                password: String::new(),
                windows_auth: false,
                tls: TlsMode::TrustServer,
                ca_file: String::new(),
                path: std::env::temp_dir().join(nombre).to_string_lossy().into_owned(),
            }
        };
        (uno(a), uno(b))
    }

    /// Siembra los dos ficheros, igual que `siembra` hace con las bases de un
    /// servidor y leyendo la misma marca del mismo modo.
    async fn siembra_sqlite(a: &ConnectionConfig, b: &ConnectionConfig, ruta: &str) {
        const MARCA: &str = "-- ===== SOLO EN B =====";
        let sql = std::fs::read_to_string(ruta).unwrap_or_else(|e| panic!("no se pudo leer {ruta}: {e}"));
        let (hasta_la_marca, _) =
            sql.split_once(MARCA).unwrap_or_else(|| panic!("la semilla {ruta} tiene que llevar la marca «{MARCA}»"));

        for (cfg, trozo) in [(a, hasta_la_marca), (b, sql.as_str())] {
            let _ = std::fs::remove_file(&cfg.path);
            // El fichero se crea aquí a mano porque `apply_script` se niega a
            // aplicar sobre una base que no existe, y esa guardia está puesta a
            // propósito: una ruta mal escrita no debe acabar creando una base
            // nueva en silencio.
            rusqlite::Connection::open(&cfg.path).unwrap_or_else(|e| panic!("creando {}: {e}", cfg.path));
            apply_script(cfg, trozo).await.unwrap_or_else(|e| panic!("sembrando {}: {e}", cfg.path));
        }
    }

    /// Siembra las dos bases grandes desde la semilla del repositorio.
    ///
    /// **Por qué siembra la prueba y no se siembra a mano.** Es la regla de todas
    /// las demás, y está escrita en `scripts/semillas/LEEME.md` con su razón: una
    /// prueba que dependa de una siembra hecha fuera solo vale la primera vez. Y
    /// aquí además la siembra es lo que define lo que se exige —cinco filas que
    /// faltan, tres de más y siete cambiadas—, así que si se hiciera fuera, las
    /// cuentas del final serían un número mágico que nadie podría comprobar.
    ///
    /// La semilla lleva una marca, `SOLO EN B`: el lado A se siembra hasta ahí y
    /// el B entero. Así los dos lados salen de un mismo archivo y es imposible que
    /// se desincronicen.
    async fn siembra(a: &ConnectionConfig, b: &ConnectionConfig, ruta: &str) {
        const MARCA: &str = "-- ===== SOLO EN B =====";
        let sql = std::fs::read_to_string(ruta).unwrap_or_else(|e| panic!("no se pudo leer {ruta}: {e}"));
        let (hasta_la_marca, _) =
            sql.split_once(MARCA).unwrap_or_else(|| panic!("la semilla {ruta} tiene que llevar la marca «{MARCA}»"));

        // GUARDIA, la misma que `sqlserver::tests::prepara_escenario` y por el
        // mismo motivo: debajo se TIRAN las dos bases, el servidor lo dicen unas
        // variables de entorno y los nombres se pueden cambiar con otras dos, así
        // que nada impide apuntar esto a una máquina con bases de verdad. Lo
        // único que separa una siembra de un desastre es el nombre, y salta
        // ANTES de mandar nada.
        for base in [&a.database, &b.database] {
            assert!(
                base.starts_with("schemir_"),
                "«{base}» no empieza por «schemir_», así que esta prueba se niega a \
                 tirarla: rehace la base desde cero y no hay forma de distinguir \
                 una base de prueba de la de un cliente salvo por el nombre."
            );
        }

        // Las bases se crean desde una conexión que NO sea a ellas: no se puede
        // tirar una base a la que se está conectado. Y cada sentencia va en su
        // propia llamada porque PostgreSQL no deja un DROP DATABASE dentro de un
        // bloque de transacción, y varias sentencias juntas son justo eso.
        let mut raiz = a.clone();
        raiz.database = match a.engine {
            EngineKind::Postgres => "postgres".to_string(),
            EngineKind::SqlServer => "master".to_string(),
            _ => String::new(),
        };
        for base in [&a.database, &b.database] {
            // SQL Server va aparte en las dos cosas. Primero, el `IF DB_ID(...)`
            // en vez de `DROP DATABASE IF EXISTS`: lo segundo existe desde 2016,
            // pero no echa a quien esté dentro, y una conexión viva de una pasada
            // anterior deja el DROP colgado. Y segundo, estas sentencias NO
            // pueden ir por `apply_script`, que las envuelve en una transacción:
            // `CREATE DATABASE` dentro de una no se admite.
            if matches!(a.engine, EngineKind::SqlServer) {
                for stmt in [
                    format!("IF DB_ID('{base}') IS NOT NULL ALTER DATABASE [{base}] SET SINGLE_USER WITH ROLLBACK IMMEDIATE"),
                    format!("IF DB_ID('{base}') IS NOT NULL DROP DATABASE [{base}]"),
                    format!("CREATE DATABASE [{base}]"),
                ] {
                    sqlserver::consulta(&raiz, &stmt)
                        .await
                        .unwrap_or_else(|e| panic!("«{stmt}»: {e}"));
                }
            } else {
                for stmt in [format!("DROP DATABASE IF EXISTS {base}"), format!("CREATE DATABASE {base}")] {
                    apply_script(&raiz, &stmt).await.unwrap_or_else(|e| panic!("«{stmt}»: {e}"));
                }
            }
        }
        apply_script(a, hasta_la_marca).await.expect("sembrando el lado A");
        apply_script(b, &sql).await.expect("sembrando el lado B");
    }

    /// Las cuentas que se esperan de una tabla sembrada a propósito.
    struct Esperado {
        tabla: &'static str,
        solo_a: usize,
        solo_b: usize,
        distintas: usize,
        iguales: usize,
    }

    /// Comprueba una tabla grande de verdad, de punta a punta.
    ///
    /// **Por qué esta prueba existe aparte de la de equivalencia.** En el núcleo
    /// hay una prueba que exige que el camino por pasadas dé lo mismo que el de
    /// siempre; esa prueba alimenta el comparador a mano y no toca ningún
    /// servidor. Lo que NO puede ver es lo único que de verdad da miedo aquí: que
    /// el corte entre dos páginas se salte una fila o la devuelva dos veces. Eso
    /// solo se ve contra una tabla que no quepa en una página, y por eso las
    /// cuentas van exigidas al número exacto: si una sola fila se perdiera, las
    /// «iguales» bajarían y «solo en A» subiría.
    async fn comprueba(izq: &ConnectionConfig, der: &ConnectionConfig, d: Dialect, e: &Esperado) {
        let (forma_izq, n_izq) = read_table_shape(izq, e.tabla).await.expect("la forma de A");
        let (forma_der, n_der) = read_table_shape(der, e.tabla).await.expect("la forma de B");
        println!("  {} -> A: {n_izq} filas, B: {n_der} filas", e.tabla);
        assert!(
            n_izq > schemir_core::DATA_ROW_CAP || n_der > schemir_core::DATA_ROW_CAP,
            "«{}» cabe en memoria, así que esta prueba no estaría probando las pasadas",
            e.tabla
        );

        let t = std::time::Instant::now();
        let cmp = compare_table_data_paged(izq, der, e.tabla, forma_izq, forma_der, d)
            .await
            .expect("la comparación por pasadas");
        println!(
            "  {} -> solo A {}, solo B {}, distintas {}, iguales {} ({:.1} s)",
            e.tabla,
            cmp.only_in_left,
            cmp.only_in_right,
            cmp.different,
            cmp.equal,
            t.elapsed().as_secs_f64()
        );

        assert!(cmp.paged, "tenía que venir marcada como comparada por pasadas");
        assert_eq!(cmp.note, "", "no tenía que negarse a comparar");
        assert_eq!(cmp.only_in_left, e.solo_a, "filas que sobran en A");
        assert_eq!(cmp.only_in_right, e.solo_b, "filas que sobran en B");
        assert_eq!(cmp.different, e.distintas, "filas que cambiaron");
        // La de verdad: si una fila se perdiera o se repitiera en el corte entre
        // dos paginas, esta cuenta no cuadraria.
        assert_eq!(cmp.equal, e.iguales, "filas iguales");
    }

    /// Aplica a B el guion que escribió la comparación y vuelve a comparar: los
    /// dos lados tienen que quedar IGUALES.
    ///
    /// **Por qué hace falta aparte de `comprueba`.** Aquella solo mira las
    /// cuentas, y las cuentas salen bien aunque los literales que se escriben
    /// estén mal: son dos cosas distintas, leer y volver a escribir. El caso que
    /// lo demostró fue el de las claves binarias en SQL Server, donde el `0x`
    /// salía dos veces y el guion se caía al aplicarlo con «Incorrect syntax
    /// near 'x…'». Está medido: con el fallo puesto de vuelta a propósito, las
    /// TRES comprobaciones de cuentas pasaban —5/3/7, 0/0/3 y 2/1/4, exactas— y
    /// solo saltaba esta. Es decir, `comprueba` por sí sola lo daba por bueno.
    async fn aplica_y_comprueba_que_quedan_iguales(
        izq: &ConnectionConfig,
        der: &ConnectionConfig,
        tabla: &str,
        d: Dialect,
    ) {
        let (fi, _) = read_table_shape(izq, tabla).await.expect("la forma de A");
        let (fd, _) = read_table_shape(der, tabla).await.expect("la forma de B");
        let cmp = compare_table_data_paged(izq, der, tabla, fi, fd, d).await.expect("la comparación por pasadas");
        assert!(!cmp.dml.trim().is_empty(), "«{tabla}»: no escribió ningún guion");
        assert!(!cmp.dml_truncated, "«{tabla}»: el guion salió cortado, la prueba no valdría");

        apply_script(der, &cmp.dml)
            .await
            .unwrap_or_else(|e| panic!("«{tabla}»: aplicando el guion a B: {e}\n{}", cmp.dml));

        let (fi, _) = read_table_shape(izq, tabla).await.expect("la forma de A, otra vez");
        let (fd, _) = read_table_shape(der, tabla).await.expect("la forma de B, otra vez");
        let otra = compare_table_data_paged(izq, der, tabla, fi, fd, d).await.expect("la segunda comparación");
        println!(
            "  {tabla} -> tras aplicar: solo A {}, solo B {}, distintas {}",
            otra.only_in_left, otra.only_in_right, otra.different
        );
        // Lo que de verdad se exige. Si un literal estuviera mal escrito, el
        // motor se habria quejado arriba... o no, que es justo el caso malo: una
        // sentencia que no casa con nada se aplica sin error y no cambia nada.
        assert_eq!(otra.only_in_left, 0, "«{tabla}»: B sigue sin filas que A tiene");
        assert_eq!(otra.only_in_right, 0, "«{tabla}»: a B le siguen sobrando filas");
        assert_eq!(otra.different, 0, "«{tabla}»: siguen quedando filas distintas");
    }

    /// Una tabla de millones de filas se compara entera y sin saltarse ninguna.
    ///
    /// Se salta sola, diciendo por qué, si no hay servidor sembrado. Lo que hace
    /// falta está en `scripts/semillas/LEEME.md`.
    #[tokio::test]
    #[ignore]
    async fn una_tabla_de_millones_de_filas_se_compara_entera() {
        // Cada motor en su propio bloque, y ninguno corta a los demas. Antes el
        // primero que faltara hacia `return` y se llevaba por delante a los otros
        // dos, asi que con solo SQL Server a mano no habia forma de probar SQL
        // Server.

        // ---------------- PostgreSQL ----------------
        if let Some((a, b)) = dos_bases(
            "SCHEMIR_PG",
            EngineKind::Postgres,
            &std::env::var("SCHEMIR_PG_GRANDE_A").unwrap_or_else(|_| "schemir_grande_a".into()),
            &std::env::var("SCHEMIR_PG_GRANDE_B").unwrap_or_else(|_| "schemir_grande_b".into()),
        ) {
            siembra(&a, &b, concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/semillas/postgres-tabla-grande.sql"))
                .await;
            println!("PostgreSQL:");
            comprueba(
                &a,
                &b,
                Dialect::Postgres,
                &Esperado { tabla: "public.movimiento", solo_a: 5, solo_b: 3, distintas: 7, iguales: 2_999_988 },
            )
            .await;
            // La de las mayusculas va aparte: lo que prueba no es el tamano, es que
            // el orden no empate. 'COD1' y 'cod1' son la misma clave para una
            // intercalacion que ignore mayusculas, y hay 75 000 parejas repartidas
            // por todas las paginas.
            comprueba(
                &a,
                &b,
                Dialect::Postgres,
                &Esperado { tabla: "public.etiqueta", solo_a: 0, solo_b: 0, distintas: 3, iguales: 149_997 },
            )
            .await;
            // Y ahora se APLICA, que es la otra mitad. Va al final del bloque a
            // propósito: aplicar deja B igual que A, así que cualquier
            // comprobación de cuentas que viniera después ya no vería las
            // diferencias que espera.
            aplica_y_comprueba_que_quedan_iguales(&a, &b, "public.movimiento", Dialect::Postgres).await;
            aplica_y_comprueba_que_quedan_iguales(&a, &b, "public.etiqueta", Dialect::Postgres).await;
        } else {
            println!("sin SCHEMIR_PG_HOST: no hay PostgreSQL sembrado, se salta");
        }

        // ---------------- MySQL / MariaDB ----------------
        if let Some((a, b)) = dos_bases(
            "SCHEMIR_MYSQL",
            EngineKind::MySql,
            &std::env::var("SCHEMIR_MYSQL_GRANDE_A").unwrap_or_else(|_| "schemir_grande_a".into()),
            &std::env::var("SCHEMIR_MYSQL_GRANDE_B").unwrap_or_else(|_| "schemir_grande_b".into()),
        ) {
            // Sin calificar a proposito. En MySQL el «esquema» ES la base, asi que
            // «schemir_grande_a.movimiento» haria que los DOS lados leyeran de
            // schemir_grande_a y la comparacion no compararia nada. Sin prefijo,
            // cada lector usa la base de SU conexion, que es lo que aqui hace falta.
            siembra(&a, &b, concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/semillas/mysql-tabla-grande.sql")).await;
            println!("MySQL:");
            comprueba(
                &a,
                &b,
                Dialect::MySql,
                &Esperado { tabla: "movimiento", solo_a: 5, solo_b: 3, distintas: 7, iguales: 999_988 },
            )
            .await;
            // Y aqui la clave va declarada `COLLATE utf8mb4_bin` a proposito. Con la
            // intercalacion por defecto de MySQL, 'COD1' y 'cod1' son la MISMA clave y
            // la propia PRIMARY KEY rechaza la pareja, asi que el empate no podria
            // existir. Declarada binaria, las dos filas conviven; y si la paginacion
            // ordenara por la intercalacion de la conexion, empatarian y el corte
            // entre dos paginas podria saltarse o repetir una fila.
            comprueba(
                &a,
                &b,
                Dialect::MySql,
                &Esperado { tabla: "etiqueta", solo_a: 0, solo_b: 0, distintas: 3, iguales: 149_997 },
            )
            .await;
            aplica_y_comprueba_que_quedan_iguales(&a, &b, "movimiento", Dialect::MySql).await;
            aplica_y_comprueba_que_quedan_iguales(&a, &b, "etiqueta", Dialect::MySql).await;
        } else {
            println!("sin SCHEMIR_MYSQL_HOST: no hay MySQL sembrado, se salta esa parte");
        }

        // ---------------- SQL Server ----------------
        if let Some((a, b)) = dos_bases(
            "SCHEMIR_MSSQL",
            EngineKind::SqlServer,
            &std::env::var("SCHEMIR_MSSQL_GRANDE_A").unwrap_or_else(|_| "schemir_grande_a".into()),
            &std::env::var("SCHEMIR_MSSQL_GRANDE_B").unwrap_or_else(|_| "schemir_grande_b".into()),
        ) {
            siembra(&a, &b, concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/semillas/sqlserver-tabla-grande.sql"))
                .await;
            println!("SQL Server:");
            comprueba(
                &a,
                &b,
                Dialect::SqlServer,
                &Esperado { tabla: "dbo.movimiento", solo_a: 5, solo_b: 3, distintas: 7, iguales: 999_988 },
            )
            .await;
            // La intercalacion de fabrica de SQL Server
            // (SQL_Latin1_General_CP1_CI_AS) ignora las mayusculas, asi que la
            // columna va declarada `COLLATE Latin1_General_BIN2`: sin eso la propia
            // PRIMARY KEY rechazaria la pareja 'COD1'/'cod1' y el empate que esto
            // prueba no podria ni existir. Mismo caso que MySQL.
            comprueba(
                &a,
                &b,
                Dialect::SqlServer,
                &Esperado { tabla: "dbo.etiqueta", solo_a: 0, solo_b: 0, distintas: 3, iguales: 149_997 },
            )
            .await;
            // Y la de clave BINARIA, que es la que de verdad hacia falta. El texto
            // de un binario es su hexadecimal, y el literal que se vuelve a escribir
            // lleva `0x` delante; cuando el lector devolvia el hexadecimal CON `0x`
            // el prefijo salia dos veces y SQL Server NO se quejaba —lee `0x0` como
            // el byte 0x00 y toma el resto por alias—, asi que un DELETE por clave
            // binaria no casaba con nada y la sincronizacion decia que habia ido
            // bien. Que aqui sobren filas en A obliga a escribir ese DELETE.
            comprueba(
                &a,
                &b,
                Dialect::SqlServer,
                &Esperado { tabla: "dbo.huella", solo_a: 2, solo_b: 1, distintas: 4, iguales: 149_994 },
            )
            .await;
            // Y aqui se aplica de verdad: las tres clases de sentencia tocan la
            // clave binaria —el INSERT de las dos que faltan, el DELETE de la que
            // sobra y el WHERE de las cuatro cambiadas—, asi que un literal mal
            // escrito se ve aqui: o el motor rechaza el guion, o al volver a
            // comparar siguen saliendo diferencias.
            // La clave de TEXTO UNICODE, que es lo ultimo que faltaba por ver de
            // punta a punta. Todas sus claves llevan un emoji, asi que los siete
            // cortes de pagina lo pisan: si alguno escribiera su literal sin `N`,
            // viajaria como «clave-??-…» y estas cuentas no cuadrarian. El fallo
            // estaba medido a mano —`> 'emoji-(emoji)'` devolvia 2 filas donde
            // hay 1— pero nunca se habia visto por el camino de pasadas.
            comprueba(
                &a,
                &b,
                Dialect::SqlServer,
                &Esperado { tabla: "dbo.clave_unicode", solo_a: 3, solo_b: 2, distintas: 5, iguales: 149_992 },
            )
            .await;
            aplica_y_comprueba_que_quedan_iguales(&a, &b, "dbo.huella", Dialect::SqlServer).await;
            // Y aplicado: aqui el literal Unicode va en las tres clases de
            // sentencia —el WHERE de las cambiadas, el de las que sobran y el
            // INSERT de las que faltan—, asi que un literal mal escrito o no se
            // aplica o no casa con nada.
            aplica_y_comprueba_que_quedan_iguales(&a, &b, "dbo.clave_unicode", Dialect::SqlServer).await;
            aplica_y_comprueba_que_quedan_iguales(&a, &b, "dbo.movimiento", Dialect::SqlServer).await;
            aplica_y_comprueba_que_quedan_iguales(&a, &b, "dbo.etiqueta", Dialect::SqlServer).await;
        } else {
            println!("sin SCHEMIR_MSSQL_HOST: no hay SQL Server sembrado, se salta esa parte");
        }

        // ---------------- SQLite ----------------
        // Sin `if let` y sin `else` que diga que se salta: aquí no hay servidor
        // que montar, así que este tramo corre SIEMPRE que se pida la prueba.
        //
        // Y es el único de los cuatro que no pagina. Su lector ya devuelve las
        // filas de una en una; lo que las juntaba todas era el `collect()` del
        // final. Así que lo que se prueba aquí no es el corte entre páginas —no
        // hay cortes— sino que el recorrido entero aguante el volumen.
        {
            let (a, b) = dos_ficheros_sqlite("schemir_grande_a.db", "schemir_grande_b.db");
            siembra_sqlite(&a, &b, concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/semillas/sqlite-tabla-grande.sql"))
                .await;
            println!("SQLite:");
            comprueba(
                &a,
                &b,
                Dialect::Sqlite,
                &Esperado { tabla: "main.movimiento", solo_a: 5, solo_b: 3, distintas: 7, iguales: 999_988 },
            )
            .await;
            // Las claves que solo se diferencian en mayúsculas. SQLite es el
            // único donde esto sale gratis: su intercalación por defecto para
            // TEXT es BINARY, o sea que distingue de serie. En MySQL hace falta
            // `COLLATE utf8mb4_bin` y en SQL Server `Latin1_General_BIN2`, y sin
            // eso la propia clave primaria rechaza la pareja.
            comprueba(
                &a,
                &b,
                Dialect::Sqlite,
                &Esperado { tabla: "main.etiqueta", solo_a: 0, solo_b: 0, distintas: 3, iguales: 149_997 },
            )
            .await;
            aplica_y_comprueba_que_quedan_iguales(&a, &b, "main.movimiento", Dialect::Sqlite).await;
            aplica_y_comprueba_que_quedan_iguales(&a, &b, "main.etiqueta", Dialect::Sqlite).await;
            // Los ficheros se van: son del orden de decenas de megas cada uno y
            // no hacen falta para nada después.
            let _ = std::fs::remove_file(&a.path);
            let _ = std::fs::remove_file(&b.path);
        }
    }
}
