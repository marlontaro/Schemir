//! Comparación de DATOS de filas entre dos tablas (al estilo SQL Data Compare).
//!
//! Esta capa es independiente del motor: recibe las filas ya leídas (cada celda
//! como texto canónico, o `None` para NULL) y una clasificación por columna para
//! saber cómo entrecomillar cada valor en el DML. Empareja las filas por clave
//! primaria y genera el script para dejar los DATOS de B iguales que los de A:
//! `INSERT` (filas solo en A), `UPDATE` (filas distintas) y `DELETE` (solo en B).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use serde::{Deserialize, Serialize};

use crate::script::Dialect;

/// Cómo se debe emitir el valor de una columna en el DML.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColumnKind {
    /// Número: se emite tal cual (sin comillas).
    Numeric,
    /// Texto: se emite entre comillas simples.
    Text,
    /// Booleano: `TRUE`/`FALSE` en PostgreSQL, `1`/`0` en los demás.
    Bool,
    /// Binario: el valor ya viene en hexadecimal; se emite como literal del motor.
    Blob,
}

/// Una columna de datos: nombre + cómo entrecomillarla.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataColumn {
    pub name: String,
    pub kind: ColumnKind,
}

/// Las filas de una tabla, con sus columnas y su clave primaria.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DataTable {
    /// Nombre calificado de la tabla ("schema.tabla").
    pub table: String,
    pub columns: Vec<DataColumn>,
    /// Nombres de las columnas que forman la clave primaria (en orden).
    pub pk: Vec<String>,
    /// Filas (en el mismo orden que `columns`); cada celda es texto o `None` (NULL).
    pub rows: Vec<Vec<Option<String>>>,
    /// La tabla superó el límite y no se leyó entera (no se compara).
    #[serde(default)]
    pub truncated: bool,
}

/// Una fila de la muestra de diferencias (para mostrarla en una cuadrícula).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SampleRow {
    /// "insert" (solo en A), "update" (distinta) o "delete" (solo en B).
    pub op: String,
    /// Valores de la fila en el orden de `columns` (texto o `None` = NULL).
    /// Para "insert"/"update" son los de A; para "delete", los de B.
    pub cells: Vec<Option<String>>,
    /// Solo en "update": los valores ACTUALES de B (para resaltar qué cambió).
    #[serde(default)]
    pub old_cells: Option<Vec<Option<String>>>,
}

/// Cuántas filas de diferencia se incluyen en la muestra (para no cargar miles).
const SAMPLE_CAP: usize = 200;

/// Cuántas filas se leen como mucho de una tabla para comparar datos.
///
/// Vivía en el lector de SQLite, que es el único que hay escrito. Pero el tope
/// no es un detalle de SQLite: es lo que impide que una tabla de millones de
/// filas se cargue entera en memoria DOS VECES, una por cada lado. El día que
/// se escriba el lector de PostgreSQL, quien lo escriba no tiene por qué saber
/// que en otro fichero había un número; aquí lo encuentra.
pub const DATA_ROW_CAP: i64 = 100_000;

/// Cuántas sentencias del script se guardan en memoria.
///
/// Un comparador que encuentra un millón de diferencias no tiene por qué
/// devolver un script de cientos de megas: ese texto se serializa entero para
/// cruzar el puente hacia la interfaz, y ahí es donde el programa se cae. Las
/// CUENTAS siguen siendo exactas —se cuentan todas las diferencias—; lo que se
/// corta es el texto, y el propio script lo dice.
pub const DML_STMT_CAP: usize = 20_000;

/// Cuántas filas trae cada página cuando una tabla se recorre por pasadas.
///
/// Las páginas no son por gusto: una sola consulta de un millón de filas la
/// devuelve ENTERA el driver, que es exactamente lo que no cabe. Veinte mil
/// filas de una tabla ancha son unos pocos megas, y el número de consultas se
/// mantiene bajo —cincuenta por cada millón de filas—.
///
/// Y una advertencia que vale para todo esto: leer por páginas NO es una foto de
/// un instante. Entre una página y la siguiente la base puede cambiar, y una
/// fila que se inserte mientras tanto puede salir o no según dónde caiga su
/// clave. Ya pasaba leyendo en varias consultas —está apuntado en el ROADMAP—,
/// pero aquí la ventana es más ancha y conviene decirlo.
pub const DATA_PAGE_ROWS: i64 = 20_000;

impl DataTable {
    /// La tabla que no se leyó porque no cabía.
    ///
    /// Se devuelve con las columnas y la clave puestas y SIN filas: la interfaz
    /// quiere seguir sabiendo qué tabla es y qué forma tiene, y comparar con
    /// cero filas diría que sobra todo lo del otro lado, que es peor que no
    /// comparar. `truncated` es lo que hace que no se compare.
    pub fn too_big(table: &str, columns: Vec<DataColumn>, pk: Vec<String>) -> Self {
        DataTable { table: table.to_string(), columns, pk, rows: Vec::new(), truncated: true }
    }
}

/// Resultado de comparar los datos de una tabla entre A y B.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DataComparison {
    pub table: String,
    pub pk: Vec<String>,
    /// Nombres de columna (de A), para los encabezados de la cuadrícula.
    #[serde(default)]
    pub columns: Vec<String>,
    /// Filas que están en A pero no en B (se insertarían en B).
    pub only_in_left: usize,
    /// Filas que están en B pero no en A (se borrarían de B).
    pub only_in_right: usize,
    /// Filas con la misma PK pero valores distintos (se actualizaría B).
    pub different: usize,
    /// Filas idénticas en ambos.
    pub equal: usize,
    /// Muestra de hasta `SAMPLE_CAP` filas con diferencias (para la cuadrícula).
    #[serde(default)]
    pub sample: Vec<SampleRow>,
    /// Script DML para dejar los datos de B iguales que los de A.
    pub dml: String,
    /// El script se cortó en `DML_STMT_CAP` sentencias. Las cuentas de arriba
    /// siguen siendo las de verdad; lo que no está entero es el texto.
    #[serde(default)]
    pub dml_truncated: bool,
    #[serde(default)]
    pub truncated: bool,
    /// Mensaje informativo cuando NO SE PUEDE comparar (sin PK, por ejemplo).
    ///
    /// Que esté puesto significa que no hay resultado que enseñar, y la
    /// interfaz lo usa justo así: esconde la cuadrícula y pone este texto. Por
    /// eso lo de «se comparó por pasadas» NO va aquí —es un resultado bueno, con
    /// sus cuentas y su script— sino en `paged`.
    #[serde(default)]
    pub note: String,
    /// La tabla no cabía y se comparó leyéndola por pasadas.
    ///
    /// Las cuentas y el script son los mismos que daría la comparación normal
    /// —hay una prueba que lo exige—; lo que cambia es que la cuadrícula no
    /// puede enseñar los valores ANTERIORES de las filas que cambiaron, porque
    /// de ese lado solo se guardó un resumen. Quien mire la pantalla tiene que
    /// saberlo, y por eso es un campo y no un detalle.
    #[serde(default)]
    pub paged: bool,
}

fn split_qualified(qn: &str) -> (&str, &str) {
    qn.split_once('.').unwrap_or(("", qn))
}

/// Literal SQL de un valor según su clasificación y el dialecto destino.
fn literal(d: Dialect, kind: ColumnKind, value: &Option<String>) -> String {
    let s = match value {
        None => return "NULL".to_string(),
        Some(s) => s,
    };
    match kind {
        ColumnKind::Numeric => {
            if s.is_empty() {
                "NULL".to_string()
            } else {
                s.clone()
            }
        }
        ColumnKind::Bool => {
            let truthy = matches!(s.to_ascii_lowercase().as_str(), "1" | "true" | "t" | "yes");
            match d {
                Dialect::Postgres => {
                    if truthy {
                        "TRUE".into()
                    } else {
                        "FALSE".into()
                    }
                }
                _ => {
                    if truthy {
                        "1".into()
                    } else {
                        "0".into()
                    }
                }
            }
        }
        ColumnKind::Blob => match d {
            Dialect::SqlServer => format!("0x{s}"),
            Dialect::Postgres => format!("'\\x{s}'"),
            // MySQL/MariaDB entienden la misma forma estándar que SQLite.
            Dialect::Sqlite | Dialect::MySql => format!("X'{s}'"),
        },
        ColumnKind::Text => {
            let q = s.replace('\'', "''");
            match d {
                // En MySQL / MariaDB la contrabarra ES un escape dentro de una
                // cadena, al revés que en los otros tres motores. Sin doblarla,
                // una ruta como `C:\tmp` se guardaba con un TABULADOR en vez de
                // la contrabarra y la `t`.
                //
                // Y lo peor de este fallo era que NO daba error: el SQL es
                // válido, el motor lo acepta, y lo que queda escrito encima del
                // dato bueno es otra cosa. Se vio aplicando el script contra un
                // servidor de verdad; leyendo el SQL generado no se ve.
                //
                // En los demás motores la contrabarra es un carácter normal
                // —PostgreSQL con `standard_conforming_strings`, que lleva en ON
                // desde la 9.1— así que doblarla ALLÍ sería el mismo fallo al
                // revés: guardaría dos donde había una.
                Dialect::MySql => format!("'{}'", q.replace('\\', "\\\\")),
                // SQL Server lleva `N` delante, y es por lo MISMO que la
                // contrabarra de arriba: sin ella el SQL es valido, el motor lo
                // acepta y encima del dato bueno queda otra cosa.
                //
                // Un literal sin `N` es `varchar`, o sea la pagina de codigos de
                // la base. Lo que no quepa en ella se convierte en `?` sin una
                // queja: con la de fabrica (CP1252), una `ñ` pasa y un emoji se
                // queda en `??`. Se vio aplicando el script contra un servidor de
                // verdad, que es la unica forma de verlo; leyendo el SQL no se ve.
                //
                // Esto NO vale para el corte de pagina del lector de SQL Server,
                // que escribe sus literales aparte y a proposito SIN `N`: alli lo
                // que se compara es una clave contra su columna, y un literal
                // `nvarchar` obliga a convertir la COLUMNA —precedencia de
                // tipos— y tira el indice a la basura. Son dos sitios con dos
                // necesidades opuestas, y por eso son dos funciones.
                Dialect::SqlServer => format!("N'{}'", q),
                _ => format!("'{}'", q),
            }
        }
    }
}

