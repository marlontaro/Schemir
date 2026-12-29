//! Corre una comparacion DE VERDAD entre dos bases SQLite y escupe el JSON que
//! el comando `compare_databases` le devuelve a la interfaz.
//!
//! Esta aqui para sacar las capturas del README sin inventarse nada: los
//! lectores, el comparador, el generador de script y los diagramas son los del
//! programa, y lo que sale por la salida estandar es lo mismo que la pantalla
//! recibe. La alternativa era dibujar una pantalla a mano, que es justo lo que
//! una captura no debe ser.
//!
//! Uso: cargo run --example captura_comparacion -- origen.db destino.db

use schemir_core::{
    compare_schemas_opts, generate_sync_script_opts, generate_sync_units_opts, to_diagram_model, to_diff_diagram_opts,
    CompareOptions, Dialect,
};

// El ejemplo se trae el modulo entero y solo usa `read_schema`. El resto no es
// codigo muerto: lo usa la aplicacion. El aviso se calla AQUI y no en el
// modulo, que es donde si valdria la pena enterarse.
#[allow(dead_code)]
#[path = "../src/db/mod.rs"]
mod db;

use db::{ConnectionConfig, EngineKind};

fn sqlite(path: &str) -> ConnectionConfig {
    ConnectionConfig {
        engine: EngineKind::Sqlite,
        host: String::new(),
        port: 0,
        database: String::new(),
        user: String::new(),
        password: String::new(),
        windows_auth: false,
        tls: db::TlsMode::default(),
        ca_file: String::new(),
        path: path.to_string(),
    }
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("uso: captura_comparacion <origen.db> <destino.db>");
        std::process::exit(2);
    }
    let left = sqlite(&args[1]);
    let right = sqlite(&args[2]);
    let opts = CompareOptions::default();

    let source = db::read_schema(&left).await.expect("no se pudo leer el ORIGEN");
    let target = db::read_schema(&right).await.expect("no se pudo leer el DESTINO");

    let salida = serde_json::json!({
        "comparison": compare_schemas_opts(&source, &target, &opts),
        "script": generate_sync_script_opts(&source, &target, Dialect::Sqlite, &opts),
        "script_units": generate_sync_units_opts(&source, &target, Dialect::Sqlite, &opts),
        "diagram_a": to_diagram_model(&source),
        "diagram_b": to_diagram_model(&target),
        "diagram_diff": to_diff_diagram_opts(&source, &target, &opts),
    });
    println!("{}", serde_json::to_string(&salida).unwrap());
}
