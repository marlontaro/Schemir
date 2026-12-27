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
    /// Mensaje informativo cuando no se puede comparar (sin PK, tabla enorme…).
    #[serde(default)]
    pub note: String,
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
                Dialect::Postgres => if truthy { "TRUE".into() } else { "FALSE".into() },
                _ => if truthy { "1".into() } else { "0".into() },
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
            if truthy { "1".into() } else { "0".into() }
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

    let rmap: BTreeMap<String, &Vec<Option<String>>> = right.rows.iter().map(|r| (row_key(&right.columns, r, &rpk), r)).collect();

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
            let kind = left
                .columns
                .iter()
                .find(|c| &c.name == name)
                .map(|c| c.kind)
                .unwrap_or(ColumnKind::Text);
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
fn row_values_differ(left: &DataTable, right: &DataTable, lrow: &[Option<String>], rrow: &[Option<String>], ridx: &BTreeMap<&str, usize>) -> bool {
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

fn assemble_dml(d: Dialect, origen: &str, destino: &str, inserts: &str, updates: &str, deletes: &str, cmp: &DataComparison) -> String {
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

#[cfg(test)]
mod tests {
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
    fn tabla_en(nombre: &str, clases: &[(&str, ColumnKind)], pk: &[&str], filas: Vec<Vec<Option<String>>>) -> DataTable {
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
        let a = tabla_en("origen.t", &cols, &["id"], vec![
            vec![v("1"), v("queda")],      // igual
            vec![v("2"), v("CAMBIA")],     // distinta
            vec![v("3"), v("se inserta")], // solo en A
        ]);
        let b = tabla_en("destino.t", &cols, &["id"], vec![
            vec![v("1"), v("queda")],
            vec![v("2"), v("vieja")],
            vec![v("4"), v("se borra")],   // solo en B
        ]);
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
        let a = DataTable { table: "main.t".into(), columns: cols(), pk: vec!["id".into()], rows: rows.clone(), truncated: false };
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
        let b = DataTable { table: "main.t".into(), columns: cols(), pk: vec!["id".into()], rows: vec![], truncated: false };
        let c = compare_table_data(&a, &b, Dialect::Sqlite);
        assert!(c.dml.contains("'O''Brien'"), "{}", c.dml);
    }

    #[test]
    fn el_script_se_corta_pero_las_cuentas_no() {
        // Mas diferencias de las que caben en el texto: lo que se recorta es el
        // script, nunca el recuento, porque el recuento es la respuesta a «¿que
        // hay distinto?» y el script solo una de las formas de arreglarlo.
        let de_mas = 37;
        let filas: Vec<Vec<Option<String>>> = (0..DML_STMT_CAP + de_mas)
            .map(|i| vec![num(&i.to_string()), txt("Ana")])
            .collect();
        let a = DataTable { table: "main.t".into(), columns: cols(), pk: vec!["id".into()], rows: filas, truncated: false };
        let b = DataTable { table: "main.t".into(), columns: cols(), pk: vec!["id".into()], rows: vec![], truncated: false };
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
        let a = DataTable { table: "main.t".into(), columns: cols(), pk: vec!["id".into()], rows: filas, truncated: false };
        let b = DataTable { table: "main.t".into(), columns: cols(), pk: vec!["id".into()], rows: vec![], truncated: false };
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
        assert!(DATA_ROW_CAP > 0);
        assert!(DATA_ROW_CAP <= 1_000_000, "un tope que no acota no es un tope");
    }
}
