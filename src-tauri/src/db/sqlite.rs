//! Lectura del esquema de una base SQLite (un archivo local).
//!
//! Nota: SQLite no tiene procedimientos ni funciones almacenadas en el esquema,
//! así que esas listas quedan vacías. Sí tiene tablas y vistas.
//! Abrimos el archivo en modo SOLO LECTURA: nunca creamos ni modificamos nada.

use schemir_core::{
    CheckConstraint, Column, ColumnKind, DataColumn, DataShape, DataTable, ForeignKey, Identity, Index,
    Routine, RoutineKind,
    Schema, Table, Trigger, Computed, DATA_ROW_CAP,
};
use rusqlite::{Connection, OpenFlags};

use super::DbResult;

/// Abre el archivo SQLite en modo solo-lectura, validando antes la ruta.
/// Así evitamos el caso confuso en que una ruta vacía o inexistente "funciona"
/// creando una base nueva y vacía.
fn open_ro(path: &str) -> DbResult<Connection> {
    if path.trim().is_empty() {
        return Err("Indica la ruta del archivo SQLite.".into());
    }
    if !std::path::Path::new(path).exists() {
        return Err(format!("No existe el archivo: {path}").into());
    }
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    Ok(conn)
}

/// Prueba la conexión abriendo el archivo y devolviendo la versión de SQLite.
pub fn test_connection(path: &str) -> DbResult<String> {
    let conn = open_ro(path)?;
    let version: String = conn.query_row("SELECT sqlite_version()", [], |r| r.get(0))?;
    let tables: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'",
        [],
        |r| r.get(0),
    )?;
    Ok(format!("Conexión OK · SQLite {version} · {tables} tablas"))
}

/// Lee tablas (con columnas) y vistas de la base.
pub fn read_schema(path: &str) -> DbResult<Schema> {
    let conn = open_ro(path)?;
    let tables = read_tables(&conn)?;
    let foreign_keys = read_foreign_keys(&conn, &tables)?;
    let indexes = read_indexes(&conn, &tables)?;
    Ok(Schema {
        engine_label: format!("SQLite · {}", file_label(path)),
        views: read_views(&conn)?,
        procedures: Vec::new(),
        functions: Vec::new(),
        foreign_keys,
        indexes,
        checks: read_checks(&conn, &tables)?,
        triggers: read_triggers(&conn)?,
        // SQLite no tiene secuencias ni tipos del usuario, y no se inventan:
        // fingir una secuencia con una tabla de un contador daría algo que se
        // parece y no se comporta igual bajo concurrencia.
        sequences: Vec::new(),
        user_types: Vec::new(),
        // SQLite no tiene usuarios: el permiso de una base SQLite es el permiso
        // del archivo, y eso lo decide el sistema de archivos, no el motor.
        grants: Vec::new(),
        tables,
    })
}

/// Avanza hasta pasado el cierre de una cadena o un identificador entre
/// comillas. En SQL la comilla se escapa repitiendola (`'O''Brien'`), asi que
/// al encontrar el cierre hay que mirar si viene otra pegada.
fn skip_quoted(b: &[char], start: usize, open: char) -> usize {
    let close = if open == '[' { ']' } else { open };
    let mut i = start + 1;
    while i < b.len() {
        if b[i] == close {
            // `[...]` no tiene escape por repeticion; los otros si.
            if open != '[' && i + 1 < b.len() && b[i + 1] == close {
                i += 2;
                continue;
            }
            return i + 1;
        }
        i += 1;
    }
    b.len()
}

/// Avanza hasta pasado un comentario, si es que en `i` empieza uno.
/// Devuelve `None` cuando no lo es.
fn skip_comment(b: &[char], i: usize) -> Option<usize> {
    if i + 1 >= b.len() {
        return None;
    }
    if b[i] == '-' && b[i + 1] == '-' {
        let mut j = i + 2;
        while j < b.len() && b[j] != '\n' {
            j += 1;
        }
        return Some(j);
    }
    if b[i] == '/' && b[i + 1] == '*' {
        let mut j = i + 2;
        while j + 1 < b.len() && !(b[j] == '*' && b[j + 1] == '/') {
            j += 1;
        }
        return Some((j + 2).min(b.len()));
    }
    None
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

/// Saca los CHECK del texto de un `CREATE TABLE`.
///
/// SQLite no los expone por ningun pragma: el unico sitio donde estan es el
/// DDL guardado en `sqlite_master.sql`. Asi que hay que leerlo.
///
/// Esto NO es un analizador de SQL ni pretende serlo. Busca la palabra CHECK
/// fuera de comillas y de comentarios, y se lleva el parentesis que le sigue
/// contando aperturas y cierres. Basta, porque lo unico que hace falta es la
/// expresion entera y tal cual: el disenador la guarda como texto y la vuelve
/// a escribir igual, sin entenderla.
///
/// Solo cuenta el CHECK que esta al nivel de la lista de columnas (hondura 1).
/// Mas adentro ya es parte de una expresion —un `CHECK (a > (SELECT ...))`
/// lleva su propia palabra CHECK en el sitio de siempre— y mas afuera no hay
/// nada que sea una restriccion de la tabla.
fn parse_checks(ddl: &str, qualified: &str) -> Vec<CheckConstraint> {
    let b: Vec<char> = ddl.chars().collect();
    let mut out: Vec<CheckConstraint> = Vec::new();
    let mut hondura: i32 = 0;
    // El `CONSTRAINT <nombre>` visto por ultima vez, que bautiza al CHECK que
    // venga detras. Una coma lo borra: ya era de otra cosa.
    let mut nombre: Option<String> = None;
    let mut i = 0usize;
    while i < b.len() {
        if let Some(j) = skip_comment(&b, i) {
            i = j;
            continue;
        }
        let c = b[i];
        match c {
            '\'' | '"' | '`' | '[' => {
                i = skip_quoted(&b, i, c);
                continue;
            }
            '(' => {
                hondura += 1;
                i += 1;
            }
            ')' => {
                hondura -= 1;
                i += 1;
            }
            ',' if hondura == 1 => {
                nombre = None;
                i += 1;
            }
            _ if is_word(c) => {
                let ini = i;
                while i < b.len() && is_word(b[i]) {
                    i += 1;
                }
                let palabra: String = b[ini..i].iter().collect();
                if hondura != 1 {
                    continue;
                }
                if palabra.eq_ignore_ascii_case("constraint") {
                    // Lo que viene es su nombre, con comillas o sin ellas.
                    let (n, j) = lee_nombre(&b, i);
                    nombre = n;
                    i = j;
                } else if palabra.eq_ignore_ascii_case("check") {
                    // Hasta el parentesis que abre; si no lo hay, no era esto.
                    let mut j = i;
                    while j < b.len() && b[j].is_whitespace() {
                        j += 1;
                    }
                    if j >= b.len() || b[j] != '(' {
                        continue;
                    }
                    if let Some((expr, fin)) = lee_parentesis(&b, j) {
                        out.push(CheckConstraint {
                            name: nombre.clone().unwrap_or_default(),
                            // Sin `CONSTRAINT` delante, el nombre no lo puso
                            // nadie: SQLite no bautiza los CHECK.
                            system_named: nombre.is_none(),
                            table: qualified.to_string(),
                            definition: expr,
                        });
                        nombre = None;
                        i = fin;
                    }
                }
            }
            _ => i += 1,
        }
    }
    out
}

/// El identificador que viene a partir de `i`, con comillas o sin ellas.
fn lee_nombre(b: &[char], i: usize) -> (Option<String>, usize) {
    let mut j = i;
    while j < b.len() && b[j].is_whitespace() {
        j += 1;
    }
    if j >= b.len() {
        return (None, j);
    }
    let c = b[j];
    if c == '"' || c == '`' || c == '[' {
        let fin = skip_quoted(b, j, c);
        let dentro: String = b[j + 1..fin.saturating_sub(1).max(j + 1)].iter().collect();
        let cierre = if c == '[' { "]" } else { &c.to_string()[..] };
        // Deshace el escape por repeticion.
        return (Some(dentro.replace(&cierre.repeat(2), cierre)), fin);
    }
    let ini = j;
    while j < b.len() && is_word(b[j]) {
        j += 1;
    }
    if j == ini {
        return (None, j);
    }
    (Some(b[ini..j].iter().collect()), j)
}

/// El contenido del parentesis que abre en `i`, sin los parentesis de fuera.
/// `None` si no se cierra, que querria decir un DDL roto.
fn lee_parentesis(b: &[char], i: usize) -> Option<(String, usize)> {
    let mut hondura = 0i32;
    let mut j = i;
    let ini = i + 1;
    while j < b.len() {
        if let Some(k) = skip_comment(b, j) {
            j = k;
            continue;
        }
        let c = b[j];
        if c == '\'' || c == '"' || c == '`' || c == '[' {
            j = skip_quoted(b, j, c);
            continue;
        }
        if c == '(' {
            hondura += 1;
        } else if c == ')' {
            hondura -= 1;
            if hondura == 0 {
                let dentro: String = b[ini..j].iter().collect();
                return Some((dentro.trim().to_string(), j + 1));
            }
        }
        j += 1;
    }
    None
}

/// Los CHECK de todas las tablas, leidos de su DDL.
fn read_checks(conn: &Connection, tables: &[Table]) -> DbResult<Vec<CheckConstraint>> {
    let mut out = Vec::new();
    let mut st = conn.prepare("SELECT name, sql FROM sqlite_master WHERE type='table' AND sql IS NOT NULL")?;
    let filas: Vec<(String, String)> = st
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
        .collect::<Result<_, _>>()?;
    for (nombre, ddl) in filas {
        // Solo las tablas que se leyeron: las internas de SQLite ya quedaron
        // fuera, y un CHECK de una tabla que no esta no tiene donde colgarse.
        let Some(t) = tables.iter().find(|t| t.name == nombre) else { continue };
        let calificada = format!("{}.{}", t.schema, t.name);
        out.extend(parse_checks(&ddl, &calificada));
    }
    Ok(out)
}

fn file_label(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string())
}

