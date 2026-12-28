// En Windows, en modo release, evita abrir una consola detrás de la ventana.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod db;

use schemir_core::{
    compare_schemas_opts, compare_table_data, data_types, default_schema, default_version,
    engine_versions, generate_sync_script_opts, generate_sync_units_opts, identity_suffix,
    identity_max_per_table, identity_needs_key, identity_requires_sole_pk, identity_types,
    supports_index_desc, supports_index_filter, supports_index_include, supports_schemas,
    now_default, uuid_default, uuid_types, DATA_ROW_CAP,
    to_diagram_model, to_diff_diagram_opts, CompareOptions, ComparisonResult, DataComparison,
    DataType, Dialect, DiagramModel, Schema, ScriptUnit, Version,
};
use db::{ConnectionConfig, EngineKind};
use serde::Serialize;

/// Lo que devuelve la comparación a la interfaz: las diferencias y el script.
#[derive(Serialize)]
struct CompareOutput {
    comparison: ComparisonResult,
    script: String,
    /// El script separado por objeto, para que la interfaz elija qué sincronizar.
    script_units: Vec<ScriptUnit>,
    diagram_a: DiagramModel,
    diagram_b: DiagramModel,
    diagram_diff: DiagramModel,
}

/// Todo lo que el diseñador necesita saber de un motor: sus tipos de datos, las
/// versiones entre las que se puede elegir y si agrupa las tablas en esquemas.
///
/// Va en una sola respuesta porque la interfaz lo pide de golpe cada vez que se
/// cambia de dialecto, y así no hay tres idas y vueltas para pintar un
/// desplegable.
#[derive(Serialize)]
struct DialectInfo {
    types: Vec<DataType>,
    versions: Vec<Version>,
    default_version: Version,
    supports_schemas: bool,
    default_schema: String,
    /// Tipos a los que se les puede poner un contador, y lo que se escribe para
    /// declararlo.
    identity_types: Vec<String>,
    identity_suffix: String,
    /// Cuántos contadores admite una tabla (`None` = sin tope) y dónde tiene que
    /// ir el contador. Pasarse de aquí no es un consejo: la tabla no se crea.
    identity_max: Option<u32>,
    identity_needs_key: bool,
    identity_sole_pk: bool,
    /// Tipos a los que el motor sabe generarles un identificador único, y la
    /// expresión que lo genera (vacía si el motor no trae ninguna).
    uuid_types: Vec<String>,
    uuid_default: String,
    now_default: String,
    /// Qué partes de un índice sabe decir este motor. El diseñador solo ofrece
    /// las que valgan aquí: ofrecer un INCLUDE donde no existe sería dejarte
    /// escribir algo que luego no se puede generar.
    index_include: bool,
    index_filter: bool,
    index_desc: bool,
}

/// El catálogo de un motor. No toca ninguna base de datos: es conocimiento que
/// vive en el núcleo.
#[tauri::command]
fn dialect_info(dialect: Dialect) -> DialectInfo {
    DialectInfo {
        types: data_types(dialect),
        versions: engine_versions(dialect),
        default_version: default_version(dialect),
        supports_schemas: supports_schemas(dialect),
        default_schema: default_schema(dialect).to_string(),
        identity_types: identity_types(dialect).into_iter().map(String::from).collect(),
        identity_suffix: identity_suffix(dialect).to_string(),
        identity_max: identity_max_per_table(dialect),
        identity_needs_key: identity_needs_key(dialect),
        identity_sole_pk: identity_requires_sole_pk(dialect),
        uuid_types: uuid_types(dialect).into_iter().map(String::from).collect(),
        uuid_default: uuid_default(dialect).unwrap_or("").to_string(),
        now_default: now_default(dialect).to_string(),
        index_include: supports_index_include(dialect),
        index_filter: supports_index_filter(dialect),
        index_desc: supports_index_desc(dialect),
    }
}

fn dialect_of(engine: EngineKind) -> Dialect {
    match engine {
        EngineKind::SqlServer => Dialect::SqlServer,
        EngineKind::Postgres => Dialect::Postgres,
        EngineKind::MySql => Dialect::MySql,
        EngineKind::Sqlite => Dialect::Sqlite,
    }
}