fn qname(d: Dialect, table: &str) -> String {
    let (schema, name) = split_qualified(table);
    if schema.is_empty() {
        d.quote(name)
    } else {
        d.qname(schema, name)
    }
}

/// Clave de emparejamiento de una fila a partir de las columnas de la PK.
/// El valor escrito de UNA sola manera, para poder compararlo entre motores.
///
/// Las filas se comparan como texto, y cada motor escribe el mismo valor a su
/// manera: un booleano es `t` en PostgreSQL y `1` en los otros tres, y un
/// `decimal(18,2)` sale `1.50` en unos y `1.5` en otros. Sin esto, comparar dos
/// motores distintos decia que TODAS las filas eran diferentes, que es peor que
/// no comparar: parece una respuesta.
///
/// Lo que NO se toca es el texto. Un espacio al final de un `varchar` es un
/// dato, no un adorno, y recortarlo diria que dos filas distintas son iguales
/// —que es el error grave aqui: el otro solo molesta con un UPDATE de mas—.
fn normalized(kind: ColumnKind, v: &Option<String>) -> Option<String> {
    let s = v.as_deref()?;
    Some(match kind {
        // `t`, `true`, `1`, `yes`: lo mismo dicho de cuatro maneras.
        ColumnKind::Bool => {
            let truthy = matches!(s.trim().to_ascii_lowercase().as_str(), "1" | "true" | "t" | "yes" | "y");
            if truthy {
                "1".into()
            } else {
                "0".into()
            }
        }
        // El hexadecimal, siempre en mayusculas. Los lectores ya lo piden asi,
        // pero una comparacion guardada de antes puede traerlo en minusculas.
        ColumnKind::Blob => s.trim().to_ascii_uppercase(),
        ColumnKind::Numeric => normalized_number(s),
        ColumnKind::Text => s.to_string(),
    })
}

/// Un numero sin las diferencias que son solo de escritura.
///
/// `1.50` y `1.5` son el mismo numero, y `+7`, `7` y `007` tambien. Lo que NO se
/// hace es convertirlo a `f64` para compararlo: un `decimal(38,10)` no cabe
/// exacto en un flotante, y dos valores que el motor distingue acabarian siendo
/// el mismo. Se limpia el TEXTO y nada mas; lo que no tenga esta forma se deja
/// tal cual, que es lo seguro.
fn normalized_number(s: &str) -> String {
    let t = s.trim();
    if t.is_empty() {
        return String::new();
    }
    let (signo, resto) = match t.as_bytes()[0] {
        b'-' => ("-", &t[1..]),
        b'+' => ("", &t[1..]),
        _ => ("", t),
    };
    // Solo digitos y como mucho un punto. Un `1e3`, un `NaN` o una fecha mal
    // clasificada se quedan como estan.
    if resto.is_empty() || !resto.bytes().all(|c| c.is_ascii_digit() || c == b'.') || resto.matches('.').count() > 1 {
        return t.to_string();
    }
    let (mut ent, dec) = match resto.split_once('.') {
        Some((a, b)) => (a, b),
        None => (resto, ""),
    };
    // Ceros de delante: `007` es `7`. Pero no se deja vacio.
    ent = ent.trim_start_matches('0');
    let ent = if ent.is_empty() { "0" } else { ent };
    // Ceros de detras de la coma: `1.50` es `1.5`, y `1.00` es `1`.
    let dec = dec.trim_end_matches('0');
    let n = if dec.is_empty() { ent.to_string() } else { format!("{ent}.{dec}") };
    // `-0` es `0`: el signo de un cero no distingue nada.
    if n == "0" {
        return n;
    }
    format!("{signo}{n}")
}