/// Ejecuta un script SQL contra la base en modo escritura, dentro de una
/// transacción: si algo falla, se revierte todo (no deja la base a medias).
pub fn apply_script(path: &str, script: &str) -> DbResult<String> {
    if path.trim().is_empty() {
        return Err("Indica la ruta del archivo SQLite.".into());
    }
    if !std::path::Path::new(path).exists() {
        return Err(format!("No existe el archivo: {path}").into());
    }
    let mut conn = Connection::open(path)?; // lectura-escritura
    let tx = conn.transaction()?;
    tx.execute_batch(script)?;
    tx.commit()?;
    Ok("Cambios aplicados a la base SQLite.".to_string())
}

fn read_tables(conn: &Connection) -> DbResult<Vec<Table>> {
    let mut stmt = conn.prepare(
        "SELECT name FROM sqlite_master \
         WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
    )?;
    let names: Vec<String> = stmt
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<_, _>>()?;

    let mut tables = Vec::with_capacity(names.len());
    for name in names {
        let columns = read_columns(conn, &name)?;
        // SQLite no nombra la restricción de PK (va dentro del DDL de la tabla).
        tables.push(Table { schema: "main".to_string(), name, columns, pk_name: None });
    }
    Ok(tables)
}

/// La expresion de una columna calculada, sacada del DDL de la tabla.
///
/// SQLite es el unico de los cuatro que no la da en ningun catalogo: su
/// `table_xinfo` dice QUE la columna se calcula, pero no de que. Lo unico que
/// queda es el texto del `CREATE TABLE`, que `sqlite_master` si guarda.
///
/// Busca el nombre de la columna como palabra, y a partir de ahi el primer `AS`
/// seguido de parentesis, contando la anidacion para no cortar en el parentesis
/// de dentro de un `max(a, (b + c))`. Si no la encuentra devuelve `None`: una
/// expresion a medias seria peor que ninguna, porque el script la escribiria
/// rota y el motor la aceptaria o no segun donde cayera el corte.
fn computed_expr_from_ddl(ddl: &str, columna: &str) -> Option<String> {
    let b: Vec<char> = ddl.chars().collect();
    let bajo = ddl.to_lowercase();
    let col = columna.to_lowercase();
    let palabra = |i: usize, n: usize| {
        let antes = i == 0 || !b[i - 1].is_alphanumeric() && b[i - 1] != '_';
        let despues = i + n >= b.len() || !b[i + n].is_alphanumeric() && b[i + n] != '_';
        antes && despues
    };
    let mut desde = 0usize;
    while let Some(rel) = bajo[desde..].find(&col) {
        let i = desde + rel;
        desde = i + col.len();
        // El nombre puede venir entrecomillado; en ese caso los delimitadores
        // hacen de frontera igual que un espacio.
        let entre_comillas = i > 0 && matches!(b[i - 1], '"' | '`' | '[' | '\'');
        if !palabra(i, col.len()) && !entre_comillas {
            continue;
        }
        // Desde aqui hasta la coma que cierra esta columna (en profundidad 0) o
        // el final: dentro de ese trozo tiene que estar el `AS (`.
        let mut j = desde;
        let mut prof = 0i32;
        let mut as_en = None;
        while j < b.len() {
            match b[j] {
                '(' => prof += 1,
                ')' => {
                    if prof == 0 {
                        break;
                    }
                    prof -= 1;
                }
                ',' if prof == 0 => break,
                _ => {}
            }
            if prof == 0 && as_en.is_none() && j + 1 < b.len() {
                let dos: String = b[j..(j + 2).min(b.len())].iter().collect();
                if dos.eq_ignore_ascii_case("as") && palabra(j, 2) {
                    as_en = Some(j + 2);
                }
            }
            j += 1;
        }
        let Some(tras_as) = as_en else { continue };
        // El parentesis que abre la expresion.
        let abre = (tras_as..j).find(|&k| !b[k].is_whitespace())?;
        if b[abre] != '(' {
            continue;
        }
        let mut p = 1i32;
        let mut k = abre + 1;
        while k < b.len() && p > 0 {
            match b[k] {
                '(' => p += 1,
                ')' => p -= 1,
                _ => {}
            }
            k += 1;
        }
        if p != 0 {
            return None;
        }
        let expr: String = b[abre..k].iter().collect();
        return Some(expr);
    }
    None
}