/// Comando principal: lee ambos esquemas, los compara y genera el script de
/// sincronización (para dejar el DESTINO igual que el ORIGEN).
#[tauri::command]
async fn compare_databases(
    left: ConnectionConfig,
    right: ConnectionConfig,
    options: Option<CompareOptions>,
) -> Result<CompareOutput, String> {
    let mut opts = options.unwrap_or_default();
    // Comparando motores DISTINTOS, el generador necesita saber de donde viene
    // cada tipo para escribirlo como lo quiere el destino. Entre dos bases del
    // mismo motor queda en `None` y el tipo se copia letra por letra, que es lo
    // correcto ahi: traducir solo podria estropear lo que ya funciona.
    //
    // Lo decide el programa y no una casilla: el usuario ya eligio los dos
    // motores en las tarjetas de conexion, y preguntarselo otra vez seria
    // pedirle que confirme algo que el programa ya sabe.
    if left.engine != right.engine {
        opts.source_dialect = Some(dialect_of(left.engine));
    }
    let source = db::read_schema(&left)
        .await
        .map_err(|e| format!("ORIGEN: {e}"))?;
    let target = db::read_schema(&right)
        .await
        .map_err(|e| format!("DESTINO: {e}"))?;

    let comparison = compare_schemas_opts(&source, &target, &opts);
    let dialect = dialect_of(right.engine);
    let script = generate_sync_script_opts(&source, &target, dialect, &opts);
    let script_units = generate_sync_units_opts(&source, &target, dialect, &opts);
    let diagram_a = to_diagram_model(&source);
    let diagram_b = to_diagram_model(&target);
    let diagram_diff = to_diff_diagram_opts(&source, &target, &opts);
    Ok(CompareOutput { comparison, script, script_units, diagram_a, diagram_b, diagram_diff })
}

/// Compara un MODELO del disenador contra una base de datos real.
///
/// Es el caso de uso central de SSDT, y la razon de que Schemir tenga a la vez
/// comparador y disenador: el modelo es lo que QUIERES y la base es lo que HAY,
/// asi que el script sale en la direccion de dejar la base como dice el modelo.
/// Por dentro es `compare_databases` con el origen cambiado: en vez de leerlo
/// de un servidor, lo manda el disenador.
///
/// Las tres salvaguardas de abajo se ponen AQUI y no en la pantalla a
/// proposito. Son lo que separa un script util de uno que destroza una base, y
/// no pueden depender de que nadie se acuerde de marcar una casilla.
#[tauri::command]
async fn compare_model(
    model: Schema,
    target: ConnectionConfig,
    options: Option<CompareOptions>,
) -> Result<CompareOutput, String> {
    let mut opts = options.unwrap_or_default();

    // 1. El disenador NO modela vistas, procedimientos, funciones ni
    //    disparadores. Compararlos diria que TODOS los que tiene la base
    //    «sobran», y el script los borraria. No es que no haya diferencia: es
    //    que el modelo no opina de eso.
    opts.views = false;
    opts.procedures = false;
    opts.functions = false;
    opts.triggers = false;

    // 2. Y tampoco borra las tablas que el modelo no menciona. Lo normal es
    //    haber dibujado un trozo de la base, no entera.
    opts.keep_extra_tables = true;

    // 3. El modelo escribe `1` donde SQL Server guarda `((1))`. Sin esto, cada
    //    columna con valor por defecto saldria como diferencia.
    opts.normalize_defaults = true;


    let actual = db::read_schema(&target)
        .await
        .map_err(|e| format!("DESTINO: {e}"))?;

    let comparison = compare_schemas_opts(&model, &actual, &opts);
    let dialect = dialect_of(target.engine);
    let script = generate_sync_script_opts(&model, &actual, dialect, &opts);
    let script_units = generate_sync_units_opts(&model, &actual, dialect, &opts);
    let diagram_a = to_diagram_model(&model);
    let diagram_b = to_diagram_model(&actual);
    let diagram_diff = to_diff_diagram_opts(&model, &actual, &opts);
    Ok(CompareOutput { comparison, script, script_units, diagram_a, diagram_b, diagram_diff })
}

/// Lee el esquema de UNA base.
///
/// `compare_databases` ya leia dos, pero leia DOS: el disenador solo quiere
/// una, para traersela y seguir modelando sobre ella. Es el mismo lector de
/// siempre, que ya sabe de los cuatro motores; aqui no hay nada nuevo que
/// pueda equivocarse de forma distinta a como se equivoca al comparar.
#[tauri::command]
async fn read_schema(config: ConnectionConfig) -> Result<Schema, String> {
    db::read_schema(&config).await
}