fn row_key(columns: &[DataColumn], row: &[Option<String>], pk_idx: &[usize]) -> String {
    pk_idx
        .iter()
        .map(|&i| {
            let kind = columns.get(i).map(|c| c.kind).unwrap_or(ColumnKind::Text);
            match normalized(kind, row.get(i).unwrap_or(&None)) {
                Some(v) => format!("v:{v}"),
                None => "NULL".to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join("\u{1}")
}

/// Las sentencias se escriben contra el DESTINO, y por eso `destino` viene
/// aparte de `dt`.
///
/// Parece una distinción de pedante y es justo lo contrario. Los valores y los
/// nombres de columna salen del ORIGEN —son los que hay que dejar puestos—,
/// pero la tabla a la que se escribe es la del DESTINO. Aquí se calificaba todo
/// con la tabla del origen, y eso solo acierta cuando los dos lados se llaman
/// igual, que es el caso corriente: la misma `dbo.cliente` en dos bases. En
/// cuanto los nombres se separan —dos esquemas de la misma base, o dos bases de
/// MySQL, donde el esquema ES la base— el script apuntaba **a la fuente**, con
/// sus `UPDATE` y su `DELETE` incluidos. Se vio aplicándolo de verdad contra un
/// servidor; leyendo el SQL generado no se ve, porque el SQL es válido.
fn insert_stmt(d: Dialect, destino: &str, dt: &DataTable, row: &[Option<String>]) -> String {
    let cols = dt.columns.iter().map(|c| d.quote(&c.name)).collect::<Vec<_>>().join(", ");
    let vals = dt
        .columns
        .iter()
        .enumerate()
        .map(|(i, c)| literal(d, c.kind, row.get(i).unwrap_or(&None)))
        .collect::<Vec<_>>()
        .join(", ");
    format!("INSERT INTO {} ({}) VALUES ({});", qname(d, destino), cols, vals)
}

fn where_pk(d: Dialect, dt: &DataTable, row: &[Option<String>], pk_idx: &[usize]) -> String {
    dt.pk
        .iter()
        .zip(pk_idx)
        .map(|(name, &i)| {
            let kind = dt.columns.get(i).map(|c| c.kind).unwrap_or(ColumnKind::Text);
            let v = row.get(i).unwrap_or(&None);
            match v {
                None => format!("{} IS NULL", d.quote(name)),
                some => format!("{} = {}", d.quote(name), literal(d, kind, some)),
            }
        })
        .collect::<Vec<_>>()
        .join(" AND ")
}

fn update_stmt(d: Dialect, destino: &str, dt: &DataTable, row: &[Option<String>], pk_idx: &[usize]) -> String {
    let sets = dt
        .columns
        .iter()
        .enumerate()
        .filter(|(_, c)| !dt.pk.contains(&c.name))
        .map(|(i, c)| format!("{} = {}", d.quote(&c.name), literal(d, c.kind, row.get(i).unwrap_or(&None))))
        .collect::<Vec<_>>()
        .join(", ");
    format!("UPDATE {} SET {} WHERE {};", qname(d, destino), sets, where_pk(d, dt, row, pk_idx))
}

/// Índices de las columnas de la PK dentro de una lista de columnas.
fn pk_indices(columns: &[DataColumn], pk: &[String]) -> Option<Vec<usize>> {
    let idx: BTreeMap<&str, usize> = columns.iter().enumerate().map(|(i, c)| (c.name.as_str(), i)).collect();
    pk.iter().map(|p| idx.get(p.as_str()).copied()).collect()
}

/// Compara los datos de una tabla y arma el DML para dejar B igual que A.
pub fn compare_table_data(left: &DataTable, right: &DataTable, d: Dialect) -> DataComparison {
    let mut out = DataComparison { table: left.table.clone(), pk: left.pk.clone(), ..Default::default() };

    if left.truncated || right.truncated {
        out.truncated = true;
        out.note = "La tabla supera el límite para comparar datos.".into();
        return out;
    }
    if left.pk.is_empty() {
        out.note = "La tabla no tiene clave primaria; no se pueden comparar datos por fila.".into();
        return out;
    }

    let lpk = match pk_indices(&left.columns, &left.pk) {
        Some(v) => v,
        None => {
            out.note = "No se encontró la clave primaria en las columnas de A.".into();
            return out;
        }
    };
    let rpk = match pk_indices(&right.columns, &left.pk) {
        Some(v) => v,
        None => {
            out.note = "La clave primaria de A no existe en B.".into();
            return out;
        }
    };

    // Índice de columnas de B por nombre, para comparar por nombre (no por posición).
    let ridx: BTreeMap<&str, usize> = right.columns.iter().enumerate().map(|(i, c)| (c.name.as_str(), i)).collect();

    out.columns = left.columns.iter().map(|c| c.name.clone()).collect();

    let rmap: BTreeMap<String, &Vec<Option<String>>> =
        right.rows.iter().map(|r| (row_key(&right.columns, r, &rpk), r)).collect();

    let mut left_keys: BTreeSet<String> = BTreeSet::new();
    let mut inserts = String::new();
    let mut updates = String::new();
    // Una sola cuenta para los tres bloques: lo que se escribe es el PRINCIPIO
    // del script entero, no un trozo de cada parte.
    let mut escritas = 0usize;

    for lrow in &left.rows {
        let k = row_key(&left.columns, lrow, &lpk);
        left_keys.insert(k.clone());
        match rmap.get(&k) {
            None => {
                out.only_in_left += 1;
                if escritas < DML_STMT_CAP {
                    let _ = writeln!(inserts, "{}", insert_stmt(d, &right.table, left, lrow));
                    escritas += 1;
                }
                if out.sample.len() < SAMPLE_CAP {
                    out.sample.push(SampleRow { op: "insert".into(), cells: lrow.clone(), old_cells: None });
                }
            }
            Some(rrow) => {
                if row_values_differ(left, right, lrow, rrow, &ridx) {
                    out.different += 1;
                    if escritas < DML_STMT_CAP {
                        let _ = writeln!(updates, "{}", update_stmt(d, &right.table, left, lrow, &lpk));
                        escritas += 1;
                    }
                    if out.sample.len() < SAMPLE_CAP {
                        // Valores actuales de B, reordenados al orden de columnas de A.
                        let old = left
                            .columns
                            .iter()
                            .map(|c| ridx.get(c.name.as_str()).and_then(|&j| rrow.get(j).cloned().flatten()))
                            .collect();
                        out.sample.push(SampleRow { op: "update".into(), cells: lrow.clone(), old_cells: Some(old) });
                    }
                } else {
                    out.equal += 1;
                }
            }
        }
    }

    let mut deletes = String::new();
    for rrow in &right.rows {
        let k = row_key(&right.columns, rrow, &rpk);
        if !left_keys.contains(&k) {
            out.only_in_right += 1;
            if escritas < DML_STMT_CAP {
                let _ = writeln!(deletes, "{}", delete_stmt_right(d, &right.table, left, rrow, &rpk));
                escritas += 1;
            }
            if out.sample.len() < SAMPLE_CAP {
                // Reordenamos la fila de B al orden de columnas de A para la cuadrícula.
                let cells = left
                    .columns
                    .iter()
                    .map(|c| ridx.get(c.name.as_str()).and_then(|&j| rrow.get(j).cloned().flatten()))
                    .collect();
                out.sample.push(SampleRow { op: "delete".into(), cells, old_cells: None });
            }
        }
    }

    out.dml_truncated = escritas < out.only_in_left + out.different + out.only_in_right;
    out.dml = assemble_dml(d, &left.table, &right.table, &inserts, &updates, &deletes, &out);
    out
}

/// DELETE usando los valores de PK de una fila de B (puede tener otras columnas).
fn delete_stmt_right(d: Dialect, destino: &str, left: &DataTable, rrow: &[Option<String>], rpk: &[usize]) -> String {
    // Construimos el WHERE con los nombres de PK (de A) y los valores de la fila de B.
    let clause = left
        .pk
        .iter()
        .zip(rpk)
        .map(|(name, &i)| {
            // La clasificación la tomamos de A (misma columna, misma tabla).
            let kind = left.columns.iter().find(|c| &c.name == name).map(|c| c.kind).unwrap_or(ColumnKind::Text);
            let v = rrow.get(i).unwrap_or(&None);
            match v {
                None => format!("{} IS NULL", d.quote(name)),
                some => format!("{} = {}", d.quote(name), literal(d, kind, some)),
            }
        })
        .collect::<Vec<_>>()
        .join(" AND ");
    format!("DELETE FROM {} WHERE {};", qname(d, destino), clause)
}

/// ¿Difieren los valores (no-PK) de dos filas emparejadas? Compara por nombre de
/// columna; si B no tiene una columna de A, se considera distinta.
fn row_values_differ(
    left: &DataTable,
    right: &DataTable,
    lrow: &[Option<String>],
    rrow: &[Option<String>],
    ridx: &BTreeMap<&str, usize>,
) -> bool {
    for (i, c) in left.columns.iter().enumerate() {
        if left.pk.contains(&c.name) {
            continue;
        }
        match ridx.get(c.name.as_str()) {
            Some(&j) => {
                // Normalizados los DOS, y cada uno con SU clase: la del destino
                // puede no ser la misma —un booleano de PostgreSQL es un
                // `tinyint(1)` en MySQL— y comparar `t` contra `1` a pelo diría
                // que la fila cambió.
                let kl = c.kind;
                let kr = right.columns.get(j).map(|x| x.kind).unwrap_or(kl);
                if normalized(kl, lrow.get(i).unwrap_or(&None)) != normalized(kr, rrow.get(j).unwrap_or(&None)) {
                    return true;
                }
            }
            None => return true,
        }
    }
    false
}

fn assemble_dml(
    d: Dialect,
    origen: &str,
    destino: &str,
    inserts: &str,
    updates: &str,
    deletes: &str,
    cmp: &DataComparison,
) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "-- ============================================================");
    let _ = writeln!(out, "-- Sincronización de DATOS generada por Schemir");
    // Cuando los dos lados se llaman distinto se dicen LOS DOS. Quien copia
    // este texto para ejecutarlo tiene derecho a ver, sin salir del script, a
    // qué tabla le va a escribir: ahí es donde el fallo de arriba se habría
    // notado a simple vista.
    if origen == destino {
        let _ = writeln!(out, "-- Tabla: {}  ·  Motor destino: {}", destino, d.label());
    } else {
        let _ = writeln!(out, "-- Origen: {origen}  →  DESTINO (se escribe aquí): {destino}");
        let _ = writeln!(out, "-- Motor destino: {}", d.label());
    }
    let _ = writeln!(out, "-- Deja los datos del DESTINO iguales que los del ORIGEN");
    let _ = writeln!(out, "-- (!) Revísalo y respalda el destino antes de ejecutarlo.");
    let _ = writeln!(out, "-- ============================================================\n");

    if cmp.only_in_left == 0 && cmp.only_in_right == 0 && cmp.different == 0 {
        let _ = writeln!(out, "-- Sin diferencias de datos: las filas ya coinciden.");
        return out;
    }
    // Va en el SCRIPT y no solo en la pantalla: quien copie este texto y lo
    // ejecute tiene que leer aquí mismo por qué su destino se quedó a medias,
    // sin tener que volver al programa a preguntarlo.
    if cmp.dml_truncated {
        let total = cmp.only_in_left + cmp.different + cmp.only_in_right;
        let _ = writeln!(out, "-- (!) CORTADO: aquí van {DML_STMT_CAP} sentencias de {total}.");
        let _ = writeln!(out, "--     Las cuentas de arriba sí son las de verdad; el texto no.");
        let _ = writeln!(out, "--     Ejecutarlo deja el destino A MEDIAS: vuelve a comparar");
        let _ = writeln!(out, "--     después para generar lo que falte.\n");
    }
    if !inserts.is_empty() {
        let _ = write!(out, "-- ─── Filas nuevas (solo en A) ───\n{inserts}\n");
    }
    if !updates.is_empty() {
        let _ = write!(out, "-- ─── Filas distintas ───\n{updates}\n");
    }
    if !deletes.is_empty() {
        let _ = write!(out, "-- ─── Filas sobrantes (solo en B) ───\n{deletes}\n");
    }
    out
}

// ─────────────────────────────────────────────────────────────────────────────
// Comparación por PASADAS, para tablas que no caben en memoria
// ─────────────────────────────────────────────────────────────────────────────

/// La forma de una tabla de datos: lo que el lector sabe ANTES de leer filas.
///
/// `DataTable` trae la forma Y las filas, y eso obliga a tenerlas todas en
/// memoria antes de poder comparar nada. Para ir fila a fila hace falta separar
/// las dos cosas: primero la forma, y luego las filas de una en una.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DataShape {
    /// Nombre calificado de la tabla ("schema.tabla").
    pub table: String,
    pub columns: Vec<DataColumn>,
    /// Nombres de las columnas que forman la clave primaria (en orden).
    pub pk: Vec<String>,
}

impl DataTable {
    /// La forma de esta tabla, sin sus filas.
    pub fn shape(&self) -> DataShape {
        DataShape { table: self.table.clone(), columns: self.columns.clone(), pk: self.pk.clone() }
    }
}

/// Resumen de 128 bits de los valores de una fila, con FNV-1a.
///
/// **Por qué un resumen y no los valores.** Guardar las filas del lado derecho
/// para poder buscarlas es justo lo que hace que una tabla de millones de filas
/// no quepa: una tabla ancha son kilobytes por fila. Del lado derecho solo hacen
/// falta dos cosas, su clave —para emparejar— y si sus valores son los mismos
/// —para lo cual basta un número—.
///
/// **Por qué 128 bits y no 64.** Dos filas distintas con el mismo resumen se
/// darían por IGUALES, que es el error grave de un comparador: el que sobra un
/// `UPDATE` solo molesta, el que falta miente. Con 64 bits y un millón de filas
/// la probabilidad ronda 1 entre 37 millones, que para una herramienta que se
/// usa antes de tocar producción no es «nunca»; con 128 queda en el orden de 1
/// entre 10²⁷, que ya es menos probable que un fallo del disco. **No es cero**, y
/// queda dicho.
///
/// **Por qué lo calcula el programa y no el servidor.** Un `MD5(CONCAT_WS(...))`
/// viajaría en vez de los datos, que sería mucho más barato, pero cada motor
/// escribe el mismo valor a su manera —`t` contra `1`, `1.50` contra `1.5`— así
/// que dos motores darían resúmenes distintos para la MISMA fila y todo saldría
/// diferente. Comparar motores distintos es media razón de ser de este programa,
/// y `normalized()` existe justo para eso. El resumen se calcula aquí, sobre el
/// texto ya normalizado.
///
/// **Por qué no se recorren los dos lados a la vez por orden de clave.** Sería
/// memoria de verdad constante y ni siquiera haría falta resumen: se compararían
/// los valores. Pero obliga a que los dos servidores ordenen IGUAL, y no lo
/// hacen: el orden de un texto depende de la intercalación, y un
/// `uniqueidentifier` de SQL Server no se ordena por sus bytes en el orden en que
/// se escriben. Un orden que no coincide rompe el emparejamiento sin avisar de
/// nada, que vuelve a ser el error grave. Por eso se emparejan por clave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RowDigest(u128);