fn read_columns(conn: &Connection, table: &str) -> DbResult<Vec<Column>> {
    // `table_info` no dice nada de AUTOINCREMENT: hay que mirar el DDL que
    // guarda `sqlite_master`. Y como SQLite solo lo admite en la columna
    // «INTEGER PRIMARY KEY», basta con saber si la tabla lo lleva: la columna
    // que lo tiene es, necesariamente, la clave primaria.
    let ddl: String = conn
        .query_row(
            "SELECT COALESCE(sql, '') FROM sqlite_master WHERE type = 'table' AND name = ?1",
            [table],
            |r| r.get(0),
        )
        .unwrap_or_default();
    let autoincrement = ddl.to_ascii_uppercase().contains("AUTOINCREMENT");

    // PRAGMA no admite parámetros; el nombre viene de sqlite_master, aun así
    // escapamos las comillas dobles por prolijidad.
    // `table_xinfo` y no `table_info`: el primero trae la columna `hidden`, que
    // es donde SQLite dice si la columna se calcula (2 = se recalcula al leer,
    // 3 = se guarda). Devuelve ademas las columnas ocultas de las tablas
    // virtuales, que aqui no aparecen porque solo se leen las `type = 'table'`.
    let sql = format!("PRAGMA table_xinfo(\"{}\")", table.replace('"', "\"\""));
    let mut stmt = conn.prepare(&sql)?;
    // Columnas de table_info: cid, name, type, notnull, dflt_value, pk
    let cols = stmt
        .query_map([], |row| {
            let cid: i32 = row.get("cid")?;
            let name: String = row.get("name")?;
            let decl_type: String = row.get::<_, Option<String>>("type")?.unwrap_or_default();
            let notnull: i32 = row.get("notnull")?;
            let default: Option<String> = row.get("dflt_value")?;
            let pk: i32 = row.get("pk")?;
            let hidden: i32 = row.get::<_, Option<i32>>("hidden")?.unwrap_or(0);
            let computed = matches!(hidden, 2 | 3)
                .then(|| computed_expr_from_ddl(&ddl, &name))
                .flatten()
                .map(|expression| Computed { expression, persisted: hidden == 3 });
            Ok(Column {
                name,
                data_type: if decl_type.is_empty() {
                    "BLOB".to_string()
                } else {
                    decl_type.to_lowercase()
                },
                is_nullable: notnull == 0,
                default_value: default,
                ordinal: cid,
                is_primary_key: pk > 0,
                identity: (autoincrement && pk > 0).then(Identity::simple),
                computed,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(cols)
}

fn read_foreign_keys(conn: &Connection, tables: &[Table]) -> DbResult<Vec<ForeignKey>> {
    use std::collections::BTreeMap;
    let mut fks = Vec::new();
    for t in tables {
        let sql = format!("PRAGMA foreign_key_list(\"{}\")", t.name.replace('"', "\"\""));
        let mut stmt = conn.prepare(&sql)?;
        // Columnas: id, seq, table (referenciada), from (col local), to (col ref), ...
        let rows: Vec<(i64, String, String, Option<String>)> = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>("id")?,
                    r.get::<_, String>("table")?,
                    r.get::<_, String>("from")?,
                    r.get::<_, Option<String>>("to")?,
                ))
            })?
            .collect::<Result<_, _>>()?;

        let mut by_id: BTreeMap<i64, ForeignKey> = BTreeMap::new();
        for (id, ref_table, from_col, to_col) in rows {
            let fk = by_id.entry(id).or_insert_with(|| ForeignKey {
                // El nombre lo arma Schemir a partir de la tabla y el id que da
                // `PRAGMA foreign_key_list`, así que es igual en las dos bases.
                name: format!("fk_{}_{id}", t.name),
                system_named: false,
                from_table: format!("main.{}", t.name),
                from_columns: Vec::new(),
                to_table: format!("main.{ref_table}"),
                to_columns: Vec::new(),
            });
            fk.from_columns.push(from_col);
            if let Some(tc) = to_col {
                fk.to_columns.push(tc);
            }
        }
        fks.extend(by_id.into_values());
    }
    Ok(fks)
}

/// El `WHERE` de un indice parcial, sacado de su DDL.
///
/// `PRAGMA index_list` dice SI un indice es parcial, pero no con que
/// condicion, y esa condicion es parte de que indice es: uno con
/// `WHERE activo = 1` cubre otras filas. Asi que se busca el WHERE en el texto
/// del `CREATE INDEX`, con el mismo cuidado que los CHECK: fuera de comillas,
/// fuera de comentarios y fuera de parentesis, para no confundirlo con el de
/// una subconsulta en la lista de columnas.
fn parse_index_filter(ddl: &str) -> Option<String> {
    let b: Vec<char> = ddl.chars().collect();
    let mut i = 0usize;
    let mut hondura = 0i32;
    while i < b.len() {
        if let Some(j) = skip_comment(&b, i) {
            i = j;
            continue;
        }
        match b[i] {
            '\'' | '"' | '`' | '[' => {
                i = skip_quoted(&b, i, b[i]);
                continue;
            }
            '(' => hondura += 1,
            ')' => hondura -= 1,
            _ => {}
        }
        if hondura == 0
            && (b[i] == 'w' || b[i] == 'W')
            && i + 5 <= b.len()
            && b[i..i + 5].iter().collect::<String>().eq_ignore_ascii_case("where")
            && (i == 0 || !is_word(b[i - 1]))
            && (i + 5 == b.len() || !is_word(b[i + 5]))
        {
            let resto: String = b[i + 5..].iter().collect();
            let t = resto.trim().trim_end_matches(';').trim();
            return if t.is_empty() { None } else { Some(t.to_string()) };
        }
        i += 1;
    }
    None
}