/// Lista las bases de datos del servidor, para que se puedan elegir.
#[tauri::command]
async fn list_databases(config: ConnectionConfig) -> Result<Vec<String>, String> {
    db::list_databases(&config).await
}

/// Prueba una conexión y devuelve un mensaje legible (versión del motor, etc.).
#[tauri::command]
async fn test_connection(config: ConnectionConfig) -> Result<String, String> {
    db::test_connection(&config).await
}

/// Guarda texto en un archivo (lo usa el botón "Guardar .sql" y "Exportar SVG").
#[tauri::command]
async fn save_text_file(path: String, content: String) -> Result<(), String> {
    std::fs::write(&path, content).map_err(|e| format!("No se pudo guardar el archivo: {e}"))
}

/// Guarda bytes en un archivo (lo usa "Exportar PNG" del diagrama).
#[tauri::command]
async fn save_binary_file(path: String, data: Vec<u8>) -> Result<(), String> {
    std::fs::write(&path, data).map_err(|e| format!("No se pudo guardar el archivo: {e}"))
}

/// Lee un archivo de texto (lo usa "Abrir comparación").
#[tauri::command]
async fn read_text_file(path: String) -> Result<String, String> {
    std::fs::read_to_string(&path).map_err(|e| format!("No se pudo leer el archivo: {e}"))
}

/// Aplica (ejecuta) el script de sincronización contra la base indicada.
#[tauri::command]
async fn apply_script(config: ConnectionConfig, script: String) -> Result<String, String> {
    db::apply_script(&config, &script).await
}

/// Compara los DATOS de una tabla entre A y B y arma el DML que iguala B con A.
///
/// Los cuatro motores, y ya tambien entre motores DISTINTOS. Antes se exigia el
/// mismo a los dos lados porque las filas se comparan como texto y cada motor
/// escribe el mismo valor a su manera —un booleano es `t` en PostgreSQL y `1` en
/// los otros tres, un `decimal(18,2)` sale `1.50` en unos y `1.5` en otros—, asi
/// que entre dos motores distintos salia que TODAS las filas eran diferentes.
/// Ahora los valores se normalizan por su clase antes de compararlos, que es lo
/// que faltaba.
///
/// Lo que sigue haciendo falta es que la tabla se llame IGUAL en los dos lados:
/// este comando compara una tabla contra la del mismo nombre, y emparejar
/// `dbo.pedido` con `ventas.orders` seria otra cosa, que el usuario tendria que
/// decir tabla por tabla.
#[tauri::command]
async fn compare_data(
    left: ConnectionConfig,
    right: ConnectionConfig,
    table: String,
) -> Result<DataComparison, String> {
    let dialect = dialect_of(right.engine);

    // Se pregunta la FORMA y la cuenta antes de leir una sola fila, y con eso se
    // decide el camino. Antes el tope de filas lo miraba cada lector por su
    // cuenta y, si se pasaba, devolvia la tabla marcada y aqui no se comparaba
    // nada: la tabla grande era justamente la que no se podia mirar.
    let (forma_izq, n_izq) = db::read_table_shape(&left, &table)
        .await
        .map_err(|e| format!("ORIGEN: {e}"))?;
    let (forma_der, n_der) = db::read_table_shape(&right, &table)
        .await
        .map_err(|e| format!("DESTINO: {e}"))?;

    // Mientras quepan las dos, el camino de siempre: tiene las filas de los DOS
    // lados a la vez, asi que la cuadricula puede ensenar los valores anteriores
    // de lo que cambio. Lo que cambia es que pasarse ya no significa rendirse.
    if n_izq <= DATA_ROW_CAP && n_der <= DATA_ROW_CAP {
        let lt = db::read_table_data(&left, &table)
            .await
            .map_err(|e| format!("ORIGEN: {e}"))?;
        let rt = db::read_table_data(&right, &table)
            .await
            .map_err(|e| format!("DESTINO: {e}"))?;
        return Ok(compare_table_data(&lt, &rt, dialect));
    }

    db::compare_table_data_paged(&left, &right, &table, forma_izq, forma_der, dialect).await
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            compare_databases,
            compare_model,
            read_schema,
            test_connection,
            list_databases,
            save_text_file,
            save_binary_file,
            read_text_file,
            apply_script,
            compare_data,
            dialect_info
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar Schemir");
}