const FNV_OFFSET_128: u128 = 0x6c62272e07bb014262b821756295c58d;
const FNV_PRIME_128: u128 = 0x0000000001000000000000000000013b;

impl RowDigest {
    fn nuevo() -> Self {
        RowDigest(FNV_OFFSET_128)
    }
    fn mete(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 ^= *b as u128;
            self.0 = self.0.wrapping_mul(FNV_PRIME_128);
        }
    }
    /// Un valor, con su separador. El separador va SIEMPRE, también para el
    /// NULL, porque si no `("ab", None)` y `("a", "b")` darían el mismo resumen.
    fn mete_valor(&mut self, v: &Option<String>) {
        match v {
            None => self.mete(b"\x00N"),
            Some(s) => {
                self.mete(b"\x00V");
                self.mete(s.as_bytes());
            }
        }
    }
    /// La columna que el otro lado NO tiene. Se marca distinto de un NULL
    /// porque no es lo mismo: `row_values_differ` da la fila por diferente en
    /// cuanto falta una columna, y el resumen tiene que decir lo mismo.
    fn mete_ausente(&mut self) {
        self.mete(b"\x00X");
    }
}

/// El resumen de una fila del lado IZQUIERDO.
fn digest_left(shape: &DataShape, row: &[Option<String>]) -> RowDigest {
    let mut h = RowDigest::nuevo();
    for (i, c) in shape.columns.iter().enumerate() {
        if shape.pk.contains(&c.name) {
            continue;
        }
        h.mete_valor(&normalized(c.kind, row.get(i).unwrap_or(&None)));
    }
    h
}

/// El resumen de una fila del lado DERECHO, recorrido en el orden de las
/// columnas de la IZQUIERDA, que es lo que hace que los dos resúmenes se puedan
/// comparar. Cada valor se normaliza con la clase de SU lado: un booleano de
/// PostgreSQL es un `tinyint(1)` en MySQL, y comparar `t` contra `1` a pelo
/// diría que la fila cambió.
fn digest_right(izq: &DataShape, der: &DataShape, ridx: &BTreeMap<String, usize>, row: &[Option<String>]) -> RowDigest {
    let mut h = RowDigest::nuevo();
    for c in &izq.columns {
        if izq.pk.contains(&c.name) {
            continue;
        }
        match ridx.get(&c.name) {
            Some(&j) => {
                let kr = der.columns.get(j).map(|x| x.kind).unwrap_or(c.kind);
                h.mete_valor(&normalized(kr, row.get(j).unwrap_or(&None)));
            }
            None => h.mete_ausente(),
        }
    }
    h
}

/// La clave de emparejamiento como tupla, no como texto pegado.
///
/// `row_key` la devuelve pegada con un separador para usarla de clave de un
/// mapa; aquí hace falta además poder ESCRIBIRLA en el `WHERE` de un `DELETE`,
/// y de un texto pegado no se sacan los trozos sin volver a partirlo.
fn pk_tuple(columns: &[DataColumn], row: &[Option<String>], pk_idx: &[usize]) -> Vec<Option<String>> {
    pk_idx
        .iter()
        .map(|&i| {
            let kind = columns.get(i).map(|c| c.kind).unwrap_or(ColumnKind::Text);
            normalized(kind, row.get(i).unwrap_or(&None))
        })
        .collect()
}

/// Lo que se guarda de cada fila del lado derecho mientras se compara.
#[derive(Debug)]
struct RightRow {
    /// Los valores de la PK tal como vinieron, para el `DELETE`. Los
    /// normalizados sirven de clave, pero escribirlos en el SQL sería escribir
    /// otra cosa: un booleano normalizado es `1`, no `t`.
    pk_raw: Vec<Option<String>>,
    digest: RowDigest,
    /// ¿Apareció la misma clave en el lado izquierdo?
    seen: bool,
}

/// Compara los datos de una tabla recibiendo las filas de UNA EN UNA.
///
/// Se usa en dos pasadas y en este orden: todas las filas del lado derecho con
/// `feed_right`, luego todas las del izquierdo con `feed_left`, y al final
/// `finish`. El orden importa y no es casual: el lado derecho queda resumido en
/// un mapa, y cuando llega una fila de la izquierda ya se puede decir en el acto
/// si sobra, si falta o si cambió —y en ese momento la fila de la izquierda está
/// en la mano, que es la que hace falta para el `INSERT` y para el `UPDATE`—.
///
/// Lo que NO se puede dar así son los valores ANTERIORES de una fila que cambió:
/// cuando se sabe que cambió, la fila del lado derecho ya no está, solo su
/// resumen. La cuadrícula los enseña en la comparación normal y aquí no; lo dice
/// la nota del resultado.
///
/// La memoria deja de depender de lo ANCHA que sea la tabla y pasa a depender
/// solo de cuántas filas tiene: por cada fila del lado derecho se guardan su
/// clave y dieciséis bytes. No es constante —eso solo lo da recorrer los dos
/// lados a la vez, que exige que los dos servidores ordenen igual—, pero una
/// tabla de un millón de filas y cincuenta columnas pasa de no poder compararse
/// a caber de sobra.
#[derive(Debug)]
pub struct DataStreamCompare {
    d: Dialect,
    left: DataShape,
    right: DataShape,
    lpk: Vec<usize>,
    rpk: Vec<usize>,
    ridx: BTreeMap<String, usize>,
    rows: BTreeMap<Vec<Option<String>>, RightRow>,
    fed_left: bool,
    only_in_left: usize,
    different: usize,
    equal: usize,
    inserts: String,
    updates: String,
    sample: Vec<SampleRow>,
    written: usize,
}

impl DataStreamCompare {
    /// Prepara la comparación, o dice por qué no se puede hacer.
    ///
    /// Los mismos motivos que la comparación normal, y comprobados ANTES de leer
    /// una sola fila: leer un millón de filas para descubrir después que la tabla
    /// no tiene clave primaria sería tirar el trabajo y el tiempo del usuario.
    pub fn new(left: DataShape, right: DataShape, d: Dialect) -> Result<Self, String> {
        if left.pk.is_empty() {
            return Err("La tabla no tiene clave primaria; no se pueden comparar datos por fila.".into());
        }
        let lpk = pk_indices(&left.columns, &left.pk)
            .ok_or_else(|| "No se encontró la clave primaria en las columnas de A.".to_string())?;
        let rpk =
            pk_indices(&right.columns, &left.pk).ok_or_else(|| "La clave primaria de A no existe en B.".to_string())?;
        let ridx = right.columns.iter().enumerate().map(|(i, c)| (c.name.clone(), i)).collect();
        Ok(DataStreamCompare {
            d,
            left,
            right,
            lpk,
            rpk,
            ridx,
            rows: BTreeMap::new(),
            fed_left: false,
            only_in_left: 0,
            different: 0,
            equal: 0,
            inserts: String::new(),
            updates: String::new(),
            sample: Vec::new(),
            written: 0,
        })
    }

    /// Una fila del lado DERECHO. Todas antes de la primera de la izquierda.
    pub fn feed_right(&mut self, row: &[Option<String>]) {
        debug_assert!(!self.fed_left, "el lado derecho se mete ENTERO antes que el izquierdo");
        let clave = pk_tuple(&self.right.columns, row, &self.rpk);
        let pk_raw = self.rpk.iter().map(|&i| row.get(i).cloned().flatten()).collect();
        let digest = digest_right(&self.left, &self.right, &self.ridx, row);
        self.rows.insert(clave, RightRow { pk_raw, digest, seen: false });
    }

    /// Una fila del lado IZQUIERDO.
    pub fn feed_left(&mut self, row: &[Option<String>]) {
        self.fed_left = true;
        let clave = pk_tuple(&self.left.columns, row, &self.lpk);
        let propio = digest_left(&self.left, row);
        match self.rows.get_mut(&clave) {
            None => {
                self.only_in_left += 1;
                if self.written < DML_STMT_CAP {
                    let _ = writeln!(self.inserts, "{}", insert_stmt_shape(self.d, &self.right.table, &self.left, row));
                    self.written += 1;
                }
                if self.sample.len() < SAMPLE_CAP {
                    self.sample.push(SampleRow { op: "insert".into(), cells: row.to_vec(), old_cells: None });
                }
            }
            Some(der) => {
                der.seen = true;
                if der.digest != propio {
                    self.different += 1;
                    if self.written < DML_STMT_CAP {
                        let _ = writeln!(
                            self.updates,
                            "{}",
                            update_stmt_shape(self.d, &self.right.table, &self.left, row, &self.lpk)
                        );
                        self.written += 1;
                    }
                    if self.sample.len() < SAMPLE_CAP {
                        // Sin `old_cells`: la fila del otro lado ya no está, solo
                        // su resumen. Es lo que cuesta no tenerlas todas.
                        self.sample.push(SampleRow { op: "update".into(), cells: row.to_vec(), old_cells: None });
                    }
                } else {
                    self.equal += 1;
                }
            }
        }
    }