fn read_indexes(conn: &Connection, tables: &[Table]) -> DbResult<Vec<Index>> {
    let mut out = Vec::new();
    for t in tables {
        let list_sql = format!("PRAGMA index_list(\"{}\")", t.name.replace('"', "\"\""));
        let mut stmt = conn.prepare(&list_sql)?;
        // Columnas: seq, name, unique, origin, partial
        let idxs: Vec<(String, i64, String, i64)> = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>("name")?,
                    r.get::<_, i64>("unique")?,
                    r.get::<_, String>("origin")?,
                    r.get::<_, i64>("partial")?,
                ))
            })?
            .collect::<Result<_, _>>()?;

        for (iname, uniq, origin, parcial) in idxs {
            if origin == "pk" {
                continue; // el índice de la PK se compara como clave primaria
            }
            // `index_xinfo` y no `index_info` porque es el unico que trae el
            // sentido de cada columna. A cambio lista tambien las que SQLite
            // le pega por dentro al indice (el rowid, la clave primaria), que
            // vienen con `key = 0` y no son parte de la clave que escribio
            // nadie: de ahi el filtro.
            let info_sql = format!("PRAGMA index_xinfo(\"{}\")", iname.replace('"', "\"\""));
            let mut s2 = conn.prepare(&info_sql)?;
            // Columnas: seqno, cid, name, desc, coll, key
            let filas: Vec<(Option<String>, i64, i64)> = s2
                .query_map([], |r| {
                    Ok((
                        r.get::<_, Option<String>>("name")?,
                        r.get::<_, i64>("desc")?,
                        r.get::<_, i64>("key")?,
                    ))
                })?
                .collect::<Result<_, _>>()?;
            let mut cols: Vec<String> = Vec::new();
            let mut sentidos: Vec<bool> = Vec::new();
            for (nombre, desc, key) in filas {
                if key == 0 {
                    continue;
                }
                let Some(n) = nombre else { continue };
                cols.push(n);
                sentidos.push(desc != 0);
            }
            // El DDL solo se pide si el indice es parcial; para los demas no
            // hay nada que sacar de el.
            let filter = if parcial != 0 {
                conn.query_row(
                    "SELECT sql FROM sqlite_master WHERE type='index' AND name=?1",
                    [&iname],
                    |r| r.get::<_, Option<String>>(0),
                )
                .unwrap_or(None)
                .as_deref()
                .and_then(parse_index_filter)
            } else {
                None
            };
            out.push(Index {
                prefixes: Vec::new(),
                name: iname,
                system_named: false,
                table: format!("main.{}", t.name),
                columns: cols,
                is_unique: uniq != 0,
                // `origin` ya venia leido: «u» es una restriccion UNIQUE
                // declarada dentro del CREATE TABLE y «c» un CREATE INDEX.
                is_constraint: origin == "u",
                // SQLite no tiene INCLUDE.
                include: Vec::new(),
                filter,
                descending: sentidos,
            });
        }
    }
    Ok(out)
}