    /// Cierra la comparación: lo que quedó sin ver en el lado derecho sobra.
    pub fn finish(mut self) -> DataComparison {
        let mut deletes = String::new();
        let mut only_in_right = 0usize;
        for (clave, der) in &self.rows {
            if der.seen {
                continue;
            }
            only_in_right += 1;
            if self.written < DML_STMT_CAP {
                let _ = writeln!(deletes, "{}", delete_stmt_pk(self.d, &self.right.table, &self.left, &der.pk_raw));
                self.written += 1;
            }
            if self.sample.len() < SAMPLE_CAP {
                // Solo la clave: de esta fila nunca se guardaron los demás
                // valores. La cuadrícula enseña la clave y el resto en blanco,
                // que es verdad, en vez de inventarlo.
                let cells = self
                    .left
                    .columns
                    .iter()
                    .map(|c| {
                        self.left.pk.iter().position(|p| *p == c.name).and_then(|k| clave.get(k).cloned().flatten())
                    })
                    .collect();
                self.sample.push(SampleRow { op: "delete".into(), cells, old_cells: None });
            }
        }

        let mut out = DataComparison {
            table: self.left.table.clone(),
            pk: self.left.pk.clone(),
            columns: self.left.columns.iter().map(|c| c.name.clone()).collect(),
            only_in_left: self.only_in_left,
            only_in_right,
            different: self.different,
            equal: self.equal,
            sample: std::mem::take(&mut self.sample),
            dml: String::new(),
            dml_truncated: false,
            truncated: false,
            note: String::new(),
            paged: true,
        };
        out.dml_truncated = self.written < out.only_in_left + out.different + out.only_in_right;
        out.dml =
            assemble_dml(self.d, &self.left.table, &self.right.table, &self.inserts, &self.updates, &deletes, &out);
        out
    }
}

/// `INSERT` a partir de la forma, sin necesitar la tabla entera.
fn insert_stmt_shape(d: Dialect, destino: &str, shape: &DataShape, row: &[Option<String>]) -> String {
    let cols = shape.columns.iter().map(|c| d.quote(&c.name)).collect::<Vec<_>>().join(", ");
    let vals = shape
        .columns
        .iter()
        .enumerate()
        .map(|(i, c)| literal(d, c.kind, row.get(i).unwrap_or(&None)))
        .collect::<Vec<_>>()
        .join(", ");
    format!("INSERT INTO {} ({}) VALUES ({});", qname(d, destino), cols, vals)
}

/// `UPDATE` a partir de la forma.
fn update_stmt_shape(d: Dialect, destino: &str, shape: &DataShape, row: &[Option<String>], pk_idx: &[usize]) -> String {
    let sets = shape
        .columns
        .iter()
        .enumerate()
        .filter(|(_, c)| !shape.pk.contains(&c.name))
        .map(|(i, c)| format!("{} = {}", d.quote(&c.name), literal(d, c.kind, row.get(i).unwrap_or(&None))))
        .collect::<Vec<_>>()
        .join(", ");
    let conds = pk_idx
        .iter()
        .map(|&i| {
            let c = &shape.columns[i];
            match row.get(i).unwrap_or(&None) {
                None => format!("{} IS NULL", d.quote(&c.name)),
                v => format!("{} = {}", d.quote(&c.name), literal(d, c.kind, v)),
            }
        })
        .collect::<Vec<_>>()
        .join(" AND ");
    format!("UPDATE {} SET {} WHERE {};", qname(d, destino), sets, conds)
}

/// `DELETE` con solo los valores de la clave, que es lo único que se guarda.
fn delete_stmt_pk(d: Dialect, destino: &str, shape: &DataShape, pk_vals: &[Option<String>]) -> String {
    let conds = shape
        .pk
        .iter()
        .enumerate()
        .map(|(k, nombre)| {
            let kind = shape.columns.iter().find(|c| c.name == *nombre).map(|c| c.kind).unwrap_or(ColumnKind::Text);
            match pk_vals.get(k).unwrap_or(&None) {
                None => format!("{} IS NULL", d.quote(nombre)),
                v => format!("{} = {}", d.quote(nombre), literal(d, kind, v)),
            }
        })
        .collect::<Vec<_>>()
        .join(" AND ");
    format!("DELETE FROM {} WHERE {};", qname(d, destino), conds)
}

#[cfg(test)]
mod tests {
    // ── Comparación por pasadas ────────────────────────────────────────────

    /// Pasa el mismo escenario por los DOS caminos y devuelve lo que cada uno
    /// dice, para poder exigir que digan lo mismo.
    fn por_los_dos_caminos(a: &DataTable, b: &DataTable, d: Dialect) -> (DataComparison, DataComparison) {
        let enteras = compare_table_data(a, b, d);
        let mut s = DataStreamCompare::new(a.shape(), b.shape(), d).expect("no se pudo preparar");
        for r in &b.rows {
            s.feed_right(r);
        }
        for r in &a.rows {
            s.feed_left(r);
        }
        (enteras, s.finish())
    }

    /// Las sentencias del script, sueltas y ordenadas: el ORDEN de los `DELETE`
    /// no es el mismo en los dos caminos —uno recorre las filas como vinieron y
    /// el otro por orden de clave— y eso da igual, lo que no puede cambiar es
    /// QUÉ sentencias salen.
    fn sentencias(dml: &str) -> Vec<String> {
        let mut v: Vec<String> = dml
            .lines()
            .map(|l| l.trim())
            .filter(|l| {
                !l.is_empty()
                    && !l.starts_with("--")
                    && !l.starts_with("BEGIN")
                    && !l.starts_with("COMMIT")
                    && !l.starts_with("GO")
                    && !l.starts_with("SET ")
            })
            .map(|l| l.to_string())
            .collect();
        v.sort();
        v
    }

    fn mismas_cuentas(x: &DataComparison, y: &DataComparison, caso: &str) {
        assert_eq!(
            (x.only_in_left, x.only_in_right, x.different, x.equal),
            (y.only_in_left, y.only_in_right, y.different, y.equal),
            "{caso}: las cuentas no coinciden\n  enteras: {:?}\n  pasadas: {:?}",
            (x.only_in_left, x.only_in_right, x.different, x.equal),
            (y.only_in_left, y.only_in_right, y.different, y.equal)
        );
        assert_eq!(sentencias(&x.dml), sentencias(&y.dml), "{caso}: el script no es el mismo");
    }

    /// Lo que de verdad hay que demostrar: comparar fila a fila contesta LO
    /// MISMO que comparar con todo en memoria. Si alguna vez dejan de coincidir,
    /// el que miente es el nuevo, y el usuario no tendría cómo saberlo.
    #[test]
    fn comparar_por_pasadas_contesta_lo_mismo_que_con_todo_en_memoria() {
        let filas_a = vec![
            vec![Some("1".into()), Some("Ana".into()), Some("10.50".into())],
            vec![Some("2".into()), Some("Luis".into()), Some("20".into())],
            vec![Some("3".into()), None, Some("30".into())],
            vec![Some("4".into()), Some("Solo en A".into()), None],
        ];
        let filas_b = vec![
            vec![Some("1".into()), Some("Ana".into()), Some("10.5".into())], // igual (1.50 == 1.5)
            vec![Some("2".into()), Some("LUIS".into()), Some("20".into())],  // distinta
            vec![Some("3".into()), None, Some("30".into())],                 // igual, con NULL
            vec![Some("9".into()), Some("Solo en B".into()), Some("90".into())], // sobra
        ];
        let cols = vec![
            DataColumn { name: "id".into(), kind: ColumnKind::Numeric },
            DataColumn { name: "nombre".into(), kind: ColumnKind::Text },
            DataColumn { name: "precio".into(), kind: ColumnKind::Numeric },
        ];
        let a = DataTable {
            table: "dbo.t".into(),
            columns: cols.clone(),
            pk: vec!["id".into()],
            rows: filas_a,
            truncated: false,
        };
        let b =
            DataTable { table: "dbo.t".into(), columns: cols, pk: vec!["id".into()], rows: filas_b, truncated: false };

        for d in [Dialect::SqlServer, Dialect::Postgres, Dialect::MySql, Dialect::Sqlite] {
            let (enteras, pasadas) = por_los_dos_caminos(&a, &b, d);
            assert_eq!(
                (enteras.only_in_left, enteras.only_in_right, enteras.different, enteras.equal),
                (1, 1, 1, 2),
                "{d:?}"
            );
            mismas_cuentas(&enteras, &pasadas, &format!("{d:?}"));
        }
    }

    /// Y lo mismo cuando los dos lados no tienen la misma forma, que es donde
    /// más fácil es que un resumen se despiste: columna que falta, columnas en
    /// otro orden, y la misma columna con otra clase en cada motor.
    #[test]
    fn comparar_por_pasadas_aguanta_que_los_dos_lados_no_sean_iguales() {
        let izq = vec![
            DataColumn { name: "id".into(), kind: ColumnKind::Numeric },
            DataColumn { name: "activo".into(), kind: ColumnKind::Bool },
            DataColumn { name: "nombre".into(), kind: ColumnKind::Text },
            DataColumn { name: "notas".into(), kind: ColumnKind::Text },
        ];
        // El otro lado: otro orden, `activo` como número —un `tinyint(1)` de
        // MySQL frente a un `boolean` de PostgreSQL— y sin la columna `notas`.
        let der = vec![
            DataColumn { name: "nombre".into(), kind: ColumnKind::Text },
            DataColumn { name: "id".into(), kind: ColumnKind::Numeric },
            DataColumn { name: "activo".into(), kind: ColumnKind::Numeric },
        ];
        let a = DataTable {
            table: "dbo.t".into(),
            columns: izq,
            pk: vec!["id".into()],
            rows: vec![
                vec![Some("1".into()), Some("t".into()), Some("Ana".into()), None],
                vec![Some("2".into()), Some("f".into()), Some("Luis".into()), None],
            ],
            truncated: false,
        };
        let b = DataTable {
            table: "dbo.t".into(),
            columns: der,
            pk: vec!["id".into()],
            rows: vec![
                vec![Some("Ana".into()), Some("1".into()), Some("1".into())],
                vec![Some("Luis".into()), Some("2".into()), Some("1".into())],
            ],
            truncated: false,
        };

        let (enteras, pasadas) = por_los_dos_caminos(&a, &b, Dialect::Postgres);
        // Las dos filas salen distintas: la 1 porque le falta `notas` al otro
        // lado, y la 2 además porque `f` no es `1`.
        assert_eq!(enteras.different, 2, "{:?}", enteras);
        mismas_cuentas(&enteras, &pasadas, "formas distintas");
    }

    /// El resumen tiene que distinguir dónde acaba un valor y empieza el otro.
    /// Sin separador, `("ab", NULL)` y `("a", "b")` darían el mismo número y dos
    /// filas distintas pasarían por iguales, que es el error que importa.
    #[test]
    fn el_resumen_no_confunde_dos_filas_por_donde_se_parten_sus_valores() {
        let cols = vec![
            DataColumn { name: "id".into(), kind: ColumnKind::Numeric },
            DataColumn { name: "x".into(), kind: ColumnKind::Text },
            DataColumn { name: "y".into(), kind: ColumnKind::Text },
        ];
        let forma = DataShape { table: "dbo.t".into(), columns: cols, pk: vec!["id".into()] };

        let pegado = vec![Some("1".into()), Some("ab".into()), None];
        let partido = vec![Some("1".into()), Some("a".into()), Some("b".into())];
        assert_ne!(
            digest_left(&forma, &pegado),
            digest_left(&forma, &partido),
            "«ab»+NULL y «a»+«b» no pueden dar el mismo resumen"
        );

        // Y un NULL no es una cadena vacía.
        let vacio = vec![Some("1".into()), Some(String::new()), Some("b".into())];
        let nulo = vec![Some("1".into()), None, Some("b".into())];
        assert_ne!(
            digest_left(&forma, &vacio),
            digest_left(&forma, &nulo),
            "la cadena vacía y el NULL no son lo mismo"
        );

        // Lo que sí tiene que coincidir: la misma fila dos veces.
        assert_eq!(digest_left(&forma, &partido), digest_left(&forma, &partido));
    }