fn read_views(conn: &Connection) -> DbResult<Vec<Routine>> {
    let mut stmt = conn.prepare(
        "SELECT name, COALESCE(sql, '') AS definition FROM sqlite_master \
         WHERE type = 'view' ORDER BY name",
    )?;
    let views = stmt
        .query_map([], |row| {
            Ok(Routine {
                references: vec![],
                schema: "main".to_string(),
                name: row.get("name")?,
                kind: RoutineKind::View,
                definition: row.get("definition")?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(views)
}

fn read_triggers(conn: &Connection) -> DbResult<Vec<Trigger>> {
    let mut stmt = conn.prepare(
        "SELECT name, tbl_name, COALESCE(sql, '') AS definition FROM sqlite_master \
         WHERE type = 'trigger' AND name NOT LIKE 'sqlite_%' ORDER BY name",
    )?;
    let triggers = stmt
        .query_map([], |row| {
            let name: String = row.get("name")?;
            let tbl: String = row.get("tbl_name")?;
            Ok(Trigger {
                schema: "main".to_string(),
                name,
                table: format!("main.{tbl}"),
                definition: row.get("definition")?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(triggers)
}

/// Clasifica el tipo declarado de SQLite para saber cómo entrecomillar en el DML.
fn sqlite_kind(ty: &str) -> ColumnKind {
    let t = ty.to_lowercase();
    if t.contains("int") || t.contains("real") || t.contains("floa") || t.contains("doub") || t.contains("num") || t.contains("dec") {
        ColumnKind::Numeric
    } else if t.contains("bool") {
        ColumnKind::Bool
    } else if t.contains("blob") {
        ColumnKind::Blob
    } else {
        ColumnKind::Text
    }
}

/// Convierte el valor de una celda a texto canónico (o `None` para NULL).
fn cell_to_text(v: rusqlite::types::ValueRef<'_>) -> Option<String> {
    use rusqlite::types::ValueRef;
    match v {
        ValueRef::Null => None,
        ValueRef::Integer(n) => Some(n.to_string()),
        ValueRef::Real(f) => Some(f.to_string()),
        ValueRef::Text(t) => Some(String::from_utf8_lossy(t).into_owned()),
        ValueRef::Blob(b) => Some(b.iter().map(|x| format!("{x:02X}")).collect()),
    }
}

/// Lee los datos de una tabla para comparar filas (columnas, PK y filas).
/// La forma de la tabla: columnas, clases y clave. Estaba dentro de
/// `read_table_data`; ahora hace falta también para decidir por qué camino va la
/// comparación y para recorrerla fila a fila.
fn lee_la_forma(conn: &Connection, table: &str, qualified: &str) -> DbResult<DataShape> {
    let quoted = format!("\"{}\"", table.replace('"', "\"\""));
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({quoted})"))?;
    let info: Vec<(String, String, i32)> = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>("name")?,
                r.get::<_, Option<String>>("type")?.unwrap_or_default(),
                r.get::<_, i32>("pk")?,
            ))
        })?
        .collect::<Result<_, _>>()?;
    if info.is_empty() {
        return Err(format!("La tabla «{table}» no existe o no tiene columnas.").into());
    }

    let mut columns = Vec::with_capacity(info.len());
    let mut pk_order: Vec<(i32, String)> = Vec::new();
    for (name, ty, pk) in &info {
        columns.push(DataColumn { name: name.clone(), kind: sqlite_kind(ty) });
        if *pk > 0 {
            pk_order.push((*pk, name.clone()));
        }
    }
    pk_order.sort();
    let pk: Vec<String> = pk_order.into_iter().map(|(_, n)| n).collect();
    Ok(DataShape { table: qualified.to_string(), columns, pk })
}

/// La forma de una tabla de datos y cuántas filas tiene, sin leer ninguna.
pub fn read_table_shape(path: &str, qualified: &str) -> DbResult<(DataShape, i64)> {
    let table = qualified.rsplit('.').next().unwrap_or(qualified).to_string();
    let quoted = format!("\"{}\"", table.replace('"', "\"\""));
    let conn = open_ro(path)?;
    let forma = lee_la_forma(&conn, &table, qualified)?;
    let count: i64 = conn.query_row(&format!("SELECT COUNT(*) FROM {quoted}"), [], |r| r.get(0))?;
    Ok((forma, count))
}

/// Recorre TODAS las filas de una tabla sin tenerlas a la vez.
///
/// Aquí **no hacen falta páginas**, y conviene decir por qué: `query_map` de
/// rusqlite devuelve un iterador que va pidiéndole las filas al motor según se
/// consumen, así que la memoria ya es de una fila cada vez. Lo que había antes
/// era un `.collect()` al final, que es lo que las juntaba todas.
///
/// Los otros tres motores sí pasan por páginas porque sus drivers devuelven la
/// consulta ENTERA, y pedir un millón de filas de golpe es justo lo que no cabe.
/// Mismo problema, dos soluciones, porque las herramientas no son las mismas.
pub fn for_each_row(
    path: &str,
    qualified: &str,
    mut f: impl FnMut(&[Option<String>]),
) -> DbResult<DataShape> {
    let table = qualified.rsplit('.').next().unwrap_or(qualified).to_string();
    let quoted = format!("\"{}\"", table.replace('"', "\"\""));
    let conn = open_ro(path)?;
    let forma = lee_la_forma(&conn, &table, qualified)?;

    let collist = forma
        .columns
        .iter()
        .map(|c| format!("\"{}\"", c.name.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(", ");
    let n = forma.columns.len();
    let mut s2 = conn.prepare(&format!("SELECT {collist} FROM {quoted}"))?;
    let mut filas = s2.query([])?;
    while let Some(row) = filas.next()? {
        let mut cells = Vec::with_capacity(n);
        for i in 0..n {
            cells.push(cell_to_text(row.get_ref(i)?));
        }
        f(&cells);
    }
    Ok(forma)
}

pub fn read_table_data(path: &str, qualified: &str) -> DbResult<DataTable> {
    // "main.clientes" -> "clientes"
    let table = qualified.rsplit('.').next().unwrap_or(qualified).to_string();
    let quoted = format!("\"{}\"", table.replace('"', "\"\""));
    let conn = open_ro(path)?;

    let forma = lee_la_forma(&conn, &table, qualified)?;
    let (columns, pk) = (forma.columns.clone(), forma.pk.clone());

    // ¿Demasiado grande? No la comparamos (sería parcial y peligroso).
    let count: i64 = conn.query_row(&format!("SELECT COUNT(*) FROM {quoted}"), [], |r| r.get(0))?;
    if count > DATA_ROW_CAP {
        return Ok(DataTable::too_big(qualified, columns, pk));
    }

    // Filas.
    let collist = columns
        .iter()
        .map(|c| format!("\"{}\"", c.name.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(", ");
    let sel = format!("SELECT {collist} FROM {quoted}");
    let mut s2 = conn.prepare(&sel)?;
    let n = columns.len();
    let rows: Vec<Vec<Option<String>>> = s2
        .query_map([], |row| {
            let mut cells = Vec::with_capacity(n);
            for i in 0..n {
                cells.push(cell_to_text(row.get_ref(i)?));
            }
            Ok(cells)
        })?
        .collect::<Result<_, _>>()?;

    Ok(DataTable { table: qualified.to_string(), columns, pk, rows, truncated: false })
}

#[cfg(test)]
mod tests {
    #[test]
    fn saca_el_where_de_un_indice_parcial() {
        assert_eq!(
            parse_index_filter("CREATE INDEX i ON t (a) WHERE activo = 1"),
            Some("activo = 1".to_string())
        );
        // El punto y coma del final no es parte de la condicion.
        assert_eq!(
            parse_index_filter("CREATE INDEX i ON t (a) WHERE b > 0;"),
            Some("b > 0".to_string())
        );
        // Sin WHERE no hay filtro.
        assert_eq!(parse_index_filter("CREATE INDEX i ON t (a)"), None);
        // Un WHERE dentro de una cadena no cuenta.
        assert_eq!(parse_index_filter("CREATE INDEX i ON t (a) WHERE x = 'where'"),
                   Some("x = 'where'".to_string()));
        assert_eq!(parse_index_filter("CREATE INDEX i ON t (nota) -- WHERE no\n"), None);
        // Ni uno pegado a otra palabra.
        assert_eq!(parse_index_filter("CREATE INDEX i ON t (wherever)"), None);
    }

    #[test]
    fn lee_el_sentido_de_cada_columna_de_una_base_de_verdad() {
        let dir = std::env::temp_dir().join(format!("schemir_ixd_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("d.db");
        let _ = std::fs::remove_file(&path);
        {
            let c = Connection::open(&path).unwrap();
            c.execute_batch(
                "CREATE TABLE evento (id INTEGER PRIMARY KEY, fecha TEXT, sala TEXT);
                 CREATE INDEX ix_mixto ON evento (sala, fecha DESC);
                 CREATE INDEX ix_sube ON evento (fecha);",
            )
            .unwrap();
        }
        let sch = read_schema(&path.to_string_lossy()).unwrap();

        let m = sch.indexes.iter().find(|i| i.name == "ix_mixto").expect("falta ix_mixto");
        assert_eq!(m.columns, vec!["sala".to_string(), "fecha".to_string()]);
        assert_eq!(m.descending, vec![false, true], "solo la segunda baja: {m:?}");
        assert_eq!(m.key_signature(), "sala,fecha DESC");

        // Y el que no lleva sentido no inventa ninguno.
        let a = sch.indexes.iter().find(|i| i.name == "ix_sube").expect("falta ix_sube");
        assert_eq!(a.key_signature(), "fecha");

        // `index_xinfo` lista ademas las columnas que SQLite pega por dentro
        // (el rowid); si el filtro por `key` fallara, apareceria aqui.
        assert_eq!(a.columns.len(), 1, "se colo una columna interna: {a:?}");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn lee_un_indice_parcial_de_una_base_de_verdad() {
        let dir = std::env::temp_dir().join(format!("schemir_ixp_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("p.db");
        let _ = std::fs::remove_file(&path);
        {
            let c = Connection::open(&path).unwrap();
            c.execute_batch(
                "CREATE TABLE tarea (id INTEGER PRIMARY KEY, titulo TEXT, hecha INTEGER);
                 CREATE INDEX ix_pendientes ON tarea (titulo) WHERE hecha = 0;
                 CREATE INDEX ix_todas ON tarea (hecha);",
            )
            .unwrap();
        }
        let sch = read_schema(&path.to_string_lossy()).unwrap();
        let p = sch.indexes.iter().find(|i| i.name == "ix_pendientes").expect("falta el parcial");
        assert_eq!(p.filter.as_deref(), Some("hecha = 0"), "{:?}", p);
        assert_eq!(p.columns, vec!["titulo".to_string()]);
        let t = sch.indexes.iter().find(|i| i.name == "ix_todas").expect("falta el normal");
        assert_eq!(t.filter, None, "un indice sin WHERE no debe traer filtro");
        let _ = std::fs::remove_file(&path);
    }

    use super::*;

    #[test]
    fn lee_disparadores_de_sqlite() {
        // Crea una base temporal con un trigger y confirma que read_schema lo lee.
        let path = std::env::temp_dir().join(format!("schemir_trg_{}.db", std::process::id()));
        let p = path.to_string_lossy().into_owned();
        let _ = std::fs::remove_file(&p);
        {
            let conn = Connection::open(&p).unwrap();
            conn.execute_batch(
                "CREATE TABLE t(id INTEGER PRIMARY KEY, n TEXT);\
                 CREATE TABLE log(msg TEXT);\
                 CREATE TRIGGER trg_ins AFTER INSERT ON t BEGIN INSERT INTO log(msg) VALUES('x'); END;",
            )
            .unwrap();
        }
        let schema = read_schema(&p).unwrap();
        let _ = std::fs::remove_file(&p);
        assert_eq!(schema.triggers.len(), 1, "debe leer 1 disparador");
        let tr = &schema.triggers[0];
        assert_eq!(tr.name, "trg_ins");
        assert_eq!(tr.table, "main.t");
        assert!(tr.definition.to_uppercase().contains("CREATE TRIGGER"), "def: {}", tr.definition);
    }

    #[test]
    fn compara_datos_sqlite_end_to_end() {
        use schemir_core::{compare_table_data, Dialect};
        let path = std::env::temp_dir().join(format!("schemir_data_{}.db", std::process::id()));
        let p = path.to_string_lossy().into_owned();
        let _ = std::fs::remove_file(&p);
        {
            let conn = Connection::open(&p).unwrap();
            conn.execute_batch(
                "CREATE TABLE cli(id INTEGER PRIMARY KEY, nombre TEXT, saldo REAL);\
                 INSERT INTO cli VALUES (1,'Ana',10.5),(2,'Beto',0);",
            )
            .unwrap();
        }
        let dt = read_table_data(&p, "main.cli").unwrap();
        let _ = std::fs::remove_file(&p);
        assert_eq!(dt.pk, vec!["id".to_string()]);
        assert_eq!(dt.columns.len(), 3);
        assert_eq!(dt.rows.len(), 2);
        // Comparar contra una tabla vacía → 2 INSERT, con tipos bien entrecomillados.
        let empty = DataTable { table: "main.cli".into(), columns: dt.columns.clone(), pk: dt.pk.clone(), rows: vec![], truncated: false };
        let c = compare_table_data(&dt, &empty, Dialect::Sqlite);
        assert_eq!(c.only_in_left, 2);
        assert!(c.dml.contains("INSERT INTO \"main\".\"cli\""), "{}", c.dml);
        assert!(c.dml.contains("'Ana'"), "{}", c.dml); // texto entrecomillado
        assert!(c.dml.contains("10.5"), "{}", c.dml); // número sin comillas
    }

    /// El script de DATOS, **aplicado**, contra SQLite.
    ///
    /// La de arriba mira el SQL que SALE —que `'Ana'` lleva comillas y `10.5` no—
    /// y ahí se queda. Eso es comprobar que el freno está puesto sin pisarlo, y
    /// en los otros tres motores pisarlo sacó un fallo cada vez: la contrabarra
    /// de MySQL que guardaba un tabulador, el `money` y los arrays de PostgreSQL
    /// sin comillas, y el emoji que en SQL Server se convertía en `??`. Ninguno
    /// daba error; los tres dejaban otro dato encima del bueno.
    ///
    /// Esta pisa: dos tablas que se diferencian en una fila de cada clase, se le
    /// pide a Schemir el script que las iguala, se APLICA, y después las dos
    /// tienen que salir idénticas.
    ///
    /// Y a diferencia de sus tres hermanas, esta NO lleva `#[ignore]`: SQLite no
    /// necesita servidor, así que corre en cada `cargo test` y en CI.
    #[test]
    fn el_script_de_datos_aplicado_deja_las_dos_tablas_iguales() {
        use schemir_core::{compare_table_data, Dialect};
        let path = std::env::temp_dir().join(format!("schemir_sincro_{}.db", std::process::id()));
        let p = path.to_string_lossy().into_owned();
        let _ = std::fs::remove_file(&p);

        // El fichero se crea antes a mano: `apply_script` se niega a aplicar sobre
        // una base que no existe, y eso es una guardia a propósito —no vaya a ser
        // que una ruta mal escrita acabe creando una base nueva en silencio—.
        Connection::open(&p).expect("no se pudo crear la base de prueba");

        let ruta = concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/semillas/sqlite-sincro.sql");
        let semilla = std::fs::read_to_string(ruta).unwrap_or_else(|e| panic!("no se pudo leer {ruta}: {e}"));
        apply_script(&p, &semilla).unwrap_or_else(|e| panic!("sembrando el escenario: {e}"));

        let a = read_table_data(&p, "main.sincro_a").expect("no se pudo leer A");
        let b = read_table_data(&p, "main.sincro_b").expect("no se pudo leer B");

        // Primero, que el escenario sea el que se cree que es. Si esto falla, lo
        // que está mal es la semilla, y conviene saberlo antes de culpar al
        // script: una de cada clase.
        let antes = compare_table_data(&a, &b, Dialect::Sqlite);
        assert_eq!(
            (antes.equal, antes.different, antes.only_in_left, antes.only_in_right),
            (2, 1, 1, 1),
            "el escenario no es el esperado: {antes:?}"
        );
        assert!(!antes.dml.trim().is_empty(), "no se generó ningún script de datos");
        assert!(!antes.dml_truncated, "el script salió cortado, así que no prueba nada entero");

        apply_script(&p, &antes.dml)
            .unwrap_or_else(|e| panic!("SQLite RECHAZÓ el script de datos: {e}\n{}", antes.dml));

        // Y ahora lo que de verdad se quería saber. Se relee del fichero: dar por
        // bueno lo que el script decía que iba a hacer sería comprobar el freno
        // sin pisarlo otra vez.
        let b2 = read_table_data(&p, "main.sincro_b").expect("no se pudo releer B");
        let despues = compare_table_data(&a, &b2, Dialect::Sqlite);
        let _ = std::fs::remove_file(&p);
        assert_eq!(
            (despues.equal, despues.different, despues.only_in_left, despues.only_in_right),
            (4, 0, 0, 0),
            "aplicar el script NO dejó las dos tablas iguales: {despues:?}\nel script fue:\n{}",
            antes.dml
        );
    }

    /// Un CHECK de columna, sin nombre porque SQLite no los bautiza.
    #[test]
    fn saca_un_check_de_columna() {
        let c = parse_checks("CREATE TABLE t(edad INTEGER CHECK (edad >= 0))", "main.t");
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].definition, "edad >= 0");
        assert_eq!(c[0].table, "main.t");
        assert!(c[0].system_named, "sin CONSTRAINT delante no lo bautizo nadie");
        assert_eq!(c[0].name, "");
    }

    /// Con `CONSTRAINT` delante si tiene nombre, y es el que hay que guardar.
    #[test]
    fn saca_el_nombre_del_constraint() {
        let c = parse_checks(
            "CREATE TABLE t(a INT, CONSTRAINT ck_a CHECK (a > 0), CONSTRAINT \"ck b\" CHECK (a < 9))",
            "main.t",
        );
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].name, "ck_a");
        assert!(!c[0].system_named);
        assert_eq!(c[1].name, "ck b", "con comillas y con un espacio dentro");
        assert!(!c[1].system_named);
    }

    /// Una coma corta el `CONSTRAINT`: ese nombre era de otra cosa y el CHECK
    /// que venga despues NO debe quedarse con el.
    #[test]
    fn la_coma_corta_el_nombre_pendiente() {
        let c = parse_checks(
            "CREATE TABLE t(a INT, CONSTRAINT uq_a UNIQUE (a), b INT CHECK (b > 0))",
            "main.t",
        );
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].name, "", "uq_a era del UNIQUE, no de este CHECK");
        assert!(c[0].system_named);
    }

    /// La expresion puede llevar sus propios parentesis, y hay que llevarse
    /// TODA la expresion y no pararse en el primer cierre.
    #[test]
    fn cuenta_los_parentesis_de_dentro() {
        let c = parse_checks(
            "CREATE TABLE t(a INT CHECK (a IN (1, 2, (3 + 4))), b INT CHECK (b > 0))",
            "main.t",
        );
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].definition, "a IN (1, 2, (3 + 4))");
        assert_eq!(c[1].definition, "b > 0");
    }

    /// El caso que tumba a un buscador ingenuo: un parentesis DENTRO de una
    /// cadena. Si no se salta lo que hay entre comillas, el conteo se descuadra
    /// y a partir de ahi todo sale mal.
    #[test]
    fn un_parentesis_dentro_de_una_cadena_no_cuenta() {
        let c = parse_checks(
            "CREATE TABLE t(s TEXT CHECK (s <> ')' AND s <> '('), b INT CHECK (b > 0))",
            "main.t",
        );
        assert_eq!(c.len(), 2, "el de despues se pierde si el conteo se descuadra");
        assert_eq!(c[0].definition, "s <> ')' AND s <> '('");
        assert_eq!(c[1].definition, "b > 0");
    }

    /// Y la palabra CHECK dentro de una cadena no es un CHECK.
    #[test]
    fn la_palabra_check_dentro_de_una_cadena_no_cuenta() {
        let c = parse_checks(
            "CREATE TABLE t(s TEXT DEFAULT 'CHECK (mentira)', b INT CHECK (b > 0))",
            "main.t",
        );
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].definition, "b > 0");
    }

    /// La comilla se escapa repitiendola, y al verla no hay que creerse que la
    /// cadena se ha cerrado.
    #[test]
    fn la_comilla_repetida_no_cierra_la_cadena() {
        let c = parse_checks(
            "CREATE TABLE t(s TEXT CHECK (s <> 'O''Brien)'), b INT CHECK (b > 0))",
            "main.t",
        );
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].definition, "s <> 'O''Brien)'");
        assert_eq!(c[1].definition, "b > 0");
    }

    /// Un identificador entre comillas puede llevar dentro un parentesis, o la
    /// palabra check, y sigue sin ser ninguna de las dos cosas.
    #[test]
    fn un_identificador_entre_comillas_tampoco_cuenta() {
        let c = parse_checks(
            "CREATE TABLE t(\"ra)ro\" INT, \"check\" INT, b INT CHECK (\"ra)ro\" > 0))",
            "main.t",
        );
        assert_eq!(c.len(), 1, "ni el parentesis ni la palabra check de los nombres");
        assert_eq!(c[0].definition, "\"ra)ro\" > 0");
    }

    /// Lo que esta comentado no esta.
    #[test]
    fn los_comentarios_no_cuentan() {
        let ddl = "CREATE TABLE t(\n  a INT, -- CHECK (mentira)\n  /* CHECK (otra mentira) */\n  b INT CHECK (b > 0)\n)";
        let c = parse_checks(ddl, "main.t");
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].definition, "b > 0");
    }

    /// Una tabla sin ningun CHECK no devuelve ninguno, y un DDL al que le falta
    /// el cierre no cuelga ni inventa.
    #[test]
    fn sin_checks_no_hay_checks() {
        assert!(parse_checks("CREATE TABLE t(a INT, b TEXT)", "main.t").is_empty());
        assert!(parse_checks("CREATE TABLE t(a INT CHECK (a > 0", "main.t").is_empty());
        assert!(parse_checks("", "main.t").is_empty());
    }

    /// Y con una base de verdad, de punta a punta.
    #[test]
    fn lee_los_checks_de_una_base_de_verdad() {
        let path = std::env::temp_dir().join(format!("schemir_ck_{}.db", std::process::id()));
        let p = path.to_string_lossy().into_owned();
        let _ = std::fs::remove_file(&p);
        {
            let conn = Connection::open(&p).unwrap();
            conn.execute_batch(
                "CREATE TABLE persona(\
                   id INTEGER PRIMARY KEY,\
                   edad INTEGER CHECK (edad BETWEEN 0 AND 150),\
                   estado TEXT CONSTRAINT ck_estado CHECK (estado IN ('alta','baja')),\
                   CONSTRAINT ck_pareja CHECK (edad > 0 OR estado = 'baja'));\
                 CREATE TABLE simple(id INTEGER PRIMARY KEY, n TEXT);",
            )
            .unwrap();
        }
        let schema = read_schema(&p).unwrap();
        let _ = std::fs::remove_file(&p);

        let mut de_persona: Vec<_> = schema
            .checks
            .iter()
            .filter(|c| c.table.ends_with("persona"))
            .collect();
        de_persona.sort_by(|a, b| a.definition.cmp(&b.definition));
        assert_eq!(de_persona.len(), 3, "{:?}", schema.checks);
        assert_eq!(de_persona[0].definition, "edad > 0 OR estado = 'baja'");
        assert_eq!(de_persona[0].name, "ck_pareja");
        assert_eq!(de_persona[1].definition, "edad BETWEEN 0 AND 150");
        assert!(de_persona[1].system_named, "este no lleva CONSTRAINT");
        assert_eq!(de_persona[2].definition, "estado IN ('alta','baja')");
        assert_eq!(de_persona[2].name, "ck_estado");
        assert!(
            !schema.checks.iter().any(|c| c.table.ends_with("simple")),
            "la tabla sin CHECK no debe traer ninguno"
        );
    }

    /// Que los CHECK lleguen cambia TAMBIEN el comparador, no solo el
    /// disenador: los dos usan este mismo lector. Antes, dos bases SQLite que
    /// solo se diferenciaban en un CHECK salian iguales, porque al comparador
    /// le llegaba la lista vacia por los dos lados. Ya no.
    #[test]
    fn el_comparador_ve_los_checks_de_sqlite() {
        use schemir_core::compare_schemas;
        let dir = std::env::temp_dir();
        let pa = dir.join(format!("schemir_cmpa_{}.db", std::process::id()));
        let pb = dir.join(format!("schemir_cmpb_{}.db", std::process::id()));
        let (a, b) = (pa.to_string_lossy().into_owned(), pb.to_string_lossy().into_owned());
        for (ruta, ddl) in [
            (&a, "CREATE TABLE t(id INTEGER PRIMARY KEY, edad INTEGER CHECK (edad >= 0))"),
            (&b, "CREATE TABLE t(id INTEGER PRIMARY KEY, edad INTEGER CHECK (edad >= 18))"),
        ] {
            let _ = std::fs::remove_file(ruta);
            Connection::open(ruta).unwrap().execute_batch(ddl).unwrap();
        }
        let izq = read_schema(&a).unwrap();
        let der = read_schema(&b).unwrap();
        let _ = std::fs::remove_file(&a);
        let _ = std::fs::remove_file(&b);

        let d = compare_schemas(&izq, &der);
        assert!(
            d.objects.iter().any(|o| format!("{:?}", o).contains("18")),
            "la diferencia del CHECK tiene que salir: {:?}",
            d.objects
        );
    }

    /// El contrato que usa el disenador al traerse una base.
    ///
    /// No basta con que el lector «funcione»: el disenador lee este JSON por el
    /// NOMBRE de cada campo, asi que renombrar uno en Rust le rompe el
    /// importador sin que nada mas se entere. Esta prueba fija las dos cosas:
    /// los valores y como se llaman.
    #[test]
    fn el_esquema_leido_trae_lo_que_el_disenador_necesita() {
        let path = std::env::temp_dir().join(format!("schemir_imp_{}.db", std::process::id()));
        let p = path.to_string_lossy().into_owned();
        let _ = std::fs::remove_file(&p);
        {
            let conn = Connection::open(&p).unwrap();
            conn.execute_batch(
                "CREATE TABLE autor(\
                   id INTEGER PRIMARY KEY AUTOINCREMENT,\
                   nombre TEXT NOT NULL,\
                   activo INTEGER NOT NULL DEFAULT 1,\
                   edad INTEGER CHECK (edad >= 0));\
                 CREATE TABLE articulo(\
                   id INTEGER PRIMARY KEY AUTOINCREMENT,\
                   autor_id INTEGER NOT NULL REFERENCES autor(id),\
                   titulo VARCHAR(200) NOT NULL,\
                   precio DECIMAL(10,2));\
                 CREATE UNIQUE INDEX ix_titulo ON articulo(titulo);\
                 CREATE INDEX ix_autor ON articulo(autor_id);",
            )
            .unwrap();
        }
        let schema = read_schema(&p).unwrap();
        let _ = std::fs::remove_file(&p);

        let art = schema.tables.iter().find(|t| t.name == "articulo").expect("articulo");
        let aut = schema.tables.iter().find(|t| t.name == "autor").expect("autor");

        // La clave primaria se marca EN LA COLUMNA: es de ahi de donde el
        // disenador saca que columnas van en el compartimento de arriba.
        assert!(aut.columns.iter().find(|c| c.name == "id").unwrap().is_primary_key);
        assert!(!aut.columns.iter().find(|c| c.name == "nombre").unwrap().is_primary_key);
        // El contador, para que la columna llegue marcada como autogenerada.
        assert!(aut.columns.iter().find(|c| c.name == "id").unwrap().identity.is_some());
        // Nulabilidad y valor por defecto.
        let activo = aut.columns.iter().find(|c| c.name == "activo").unwrap();
        assert!(!activo.is_nullable);
        assert_eq!(activo.default_value.as_deref(), Some("1"));
        // El tipo llega YA formateado, que es lo que `dzTipoDeSql` parte.
        let precio = art.columns.iter().find(|c| c.name == "precio").unwrap();
        assert!(precio.data_type.to_lowercase().starts_with("decimal"), "{}", precio.data_type);
        assert!(precio.data_type.contains("10"), "{}", precio.data_type);

        // La foranea, con sus columnas en orden y las tablas CALIFICADAS: el
        // disenador empareja por el nombre calificado.
        let fk = schema.foreign_keys.iter().find(|f| f.from_table.ends_with("articulo")).expect("fk");
        assert_eq!(fk.from_columns, vec!["autor_id".to_string()]);
        assert_eq!(fk.to_columns, vec!["id".to_string()]);
        assert!(fk.to_table.ends_with("autor"), "{}", fk.to_table);
        assert!(fk.from_table.contains('.'), "calificada: {}", fk.from_table);

        let ix = schema.indexes.iter().find(|i| i.name == "ix_titulo").expect("ix_titulo");
        assert!(ix.is_unique);
        assert_eq!(ix.columns, vec!["titulo".to_string()]);
        // Los CHECK si vienen: se sacan del DDL de la tabla, que es el unico
        // sitio donde SQLite los guarda. Las pruebas de `parse_checks` cubren
        // el texto rebuscado; aqui solo se comprueba que llegan hasta arriba.
        let ck = schema.checks.iter().find(|c| c.table.ends_with("autor")).expect("el CHECK de autor");
        assert!(ck.definition.contains("edad"), "{}", ck.definition);
        assert!(ck.system_named, "SQLite no bautiza los CHECK");

        // Y ahora los NOMBRES, que es lo que el disenador escribe en su codigo.
        let j = serde_json::to_value(&schema).unwrap();
        let t0 = &j["tables"][0];
        for k in ["schema", "name", "columns"] {
            assert!(t0.get(k).is_some(), "falta tables[].{k}");
        }
        let c0 = &t0["columns"][0];
        for k in ["name", "data_type", "is_nullable", "default_value", "ordinal", "is_primary_key", "identity"] {
            assert!(c0.get(k).is_some(), "falta columns[].{k}");
        }
        let f0 = &j["foreign_keys"][0];
        for k in ["name", "from_table", "from_columns", "to_table", "to_columns", "system_named"] {
            assert!(f0.get(k).is_some(), "falta foreign_keys[].{k}");
        }
        let i0 = &j["indexes"][0];
        for k in ["name", "table", "columns", "is_unique", "system_named"] {
            assert!(i0.get(k).is_some(), "falta indexes[].{k}");
        }
        assert!(j["checks"].is_array(), "falta el array checks");
        // Como SQLite no da ninguno, los nombres de sus campos se fijan sobre
        // uno hecho a mano: el disenador los lee igual venga del motor que
        // venga, y de otro modo este contrato se quedaria sin comprobar.
        let ck = serde_json::to_value(schemir_core::CheckConstraint {
            name: "ck".into(), system_named: false, table: "main.t".into(), definition: "x > 0".into(),
        })
        .unwrap();
        for k in ["name", "table", "definition"] {
            assert!(ck.get(k).is_some(), "falta checks[].{k}");
        }
    }
}