    /// Clave compuesta, y con un NULL dentro. El `DELETE` se escribe solo con
    /// los valores de la clave, que es lo único que se guarda del otro lado, así
    /// que es justo donde se vería si se guardó mal.
    #[test]
    fn por_pasadas_con_clave_compuesta_escribe_bien_el_delete() {
        let cols = vec![
            DataColumn { name: "pais".into(), kind: ColumnKind::Text },
            DataColumn { name: "anio".into(), kind: ColumnKind::Numeric },
            DataColumn { name: "total".into(), kind: ColumnKind::Numeric },
        ];
        let a = DataTable {
            table: "dbo.v".into(),
            columns: cols.clone(),
            pk: vec!["pais".into(), "anio".into()],
            rows: vec![],
            truncated: false,
        };
        let b = DataTable {
            table: "dbo.v".into(),
            columns: cols,
            pk: vec!["pais".into(), "anio".into()],
            rows: vec![
                vec![Some("PE".into()), Some("2024".into()), Some("5".into())],
                vec![None, Some("2025".into()), Some("7".into())],
            ],
            truncated: false,
        };

        let (enteras, pasadas) = por_los_dos_caminos(&a, &b, Dialect::Postgres);
        assert_eq!((pasadas.only_in_right, pasadas.only_in_left), (2, 0), "{pasadas:?}");
        mismas_cuentas(&enteras, &pasadas, "clave compuesta");
        assert!(
            pasadas.dml.contains(r#"DELETE FROM "dbo"."v" WHERE "pais" = 'PE' AND "anio" = 2024;"#),
            "{}",
            pasadas.dml
        );
        assert!(
            pasadas.dml.contains(r#"DELETE FROM "dbo"."v" WHERE "pais" IS NULL AND "anio" = 2025;"#),
            "un NULL en la clave se compara con IS NULL, no con = NULL:\n{}",
            pasadas.dml
        );
    }

    /// Y los motivos para no comparar se dan ANTES de leir una sola fila, que es
    /// la diferencia entre avisar y tirar el trabajo de leer un millón.
    #[test]
    fn por_pasadas_dice_que_no_puede_antes_de_leer_nada() {
        let cols = vec![DataColumn { name: "id".into(), kind: ColumnKind::Numeric }];
        let sin_pk = DataShape { table: "dbo.t".into(), columns: cols.clone(), pk: vec![] };
        let con_pk = DataShape { table: "dbo.t".into(), columns: cols, pk: vec!["id".into()] };
        assert!(DataStreamCompare::new(sin_pk.clone(), con_pk.clone(), Dialect::Postgres)
            .unwrap_err()
            .contains("clave primaria"));

        let otra = DataShape {
            table: "dbo.t".into(),
            columns: vec![DataColumn { name: "otro".into(), kind: ColumnKind::Numeric }],
            pk: vec!["id".into()],
        };
        assert!(DataStreamCompare::new(con_pk, otra, Dialect::Postgres).unwrap_err().contains("no existe en B"));
    }

    /// Una tabla de datos con las clases dadas.
    fn tabla(clases: &[(&str, ColumnKind)], pk: &[&str], filas: Vec<Vec<Option<String>>>) -> DataTable {
        DataTable {
            table: "dbo.pedido".into(),
            columns: clases.iter().map(|(n, k)| DataColumn { name: n.to_string(), kind: *k }).collect(),
            pk: pk.iter().map(|x| x.to_string()).collect(),
            rows: filas,
            truncated: false,
        }
    }

    fn v(x: &str) -> Option<String> {
        Some(x.to_string())
    }

    /// Lo mismo, pero pudiendo decir CÓMO se llama la tabla.
    fn tabla_en(
        nombre: &str,
        clases: &[(&str, ColumnKind)],
        pk: &[&str],
        filas: Vec<Vec<Option<String>>>,
    ) -> DataTable {
        DataTable { table: nombre.into(), ..tabla(clases, pk, filas) }
    }

    /// El script de datos se escribe contra el DESTINO, no contra el origen.
    ///
    /// Salió aplicándolo de verdad contra un PostgreSQL: comparando el esquema
    /// `sincro_a` con `sincro_b`, el `DELETE` que generaba decía
    /// `DELETE FROM "sincro_a"."sincro"` —la FUENTE—. Leyendo el SQL no se ve,
    /// porque es SQL válido; y con los dos lados llamándose igual, que es el
    /// caso corriente, tampoco: por eso ninguna prueba de las que había lo
    /// pillaba. Todas comparaban `dbo.pedido` contra `dbo.pedido`.
    #[test]
    fn el_script_de_datos_apunta_al_destino_y_no_al_origen() {
        let cols = [("id", ColumnKind::Numeric), ("t", ColumnKind::Text)];
        let a = tabla_en(
            "origen.t",
            &cols,
            &["id"],
            vec![
                vec![v("1"), v("queda")],      // igual
                vec![v("2"), v("CAMBIA")],     // distinta
                vec![v("3"), v("se inserta")], // solo en A
            ],
        );
        let b = tabla_en(
            "destino.t",
            &cols,
            &["id"],
            vec![
                vec![v("1"), v("queda")],
                vec![v("2"), v("vieja")],
                vec![v("4"), v("se borra")], // solo en B
            ],
        );
        let c = compare_table_data(&a, &b, Dialect::Postgres);
        assert_eq!((c.equal, c.different, c.only_in_left, c.only_in_right), (1, 1, 1, 1), "{c:?}");

        // Las tres clases de sentencia van contra el destino...
        for frase in ["INSERT INTO \"destino\".\"t\"", "UPDATE \"destino\".\"t\"", "DELETE FROM \"destino\".\"t\""] {
            assert!(c.dml.contains(frase), "falta «{frase}» en:\n{}", c.dml);
        }
        // ...y NINGUNA contra el origen. Esta es la mitad que importa: que el
        // destino aparezca no basta si el origen aparece también.
        for verbo in ["INSERT INTO \"origen\"", "UPDATE \"origen\"", "DELETE FROM \"origen\""] {
            assert!(!c.dml.contains(verbo), "el script escribe en el ORIGEN: «{verbo}» en:\n{}", c.dml);
        }
        // Y la cabecera lo dice, que es donde se habría visto a simple vista.
        assert!(c.dml.contains("DESTINO (se escribe aquí): destino.t"), "{}", c.dml);
    }

    /// La contrabarra se dobla en MySQL y NO se dobla en los demás.
    ///
    /// También salió aplicando el script: en MySQL la contrabarra es un escape
    /// dentro de la cadena, así que `C:\tmp` se guardaba con un TABULADOR.
    /// Y lo peor es que no daba error —el SQL es válido—, solo dejaba otro dato
    /// encima del bueno. Doblarla en los demás motores sería el mismo fallo al
    /// revés, así que se comprueban los cuatro.
    #[test]
    fn la_contrabarra_se_dobla_solo_donde_es_un_escape() {
        let cols = [("id", ColumnKind::Numeric), ("t", ColumnKind::Text)];
        // En Rust `"C:\\tmp\\n"` es C: contrabarra tmp contrabarra n: UNA sola
        // contrabarra cada una, que es lo que estaría guardado en la tabla.
        let a = tabla_en("o.t", &cols, &["id"], vec![vec![v("1"), v("C:\\tmp\\n")]]);
        let b = tabla_en("d.t", &cols, &["id"], vec![vec![v("1"), v("otra cosa")]]);

        // En MySQL el literal tiene que llevarla DOBLADA, o el motor se come el
        // `\t` y guarda un tabulador. Las cadenas crudas (`r"…"`) se usan a
        // propósito: aquí se compara texto SQL carácter a carácter, y con
        // escapes de Rust encima no hay quien lea lo que se está exigiendo.
        let my = compare_table_data(&a, &b, Dialect::MySql).dml;
        assert!(my.contains(r"'C:\\tmp\\n'"), "MySQL no dobló la contrabarra:\n{my}");

        // Y en los otros tres va TAL CUAL: allí es un carácter normal, y
        // doblarla sería el mismo fallo al revés —guardar dos donde hay una—.
        for d in [Dialect::Postgres, Dialect::SqlServer, Dialect::Sqlite] {
            let otro = compare_table_data(&a, &b, d).dml;
            assert!(otro.contains(r"'C:\tmp\n'"), "{d:?} cambió la contrabarra:\n{otro}");
            assert!(!otro.contains(r"\\tmp"), "{d:?} dobló una contrabarra normal:\n{otro}");
        }
    }

    /// En SQL Server el literal de texto lleva `N` delante, o pierde caracteres.
    ///
    /// Tercer fallo de esta misma familia, y los tres aparecieron igual: no
    /// leyendo el SQL generado, sino APLICÁNDOLO contra un servidor de verdad.
    /// Un literal sin `N` es `varchar`, o sea la página de códigos de la base, y
    /// lo que no quepa en ella se convierte en `?` **sin una queja**: con la de
    /// fábrica (CP1252) la `ñ` pasa y un emoji se queda en `??`. El SQL es
    /// válido, el motor lo acepta, y encima del dato bueno queda otra cosa.
    ///
    /// Antes de esto, ninguna de las 218 pruebas del núcleo fijaba la forma de
    /// ese literal: la de la contrabarra lo mira con `contains("'C:\tmp\n'")`,
    /// y `N'C:\tmp\n'` también lo contiene, así que pasaba igual de verde con la
    /// `N` y sin ella.
    #[test]
    fn en_sql_server_el_texto_lleva_la_ene_delante() {
        let cols = [("id", ColumnKind::Numeric), ("t", ColumnKind::Text)];
        let a = tabla_en("o.t", &cols, &["id"], vec![vec![v("1"), v("ñandú 😀")]]);
        let b = tabla_en("d.t", &cols, &["id"], vec![vec![v("1"), v("otra cosa")]]);

        let ss = compare_table_data(&a, &b, Dialect::SqlServer).dml;
        assert!(ss.contains("N'ñandú 😀'"), "SQL Server escribió el texto sin «N»:\n{ss}");

        // Y en los otros tres NO: allí la `N` no significa nada y sería un
        // literal distinto del que se quería escribir.
        for d in [Dialect::Postgres, Dialect::MySql, Dialect::Sqlite] {
            let otro = compare_table_data(&a, &b, d).dml;
            assert!(otro.contains("'ñandú 😀'"), "{d:?} no escribió el texto:\n{otro}");
            assert!(!otro.contains("N'ñandú"), "{d:?} le puso una «N» que allí no pinta nada:\n{otro}");
        }
    }

    /// La `N` va en el VALOR y también en el `WHERE` de la clave.
    ///
    /// Si solo fuera en el valor, una clave de texto con un carácter fuera de la
    /// página de códigos no casaría con ninguna fila: el `UPDATE` o el `DELETE`
    /// se aplicarían sin error y sin tocar nada, que es la peor forma de fallar.
    #[test]
    fn la_ene_tambien_va_en_la_clave_de_texto() {
        let cols = [("codigo", ColumnKind::Text), ("valor", ColumnKind::Numeric)];
        let a = tabla_en("o.t", &cols, &["codigo"], vec![vec![v("añil 😀"), v("1")]]);
        let b = tabla_en("d.t", &cols, &["codigo"], vec![vec![v("añil 😀"), v("2")], vec![v("sobra 😀"), v("3")]]);
        let ss = compare_table_data(&a, &b, Dialect::SqlServer).dml;
        assert!(ss.contains("WHERE [codigo] = N'añil 😀'"), "el UPDATE no lleva «N» en la clave:\n{ss}");
        assert!(ss.contains("WHERE [codigo] = N'sobra 😀'"), "el DELETE no lleva «N» en la clave:\n{ss}");
    }

    #[test]
    fn un_booleano_dicho_de_cuatro_maneras_es_el_mismo() {
        // `t` en PostgreSQL, `1` en los otros tres. Sin normalizar, comparar dos
        // motores distintos decia que TODAS las filas eran diferentes.
        let cols: &[(&str, ColumnKind)] = &[("id", ColumnKind::Numeric), ("activo", ColumnKind::Bool)];
        let a = tabla(cols, &["id"], vec![vec![v("1"), v("t")]]);
        let b = tabla(cols, &["id"], vec![vec![v("1"), v("1")]]);
        let r = compare_table_data(&a, &b, Dialect::SqlServer);
        assert_eq!(r.different, 0, "{r:?}");
        assert!(r.dml.trim().is_empty() || !r.dml.contains("UPDATE"), "{}", r.dml);
        // Y uno que de VERDAD cambia si sale.
        let c = tabla(cols, &["id"], vec![vec![v("1"), v("f")]]);
        let r2 = compare_table_data(&a, &c, Dialect::SqlServer);
        assert_eq!(r2.different, 1, "{r2:?}");
    }

    #[test]
    fn un_decimal_escrito_con_otros_ceros_es_el_mismo_numero() {
        let cols: &[(&str, ColumnKind)] = &[("id", ColumnKind::Numeric), ("total", ColumnKind::Numeric)];
        let a = tabla(cols, &["id"], vec![vec![v("1"), v("1.50")]]);
        let b = tabla(cols, &["id"], vec![vec![v("1"), v("1.5")]]);
        assert_eq!(compare_table_data(&a, &b, Dialect::SqlServer).different, 0);
        // Y `1.00` contra `1`.
        let c = tabla(cols, &["id"], vec![vec![v("1"), v("1.00")]]);
        let dd = tabla(cols, &["id"], vec![vec![v("1"), v("1")]]);
        assert_eq!(compare_table_data(&c, &dd, Dialect::SqlServer).different, 0);
        // Pero `1.5` y `1.6` no.
        let e = tabla(cols, &["id"], vec![vec![v("1"), v("1.6")]]);
        assert_eq!(compare_table_data(&a, &e, Dialect::SqlServer).different, 1);
    }

    #[test]
    fn la_clave_tambien_se_normaliza_para_emparejar() {
        // Si no, una fila con la clave escrita distinto no se emparejaria: el
        // script la insertaria otra vez y chocaria contra la que ya esta.
        let cols: &[(&str, ColumnKind)] = &[("id", ColumnKind::Numeric), ("nombre", ColumnKind::Text)];
        let a = tabla(cols, &["id"], vec![vec![v("007"), v("Ana")]]);
        let b = tabla(cols, &["id"], vec![vec![v("7"), v("Ana")]]);
        let r = compare_table_data(&a, &b, Dialect::SqlServer);
        assert_eq!(r.only_in_left, 0, "la insertaria de nuevo: {r:?}");
        assert_eq!(r.only_in_right, 0, "{r:?}");
        assert_eq!(r.different, 0, "{r:?}");
    }

    #[test]
    fn el_texto_no_se_toca() {
        // Un espacio al final de un `varchar` es un dato, no un adorno.
        // Recortarlo diria que dos filas DISTINTAS son iguales, que es el error
        // grave: el otro solo molesta con un UPDATE de mas.
        let cols: &[(&str, ColumnKind)] = &[("id", ColumnKind::Numeric), ("nombre", ColumnKind::Text)];
        let a = tabla(cols, &["id"], vec![vec![v("1"), v("Ana ")]]);
        let b = tabla(cols, &["id"], vec![vec![v("1"), v("Ana")]]);
        assert_eq!(compare_table_data(&a, &b, Dialect::SqlServer).different, 1);
    }

    #[test]
    fn un_binario_en_minusculas_es_el_mismo() {
        let cols: &[(&str, ColumnKind)] = &[("id", ColumnKind::Numeric), ("foto", ColumnKind::Blob)];
        let a = tabla(cols, &["id"], vec![vec![v("1"), v("4142")]]);
        let b = tabla(cols, &["id"], vec![vec![v("1"), v("4142")]]);
        assert_eq!(compare_table_data(&a, &b, Dialect::SqlServer).different, 0);
        let c = tabla(cols, &["id"], vec![vec![v("1"), v("4142ab")]]);
        let dd = tabla(cols, &["id"], vec![vec![v("1"), v("4142AB")]]);
        assert_eq!(compare_table_data(&c, &dd, Dialect::SqlServer).different, 0);
    }

    #[test]
    fn la_clase_de_cada_lado_puede_ser_distinta() {
        // Un booleano de PostgreSQL es un `tinyint(1)` en MySQL, que el lector
        // de alli clasifica como Bool igual; pero si un lado lo trajera como
        // numero, comparar `t` contra `1` a pelo diria que la fila cambio.
        let izq: &[(&str, ColumnKind)] = &[("id", ColumnKind::Numeric), ("activo", ColumnKind::Bool)];
        let der: &[(&str, ColumnKind)] = &[("id", ColumnKind::Numeric), ("activo", ColumnKind::Numeric)];
        let a = tabla(izq, &["id"], vec![vec![v("1"), v("true")]]);
        let b = tabla(der, &["id"], vec![vec![v("1"), v("1")]]);
        assert_eq!(compare_table_data(&a, &b, Dialect::MySql).different, 0);
    }

    #[test]
    fn lo_que_no_parece_un_numero_se_deja_como_esta() {
        // Un `1e3`, un `NaN` o una fecha mal clasificada: tocarlos seria
        // arriesgarse a decir que dos valores distintos son el mismo.
        assert_eq!(normalized_number("1e3"), "1e3");
        assert_eq!(normalized_number("NaN"), "NaN");
        assert_eq!(normalized_number("2024-01-15"), "2024-01-15");
        assert_eq!(normalized_number("1.2.3"), "1.2.3");
        assert_eq!(normalized_number(""), "");
        // Y los que si lo parecen.
        assert_eq!(normalized_number("007"), "7");
        assert_eq!(normalized_number("+7"), "7");
        assert_eq!(normalized_number("-0"), "0");
        assert_eq!(normalized_number("-0.00"), "0");
        assert_eq!(normalized_number("0.50"), "0.5");
        assert_eq!(normalized_number("-1.250"), "-1.25");
        assert_eq!(normalized_number(".5"), "0.5");
    }

    #[test]
    fn un_decimal_grande_no_pasa_por_coma_flotante() {
        // Un `decimal(38,10)` no cabe exacto en un flotante: convertirlo para
        // compararlo haria que dos valores que el motor DISTINGUE acabaran
        // siendo el mismo.
        let a = "12345678901234567890.1234567891";
        let b = "12345678901234567890.1234567892";
        assert_ne!(normalized_number(a), normalized_number(b));
    }

    use super::*;

    fn num(n: &str) -> Option<String> {
        Some(n.to_string())
    }
    fn txt(s: &str) -> Option<String> {
        Some(s.to_string())
    }
    fn cols() -> Vec<DataColumn> {
        vec![
            DataColumn { name: "id".into(), kind: ColumnKind::Numeric },
            DataColumn { name: "nombre".into(), kind: ColumnKind::Text },
        ]
    }

    #[test]
    fn insert_update_delete() {
        // A: (1,"Ana"),(2,"Beto")   B: (2,"Beto cambiado"),(3,"Caro")
        let a = DataTable {
            table: "main.cli".into(),
            columns: cols(),
            pk: vec!["id".into()],
            rows: vec![vec![num("1"), txt("Ana")], vec![num("2"), txt("Beto")]],
            truncated: false,
        };
        let b = DataTable {
            table: "main.cli".into(),
            columns: cols(),
            pk: vec!["id".into()],
            rows: vec![vec![num("2"), txt("Beto cambiado")], vec![num("3"), txt("Caro")]],
            truncated: false,
        };
        let c = compare_table_data(&a, &b, Dialect::Sqlite);
        assert_eq!(c.only_in_left, 1); // id=1 → INSERT
        assert_eq!(c.only_in_right, 1); // id=3 → DELETE
        assert_eq!(c.different, 1); // id=2 → UPDATE
        assert_eq!(c.equal, 0);
        assert!(c.dml.contains("INSERT INTO \"main\".\"cli\" (\"id\", \"nombre\") VALUES (1, 'Ana');"), "{}", c.dml);
        assert!(c.dml.contains("UPDATE \"main\".\"cli\" SET \"nombre\" = 'Beto' WHERE \"id\" = 2;"), "{}", c.dml);
        assert!(c.dml.contains("DELETE FROM \"main\".\"cli\" WHERE \"id\" = 3;"), "{}", c.dml);
        // Muestra para la cuadrícula: 1 insert + 1 update + 1 delete, con encabezados.
        assert_eq!(c.columns, vec!["id".to_string(), "nombre".to_string()]);
        assert_eq!(c.sample.len(), 3);
        let ins = c.sample.iter().find(|s| s.op == "insert").unwrap();
        assert_eq!(ins.cells, vec![Some("1".to_string()), Some("Ana".to_string())]);
        // La fila de borrado viene de B (id=3, Caro), reordenada al orden de A.
        let del = c.sample.iter().find(|s| s.op == "delete").unwrap();
        assert_eq!(del.cells, vec![Some("3".to_string()), Some("Caro".to_string())]);
        // La fila "update" trae los valores de A y los PREVIOS de B (para resaltar).
        let upd = c.sample.iter().find(|s| s.op == "update").unwrap();
        assert_eq!(upd.cells, vec![Some("2".to_string()), Some("Beto".to_string())]);
        assert_eq!(upd.old_cells, Some(vec![Some("2".to_string()), Some("Beto cambiado".to_string())]));
    }

    #[test]
    fn sin_pk_lo_dice() {
        let a = DataTable { table: "main.t".into(), columns: cols(), pk: vec![], rows: vec![], truncated: false };
        let b = a.clone();
        let c = compare_table_data(&a, &b, Dialect::Sqlite);
        assert!(c.note.contains("clave primaria"), "{}", c.note);
        assert!(c.dml.is_empty());
    }

    #[test]
    fn iguales_sin_dml() {
        let rows = vec![vec![num("1"), txt("Ana")]];
        let a = DataTable {
            table: "main.t".into(),
            columns: cols(),
            pk: vec!["id".into()],
            rows: rows.clone(),
            truncated: false,
        };
        let b = DataTable { table: "main.t".into(), columns: cols(), pk: vec!["id".into()], rows, truncated: false };
        let c = compare_table_data(&a, &b, Dialect::Sqlite);
        assert_eq!(c.equal, 1);
        assert_eq!(c.only_in_left + c.only_in_right + c.different, 0);
        assert!(c.dml.contains("Sin diferencias de datos"), "{}", c.dml);
    }

    #[test]
    fn texto_con_comilla_se_escapa() {
        let a = DataTable {
            table: "main.t".into(),
            columns: cols(),
            pk: vec!["id".into()],
            rows: vec![vec![num("1"), txt("O'Brien")]],
            truncated: false,
        };
        let b = DataTable {
            table: "main.t".into(),
            columns: cols(),
            pk: vec!["id".into()],
            rows: vec![],
            truncated: false,
        };
        let c = compare_table_data(&a, &b, Dialect::Sqlite);
        assert!(c.dml.contains("'O''Brien'"), "{}", c.dml);
    }

    #[test]
    fn el_script_se_corta_pero_las_cuentas_no() {
        // Mas diferencias de las que caben en el texto: lo que se recorta es el
        // script, nunca el recuento, porque el recuento es la respuesta a «¿que
        // hay distinto?» y el script solo una de las formas de arreglarlo.
        let de_mas = 37;
        let filas: Vec<Vec<Option<String>>> =
            (0..DML_STMT_CAP + de_mas).map(|i| vec![num(&i.to_string()), txt("Ana")]).collect();
        let a =
            DataTable { table: "main.t".into(), columns: cols(), pk: vec!["id".into()], rows: filas, truncated: false };
        let b = DataTable {
            table: "main.t".into(),
            columns: cols(),
            pk: vec!["id".into()],
            rows: vec![],
            truncated: false,
        };
        let c = compare_table_data(&a, &b, Dialect::Sqlite);

        assert_eq!(c.only_in_left, DML_STMT_CAP + de_mas, "la cuenta es la de verdad");
        assert!(c.dml_truncated);
        let sentencias = c.dml.matches("INSERT INTO").count();
        assert_eq!(sentencias, DML_STMT_CAP, "el texto se queda en el tope");
        assert!(c.dml.contains("CORTADO"), "el script tiene que decirlo el mismo");
        // Y lo que hay escrito son sentencias ENTERAS: cortar a mitad de un
        // INSERT daria un script que el motor rechaza en la ultima linea.
        assert_eq!(c.dml.matches(");").count(), DML_STMT_CAP);
    }

    #[test]
    fn el_script_entero_no_avisa_de_nada() {
        let filas: Vec<Vec<Option<String>>> = (0..5).map(|i| vec![num(&i.to_string()), txt("Ana")]).collect();
        let a =
            DataTable { table: "main.t".into(), columns: cols(), pk: vec!["id".into()], rows: filas, truncated: false };
        let b = DataTable {
            table: "main.t".into(),
            columns: cols(),
            pk: vec!["id".into()],
            rows: vec![],
            truncated: false,
        };
        let c = compare_table_data(&a, &b, Dialect::Sqlite);
        assert!(!c.dml_truncated);
        assert!(!c.dml.contains("CORTADO"));
        assert_eq!(c.dml.matches("INSERT INTO").count(), 5);
    }

    #[test]
    fn la_tabla_que_no_cabe_no_se_compara() {
        // `too_big` conserva columnas y clave: la interfaz sigue sabiendo que
        // tabla es. Lo que no puede pasar es que se compare contra cero filas,
        // porque entonces diria que sobra TODO lo del otro lado.
        let grande = DataTable::too_big("main.t", cols(), vec!["id".into()]);
        assert!(grande.truncated);
        assert_eq!(grande.pk, vec!["id".to_string()]);
        assert!(grande.rows.is_empty());

        let b = DataTable {
            table: "main.t".into(),
            columns: cols(),
            pk: vec!["id".into()],
            rows: vec![vec![num("1"), txt("Ana")]],
            truncated: false,
        };
        let c = compare_table_data(&grande, &b, Dialect::Sqlite);
        assert!(c.truncated);
        assert_eq!(c.only_in_right, 0, "no puede decir que sobra lo que no ha leido");
        assert!(!c.note.is_empty());
    }

    #[test]
    fn el_tope_de_filas_es_del_nucleo_y_no_de_un_motor() {
        // Si alguien lo baja a cero o lo quita, esta prueba lo dice: el tope es
        // lo unico que impide cargar dos tablas enteras en memoria.
        //
        // Clippy avisa de que son aserciones sobre una constante, y tiene razon:
        // en cuanto se compila ya se sabe si pasan. Se quedan igual, porque de
        // eso se trata — lo que se quiere es que al EDITAR la constante salte
        // algo, y aqui salta con el motivo escrito al lado en vez de que el tope
        // se vuelva inofensivo sin que nadie se entere.
        #[allow(clippy::assertions_on_constants)]
        {
            assert!(DATA_ROW_CAP > 0);
            assert!(DATA_ROW_CAP <= 1_000_000, "un tope que no acota no es un tope");
        }
    }
}
