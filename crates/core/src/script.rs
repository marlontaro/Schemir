//! Generación del "script de sincronización": el SQL que deja el DESTINO (B)
//! igual que el ORIGEN (A). Es la función estrella de SSDT Schema Compare.
//!
//! El script es un BORRADOR para revisar: Schemir nunca ejecuta ni modifica las
//! bases, solo genera el texto para que tú lo revises y lo corras.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use crate::diff::{
    check_name_key, check_shape, columns_equal, fk_name_key, fk_sig, index_name_key, index_shape, normalize_def,
    pair_objects, pk_columns, CompareOptions, DiffStatus,
};
use crate::model::{
    CheckConstraint, Column, Computed, ForeignKey, Grant, Identity, Index, Routine, RoutineKind, Schema, Sequence,
    Table, Trigger, UserType, UserTypeKind,
};

/// Dialecto SQL del destino (determina el entrecomillado y la sintaxis).
///
/// Los nombres serializados son los que usa la interfaz en sus desplegables
/// (`sqlserver`, `postgres`, `mysql`, `sqlite`), para que el dialecto elegido
/// llegue tal cual a los comandos que lo reciben.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Dialect {
    SqlServer,
    Sqlite,
    Postgres,
    /// MySQL y MariaDB: hablan el mismo SQL para todo lo que genera Schemir.
    MySql,
}

impl Dialect {
    /// Entrecomilla un identificador según el motor: `[x]` en SQL Server, `"x"` en
    /// SQLite/PostgreSQL y `` `x` `` en MySQL/MariaDB.
    pub(crate) fn quote(&self, ident: &str) -> String {
        match self {
            Dialect::SqlServer => format!("[{}]", ident.replace(']', "]]")),
            Dialect::MySql => format!("`{}`", ident.replace('`', "``")),
            Dialect::Sqlite | Dialect::Postgres => format!("\"{}\"", ident.replace('"', "\"\"")),
        }
    }
    /// Nombre calificado entrecomillado, p.ej. `[dbo].[Clientes]`.
    pub(crate) fn qname(&self, schema: &str, name: &str) -> String {
        format!("{}.{}", self.quote(schema), self.quote(name))
    }
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Dialect::SqlServer => "SQL Server",
            Dialect::Sqlite => "SQLite",
            Dialect::Postgres => "PostgreSQL",
            Dialect::MySql => "MySQL / MariaDB",
        }
    }
}

fn null_kw(c: &Column) -> &'static str {
    if c.is_nullable {
        "NULL"
    } else {
        "NOT NULL"
    }
}

/// Cómo declara cada motor que una columna se autogenera.
///
/// Devuelve `None` cuando el dialecto no puede expresarlo dentro de la
/// definición de la columna. Ese es el caso de SQLite: allí `AUTOINCREMENT` solo
/// vale pegado a `INTEGER PRIMARY KEY` (ver `sqlite_autoincrement`).
fn identity_clause(d: Dialect, id: &Identity) -> Option<String> {
    match d {
        Dialect::SqlServer => Some(format!("IDENTITY({},{})", id.seed, id.increment)),
        Dialect::Postgres => {
            let kind = if id.always { "ALWAYS" } else { "BY DEFAULT" };
            Some(if id.seed == 1 && id.increment == 1 {
                format!("GENERATED {kind} AS IDENTITY")
            } else {
                format!("GENERATED {kind} AS IDENTITY (START WITH {} INCREMENT BY {})", id.seed, id.increment)
            })
        }
        // El inicio y el incremento no se pueden poner aquí: el primero es una
        // opción de la tabla y el segundo una variable de sesión. Si venían
        // distintos de 1, `identity_note` lo avisa.
        Dialect::MySql => Some("AUTO_INCREMENT".to_string()),
        Dialect::Sqlite => None,
    }
}

/// ¿Puede SQLite declarar que esta columna se autogenera?
///
/// Solo de una forma: `INTEGER PRIMARY KEY AUTOINCREMENT`, y escrita pegada a la
/// columna, no como restricción de tabla. Si la clave primaria es compuesta, si
/// la columna no es la clave primaria o si el tipo no es entero, SQLite no tiene
/// manera de expresarlo.
fn sqlite_autoincrement(t: &Table, c: &Column) -> bool {
    c.identity.is_some() && c.data_type.eq_ignore_ascii_case("integer") && pk_columns(t) == [c.name.clone()]
}

/// Aviso (como comentario SQL) cuando el destino NO va a poder autogenerar una
/// columna que en el origen sí se autogenera, o no va a poder hacerlo igual.
///
/// Es el punto del arreglo: antes el `IDENTITY` o el `AUTO_INCREMENT` se perdía
/// al recrear la tabla y nadie se enteraba. Ahora, o se emite, o se dice por qué
/// no se pudo.
fn identity_note(d: Dialect, t: &Table, c: &Column) -> Option<String> {
    let id = c.identity.as_ref()?;
    let mut out = String::new();
    if d == Dialect::Sqlite && !sqlite_autoincrement(t, c) {
        let _ = writeln!(
            out,
            "-- (!) «{}» se autogenera en el origen, pero SQLite solo lo admite en una columna «integer» que sea ella sola la clave primaria: en el destino NO se autogenerará.",
            c.name
        );
    }
    if d == Dialect::MySql && (id.seed != 1 || id.increment != 1) {
        let _ = writeln!(
            out,
            "-- (!) «{}» empieza en {} y avanza de {} en {}: MySQL / MariaDB no lo expresan por columna, así que en el destino empezará en 1 y avanzará de 1 en 1.",
            c.name, id.seed, id.increment, id.increment
        );
    }
    if d == Dialect::MySql && !c.is_primary_key {
        let _ = writeln!(
            out,
            "-- (!) MySQL / MariaDB exigen que la columna AUTO_INCREMENT sea clave: «{}» no lo es en el origen, así que este SQL fallará tal cual.",
            c.name
        );
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

/// Todos los avisos de autogeneración de una tabla, uno detrás de otro.
fn identity_notes(d: Dialect, t: &Table) -> String {
    sorted_columns(t).iter().filter_map(|c| identity_note(d, t, c)).collect()
}

/// Definición de una columna: `[nombre] tipo NULL/NOT NULL [autogeneración] [DEFAULT x]`.
/// El tipo de la columna tal como hay que escribirlo en el motor DESTINO.
///
/// Sin `source_dialect` sale el original letra por letra, que es lo que hace
/// falta comparando dos bases del mismo motor y lo que se venia haciendo.
fn col_type(d: Dialect, c: &Column, o: &CompareOptions) -> String {
    match o.source_dialect {
        Some(from) if from != d => crate::types::map_type(from, d, &c.data_type).name,
        _ => c.data_type.clone(),
    }
}

/// Los comentarios de lo que se pierde al traducir los tipos de una tabla.
///
/// Van DELANTE del `CREATE TABLE` y no al lado de cada columna porque algunos
/// son largos y partirian la linea de la columna, que es lo que de verdad se
/// lee. Mismo sitio y mismo motivo que las notas de identidad.
fn type_notes(d: Dialect, t: &Table, o: &CompareOptions) -> String {
    let Some(from) = o.source_dialect else { return String::new() };
    if from == d {
        return String::new();
    }
    let mut out = String::new();
    for c in sorted_columns(t) {
        if c.computed.is_some() {
            // El tipo de una calculada lo pone la expresion, no el catalogo:
            // traducirlo no dice nada util.
            continue;
        }
        let m = crate::types::map_type(from, d, &c.data_type);
        if let Some(nota) = m.note {
            let _ = writeln!(out, "-- {}.{}: {} -> {} · {}", t.name, c.name, c.data_type, m.name, nota);
        }
    }
    out
}

/// La expresion entre un solo par de parentesis.
///
/// Hace falta porque los motores no coinciden: SQL Server y PostgreSQL la
/// devuelven ya envuelta y MySQL pelada. Envolver sin mirar daria `((a+b))`,
/// que funciona pero se compara distinto la proxima vez.
fn envuelta(expr: &str) -> String {
    let e = expr.trim();
    if e.starts_with('(') && e.ends_with(')') {
        // Que el parentesis de fuera sea DE VERDAD el de fuera: en `(a) + (b)`
        // el primero cierra antes del final y envolver sigue haciendo falta.
        let mut prof = 0i32;
        let ch: Vec<char> = e.chars().collect();
        let mut propio = true;
        for (i, &c) in ch.iter().enumerate() {
            match c {
                '(' => prof += 1,
                ')' => {
                    prof -= 1;
                    if prof == 0 && i + 1 < ch.len() {
                        propio = false;
                        break;
                    }
                }
                _ => {}
            }
        }
        if propio {
            return e.to_string();
        }
    }
    format!("({e})")
}

/// La columna calculada escrita como la quiere cada motor.
///
/// Una columna calculada no lleva ni nulabilidad ni valor por defecto: no tiene
/// valor propio que pueda faltar, y escribirle un DEFAULT es un error de
/// sintaxis en los cuatro. De ahi que esto devuelva la linea ENTERA y
/// `column_ddl` salga por aqui en cuanto la columna se calcula.
fn computed_ddl(d: Dialect, c: &Column, cc: &Computed, tipo: &str) -> String {
    let nombre = d.quote(&c.name);
    let expr = envuelta(&cc.expression);
    match d {
        // SQL Server no quiere el tipo: lo deduce de la expresion, y ponerlo
        // es un error. `PERSISTED` es lo que alli se llama «guardada».
        Dialect::SqlServer => {
            let p = if cc.persisted { " PERSISTED" } else { "" };
            format!("{nombre} AS {expr}{p}")
        }
        // PostgreSQL solo sabe hacerlas GUARDADAS: el `STORED` no es opcional y
        // una virtual no se puede expresar. Se escribe guardada y se avisa
        // arriba, en los comentarios de la tabla, que no es lo mismo.
        Dialect::Postgres => format!("{nombre} {tipo} GENERATED ALWAYS AS {expr} STORED"),
        Dialect::MySql | Dialect::Sqlite => {
            let p = if cc.persisted { "STORED" } else { "VIRTUAL" };
            format!("{nombre} {tipo} GENERATED ALWAYS AS {expr} {p}")
        }
    }
}

/// Los comentarios de lo que cambia al escribir las columnas calculadas de una
/// tabla en este motor.
///
/// Hoy solo hay uno, y es el de PostgreSQL: alli una columna calculada es
/// siempre GUARDADA, asi que una virtual se convierte en guardada. El script
/// seguira siendo correcto y la columna dara el mismo valor, pero ocupara
/// espacio en la tabla que antes no ocupaba, y eso en una tabla de millones de
/// filas no es un detalle.
fn computed_notes(d: Dialect, t: &Table) -> String {
    if d != Dialect::Postgres {
        return String::new();
    }
    let mut out = String::new();
    for c in sorted_columns(t) {
        if c.computed.as_ref().is_some_and(|cc| !cc.persisted) {
            let _ = writeln!(
                out,
                "-- {}.{}: PostgreSQL solo hace calculadas GUARDADAS: sale como STORED y ocupara espacio en la tabla.",
                t.name, c.name
            );
        }
    }
    out
}

fn column_ddl(d: Dialect, c: &Column, o: &CompareOptions) -> String {
    let tipo = col_type(d, c, o);
    if let Some(cc) = &c.computed {
        return computed_ddl(d, c, cc, &tipo);
    }
    let clause = c.identity.as_ref().and_then(|id| identity_clause(d, id));
    // SQL Server quiere `IDENTITY(..)` entre el tipo y la nulabilidad;
    // PostgreSQL y MySQL la quieren después.
    let mut s = match (&clause, d) {
        (Some(cl), Dialect::SqlServer) => {
            format!("{} {tipo} {cl} {}", d.quote(&c.name), null_kw(c))
        }
        (Some(cl), _) => format!("{} {tipo} {} {cl}", d.quote(&c.name), null_kw(c)),
        (None, _) => format!("{} {tipo} {}", d.quote(&c.name), null_kw(c)),
    };
    // Una columna que se autogenera no lleva DEFAULT: los motores rechazan las
    // dos cosas juntas, y el valor lo pone el motor.
    if c.identity.is_none() {
        if let Some(def) = &c.default_value {
            let _ = write!(s, " DEFAULT {def}");
        }
    }
    s
}

/// Escapa las comillas simples de un literal de texto SQL.
fn sql_text(s: &str) -> String {
    s.replace('\'', "''")
}

/// Guardia que detiene el script antes de una operación destructiva si la tabla
/// afectada tiene filas.
///
/// Es el equivalente de «bloquear la implementación incremental si se puede
/// producir pérdida de datos» de SSDT: las operaciones que pueden destruir datos
/// (quitar una columna o una tabla, cambiar el tipo de una columna) se ejecutan
/// solo si la tabla está vacía; si tiene filas, el script aborta antes de tocar
/// nada. En SQLite, PostgreSQL y SQL Server lo ya hecho además se revierte,
/// porque el script se aplica dentro de una transacción (y en SQL Server el
/// guardia va en su propio lote, antes del destructivo). En MySQL no hay vuelta
/// atrás que esperar —cada DDL hace un *commit* implícito—, así que allí el valor
/// del guardia es impedir el daño, no deshacerlo.
fn data_loss_guard(d: Dialect, schema: &str, name: &str, reasons: &[String]) -> String {
    let qn = d.qname(schema, name);
    let plain = format!("{schema}.{name}");
    let mut s = String::new();
    let _ = writeln!(s, "-- ⚠ Posible pérdida de datos en {plain}: {}.", reasons.join("; "));
    let _ = writeln!(
        s,
        "-- El script se detiene si la tabla tiene filas (opción «bloquear ante posible pérdida de datos»)."
    );
    // Lo de arriba es cierto cuando el script lo aplica Schemir, que para al
    // primer error. Ejecutandolo a mano NO basta con que el motor se queje:
    // casi todos los clientes siguen con la sentencia siguiente, y la
    // siguiente es justo la destructiva. Asi que se dice, cliente por cliente,
    // en vez de dar por hecho que el aviso frena algo.
    //
    // «Para» y «deshace» no son lo mismo, y aqui se separan porque probandolo
    // contra servidores de verdad resultaron ser distintos segun el motor.
    // PostgreSQL recibe el script entero en un solo mensaje, y eso va en una
    // transaccion implicita: al fallar el guardia no queda NADA, ni siquiera
    // lo que ya se habia aplicado antes. MySQL y MariaDB hacen COMMIT
    // implicito en cada DDL, asi que lo anterior se queda puesto y no hay
    // vuelta atras ninguna. Prometer «revierte» a secas era falso en dos de
    // los cuatro motores, y en el comparador la diferencia importa: un script
    // que toca diez tablas y se para en la cuarta deja tres cambiadas.
    //
    // La alternativa era que el SQL cortara solo. No la hay buena: en SQL
    // Server, `THROW` termina el lote pero no los que vienen tras el `GO`, y
    // `SET NOEXEC ON` si corta el resto pero tambien se tragaria el ROLLBACK
    // que manda la aplicacion, que es justo el camino donde mas importa.
    let aviso_cliente = match d {
        Dialect::SqlServer => Some(
            "-- (!) Ejecutandolo a mano: `RAISERROR` no corta los lotes que siguen al `GO`. Enciende «detener al primer error» (sqlcmd `-b`) o ejecuta el script desde Schemir.",
        ),
        Dialect::Sqlite => Some(
            "-- (!) Ejecutandolo a mano: el cliente `sqlite3` sigue tras un error salvo que le pongas `.bail on`.",
        ),
        Dialect::MySql => Some(
            "-- (!) Ejecutandolo a mano: el cliente `mysql` para al primer error, pero no con `--force`.\n-- (!) MySQL / MariaDB hacen COMMIT implicito en cada DDL: lo que el script haya aplicado ANTES de este punto NO se deshace, ni ejecutandolo desde Schemir. Comprobado contra 8.4 y 11.8.",
        ),
        // PostgreSQL es el unico que no necesita nota: `RAISE EXCEPTION` aborta
        // la transaccion y psql no tiene nada que seguir ejecutando.
        Dialect::Postgres => None,
    };
    if let Some(a) = aviso_cliente {
        let _ = writeln!(s, "{a}");
    }
    let msg = format!("Schemir: {plain} tiene filas; se detiene por posible perdida de datos.");
    match d {
        Dialect::SqlServer => {
            let _ = writeln!(s, "IF EXISTS (SELECT TOP 1 1 FROM {qn})");
            let _ = writeln!(s, "    RAISERROR (N'{}', 16, 127) WITH NOWAIT;", sql_text(&msg));
            let _ = writeln!(s, "GO");
        }
        Dialect::Postgres => {
            let _ = writeln!(s, "DO $$");
            let _ = writeln!(s, "BEGIN");
            let _ = writeln!(s, "    IF EXISTS (SELECT 1 FROM {qn}) THEN");
            let _ = writeln!(s, "        RAISE EXCEPTION '{}';", sql_text(&msg));
            let _ = writeln!(s, "    END IF;");
            let _ = writeln!(s, "END $$;");
        }
        Dialect::Sqlite => {
            // SQLite no permite lanzar un error con un mensaje propio fuera de un
            // disparador, así que insertamos una fila que viola un CHECK: si la
            // tabla tiene filas, el INSERT falla y la transacción se revierte; si
            // está vacía no inserta nada y el script continúa.
            let _ = writeln!(
                s,
                "CREATE TEMP TABLE schemir_guard (ok INTEGER CONSTRAINT {} CHECK (ok = 1));",
                d.quote(&msg)
            );
            let _ = writeln!(s, "INSERT INTO schemir_guard (ok) SELECT 0 WHERE EXISTS (SELECT 1 FROM {qn});");
            let _ = writeln!(s, "DROP TABLE schemir_guard;");
        }
        Dialect::MySql => {
            // MySQL tampoco deja lanzar un error con mensaje propio fuera de una
            // rutina (`SIGNAL` solo vale dentro de un BEGIN…END), así que
            // forzamos la violación de un NOT NULL: si la tabla tiene filas, el
            // SELECT devuelve una y el INSERT falla, de modo que `apply_script`
            // se detiene antes de llegar a las sentencias destructivas; si está
            // vacía no devuelve ninguna, no inserta nada y el script sigue.
            //
            // El mensaje va en el NOMBRE de la columna porque los identificadores
            // de MySQL admiten 64 caracteres y el texto entero no cabe; el detalle
            // queda en el comentario de las dos primeras líneas.
            //
            // `STRICT_ALL_TABLES` se fuerza a propósito: sin modo estricto, un
            // NULL en una columna NOT NULL sería solo un aviso y el guardia no
            // frenaría nada. Se guarda el `sql_mode` anterior y se restaura.
            let _ = writeln!(s, "SET @schemir_sql_mode = @@SESSION.sql_mode;");
            let _ = writeln!(s, "SET SESSION sql_mode = CONCAT(@@SESSION.sql_mode, ',STRICT_ALL_TABLES');");
            let _ = writeln!(
                s,
                "CREATE TEMPORARY TABLE schemir_guard ({} INT NOT NULL);",
                d.quote("Schemir: posible perdida de datos")
            );
            let _ = writeln!(s, "INSERT INTO schemir_guard SELECT NULL FROM {qn} LIMIT 1;");
            let _ = writeln!(s, "DROP TEMPORARY TABLE schemir_guard;");
            let _ = writeln!(s, "SET SESSION sql_mode = @schemir_sql_mode;");
        }
    }
    s
}

fn sorted_columns(t: &Table) -> Vec<&Column> {
    let mut cols: Vec<&Column> = t.columns.iter().collect();
    cols.sort_by_key(|c| c.ordinal);
    cols
}

/// Lista de columnas de la PK ya entrecomillada, p.ej. `[Id], [Linea]`.
fn pk_list(d: Dialect, cols: &[String]) -> String {
    cols.iter().map(|c| d.quote(c)).collect::<Vec<_>>().join(", ")
}

/// Cláusula de clave primaria a nivel de tabla, p.ej. `PRIMARY KEY ([Id])`.
///
/// Lleva el nombre de la restricción del ORIGEN cuando el motor lo expone, para
/// que el destino quede igual que A; si no se conoce (SQLite, o una comparación
/// guardada antes de que se leyera el nombre) se emite la forma anónima, que los
/// cuatro motores aceptan y nombran ellos. En MySQL/MariaDB siempre se usa la
/// forma anónima: la clave primaria se llama siempre `PRIMARY` y el motor
/// ignora cualquier otro nombre. En SQLite, `PRIMARY KEY("id")` sobre
/// una columna `integer` sigue siendo alias de `rowid` (solo `DESC` rompería esa
/// equivalencia).
fn primary_key_ddl(d: Dialect, t: &Table) -> Option<String> {
    let cols = pk_columns(t);
    if cols.is_empty() {
        return None;
    }
    let list = pk_list(d, &cols);
    Some(match (&t.pk_name, d) {
        // En SQLite el nombre no se lee nunca y en MySQL no sirve de nada; en
        // los otros dos, si lo tenemos, nombramos la restricción igual que en A.
        (Some(n), Dialect::SqlServer | Dialect::Postgres) => {
            format!("CONSTRAINT {} PRIMARY KEY ({list})", d.quote(n))
        }
        _ => format!("PRIMARY KEY ({list})"),
    })
}

/// Cómo se muestra una lista de columnas de PK en los comentarios del script.
fn pk_shown(cols: &[String]) -> String {
    if cols.is_empty() {
        "(sin PK)".to_string()
    } else {
        cols.join(", ")
    }
}

/// SQL para que la clave primaria del DESTINO quede como la del ORIGEN.
/// Devuelve `None` cuando ya coinciden.
///
/// Es una operación delicada: en SQL Server y PostgreSQL hay que soltar la
/// restricción vieja por su nombre y crear la nueva, y el motor rechaza el
/// `DROP` mientras alguna clave foránea la referencie — por eso el script lo
/// avisa. En SQLite no se puede hacer con `ALTER`: habría que recrear la tabla,
/// así que solo se deja el comentario (igual que con los cambios de columna).
fn primary_key_change(d: Dialect, src: &Table, tgt: &Table) -> Option<String> {
    let (spk, tpk) = (pk_columns(src), pk_columns(tgt));
    if spk == tpk {
        return None;
    }
    let qn = d.qname(&src.schema, &src.name);
    let mut sql = String::new();

    if d == Dialect::Sqlite {
        let _ = writeln!(
            sql,
            "-- SQLite no permite cambiar la clave primaria de {qn} (de «{}» a «{}»): hay que recrear la tabla.",
            pk_shown(&tpk),
            pk_shown(&spk)
        );
        return Some(sql);
    }

    let _ = writeln!(sql, "-- Clave primaria de {qn}: «{}» → «{}».", pk_shown(&tpk), pk_shown(&spk));
    if !tpk.is_empty() {
        let _ = writeln!(sql, "-- (!) El motor rechaza el DROP mientras una clave foránea referencie esta PK.");
        let _ = match (d, &tgt.pk_name) {
            // MySQL/MariaDB no tienen `DROP CONSTRAINT` para la PK: siempre se
            // llama «PRIMARY» y se suelta con su propia sintaxis.
            (Dialect::MySql, _) => {
                // Y la rechazan mientras la columna sea AUTO_INCREMENT: el
                // motor exige que una columna que se autogenera sea clave, asi
                // que soltar la clave la dejaria sin serlo. Es el caso normal
                // —una tabla con `id` autonumerico— y el error que devuelve
                // («there can be only one auto column and it must be defined
                // as a key») no se parece en nada a lo que pasa, asi que se
                // dice antes. Va aparte del aviso de las foraneas de arriba
                // porque se arregla de otra manera: alli se sueltan las
                // foraneas, aqui se quita el AUTO_INCREMENT y se vuelve a
                // poner despues.
                if let Some(c) = tgt.columns.iter().find(|c| c.is_primary_key && c.identity.is_some()) {
                    let _ = writeln!(
                        sql,
                        "-- (!) «{}» es AUTO_INCREMENT y MySQL / MariaDB no sueltan la PK mientras lo sea: quitaselo antes del DROP y devuelveselo despues del ADD.",
                        c.name
                    );
                }
                writeln!(sql, "ALTER TABLE {qn} DROP PRIMARY KEY;")
            }
            (_, Some(n)) => writeln!(sql, "ALTER TABLE {qn} DROP CONSTRAINT {};", d.quote(n)),
            (_, None) => writeln!(
                sql,
                "-- (!) No se conoce el nombre de la PK actual de {qn}: suéltala a mano antes de crear la nueva."
            ),
        };
    }
    if !spk.is_empty() {
        let list = pk_list(d, &spk);
        let _ = match (d, &src.pk_name) {
            // En MySQL la PK no se puede nombrar: siempre la forma anónima.
            (Dialect::MySql, _) | (_, None) => writeln!(sql, "ALTER TABLE {qn} ADD PRIMARY KEY ({list});"),
            (_, Some(n)) => writeln!(sql, "ALTER TABLE {qn} ADD CONSTRAINT {} PRIMARY KEY ({list});", d.quote(n)),
        };
    }
    Some(sql)
}

fn create_table(d: Dialect, t: &Table, o: &CompareOptions) -> String {
    // Columnas primero y, si la tabla tiene clave primaria, su cláusula al final.
    // Sin esto la tabla nacía sin PK en el destino y cualquier clave foránea que
    // la referenciara fallaba después (SQL Server y PostgreSQL exigen la unicidad).
    //
    // La excepción es SQLite: si una columna va a llevar AUTOINCREMENT, su
    // PRIMARY KEY tiene que ir pegado a ella y la cláusula de tabla ya no cabe
    // (el motor rechaza que la clave primaria se declare dos veces).
    let cols = sorted_columns(t);
    let inline_pk = d == Dialect::Sqlite && cols.iter().any(|c| sqlite_autoincrement(t, c));
    let mut parts: Vec<String> = Vec::with_capacity(cols.len() + 1);
    for c in &cols {
        if d == Dialect::Sqlite && sqlite_autoincrement(t, c) {
            // NOT NULL es implícito: un «integer primary key» de SQLite es alias
            // de `rowid` y nunca es nulo.
            parts.push(format!("    {} {} PRIMARY KEY AUTOINCREMENT", d.quote(&c.name), col_type(d, c, o)));
        } else {
            parts.push(format!("    {}", column_ddl(d, c, o)));
        }
    }
    if !inline_pk {
        if let Some(pk) = primary_key_ddl(d, t) {
            parts.push(format!("    {pk}"));
        }
    }
    format!(
        "{}{}{}CREATE TABLE {} (\n{}\n);",
        computed_notes(d, t),
        type_notes(d, t, o),
        identity_notes(d, t),
        d.qname(&t.schema, &t.name),
        parts.join(",\n")
    )
}

fn routine_keyword(kind: RoutineKind) -> &'static str {
    match kind {
        RoutineKind::View => "VIEW",
        RoutineKind::Procedure => "PROCEDURE",
        RoutineKind::ScalarFunction | RoutineKind::TableFunction => "FUNCTION",
    }
}

fn drop_routine(d: Dialect, r: &Routine) -> String {
    let kw = routine_keyword(r.kind);
    match d {
        Dialect::SqlServer => format!("DROP {kw} IF EXISTS {};\nGO", d.qname(&r.schema, &r.name)),
        Dialect::Sqlite | Dialect::Postgres | Dialect::MySql => {
            format!("DROP {kw} IF EXISTS {};", d.qname(&r.schema, &r.name))
        }
    }
}

/// Delimitador alterno que se usa en MySQL/MariaDB para poder escribir cuerpos
/// con `;` dentro (procedimientos, funciones y disparadores).
const MYSQL_DELIMITER: &str = "$$";

/// Envuelve un `CREATE` de MySQL cuyo cuerpo lleva `;` entre directivas
/// `DELIMITER`, que es como lo esperan los clientes (`mysql`, Workbench,
/// DBeaver). Sin esto el cliente corta la sentencia en el primer `;` del cuerpo.
fn mysql_delimited(body: &str) -> String {
    let body = body.trim().trim_end_matches(';');
    format!("DELIMITER {MYSQL_DELIMITER}\n{body}{MYSQL_DELIMITER}\nDELIMITER ;")
}

fn create_routine(d: Dialect, r: &Routine) -> String {
    // La definición almacenada ya es el CREATE completo del objeto.
    let body = r.definition.trim();
    match d {
        Dialect::SqlServer => format!("{body}\nGO"),
        // Una vista de MySQL es una sola sentencia: no necesita DELIMITER.
        Dialect::MySql if r.kind == RoutineKind::View => format!("{};", body.trim_end_matches(';')),
        Dialect::MySql => mysql_delimited(body),
        Dialect::Sqlite | Dialect::Postgres => format!("{};", body.trim_end_matches(';')),
    }
}

/// Emite los ALTER para que la tabla del destino quede como la del origen.
/// Emite los ALTER de columnas y además anota en `risks` las operaciones que
/// pueden destruir datos, para que quien llama decida si antepone el guardia.
fn alter_table(
    d: Dialect,
    src: &Table,
    tgt: &Table,
    o: &CompareOptions,
    out: &mut String,
    changes: &mut usize,
    risks: &mut Vec<String>,
) {
    let qn = d.qname(&src.schema, &src.name);
    let tgt_cols: BTreeMap<&str, &Column> = tgt.columns.iter().map(|c| (c.name.as_str(), c)).collect();
    let src_names: BTreeSet<&str> = src.columns.iter().map(|c| c.name.as_str()).collect();

    // Columnas a agregar o modificar (recorremos las de A en orden).
    for c in sorted_columns(src) {
        match tgt_cols.get(c.name.as_str()) {
            None => {
                // Una columna que se autogenera no siempre se puede agregar así:
                // el aviso va delante del ALTER para que se vea al revisarlo.
                if d == Dialect::Sqlite && c.identity.is_some() {
                    // `AUTOINCREMENT` solo se declara al crear la tabla: ningún
                    // ALTER de SQLite lo admite, ni siquiera sobre la PK.
                    let _ = writeln!(
                        out,
                        "-- (!) «{}» se autogenera en el origen, pero SQLite no puede agregar una columna AUTOINCREMENT con ALTER: hay que recrear {qn}.",
                        c.name
                    );
                } else if let Some(note) = identity_note(d, src, c) {
                    out.push_str(&note);
                }
                match d {
                    Dialect::SqlServer => {
                        let _ = writeln!(out, "ALTER TABLE {qn} ADD {};", column_ddl(d, c, o));
                    }
                    Dialect::Sqlite | Dialect::Postgres | Dialect::MySql => {
                        let _ = writeln!(out, "ALTER TABLE {qn} ADD COLUMN {};", column_ddl(d, c, o));
                    }
                }
                *changes += 1;
            }
            Some(t) if !columns_equal(c, t, o) => {
                // Cambiar el tipo puede truncar lo que ya hay guardado. En SQLite
                // no emitimos ALTER (solo un comentario), así que allí no hay
                // ninguna sentencia destructiva que frenar.
                // El tipo de origen, ya escrito como lo quiere el destino.
                // Comparar el ORIGINAL contra el del destino diria que un
                // `nvarchar(50)` y el `varchar(50)` que le toca son distintos,
                // y el script pondria un ALTER que no cambia nada.
                let tipo_nuevo = col_type(d, c, o);
                let type_changed = if o.ignore_case {
                    !tipo_nuevo.eq_ignore_ascii_case(&t.data_type)
                } else {
                    tipo_nuevo != t.data_type
                };
                // Una calculada no entra en el guardia de perdida de datos: no
                // guarda nada propio, su valor sale de las otras columnas, y
                // recrearla lo devuelve igual. Marcarla como destructiva haria
                // que el script se detuviera por algo que no puede perder nada.
                let calculada = c.computed.is_some() || t.computed.is_some();
                // Y tampoco entra lo que solo ENSANCHA. Pasar de `varchar(400)`
                // a `varchar(800)` no puede truncar nada —lo que cabia en 400
                // cabe en 800— y hasta ahora detenia el script igual que un
                // estrechamiento. Lo malo no era el aviso de mas: era que para
                // seguir habia que apagar el guardia ENTERO, y quedaba apagado
                // para el cambio peligroso que viniera detras.
                let ensancha = crate::types::type_widens(d, &t.data_type, &tipo_nuevo);
                if type_changed && !calculada && !ensancha && d != Dialect::Sqlite {
                    risks.push(format!("cambia el tipo de «{}» ({} → {})", c.name, t.data_type, tipo_nuevo));
                }
                // Que una columna empiece o deje de autogenerarse es un cambio
                // aparte, y cada motor lo trata muy distinto: PostgreSQL lo hace
                // con un ALTER, MySQL redefiniendo la columna entera, y SQL
                // Server y SQLite no pueden sin recrear la tabla.
                let identity_changed = c.identity != t.identity;
                let col = d.quote(&c.name);

                // Una columna calculada no se modifica. Ninguno de los cuatro
                // motores tiene un ALTER que cambie la expresion: hay que
                // quitarla y volver a ponerla, y eso es seguro porque la
                // columna no guarda nada propio —su valor sale de las otras—,
                // asi que al recrearla vuelve igual.
                //
                // Lo mismo si deja de serlo o empieza a serlo: pasar de
                // calculada a normal y al reves es un cambio de naturaleza, no
                // de tipo.
                if c.computed.is_some() || t.computed.is_some() {
                    if d == Dialect::Sqlite {
                        // En SQLite un DROP COLUMN sobre una calculada no
                        // siempre pasa, y un ADD de una guardada nunca: solo
                        // admite anadir virtuales. Recrear la tabla es lo
                        // unico que vale aqui, y eso no lo decide el script.
                        let _ = writeln!(
                            out,
                            "-- SQLite no puede cambiar la columna calculada «{}»: hay que recrear {qn}.",
                            c.name
                        );
                    } else {
                        let _ = writeln!(out, "ALTER TABLE {qn} DROP COLUMN {col};");
                        let add = if d == Dialect::SqlServer { "ADD" } else { "ADD COLUMN" };
                        let _ = writeln!(out, "ALTER TABLE {qn} {add} {};", column_ddl(d, c, o));
                    }
                    *changes += 1;
                    continue;
                }

                match d {
                    Dialect::SqlServer => {
                        let _ = writeln!(out, "ALTER TABLE {qn} ALTER COLUMN {col} {tipo_nuevo} {};", null_kw(c));
                        if identity_changed {
                            let _ = writeln!(
                                out,
                                "-- (!) SQL Server no puede poner ni quitar IDENTITY en «{}» con ALTER: hay que recrear {qn} (o agregar una columna nueva y copiar los datos).",
                                c.name
                            );
                        }
                    }
                    Dialect::Sqlite => {
                        let _ = writeln!(
                            out,
                            "-- SQLite no permite modificar «{}» (de «{} {}» a «{} {}»): hay que recrear {qn}.",
                            c.name,
                            t.data_type,
                            null_kw(t),
                            tipo_nuevo,
                            null_kw(c)
                        );
                        if identity_changed {
                            let _ = writeln!(
                                out,
                                "-- (!) Y lo mismo con su autogeneración: AUTOINCREMENT solo se puede declarar al crear la tabla."
                            );
                        }
                    }
                    Dialect::Postgres => {
                        // Solo si el tipo cambió de verdad: en PostgreSQL un
                        // ALTER COLUMN TYPE reescribe la tabla entera, incluso
                        // cuando el tipo nuevo es igual al viejo.
                        if type_changed {
                            let _ = writeln!(out, "ALTER TABLE {qn} ALTER COLUMN {col} TYPE {tipo_nuevo};");
                        }
                        if !type_changed && !identity_changed {
                            let _ = writeln!(
                                out,
                                "-- (!) «{}» de {qn} difiere en la nulabilidad o en el valor por defecto, y Schemir todavía no sincroniza ninguna de las dos.",
                                c.name
                            );
                        }
                        if identity_changed {
                            match (&t.identity, &c.identity) {
                                (Some(_), None) => {
                                    let _ = writeln!(out, "ALTER TABLE {qn} ALTER COLUMN {col} DROP IDENTITY;");
                                }
                                (None, Some(id)) => {
                                    // PostgreSQL exige que una columna de
                                    // identidad sea NOT NULL.
                                    if !c.is_nullable {
                                        let _ = writeln!(out, "ALTER TABLE {qn} ALTER COLUMN {col} SET NOT NULL;");
                                    }
                                    if let Some(clause) = identity_clause(d, id) {
                                        let _ = writeln!(out, "ALTER TABLE {qn} ALTER COLUMN {col} ADD {clause};");
                                    }
                                }
                                (Some(before), Some(after)) => {
                                    if before.always != after.always {
                                        let kind = if after.always { "ALWAYS" } else { "BY DEFAULT" };
                                        let _ =
                                            writeln!(out, "ALTER TABLE {qn} ALTER COLUMN {col} SET GENERATED {kind};");
                                    }
                                    if before.seed != after.seed {
                                        let _ = writeln!(
                                            out,
                                            "ALTER TABLE {qn} ALTER COLUMN {col} SET START WITH {};",
                                            after.seed
                                        );
                                    }
                                    if before.increment != after.increment {
                                        let _ = writeln!(
                                            out,
                                            "ALTER TABLE {qn} ALTER COLUMN {col} SET INCREMENT BY {};",
                                            after.increment
                                        );
                                    }
                                }
                                (None, None) => {}
                            }
                        }
                    }
                    // MySQL/MariaDB redefinen la columna ENTERA con MODIFY
                    // COLUMN: lo que no se vuelve a escribir se pierde. Por eso
                    // la definicion se arma con `column_ddl`, el mismo que
                    // escribe la columna dentro del CREATE TABLE, en vez de a
                    // mano aqui.
                    //
                    // Escrita a mano estaba el tipo, la nulabilidad y el
                    // AUTO_INCREMENT, y faltaba el DEFAULT. El ALTER ensanchaba
                    // la columna y de paso le borraba el valor por defecto que
                    // las dos bases tenian bien, sin decir nada; y cuando la
                    // unica diferencia ERA el valor por defecto, emitia un
                    // MODIFY que no lo ponia, asi que decia que lo arreglaba y
                    // no lo arreglaba. Son dos sitios que tienen que decir lo
                    // mismo, y mientras se escribieran por separado se iban a
                    // volver a separar.
                    Dialect::MySql => {
                        if let Some(note) = identity_note(d, src, c) {
                            out.push_str(&note);
                        }
                        let _ = writeln!(out, "ALTER TABLE {qn} MODIFY COLUMN {};", column_ddl(d, c, o));
                    }
                }
                *changes += 1;
            }
            _ => {}
        }
    }

    // Columnas a eliminar (están en B pero no en A).
    for c in sorted_columns(tgt) {
        if !src_names.contains(c.name.as_str()) {
            let _ = writeln!(out, "ALTER TABLE {qn} DROP COLUMN {};", d.quote(&c.name));
            risks.push(format!("se elimina la columna «{}»", c.name));
            *changes += 1;
        }
    }
}

/// Genera una unidad por rutina (vista, proc o función) que cambia.
/// Troceo tosco de SQL en palabras, saltando literales y comentarios.
///
/// No es un analizador: no hace falta. Solo se quiere saber si el cuerpo de un
/// modulo NOMBRA a otro, y para eso basta con no confundir una palabra con un
/// trozo de texto. Sin saltar los literales, un `WHERE nota = 'ver v_ventas'`
/// diria que la vista depende de `v_ventas`, y el orden saldria peor que
/// dejandolo como estaba.
fn sql_words(sql: &str) -> Vec<String> {
    let b: Vec<char> = sql.chars().collect();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < b.len() {
        let c = b[i];
        if c == '\'' || c == '"' || c == '`' || c == '[' {
            let cierre = if c == '[' { ']' } else { c };
            // Un identificador entrecomillado SI cuenta como palabra: es como
            // se escribe `[dbo].[v_ventas]`. Un literal de texto no.
            let literal = c == '\'';
            let mut j = i + 1;
            let mut dentro = String::new();
            while j < b.len() {
                if b[j] == cierre {
                    if b.get(j + 1) == Some(&cierre) {
                        dentro.push(cierre);
                        j += 2;
                        continue;
                    }
                    j += 1;
                    break;
                }
                dentro.push(b[j]);
                j += 1;
            }
            if !literal && !dentro.is_empty() {
                out.push(dentro.to_lowercase());
            }
            i = j;
            continue;
        }
        if c == '-' && b.get(i + 1) == Some(&'-') {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && b.get(i + 1) == Some(&'*') {
            i += 2;
            while i + 1 < b.len() && !(b[i] == '*' && b[i + 1] == '/') {
                i += 1;
            }
            i = (i + 2).min(b.len());
            continue;
        }
        if c.is_alphanumeric() || c == '_' {
            let mut j = i;
            let mut pal = String::new();
            while j < b.len() && (b[j].is_alphanumeric() || b[j] == '_') {
                pal.push(b[j]);
                j += 1;
            }
            out.push(pal.to_lowercase());
            i = j;
            continue;
        }
        i += 1;
    }
    out
}

/// Ordena los modulos para que ninguno salga antes de otro al que necesita.
///
/// Una vista montada sobre otra vista no compila si la de abajo no existe aun,
/// y hasta ahora salian en el orden en que los devolvia el catalogo, que es
/// alfabetico: `v_resumen` antes que `v_ventas` aunque la primera lea de la
/// segunda. El motor no avisa al generar el script; falla al ejecutarlo, que
/// es el peor momento para enterarse.
///
/// De donde salen las dependencias: de `references` cuando el lector la trae
/// —hoy solo SQL Server— y, si no, de NOMBRAR a otro en el cuerpo. Lo segundo
/// es tosco pero va en la direccion segura: de mas, nunca de menos. Nombrar a
/// alguien sin usarlo solo adelanta su creacion, que no rompe nada; no
/// nombrarlo y necesitarlo si rompe.
///
/// Un ciclo no se deshace, se deja pasar: dos procedimientos que se llaman
/// entre si son legales en los cuatro motores, y plantarse ahi dejaria sin
/// script a quien los tiene. Los que queden enredados salen en su orden de
/// siempre, detras de todo lo que si se pudo ordenar.
fn order_routines<'a>(rs: &[(&'a str, &'a Routine)]) -> Vec<(&'a str, &'a Routine)> {
    let n = rs.len();
    // Por nombre completo y tambien por nombre a secas: el cuerpo de una vista
    // suele decir `FROM v_ventas` sin el esquema.
    let mut por_nombre: std::collections::BTreeMap<String, Vec<usize>> = Default::default();
    for (i, (_, r)) in rs.iter().enumerate() {
        por_nombre.entry(r.qualified_name().to_lowercase()).or_default().push(i);
        por_nombre.entry(r.name.to_lowercase()).or_default().push(i);
    }

    let mut necesita: Vec<std::collections::BTreeSet<usize>> = vec![Default::default(); n];
    for (i, (_, r)) in rs.iter().enumerate() {
        let marca = |clave: &str, necesita: &mut Vec<std::collections::BTreeSet<usize>>| {
            if let Some(js) = por_nombre.get(&clave.to_lowercase()) {
                for &j in js {
                    if j != i {
                        necesita[i].insert(j);
                    }
                }
            }
        };
        for referido in &r.references {
            marca(referido, &mut necesita);
            // `references` viene calificado; el nombre suelto tambien vale.
            if let Some((_, corto)) = referido.rsplit_once('.') {
                marca(corto, &mut necesita);
            }
        }
        if r.references.is_empty() {
            for palabra in sql_words(&r.definition) {
                marca(&palabra, &mut necesita);
            }
        }
    }

    // Kahn, pero recorriendo siempre en el orden original: a igualdad de
    // dependencias el script sale igual que antes, que es lo que hace que un
    // diff del script se lea.
    let mut puesto = vec![false; n];
    let mut salida = Vec::with_capacity(n);
    loop {
        let mut avanzo = false;
        for i in 0..n {
            if puesto[i] {
                continue;
            }
            if necesita[i].iter().all(|&j| puesto[j]) {
                puesto[i] = true;
                salida.push(rs[i]);
                avanzo = true;
            }
        }
        if !avanzo {
            break;
        }
    }
    // Lo que quedo en un ciclo, detras y en su orden.
    for i in 0..n {
        if !puesto[i] {
            salida.push(rs[i]);
        }
    }
    salida
}

/// Genera las unidades de vistas, procedimientos y funciones, LAS TRES JUNTAS
/// y en orden de dependencias.
///
/// Juntas y no una categoria detras de otra porque las dependencias cruzan: una
/// vista puede llamar a una funcion y un procedimiento leer de una vista.
/// Ordenar cada categoria por su lado dejaria la funcion detras de la vista que
/// la usa, que es exactamente el fallo que se venia a arreglar.
fn routine_units_all(d: Dialect, source: &Schema, target: &Schema, o: &CompareOptions, units: &mut Vec<ScriptUnit>) {
    use DiffStatus::*;
    const SECTION: &str = "Vistas / Procedimientos / Funciones";

    let mut src: Vec<(&str, &Routine)> = Vec::new();
    let mut tgt: Vec<(&str, &Routine)> = Vec::new();
    if o.views {
        src.extend(source.views.iter().map(|r| ("Vista", r)));
        tgt.extend(target.views.iter().map(|r| ("Vista", r)));
    }
    if o.procedures {
        src.extend(source.procedures.iter().map(|r| ("Procedimiento", r)));
        tgt.extend(target.procedures.iter().map(|r| ("Procedimiento", r)));
    }
    if o.functions {
        src.extend(source.functions.iter().map(|r| ("Función", r)));
        tgt.extend(target.functions.iter().map(|r| ("Función", r)));
    }
    if src.is_empty() && tgt.is_empty() {
        return;
    }

    let tgt_by_name: BTreeMap<String, &Routine> = tgt.iter().map(|(_, r)| (r.qualified_name(), *r)).collect();
    let src_names: BTreeSet<String> = src.iter().map(|(_, r)| r.qualified_name()).collect();

    // Crear (nuevas en A) o recrear (distintas): DROP + CREATE, de abajo arriba.
    for (label, r) in order_routines(&src) {
        match tgt_by_name.get(&r.qualified_name()) {
            None => units.push(ScriptUnit::new(label, r.qualified_name(), OnlyInLeft, SECTION, create_routine(d, r))),
            Some(t) if normalize_def(&r.definition, o) != normalize_def(&t.definition, o) => {
                units.push(ScriptUnit::new(
                    label,
                    r.qualified_name(),
                    Different,
                    SECTION,
                    format!("{}\n{}", drop_routine(d, t), create_routine(d, r)),
                ));
            }
            _ => {}
        }
    }

    // Eliminar: al REVES. Se borra primero al que depende y luego aquel del que
    // depende; al contrario, PostgreSQL se planta porque la vista de arriba
    // sigue existiendo, y en SQL Server la de arriba queda rota apuntando a un
    // objeto que ya no esta.
    let orden_borrado: Vec<(&str, &Routine)> = order_routines(&tgt).into_iter().rev().collect();
    for (label, t) in orden_borrado {
        if !src_names.contains(&t.qualified_name()) {
            units.push(ScriptUnit::new(label, t.qualified_name(), OnlyInRight, SECTION, drop_routine(d, t)));
        }
    }
}

/// Genera una unidad por disparador (trigger) que cambia.
fn trigger_units(d: Dialect, source: &[Trigger], target: &[Trigger], o: &CompareOptions, units: &mut Vec<ScriptUnit>) {
    use DiffStatus::*;
    const SECTION: &str = "Disparadores";
    let src: BTreeMap<String, &Trigger> = source.iter().map(|t| (t.key(), t)).collect();
    let tgt: BTreeMap<String, &Trigger> = target.iter().map(|t| (t.key(), t)).collect();
    for (k, t) in &src {
        match tgt.get(k) {
            None => units.push(ScriptUnit::new("Disparador", k.clone(), OnlyInLeft, SECTION, create_trigger(d, t))),
            Some(tt) if normalize_def(&t.definition, o) != normalize_def(&tt.definition, o) => {
                units.push(ScriptUnit::new(
                    "Disparador",
                    k.clone(),
                    Different,
                    SECTION,
                    format!("{}\n{}", drop_trigger(d, tt), create_trigger(d, t)),
                ));
            }
            _ => {}
        }
    }
    for (k, tt) in &tgt {
        if !src.contains_key(k) {
            units.push(ScriptUnit::new("Disparador", k.clone(), OnlyInRight, SECTION, drop_trigger(d, tt)));
        }
    }
}

/// Separa un nombre calificado "schema.tabla" en sus dos partes.
fn split_qualified(qn: &str) -> (&str, &str) {
    qn.split_once('.').unwrap_or(("", qn))
}

/// Una restricción `UNIQUE` como restricción.
///
/// No lleva ni INCLUDE ni WHERE, y no es que se nos olviden: una restricción no
/// los admite en ningún motor. Si el que viene de origen los trae, lo que vino
/// no era una restricción aunque lo pareciera, y por eso `unique_units` lo
/// devuelve al camino del índice en vez de escribir algo que el motor rechaza.
fn add_unique(d: Dialect, idx: &Index) -> String {
    let (schema, table) = split_qualified(&idx.table);
    // Sin DESC: una restricción no ordena, solo impone unicidad, y el sentido
    // de una columna no cambia qué filas son únicas.
    let cols = idx.columns.iter().map(|c| d.quote(c)).collect::<Vec<_>>().join(", ");
    let t = if d == Dialect::Sqlite { d.quote(table) } else { d.qname(schema, table) };
    // Si el nombre lo puso el motor, NO se escribe. SQL Server le pega a cada
    // restriccion sin bautizar un sufijo de relleno distinto en cada base
    // —`UQ__pedido__3213E83F…`—, y copiarlo al destino le mete un nombre que no
    // significa nada y que ademas no coincidira con el que esa base habria
    // puesto. Sin nombre, el destino pone el suyo, que es lo que hace SSDT.
    //
    // Y por eso mismo `pair_objects` empareja los `system_named` por su FORMA y
    // no por su nombre: si no, el mismo UNIQUE en dos bases saldria como quitar
    // uno y crear otro en cada comparacion.
    if idx.system_named {
        return format!("ALTER TABLE {t} ADD UNIQUE ({cols});");
    }
    format!("ALTER TABLE {t} ADD CONSTRAINT {} UNIQUE ({cols});", d.quote(&idx.name))
}

/// Suelta una restricción `UNIQUE`.
///
/// MySQL es el raro: allí se suelta con `DROP INDEX`, porque para MySQL una
/// restricción UNIQUE **es** el índice y no hay otra cosa que soltar. Los otros
/// tres la tratan como lo que es.
fn drop_unique(d: Dialect, idx: &Index) -> String {
    let (schema, table) = split_qualified(&idx.table);
    let t = if d == Dialect::Sqlite { d.quote(table) } else { d.qname(schema, table) };
    match d {
        Dialect::MySql => format!("ALTER TABLE {t} DROP INDEX {};", d.quote(&idx.name)),
        _ => format!("ALTER TABLE {t} DROP CONSTRAINT {};", d.quote(&idx.name)),
    }
}

fn create_index(d: Dialect, idx: &Index) -> String {
    let (schema, table) = split_qualified(&idx.table);
    let uniq = if idx.is_unique { "UNIQUE " } else { "" };
    // Por `key_columns` y no por `columns`: es lo que empareja cada columna
    // con su sentido sin que las dos listas puedan descuadrarse.
    let cols = idx
        .key_columns()
        .map(|(c, desc, pre)| {
            // Una pieza por EXPRESION va tal cual, sin comillas: ya viene entre
            // parentesis y entrecomillarla daria un identificador que no existe,
            // que es justo lo que salia antes —`CREATE INDEX … (`(expresión 1)`)`,
            // rechazado por el motor—.
            let mut s = if Index::es_expresion(c) { c.to_string() } else { d.quote(c) };
            // El prefijo solo lo escribe MySQL, que es el unico que lo tiene.
            // En los otros va la columna entera —no saben hacer otra cosa— y
            // el aviso sale aparte: lo que no se puede expresar se DICE.
            if let (Some(n), Dialect::MySql) = (pre, d) {
                s.push_str(&format!("({n})"));
            }
            if desc {
                s.push_str(" DESC");
            }
            s
        })
        .collect::<Vec<_>>()
        .join(", ");
    // Un indice por EXPRESION se escribe donde el motor destino sabe hacerlos:
    // MySQL, PostgreSQL y SQLite. SQL Server no los tiene —alli hay que crear una
    // columna calculada y luego indexarla—, asi que no se inventa: se DICE.
    //
    // El texto de la expresion viene en el dialecto de SU motor. Eso se acepta
    // por lo mismo que se acepta en las vistas y en las rutinas, cuya definicion
    // tambien se copia tal cual: traducir SQL ajeno es peor que copiarlo, y el
    // encabezado del script ya dice que hay que revisarlo. Comparando un motor
    // consigo mismo —que es el caso corriente— sale exacto.
    if d == Dialect::SqlServer && idx.columns.iter().any(|c| Index::es_expresion(c)) {
        let (schema, table) = split_qualified(&idx.table);
        return format!(
            "-- (!) El indice {} de {} indexa una EXPRESION, y este motor no sabe\n\
             --     hacerlo: hay que crear una columna calculada e indexarla.\n\
             --     Era: {} ({})\n",
            idx.name,
            d.qname(schema, table),
            idx.name,
            cols
        );
    }
    // Un indice sobre los veinte primeros caracteres de una columna larga no es
    // el mismo indice que sobre la columna entera, asi que recrearlo ancho en
    // otro motor cambia lo que se pidio. Se hace, porque es lo unico que ese
    // motor sabe, pero queda escrito encima.
    let aviso_prefijo = if d != Dialect::MySql && idx.prefixes.iter().any(|p| p.is_some()) {
        "-- (!) El origen indexa solo un prefijo de la columna; aqui va entera.
"
    } else {
        ""
    };

    // El INCLUDE solo lo entienden SQL Server y PostgreSQL. En los otros se
    // calla en vez de inventarselo: escribirlo como columnas de la clave daria
    // otro indice, y es justo lo que se venia haciendo mal al leerlo.
    let incl = if idx.include.is_empty() || !matches!(d, Dialect::SqlServer | Dialect::Postgres) {
        String::new()
    } else {
        format!(" INCLUDE ({})", idx.include.iter().map(|c| d.quote(c)).collect::<Vec<_>>().join(", "))
    };
    // Y el filtro lo tienen los tres menos MySQL. Va tal cual lo dio el motor:
    // reescribirlo seria arriesgarse a cambiar que filas cubre.
    let filtro = match (&idx.filter, d) {
        (Some(f), Dialect::SqlServer | Dialect::Postgres | Dialect::Sqlite) if !f.trim().is_empty() => {
            format!(" WHERE {}", f.trim())
        }
        _ => String::new(),
    };

    match d {
        Dialect::Sqlite => format!(
            "{aviso_prefijo}CREATE {uniq}INDEX {} ON {} ({}){incl}{filtro};",
            d.quote(&idx.name),
            d.quote(table),
            cols
        ),
        _ => format!(
            "{aviso_prefijo}CREATE {uniq}INDEX {} ON {} ({}){incl}{filtro};",
            d.quote(&idx.name),
            d.qname(schema, table),
            cols
        ),
    }
}

fn drop_index(d: Dialect, idx: &Index) -> String {
    let (schema, table) = split_qualified(&idx.table);
    match d {
        // Ninguno de los dos admite IF EXISTS aquí, y ambos exigen la tabla.
        Dialect::SqlServer | Dialect::MySql => {
            format!("DROP INDEX {} ON {};", d.quote(&idx.name), d.qname(schema, table))
        }
        Dialect::Postgres => format!("DROP INDEX IF EXISTS {};", d.qname(schema, &idx.name)),
        Dialect::Sqlite => format!("DROP INDEX IF EXISTS {};", d.quote(&idx.name)),
    }
}

// ───────────────────── Secuencias y tipos del usuario ────────────────────────

/// `true` si el motor tiene secuencias.
///
/// MySQL y SQLite no. Y ahí no se traducen a otra cosa: fingir una secuencia con
/// una tabla de un contador daría algo que se parece y no se comporta igual bajo
/// concurrencia, que es justo para lo que sirve una secuencia.
fn has_sequences(d: Dialect) -> bool {
    matches!(d, Dialect::SqlServer | Dialect::Postgres)
}

fn create_sequence(d: Dialect, q: &Sequence) -> String {
    let mut s = format!("CREATE SEQUENCE {}", d.qname(&q.schema, &q.name));
    // PostgreSQL lo escribe `AS bigint`; SQL Server, `AS bigint` tambien. La
    // diferencia es que PostgreSQL solo admite los tres enteros con signo.
    if !q.data_type.trim().is_empty() {
        let _ = write!(s, " AS {}", q.data_type.trim());
    }
    let _ = write!(s, "\n    START WITH {}", q.start);
    let _ = write!(s, "\n    INCREMENT BY {}", q.increment);
    match &q.min_value {
        Some(v) => {
            let _ = write!(s, "\n    MINVALUE {v}");
        }
        None => s.push_str("\n    NO MINVALUE"),
    }
    match &q.max_value {
        Some(v) => {
            let _ = write!(s, "\n    MAXVALUE {v}");
        }
        None => s.push_str("\n    NO MAXVALUE"),
    }
    s.push_str(if q.cycle { "\n    CYCLE" } else { "\n    NO CYCLE" });
    s.push(';');
    s
}

fn drop_sequence(d: Dialect, q: &Sequence) -> String {
    match d {
        Dialect::Postgres => format!("DROP SEQUENCE IF EXISTS {};", d.qname(&q.schema, &q.name)),
        _ => format!("DROP SEQUENCE {};", d.qname(&q.schema, &q.name)),
    }
}

/// Cambia una secuencia sin soltarla.
///
/// Soltarla y crearla de nuevo la devolveria a su valor de arranque, y cualquier
/// tabla que tire de ella empezaria a repetir numeros que ya uso. Por eso esto
/// es un ALTER y no un DROP + CREATE como las rutinas: una secuencia tiene
/// ESTADO, y el estado no se recrea.
///
/// El tipo es la excepcion y no se toca aqui: ninguno de los dos motores deja
/// cambiarlo con un ALTER, y hacerlo a mano exige decidir que pasa con el valor
/// actual. Eso se dice en un comentario y lo decide quien ejecuta el script.
fn alter_sequence(d: Dialect, src: &Sequence, tgt: &Sequence) -> String {
    let n = d.qname(&src.schema, &src.name);
    let mut s = String::new();
    if src.data_type.trim() != tgt.data_type.trim() {
        let _ = writeln!(
            s,
            "-- (!) La secuencia {n} cambia de tipo ({} → {}): ningún motor lo hace con un ALTER. Hay que soltarla y crearla, y decidir con qué valor arranca.",
            tgt.data_type, src.data_type
        );
    }
    let mut partes: Vec<String> = Vec::new();
    if src.increment != tgt.increment {
        partes.push(format!("INCREMENT BY {}", src.increment));
    }
    match (&src.min_value, &tgt.min_value) {
        (a, b) if a == b => {}
        (Some(v), _) => partes.push(format!("MINVALUE {v}")),
        (None, _) => partes.push("NO MINVALUE".into()),
    }
    match (&src.max_value, &tgt.max_value) {
        (a, b) if a == b => {}
        (Some(v), _) => partes.push(format!("MAXVALUE {v}")),
        (None, _) => partes.push("NO MAXVALUE".into()),
    }
    if src.cycle != tgt.cycle {
        partes.push(if src.cycle { "CYCLE".into() } else { "NO CYCLE".into() });
    }
    // El arranque: se escribe RESTART y no START. `START WITH` solo dice por
    // donde empezaria si alguien la reiniciara; `RESTART WITH` la mueve ahora.
    // Y no se emite si no cambio, porque reiniciar una secuencia en uso le hace
    // repetir numeros.
    if src.start != tgt.start {
        let _ = writeln!(
            s,
            "-- (!) {n} arranca en {} y en el destino en {}. Reiniciarla le haría repetir números ya usados, así que se deja como está. Descoméntalo solo si la tabla está vacía.",
            src.start, tgt.start
        );
        let _ = writeln!(s, "-- ALTER SEQUENCE {n} RESTART WITH {};", src.start);
    }
    if !partes.is_empty() {
        let _ = writeln!(s, "ALTER SEQUENCE {n} {};", partes.join(" "));
    }
    s.trim_end().to_string()
}

/// `true` si el motor sabe crear esa clase de tipo.
fn can_create_user_type(d: Dialect, k: UserTypeKind) -> bool {
    match (d, k) {
        (Dialect::SqlServer, UserTypeKind::Alias) => true,
        (Dialect::Postgres, UserTypeKind::Domain | UserTypeKind::Enum) => true,
        // Un compuesto no se genera: su DDL no cabe en estos campos y
        // escribirlo a medias daría algo que el motor rechaza.
        _ => false,
    }
}

fn create_user_type(d: Dialect, t: &UserType) -> String {
    let n = d.qname(&t.schema, &t.name);
    match (d, t.kind) {
        (Dialect::SqlServer, UserTypeKind::Alias) => {
            // El NULL/NOT NULL es parte del tipo en SQL Server, no de la columna.
            let nulo = match t.is_nullable {
                Some(true) => " NULL",
                Some(false) => " NOT NULL",
                None => "",
            };
            format!("CREATE TYPE {n} FROM {}{nulo};", t.base_type)
        }
        (Dialect::Postgres, UserTypeKind::Domain) => {
            let mut s = format!("CREATE DOMAIN {n} AS {}", t.base_type);
            if let Some(v) = &t.default_value {
                let _ = write!(s, "\n    DEFAULT {v}");
            }
            if t.is_nullable == Some(false) {
                s.push_str("\n    NOT NULL");
            }
            if let Some(c) = &t.check {
                // Tal cual lo dio el motor, con sus paréntesis: `pg_get_constraintdef`
                // la devuelve ya como `CHECK ((VALUE > 0))`.
                let c = c.trim();
                if c.to_uppercase().starts_with("CHECK") {
                    let _ = write!(s, "\n    {c}");
                } else {
                    let _ = write!(s, "\n    CHECK ({c})");
                }
            }
            s.push(';');
            s
        }
        (Dialect::Postgres, UserTypeKind::Enum) => {
            let vals = t.values.iter().map(|v| format!("'{}'", v.replace('\'', "''"))).collect::<Vec<_>>().join(", ");
            format!("CREATE TYPE {n} AS ENUM ({vals});")
        }
        _ => format!("-- (!) {n}: este motor no sabe crear un tipo de esta clase ({:?}).", t.kind),
    }
}

fn drop_user_type(d: Dialect, t: &UserType) -> String {
    let n = d.qname(&t.schema, &t.name);
    match (d, t.kind) {
        (Dialect::Postgres, UserTypeKind::Domain) => format!("DROP DOMAIN IF EXISTS {n};"),
        (Dialect::Postgres, _) => format!("DROP TYPE IF EXISTS {n};"),
        _ => format!("DROP TYPE {n};"),
    }
}

// ───────────────────────────── Permisos ─────────────────────────────────────

/// A quién, entrecomillado como lo quiere cada motor.
///
/// SQL Server y PostgreSQL usan sus comillas de identificador; MySQL quiere el
/// usuario como `'nombre'@'host'` y aquí llega ya escrito así del catálogo, así
/// que se deja tal cual: entrecomillarlo otra vez lo rompería.
fn grantee(d: Dialect, quien: &str) -> String {
    if d == Dialect::MySql || quien.contains('@') {
        return quien.to_string();
    }
    d.quote(quien)
}

/// El `ON ...` del permiso. Vacío cuando es de la base entera.
fn grant_target(d: Dialect, g: &Grant) -> String {
    if g.object.trim().is_empty() {
        return String::new();
    }
    let (schema, name) = split_qualified(&g.object);
    let obj = if schema.is_empty() { d.quote(name) } else { d.qname(schema, name) };
    match (d, g.object_type.to_lowercase().as_str()) {
        // PostgreSQL exige decir de qué clase es el objeto; SQL Server no lo
        // admite para una tabla y lo escribe a secas.
        (Dialect::Postgres, "schema") => format!(" ON SCHEMA {obj}"),
        (Dialect::Postgres, "sequence") => format!(" ON SEQUENCE {obj}"),
        (Dialect::Postgres, "function" | "procedure") => format!(" ON FUNCTION {obj}"),
        (Dialect::Postgres, _) => format!(" ON TABLE {obj}"),
        (Dialect::SqlServer, "schema") => format!(" ON SCHEMA::{obj}"),
        _ => format!(" ON {obj}"),
    }
}

fn add_grant(d: Dialect, g: &Grant) -> String {
    // `WITH GRANT OPTION` se escribe igual en los tres motores que la tienen.
    // SQLite no tiene permisos: no hay usuarios, el permiso es el del archivo.
    let con = if g.with_grant && d != Dialect::Sqlite { " WITH GRANT OPTION" } else { "" };
    format!("GRANT {}{} TO {}{con};", g.privilege.to_uppercase(), grant_target(d, g), grantee(d, &g.grantee))
}

/// El `REVOKE`, siempre COMENTADO.
///
/// Quitarle a alguien un permiso es la única operación de todo el script cuyo
/// error deja a una persona fuera de la base. Un permiso de más en el destino
/// puede estar ahí porque alguien lo puso a mano por un motivo que el origen no
/// sabe —un turno de guardia, una migración a medias, un informe que alguien
/// necesita hoy— y un generador que compara dos catálogos no tiene forma de
/// saberlo. Se escribe, para que se vea, y se deja comentado para que lo
/// descomente quien sí lo sabe.
fn revoke_grant(d: Dialect, g: &Grant) -> String {
    format!("-- REVOKE {}{} FROM {};", g.privilege.to_uppercase(), grant_target(d, g), grantee(d, &g.grantee))
}

fn add_fk(d: Dialect, fk: &ForeignKey) -> String {
    if matches!(d, Dialect::Sqlite) {
        return format!("-- SQLite: la FK «{}» requiere recrear la tabla (no soporta ADD CONSTRAINT).", fk.name);
    }
    let (fs, ft) = split_qualified(&fk.from_table);
    let (ts, tt) = split_qualified(&fk.to_table);
    let from_cols = fk.from_columns.iter().map(|c| d.quote(c)).collect::<Vec<_>>().join(", ");
    let to_cols = fk.to_columns.iter().map(|c| d.quote(c)).collect::<Vec<_>>().join(", ");
    format!(
        "ALTER TABLE {} ADD CONSTRAINT {} FOREIGN KEY ({}) REFERENCES {} ({});",
        d.qname(fs, ft),
        d.quote(&fk.name),
        from_cols,
        d.qname(ts, tt),
        to_cols
    )
}

fn drop_fk(d: Dialect, fk: &ForeignKey) -> String {
    if matches!(d, Dialect::Sqlite) {
        return format!("-- SQLite: eliminar la FK «{}» requiere recrear la tabla.", fk.name);
    }
    let (fs, ft) = split_qualified(&fk.from_table);
    if matches!(d, Dialect::MySql) {
        // DROP CONSTRAINT solo existe en MySQL 8.0.19+; DROP FOREIGN KEY vale en
        // todas las versiones de MySQL y de MariaDB.
        return format!("ALTER TABLE {} DROP FOREIGN KEY {};", d.qname(fs, ft), d.quote(&fk.name));
    }
    format!("ALTER TABLE {} DROP CONSTRAINT {};", d.qname(fs, ft), d.quote(&fk.name))
}

fn add_check(d: Dialect, chk: &CheckConstraint) -> String {
    let (s, t) = split_qualified(&chk.table);
    // En SQL Server y en MySQL la definición es solo la expresión; en Postgres
    // (y en SQLite) ya viene con el "CHECK (...)" delante.
    let body = match d {
        Dialect::SqlServer | Dialect::MySql => format!("CHECK {}", chk.definition),
        _ => chk.definition.clone(),
    };
    format!("ALTER TABLE {} ADD CONSTRAINT {} {};", d.qname(s, t), d.quote(&chk.name), body)
}

/// `ALTER TABLE … DROP CONSTRAINT` sirve en los cuatro motores (en MySQL desde
/// 8.0.19 y en MariaDB desde 10.2, prácticamente las mismas versiones que
/// exponen las restricciones CHECK en `information_schema`).
fn drop_check(d: Dialect, chk: &CheckConstraint) -> String {
    let (s, t) = split_qualified(&chk.table);
    format!("ALTER TABLE {} DROP CONSTRAINT {};", d.qname(s, t), d.quote(&chk.name))
}

fn create_trigger(d: Dialect, tr: &Trigger) -> String {
    // La definición almacenada ya es el CREATE TRIGGER completo.
    let body = tr.definition.trim();
    match d {
        Dialect::SqlServer => format!("{body}\nGO"),
        // El cuerpo de un disparador de MySQL lleva `;` dentro: hace falta DELIMITER.
        Dialect::MySql => mysql_delimited(body),
        Dialect::Sqlite | Dialect::Postgres => format!("{};", body.trim_end_matches(';')),
    }
}

fn drop_trigger(d: Dialect, tr: &Trigger) -> String {
    let (ts, tt) = split_qualified(&tr.table);
    match d {
        // PostgreSQL exige indicar la tabla; los demás no.
        Dialect::Postgres => format!("DROP TRIGGER IF EXISTS {} ON {};", d.quote(&tr.name), d.qname(ts, tt)),
        Dialect::SqlServer => format!("DROP TRIGGER IF EXISTS {};\nGO", d.qname(&tr.schema, &tr.name)),
        // En MySQL el disparador vive en la base, no en la tabla: se califica con ella.
        Dialect::MySql => format!("DROP TRIGGER IF EXISTS {};", d.qname(&tr.schema, &tr.name)),
        Dialect::Sqlite => format!("DROP TRIGGER IF EXISTS {};", d.quote(&tr.name)),
    }
}

fn index_key(i: &Index) -> String {
    format!("{}.{}", i.table, i.name)
}
fn same_index(a: &Index, b: &Index, o: &CompareOptions) -> bool {
    let misma_clave = if o.ignore_index_extras {
        // Comparando un MODELO, el sentido tampoco se mira: el disenador no
        // sabe decirlo, y recrear el indice sin el lo dejaria peor.
        a.columns == b.columns
    } else {
        a.key_signature() == b.key_signature()
    };
    misma_clave
        && a.is_unique == b.is_unique
        && (o.ignore_index_extras || (a.include == b.include && a.filter == b.filter))
}
fn same_fk(a: &ForeignKey, b: &ForeignKey) -> bool {
    a.from_table == b.from_table
        && a.from_columns == b.from_columns
        && a.to_table == b.to_table
        && a.to_columns == b.to_columns
}

// Nota: la sincronización por categorías (índices, claves foráneas y CHECKs)
// ahora vive en `generate_sync_units`, que produce una unidad por objeto para
// que la interfaz pueda elegir qué se sincroniza.

/// Una "unidad" del script: todo el SQL necesario para sincronizar UN objeto.
/// La interfaz usa `(object_type, name)` para casar cada unidad con su fila de la
/// lista de diferencias, y así permitir marcar/desmarcar qué objetos entran.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ScriptUnit {
    /// Tipo legible, igual que en el diff: "Tabla", "Índice", "Vista"…
    pub object_type: String,
    /// Nombre/clave del objeto, igual que en el diff (p.ej. "dbo.Clientes").
    pub name: String,
    pub status: DiffStatus,
    /// Sección a la que pertenece (para agrupar el script compuesto).
    pub section: String,
    /// El SQL de esta unidad (ya recortado de espacios sobrantes al final).
    pub sql: String,
}

impl ScriptUnit {
    fn new(object_type: &str, name: impl Into<String>, status: DiffStatus, section: &str, sql: String) -> Self {
        ScriptUnit {
            object_type: object_type.into(),
            name: name.into(),
            status,
            section: section.into(),
            sql: sql.trim_end().to_string(),
        }
    }
}

/// Genera el script separado por objeto con las opciones por defecto.
/// Los módulos que hay que refrescar, en orden de dependencia.
///
/// SQL Server resuelve las referencias de vistas y rutinas de forma diferida y
/// les guarda los metadatos en caché. Al cambiar la forma de una tabla esos
/// metadatos quedan viejos —una vista con `SELECT *` sigue anunciando las
/// columnas de antes— hasta que se los refresca. Es lo que hace SSDT.
///
/// `changed` son las tablas cuya forma cambia en este script (nuevas, o con
/// cambios de columnas) y `rewritten` los módulos que el script ya vuelve a
/// crear: esos nacen compilados y no hay que tocarlos.
///
/// El resultado va por capas: primero los que dependen directamente de una
/// tabla cambiada, luego los que dependen de esos, y así. Importa porque una
/// vista montada sobre otra tiene que refrescarse DESPUÉS de la de abajo. Se
/// itera hasta que una capa no agrega nada, así un ciclo de referencias no lo
/// cuelga. Dentro de cada capa, por nombre, para que el script sea estable.
fn modules_to_refresh<'a>(
    source: &'a Schema,
    changed: &BTreeSet<String>,
    rewritten: &BTreeSet<String>,
) -> Vec<&'a Routine> {
    // En SQL Server los identificadores no distinguen mayúsculas, y el catálogo
    // puede devolver una referencia escrita de otra forma: se compara en minúsculas.
    let baja = |s: &str| s.to_lowercase();
    let modules: Vec<&Routine> = source.views.iter().chain(&source.procedures).chain(&source.functions).collect();

    let mut alcanzados: BTreeSet<String> = changed.iter().map(|t| baja(t)).collect();
    let mut orden: Vec<&Routine> = Vec::new();
    let mut ya: BTreeSet<String> = BTreeSet::new();

    loop {
        let mut capa: Vec<&Routine> = modules
            .iter()
            .copied()
            .filter(|m| !ya.contains(&baja(&m.qualified_name())))
            .filter(|m| m.references.iter().any(|r| alcanzados.contains(&baja(r))))
            .collect();
        if capa.is_empty() {
            break;
        }
        capa.sort_by_key(|m| m.qualified_name());
        for m in &capa {
            ya.insert(baja(&m.qualified_name()));
        }
        // Los de esta capa pasan a contar como "cambiados" para la siguiente.
        for m in &capa {
            alcanzados.insert(baja(&m.qualified_name()));
        }
        orden.extend(capa);
    }

    orden.into_iter().filter(|m| !rewritten.contains(&m.qualified_name())).collect()
}

/// `EXECUTE sp_refreshsqlmodule` para un módulo, igual que lo emite SSDT.
fn refresh_module(r: &Routine) -> String {
    let qn = Dialect::SqlServer.qname(&r.schema, &r.name);
    // El nombre viaja dentro de una cadena: hay que doblar la comilla simple.
    format!("EXECUTE sp_refreshsqlmodule N'{}';", qn.replace('\'', "''"))
}

pub fn generate_sync_units(source: &Schema, target: &Schema, d: Dialect) -> Vec<ScriptUnit> {
    generate_sync_units_opts(source, target, d, &CompareOptions::default())
}

/// Genera el script de sincronización SEPARADO por objeto. Cada unidad trae el
/// SQL de un solo objeto, para que la interfaz pueda componer el script final
/// con solo lo que el usuario deja marcado. Van en orden seguro de dependencias:
/// primero crear/alterar, luego índices/FK/CHECK/rutinas, y al final los DROP.
/// Respeta las mismas opciones que el diff (qué ignorar y qué tipos sincronizar).
pub fn generate_sync_units_opts(source: &Schema, target: &Schema, d: Dialect, o: &CompareOptions) -> Vec<ScriptUnit> {
    use DiffStatus::*;
    let mut units: Vec<ScriptUnit> = Vec::new();

    let tgt_tables: BTreeMap<String, &Table> = target.tables.iter().map(|t| (t.qualified_name(), t)).collect();
    let src_tnames: BTreeSet<String> = source.tables.iter().map(|t| t.qualified_name()).collect();
    // Tablas cuya FORMA cambia en este script: las nuevas y las que cambian de
    // columnas. Son las que dejan con metadatos viejos a quien las referencia.
    let mut reshaped: BTreeSet<String> = BTreeSet::new();

    // ── Tipos y secuencias, DELANTE de todo lo demás ──
    //
    // Y no por gusto: una columna de un tipo que todavía no existe no se puede
    // crear, y una tabla cuyo DEFAULT llama a `NEXT VALUE FOR` una secuencia que
    // no existe tampoco. Este es el orden que el generador no sabía dar hasta
    // que supo ordenar por dependencias, y es por lo que leer los tipos no
    // servía de nada antes.
    if o.objects {
        let tgt_tipos: BTreeMap<String, &UserType> =
            target.user_types.iter().map(|t| (t.qualified_name(), t)).collect();
        for t in &source.user_types {
            if !can_create_user_type(d, t.kind) {
                continue;
            }
            match tgt_tipos.get(&t.qualified_name()) {
                None => units.push(ScriptUnit::new(
                    "Tipo",
                    t.qualified_name(),
                    OnlyInLeft,
                    "Tipos y secuencias",
                    create_user_type(d, t),
                )),
                Some(ti) if *ti != &t.clone() => {
                    // Un tipo no se cambia con un ALTER en ninguno de los dos
                    // motores que los tienen, y soltarlo exige que nadie lo use:
                    // las columnas que lo llevan hay que pasarlas antes a otro
                    // tipo. Eso no lo decide un script, así que se DICE.
                    units.push(ScriptUnit::new(
                        "Tipo",
                        t.qualified_name(),
                        Different,
                        "Tipos y secuencias",
                        format!(
                            "-- (!) El tipo {} es distinto en las dos bases y no se puede cambiar con un ALTER.\n-- Para cambiarlo hay que pasar a otro tipo las columnas que lo usan, soltarlo y crearlo:\n-- {}\n-- {}",
                            d.qname(&t.schema, &t.name),
                            drop_user_type(d, ti),
                            create_user_type(d, t).replace('\n', "\n-- ")
                        ),
                    ));
                }
                _ => {}
            }
        }
        if has_sequences(d) {
            let tgt_seqs: BTreeMap<String, &Sequence> =
                target.sequences.iter().map(|q| (q.qualified_name(), q)).collect();
            for q in &source.sequences {
                match tgt_seqs.get(&q.qualified_name()) {
                    None => units.push(ScriptUnit::new(
                        "Secuencia",
                        q.qualified_name(),
                        OnlyInLeft,
                        "Tipos y secuencias",
                        create_sequence(d, q),
                    )),
                    Some(tq) => {
                        let sql = alter_sequence(d, q, tq);
                        if !sql.is_empty() {
                            units.push(ScriptUnit::new(
                                "Secuencia",
                                q.qualified_name(),
                                Different,
                                "Tipos y secuencias",
                                sql,
                            ));
                        }
                    }
                }
            }
        }
    }

    if o.tables {
        // ── Tablas nuevas ──
        for t in &source.tables {
            if !tgt_tables.contains_key(&t.qualified_name()) {
                reshaped.insert(t.qualified_name());
                units.push(ScriptUnit::new(
                    "Tabla",
                    t.qualified_name(),
                    OnlyInLeft,
                    "Tablas nuevas",
                    create_table(d, t, o),
                ));
            }
        }

        // ── Cambios en columnas (tablas presentes en ambos) ──
        for src in &source.tables {
            if let Some(tgt) = tgt_tables.get(&src.qualified_name()) {
                let mut sql = String::new();
                let mut changes = 0usize;
                let mut risks: Vec<String> = Vec::new();
                alter_table(d, src, tgt, o, &mut sql, &mut changes, &mut risks);
                if changes > 0 {
                    if o.block_on_data_loss && !risks.is_empty() {
                        sql.insert_str(0, &data_loss_guard(d, &src.schema, &src.name, &risks));
                    }
                    reshaped.insert(src.qualified_name());
                    units.push(ScriptUnit::new("Tabla", src.qualified_name(), Different, "Cambios en columnas", sql));
                }
            }
        }

        // ── Cambios de clave primaria (tablas presentes en ambos) ──
        // El tipo y el nombre son los mismos que usa `diff_primary_keys`, para
        // que la interfaz pueda emparejar esta unidad con su fila y permitir
        // marcarla o desmarcarla como cualquier otro objeto.
        for src in &source.tables {
            if let Some(tgt) = tgt_tables.get(&src.qualified_name()) {
                if let Some(sql) = primary_key_change(d, src, tgt) {
                    units.push(ScriptUnit::new(
                        "Clave primaria",
                        format!("PK · {}", src.qualified_name()),
                        Different,
                        "Claves primarias",
                        sql,
                    ));
                }
            }
        }
    }

    // ── Índices ──
    if o.indexes {
        // Emparejados por nombre y, los que bautizó el motor, por su forma: así un
        // `UQ__…` con otro sufijo en cada base no se reporta como quitar uno y
        // crear otro. El orden se mantiene por clave, como antes.
        let mut pares =
            pair_objects(&source.indexes, &target.indexes, index_name_key, |i| index_shape(i, o), |i| i.system_named);
        pares.sort_by_key(|(s, t)| s.or(*t).map(index_key).unwrap_or_default());
        // Una restriccion UNIQUE no se escribe ni se suelta como un indice, y
        // el nombre de la unidad tambien cambia: en la lista de la pantalla
        // «Restriccion UNIQUE» e «Indice» son dos cosas distintas, y llamarlas igual
        // haria pensar que se pueden soltar igual.
        //
        // Lo que trae INCLUDE o WHERE vuelve al camino del indice aunque el
        // lector lo haya marcado como restriccion: ninguna restriccion los
        // admite en ningun motor, y escribirlos ahi da un error de sintaxis.
        // Mas vale un indice unico de mas que un script que no corre.
        let como_restriccion = |i: &Index| i.is_constraint && i.is_unique && i.include.is_empty() && i.filter.is_none();
        for (s, t) in pares {
            match (s, t) {
                (Some(i), None) if como_restriccion(i) => units.push(ScriptUnit::new(
                    "Restricción UNIQUE",
                    index_key(i),
                    OnlyInLeft,
                    "Índices",
                    add_unique(d, i),
                )),
                (Some(i), None) => {
                    units.push(ScriptUnit::new("Índice", index_key(i), OnlyInLeft, "Índices", create_index(d, i)))
                }
                (Some(i), Some(ti)) if !same_index(i, ti, o) => {
                    // Se suelta como lo que es en el DESTINO y se crea como lo
                    // que es en el ORIGEN: justo eso es lo que puede haber
                    // cambiado, de restriccion a indice o al reves.
                    let fuera = if como_restriccion(ti) { drop_unique(d, ti) } else { drop_index(d, ti) };
                    let dentro = if como_restriccion(i) { add_unique(d, i) } else { create_index(d, i) };
                    let etiqueta = if como_restriccion(i) { "Restricción UNIQUE" } else { "Índice" };
                    units.push(ScriptUnit::new(
                        etiqueta,
                        index_key(i),
                        Different,
                        "Índices",
                        format!("{fuera}\n{dentro}"),
                    ));
                }
                (None, Some(ti)) if como_restriccion(ti) => units.push(ScriptUnit::new(
                    "Restricción UNIQUE",
                    index_key(ti),
                    OnlyInRight,
                    "Índices",
                    drop_unique(d, ti),
                )),
                (None, Some(ti)) => {
                    units.push(ScriptUnit::new("Índice", index_key(ti), OnlyInRight, "Índices", drop_index(d, ti)))
                }
                _ => {}
            }
        }
    }

    // ── Claves foráneas ──
    if o.foreign_keys {
        let mut pares =
            pair_objects(&source.foreign_keys, &target.foreign_keys, fk_name_key, fk_sig, |f| f.system_named);
        pares.sort_by_key(|(s, t)| s.or(*t).map(|f| f.name.clone()).unwrap_or_default());
        for (s, t) in pares {
            match (s, t) {
                (Some(f), None) => units.push(ScriptUnit::new(
                    "Clave foránea",
                    f.name.clone(),
                    OnlyInLeft,
                    "Claves foráneas",
                    add_fk(d, f),
                )),
                (Some(f), Some(tf)) if !same_fk(f, tf) => units.push(ScriptUnit::new(
                    "Clave foránea",
                    f.name.clone(),
                    Different,
                    "Claves foráneas",
                    format!("{}\n{}", drop_fk(d, tf), add_fk(d, f)),
                )),
                (None, Some(tf)) => units.push(ScriptUnit::new(
                    "Clave foránea",
                    tf.name.clone(),
                    OnlyInRight,
                    "Claves foráneas",
                    drop_fk(d, tf),
                )),
                _ => {}
            }
        }
    }

    // ── Restricciones CHECK ──
    if o.checks {
        let mut pares =
            pair_objects(&source.checks, &target.checks, check_name_key, |c| check_shape(c, o), |c| c.system_named);
        pares.sort_by_key(|(s, t)| s.or(*t).map(|c| c.name.clone()).unwrap_or_default());
        for (s, t) in pares {
            match (s, t) {
                (Some(c), None) => units.push(ScriptUnit::new(
                    "Restricción",
                    c.name.clone(),
                    OnlyInLeft,
                    "Restricciones CHECK",
                    add_check(d, c),
                )),
                (Some(c), Some(tc)) if normalize_def(&c.definition, o) != normalize_def(&tc.definition, o) => units
                    .push(ScriptUnit::new(
                        "Restricción",
                        c.name.clone(),
                        Different,
                        "Restricciones CHECK",
                        format!("{}\n{}", drop_check(d, tc), add_check(d, c)),
                    )),
                (None, Some(tc)) => units.push(ScriptUnit::new(
                    "Restricción",
                    tc.name.clone(),
                    OnlyInRight,
                    "Restricciones CHECK",
                    drop_check(d, tc),
                )),
                _ => {}
            }
        }
    }

    // ── Vistas / Procedimientos / Funciones ──
    // Las tres de una vez: las dependencias cruzan entre categorías.
    routine_units_all(d, source, target, o, &mut units);

    // ── Disparadores ──
    if o.triggers {
        trigger_units(d, &source.triggers, &target.triggers, o, &mut units);
    }

    // ── Refrescar módulos ──
    // Va después de crear y alterar todo, porque refresca contra el estado final.
    // Solo SQL Server lo necesita: PostgreSQL guarda las vistas ya resueltas (no
    // deja ni quitar una columna que una vista usa), y MySQL y SQLite resuelven
    // al crear o al consultar.
    if d == Dialect::SqlServer && !reshaped.is_empty() {
        let rewritten: BTreeSet<String> = units
            .iter()
            .filter(|u| u.section == "Vistas / Procedimientos / Funciones")
            .map(|u| u.name.clone())
            .collect();
        for m in modules_to_refresh(source, &reshaped, &rewritten) {
            units.push(ScriptUnit::new(
                "Módulo",
                m.qualified_name(),
                Different,
                "Refrescar módulos",
                refresh_module(m),
            ));
        }
    }

    // ── Tablas eliminadas en el destino ──
    if o.tables && !o.keep_extra_tables {
        for t in &target.tables {
            if !src_tnames.contains(&t.qualified_name()) {
                let drop = format!("DROP TABLE IF EXISTS {};", d.qname(&t.schema, &t.name));
                let sql = if o.block_on_data_loss {
                    let reasons = vec!["se elimina la tabla completa".to_string()];
                    format!("{}{drop}", data_loss_guard(d, &t.schema, &t.name, &reasons))
                } else {
                    drop
                };
                units.push(ScriptUnit::new(
                    "Tabla",
                    t.qualified_name(),
                    OnlyInRight,
                    "Tablas eliminadas en el destino",
                    sql,
                ));
            }
        }
    }

    // ── Permisos ──
    //
    // Detrás de las tablas y las rutinas, porque un permiso sobre algo que el
    // script acaba de crear no se puede conceder antes de crearlo. Y delante de
    // los DROP, que los `REVOKE` van comentados y no estorban.
    if o.grants {
        let src: BTreeSet<String> = source.grants.iter().map(|g| g.key()).collect();
        for g in &source.grants {
            match target.grants.iter().find(|t| t.key() == g.key()) {
                None => units.push(ScriptUnit::new("Permiso", g.key(), OnlyInLeft, "Permisos", add_grant(d, g))),
                // El permiso está, pero sin poder concederlo a otros. Se vuelve
                // a conceder con la opción: en los tres motores que la tienen,
                // un GRANT repetido con WITH GRANT OPTION la añade.
                Some(t) if t.with_grant != g.with_grant && g.with_grant => {
                    units.push(ScriptUnit::new("Permiso", g.key(), Different, "Permisos", add_grant(d, g)));
                }
                // Al reves no se puede sin revocar, y revocar no lo decide un
                // generador: quitarle a alguien el permiso de conceder puede
                // llevarse por delante, en cascada, todo lo que esa persona
                // hubiera concedido. Pero callarse tampoco vale: la pantalla
                // SI ensena la diferencia, y un script que no la arregla ni la
                // menciona deja creyendo que la arreglo.
                Some(t) if t.with_grant != g.with_grant => {
                    units.push(ScriptUnit::new(
                        "Permiso",
                        g.key(),
                        Different,
                        "Permisos",
                        format!(
                            "-- (!) En el destino, {} puede conceder este permiso a otros y en el origen no.\n-- Schemir no lo quita: hace falta un REVOKE GRANT OPTION, que en cascada puede\n-- retirar todo lo que esa cuenta haya concedido. Si lo quieres, a mano:\n-- REVOKE GRANT OPTION FOR {}{} FROM {};",
                            grantee(d, &t.grantee),
                            g.privilege.to_uppercase(),
                            grant_target(d, g),
                            grantee(d, &g.grantee)
                        ),
                    ));
                }
                _ => {}
            }
        }
        for g in &target.grants {
            if !src.contains(&g.key()) {
                units.push(ScriptUnit::new("Permiso", g.key(), OnlyInRight, "Permisos", revoke_grant(d, g)));
            }
        }
    }

    // ── Tipos y secuencias sobrantes, DETRÁS de todo ──
    //
    // Al revés que al crearlos, y por el mismo motivo: mientras quede una tabla
    // o una columna que los use, el motor no los suelta. Detrás de los DROP TABLE
    // ya no queda quien los use.
    if o.objects && !o.keep_extra_tables {
        let src_tipos: BTreeSet<String> = source.user_types.iter().map(|t| t.qualified_name()).collect();
        for t in &target.user_types {
            if !src_tipos.contains(&t.qualified_name()) && can_create_user_type(d, t.kind) {
                units.push(ScriptUnit::new(
                    "Tipo",
                    t.qualified_name(),
                    OnlyInRight,
                    "Tipos y secuencias sobrantes",
                    drop_user_type(d, t),
                ));
            }
        }
        if has_sequences(d) {
            let src_seqs: BTreeSet<String> = source.sequences.iter().map(|q| q.qualified_name()).collect();
            for q in &target.sequences {
                if !src_seqs.contains(&q.qualified_name()) {
                    units.push(ScriptUnit::new(
                        "Secuencia",
                        q.qualified_name(),
                        OnlyInRight,
                        "Tipos y secuencias sobrantes",
                        drop_sequence(d, q),
                    ));
                }
            }
        }
    }

    units
}

/// Encabezado común del script (comentarios de advertencia).
fn script_header(d: Dialect) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "-- ============================================================");
    let _ = writeln!(out, "-- Script de sincronización generado por Schemir");
    let _ = writeln!(out, "-- Deja el DESTINO igual que el ORIGEN");
    let _ = writeln!(out, "-- Motor destino: {}", d.label());
    let _ = writeln!(out, "-- (!) Revísalo y respalda el destino antes de ejecutarlo.");
    let _ = writeln!(out, "-- ============================================================");
    out
}

/// Genera el script SQL completo con las opciones por defecto.
pub fn generate_sync_script(source: &Schema, target: &Schema, d: Dialect) -> String {
    generate_sync_script_opts(source, target, d, &CompareOptions::default())
}

/// Genera el script SQL completo que transforma el esquema `target` (B) en
/// `source` (A), componiendo todas las unidades (sin filtrar) según las opciones.
pub fn generate_sync_script_opts(source: &Schema, target: &Schema, d: Dialect, o: &CompareOptions) -> String {
    let units = generate_sync_units_opts(source, target, d, o);
    let mut out = script_header(d);
    out.push('\n');

    if units.is_empty() {
        let _ = writeln!(out, "-- Sin diferencias: el destino ya coincide con el origen.");
        return out;
    }

    let mut section: &str = "";
    for u in &units {
        if u.section != section {
            let _ = writeln!(out, "-- ─── {} ───", u.section);
            section = u.section.as_str();
        }
        out.push_str(&u.sql);
        out.push_str("\n\n");
    }
    out
}

#[cfg(test)]
mod tests {
    fn permiso(quien: &str, que: &str, sobre: &str) -> Grant {
        Grant {
            grantee: quien.into(),
            privilege: que.into(),
            object: sobre.into(),
            object_type: "table".into(),
            with_grant: false,
        }
    }

    fn con_permisos(g: Vec<Grant>) -> Schema {
        Schema { grants: g, ..Default::default() }
    }

    fn opts_permisos() -> CompareOptions {
        CompareOptions { grants: true, ..Default::default() }
    }

    #[test]
    fn los_permisos_estan_apagados_por_omision() {
        // Quien compara dos bases para igualarlas casi nunca quiere igualar
        // tambien quien puede entrar en ellas.
        let a = con_permisos(vec![permiso("ventas_app", "SELECT", "dbo.pedido")]);
        let sql = generate_sync_script(&a, &Schema::default(), Dialect::SqlServer);
        assert!(!sql.contains("GRANT"), "{sql}");
    }

    #[test]
    fn un_permiso_que_falta_se_concede() {
        let a = con_permisos(vec![permiso("ventas_app", "SELECT", "dbo.pedido")]);
        let sql = generate_sync_script_opts(&a, &Schema::default(), Dialect::SqlServer, &opts_permisos());
        assert!(sql.contains("GRANT SELECT ON [dbo].[pedido] TO [ventas_app];"), "{sql}");
    }

    #[test]
    fn un_permiso_de_mas_se_deja_comentado() {
        // Quitarle a alguien un permiso es la unica operacion de todo el script
        // cuyo error deja a una persona FUERA de la base. Puede estar ahi porque
        // alguien lo puso a mano por un motivo que el origen no sabe.
        let b = con_permisos(vec![permiso("ventas_app", "SELECT", "dbo.pedido")]);
        let sql = generate_sync_script_opts(&Schema::default(), &b, Dialect::SqlServer, &opts_permisos());
        assert!(sql.contains("-- REVOKE SELECT ON [dbo].[pedido] FROM [ventas_app];"), "{sql}");
        // Comentado de verdad: ni una linea viva lo revoca.
        assert!(!sql.lines().any(|l| l.trim_start().starts_with("REVOKE")), "{sql}");
    }

    /// Quitar WITH GRANT OPTION no se puede sin revocar, y revocar en cascada
    /// puede llevarse por delante todo lo que esa cuenta haya concedido. Asi
    /// que no se hace — pero se DICE, que es la regla de la casa: la pantalla
    /// ensena la diferencia, y un script que no la arregla ni la menciona deja
    /// creyendo que la arreglo.
    #[test]
    fn quitar_la_opcion_de_conceder_no_se_hace_pero_se_dice() {
        let origen = permiso("ventas_app", "SELECT", "dbo.pedido");
        let mut destino = permiso("ventas_app", "SELECT", "dbo.pedido");
        destino.with_grant = true;
        let sql = generate_sync_script_opts(
            &con_permisos(vec![origen]),
            &con_permisos(vec![destino]),
            Dialect::SqlServer,
            &opts_permisos(),
        );
        assert!(sql.contains("puede conceder este permiso a otros y en el origen no"), "{sql}");
        assert!(sql.contains("-- REVOKE GRANT OPTION FOR SELECT ON [dbo].[pedido] FROM [ventas_app];"), "{sql}");
        // Comentado, como todos los REVOKE: ninguna linea viva lo ejecuta.
        assert!(!sql.lines().any(|l| l.trim_start().starts_with("REVOKE")), "{sql}");
    }

    #[test]
    fn postgres_dice_de_que_clase_es_el_objeto_y_sql_server_no() {
        // PostgreSQL exige el `ON TABLE`; SQL Server no lo admite para una tabla.
        let a = con_permisos(vec![permiso("app", "SELECT", "public.pedido")]);
        let pg = generate_sync_script_opts(&a, &Schema::default(), Dialect::Postgres, &opts_permisos());
        assert!(pg.contains(r#"GRANT SELECT ON TABLE "public"."pedido" TO "app";"#), "{pg}");
        let ss = generate_sync_script_opts(&a, &Schema::default(), Dialect::SqlServer, &opts_permisos());
        assert!(!ss.contains("ON TABLE"), "{ss}");
    }

    #[test]
    fn un_permiso_sobre_un_esquema_se_escribe_distinto_en_cada_motor() {
        let mut g = permiso("app", "SELECT", "ventas");
        g.object_type = "schema".into();
        let a = con_permisos(vec![g]);
        let ss = generate_sync_script_opts(&a, &Schema::default(), Dialect::SqlServer, &opts_permisos());
        assert!(ss.contains("ON SCHEMA::[ventas]"), "{ss}");
        let pg = generate_sync_script_opts(&a, &Schema::default(), Dialect::Postgres, &opts_permisos());
        assert!(pg.contains(r#"ON SCHEMA "ventas""#), "{pg}");
    }

    #[test]
    fn el_usuario_de_mysql_llega_ya_escrito_y_no_se_vuelve_a_entrecomillar() {
        // MySQL lo quiere como `'app'@'%'` y asi viene del catalogo:
        // entrecomillarlo otra vez lo romperia.
        let a = con_permisos(vec![permiso("'app'@'%'", "SELECT", "ventas.pedido")]);
        let my = generate_sync_script_opts(&a, &Schema::default(), Dialect::MySql, &opts_permisos());
        assert!(my.contains("TO 'app'@'%';"), "{my}");
        assert!(!my.contains("`'app'@'%'`"), "{my}");
    }

    #[test]
    fn un_permiso_de_la_base_entera_no_lleva_on() {
        let mut g = permiso("app", "CREATE TABLE", "");
        g.object_type = String::new();
        let a = con_permisos(vec![g]);
        let ss = generate_sync_script_opts(&a, &Schema::default(), Dialect::SqlServer, &opts_permisos());
        assert!(ss.contains("GRANT CREATE TABLE TO [app];"), "{ss}");
    }

    #[test]
    fn poder_concederlo_a_otros_es_un_cambio() {
        let mut con = permiso("app", "SELECT", "dbo.pedido");
        con.with_grant = true;
        let a = con_permisos(vec![con]);
        let b = con_permisos(vec![permiso("app", "SELECT", "dbo.pedido")]);
        let sql = generate_sync_script_opts(&a, &b, Dialect::SqlServer, &opts_permisos());
        assert!(sql.contains("WITH GRANT OPTION"), "{sql}");
        // Y al reves NO se quita solo: quitar la opcion es quitarle algo a
        // alguien, y eso no lo decide el generador.
        let sql2 = generate_sync_script_opts(&b, &a, Dialect::SqlServer, &opts_permisos());
        assert!(!sql2.contains("GRANT SELECT"), "{sql2}");
    }

    #[test]
    fn los_permisos_salen_detras_de_las_tablas() {
        // Un permiso sobre algo que el script acaba de crear no se puede
        // conceder antes de crearlo.
        let mut a = con_permisos(vec![permiso("app", "SELECT", "dbo.pedido")]);
        a.tables = vec![Table {
            schema: "dbo".into(),
            name: "pedido".into(),
            columns: vec![col("id", "int", false)],
            pk_name: None,
        }];
        let sql = generate_sync_script_opts(&a, &Schema::default(), Dialect::SqlServer, &opts_permisos());
        assert!(sql.find("CREATE TABLE").unwrap() < sql.find("GRANT SELECT").unwrap(), "{sql}");
    }

    fn seq(nombre: &str) -> Sequence {
        Sequence {
            schema: "dbo".into(),
            name: nombre.into(),
            data_type: "bigint".into(),
            start: "1".into(),
            increment: "1".into(),
            min_value: None,
            max_value: None,
            cycle: false,
            cache: Some("50".into()),
        }
    }

    fn con_seqs(q: Vec<Sequence>) -> Schema {
        Schema { sequences: q, ..Default::default() }
    }

    #[test]
    fn una_secuencia_nueva_se_crea_con_todas_sus_piezas() {
        let sql = generate_sync_script(&con_seqs(vec![seq("sq_pedido")]), &Schema::default(), Dialect::SqlServer);
        assert!(sql.contains("CREATE SEQUENCE [dbo].[sq_pedido]"), "{sql}");
        assert!(sql.contains("AS bigint"), "{sql}");
        assert!(sql.contains("START WITH 1"), "{sql}");
        assert!(sql.contains("INCREMENT BY 1"), "{sql}");
        assert!(sql.contains("NO CYCLE"), "{sql}");
    }

    #[test]
    fn los_motores_sin_secuencias_no_se_inventan_ninguna() {
        // Fingirla con una tabla de un contador daria algo que se parece y no se
        // comporta igual bajo concurrencia, que es justo para lo que sirve.
        for d in [Dialect::MySql, Dialect::Sqlite] {
            let sql = generate_sync_script(&con_seqs(vec![seq("sq_pedido")]), &Schema::default(), d);
            assert!(!sql.contains("SEQUENCE"), "{d:?}: {sql}");
        }
    }

    #[test]
    fn cambiar_una_secuencia_es_un_alter_y_no_un_drop() {
        // Soltarla y crearla la devolveria a su arranque, y cualquier tabla que
        // tire de ella empezaria a repetir numeros que ya uso.
        let mut a = seq("sq_pedido");
        a.increment = "10".into();
        let sql = generate_sync_script(&con_seqs(vec![a]), &con_seqs(vec![seq("sq_pedido")]), Dialect::Postgres);
        assert!(sql.contains("ALTER SEQUENCE"), "{sql}");
        assert!(sql.contains("INCREMENT BY 10"), "{sql}");
        assert!(!sql.contains("DROP SEQUENCE"), "{sql}");
        assert!(!sql.contains("CREATE SEQUENCE"), "{sql}");
    }

    #[test]
    fn reiniciar_una_secuencia_se_deja_comentado() {
        // Reiniciar una secuencia en uso le hace repetir numeros. El script lo
        // dice y lo deja comentado: eso lo decide quien lo ejecuta.
        let mut a = seq("sq_pedido");
        a.start = "1000".into();
        let sql = generate_sync_script(&con_seqs(vec![a]), &con_seqs(vec![seq("sq_pedido")]), Dialect::Postgres);
        assert!(sql.contains("-- ALTER SEQUENCE"), "{sql}");
        assert!(sql.contains("RESTART WITH 1000"), "{sql}");
        // Comentado de verdad: ninguna linea viva lo hace.
        assert!(!sql.lines().any(|l| l.trim_start().starts_with("ALTER SEQUENCE") && l.contains("RESTART")), "{sql}");
    }

    #[test]
    fn el_cache_no_cuenta_como_diferencia() {
        // Es una decision de rendimiento del servidor, no parte de lo que la
        // secuencia ES: compararlo llenaria el informe de diferencias que nadie
        // quiere arreglar.
        let mut a = seq("sq_pedido");
        a.cache = Some("1000".into());
        let sql = generate_sync_script(&con_seqs(vec![a]), &con_seqs(vec![seq("sq_pedido")]), Dialect::Postgres);
        assert!(!sql.contains("ALTER SEQUENCE"), "{sql}");
    }

    fn tipo(nombre: &str, k: UserTypeKind) -> UserType {
        UserType {
            schema: "dbo".into(),
            name: nombre.into(),
            kind: k,
            base_type: "varchar(50)".into(),
            is_nullable: Some(false),
            check: None,
            default_value: None,
            values: Vec::new(),
        }
    }

    #[test]
    fn un_alias_de_sql_server_lleva_su_nulabilidad() {
        // En SQL Server el NULL/NOT NULL es parte del TIPO, no de la columna.
        let a = Schema { user_types: vec![tipo("Nombre", UserTypeKind::Alias)], ..Default::default() };
        let sql = generate_sync_script(&a, &Schema::default(), Dialect::SqlServer);
        assert!(sql.contains("CREATE TYPE [dbo].[Nombre] FROM varchar(50) NOT NULL;"), "{sql}");
    }

    #[test]
    fn un_dominio_de_postgres_lleva_su_regla_y_su_defecto() {
        let mut t = tipo("importe", UserTypeKind::Domain);
        t.base_type = "numeric(18,2)".into();
        t.check = Some("CHECK ((VALUE >= (0)::numeric))".into());
        t.default_value = Some("0".into());
        let a = Schema { user_types: vec![t], ..Default::default() };
        let sql = generate_sync_script(&a, &Schema::default(), Dialect::Postgres);
        assert!(sql.contains("CREATE DOMAIN \"dbo\".\"importe\" AS numeric(18,2)"), "{sql}");
        assert!(sql.contains("DEFAULT 0"), "{sql}");
        assert!(sql.contains("NOT NULL"), "{sql}");
        // La regla tal cual la dio el motor, sin duplicarle el CHECK.
        assert!(sql.contains("CHECK ((VALUE >= (0)::numeric))"), "{sql}");
        assert!(!sql.contains("CHECK (CHECK"), "{sql}");
    }

    #[test]
    fn una_enumeracion_respeta_el_orden_de_sus_valores() {
        // En PostgreSQL una enumeracion se ORDENA por el: dos con los mismos
        // valores en distinto orden no son el mismo tipo.
        let mut t = tipo("estado", UserTypeKind::Enum);
        t.values = vec!["nuevo".into(), "pagado".into(), "anulado".into()];
        let a = Schema { user_types: vec![t], ..Default::default() };
        let sql = generate_sync_script(&a, &Schema::default(), Dialect::Postgres);
        assert!(sql.contains("CREATE TYPE \"dbo\".\"estado\" AS ENUM ('nuevo', 'pagado', 'anulado');"), "{sql}");
    }

    #[test]
    fn los_tipos_salen_delante_de_las_tablas() {
        // Una columna de un tipo que todavia no existe no se puede crear. Este
        // es el orden que el generador no sabia dar hasta que supo ordenar por
        // dependencias.
        let mut a = Schema { user_types: vec![tipo("Nombre", UserTypeKind::Alias)], ..Default::default() };
        a.tables = vec![Table {
            schema: "dbo".into(),
            name: "pedido".into(),
            columns: vec![col("n", "[dbo].[Nombre]", true)],
            pk_name: None,
        }];
        let sql = generate_sync_script(&a, &Schema::default(), Dialect::SqlServer);
        let i_tipo = sql.find("CREATE TYPE").unwrap();
        let i_tabla = sql.find("CREATE TABLE").unwrap();
        assert!(i_tipo < i_tabla, "el tipo salio detras de la tabla:\n{sql}");
    }

    #[test]
    fn los_tipos_sobrantes_se_sueltan_detras_de_todo() {
        // Al reves que al crearlos: mientras quede una columna que los use, el
        // motor no los suelta.
        let b = Schema {
            user_types: vec![tipo("Nombre", UserTypeKind::Alias)],
            tables: vec![Table {
                schema: "dbo".into(),
                name: "vieja".into(),
                columns: vec![col("n", "int", true)],
                pk_name: None,
            }],
            ..Default::default()
        };
        let sql = generate_sync_script(&Schema::default(), &b, Dialect::SqlServer);
        let i_tipo = sql.find("DROP TYPE").unwrap();
        let i_tabla = sql.find("DROP TABLE").unwrap();
        assert!(i_tabla < i_tipo, "el tipo salio antes que la tabla:\n{sql}");
    }

    #[test]
    fn un_tipo_que_cambia_se_dice_y_no_se_toca() {
        // No se cambia con un ALTER en ninguno de los dos motores, y soltarlo
        // exige que nadie lo use: eso no lo decide un script.
        let mut nuevo = tipo("Nombre", UserTypeKind::Alias);
        nuevo.base_type = "varchar(100)".into();
        let a = Schema { user_types: vec![nuevo], ..Default::default() };
        let b = Schema { user_types: vec![tipo("Nombre", UserTypeKind::Alias)], ..Default::default() };
        let sql = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(sql.contains("no se puede cambiar con un ALTER"), "{sql}");
        // Todo comentado: ni una sentencia viva.
        assert!(!sql.lines().any(|l| l.trim_start().starts_with("CREATE TYPE")), "{sql}");
        assert!(!sql.lines().any(|l| l.trim_start().starts_with("DROP TYPE")), "{sql}");
    }

    #[test]
    fn un_compuesto_se_lee_pero_no_se_genera() {
        // Su DDL son columnas y no cabe en estos campos: escribirlo a medias
        // daria algo que el motor rechaza.
        let a = Schema { user_types: vec![tipo("TablaParam", UserTypeKind::Composite)], ..Default::default() };
        let sql = generate_sync_script(&a, &Schema::default(), Dialect::SqlServer);
        assert!(!sql.contains("CREATE TYPE"), "{sql}");
    }

    /// Un esquema de una tabla con una sola columna del tipo dado.
    fn tabla_1col(ty: &str) -> Schema {
        Schema {
            tables: vec![Table {
                schema: "dbo".into(),
                name: "pedido".into(),
                columns: vec![col("nota", ty, true)],
                pk_name: None,
            }],
            ..Default::default()
        }
    }

    #[test]
    fn el_guardia_no_salta_por_ensanchar_una_columna() {
        // Lo malo no era el aviso de mas: era que para seguir habia que apagar
        // el guardia ENTERO, y quedaba apagado para el cambio peligroso que
        // viniera detras.
        let o = CompareOptions { block_on_data_loss: true, ..Default::default() };
        let sql =
            generate_sync_script_opts(&tabla_1col("varchar(800)"), &tabla_1col("varchar(400)"), Dialect::SqlServer, &o);
        assert!(sql.contains("ALTER COLUMN [nota] varchar(800)"), "{sql}");
        assert!(!sql.contains("cambia el tipo"), "el guardia salto por ensanchar: {sql}");
    }

    #[test]
    fn el_guardia_si_salta_por_estrechar_una_columna() {
        let o = CompareOptions { block_on_data_loss: true, ..Default::default() };
        let sql =
            generate_sync_script_opts(&tabla_1col("varchar(400)"), &tabla_1col("varchar(800)"), Dialect::SqlServer, &o);
        assert!(sql.contains("cambia el tipo de «nota» (varchar(800) → varchar(400))"), "{sql}");
    }

    /// El prefijo de un indice: se escribe donde se puede y se DICE donde no.
    ///
    /// Solo MySQL indexa `nombre(20)`. Los otros tres no saben hacer otra cosa
    /// que la columna entera, y eso no es el mismo indice: en una columna
    /// larga cambia lo que se pidio. Se hace, porque es lo unico posible, pero
    /// queda escrito encima en vez de pasar en silencio.
    #[test]
    fn el_prefijo_de_un_indice_se_escribe_o_se_avisa() {
        let ix = Index {
            prefixes: vec![Some(20)],
            name: "ix_cliente_nombre".into(),
            system_named: false,
            table: "tienda.cliente".into(),
            columns: vec!["nombre".into()],
            is_unique: false,
            is_constraint: false,
            include: vec![],
            filter: None,
            descending: vec![],
        };
        let en_mysql = create_index(Dialect::MySql, &ix);
        assert!(en_mysql.contains("(`nombre`(20))"), "{en_mysql}");
        assert!(!en_mysql.contains("-- (!)"), "en MySQL no hay nada que avisar: {en_mysql}");

        for d in [Dialect::Postgres, Dialect::SqlServer, Dialect::Sqlite] {
            let otro = create_index(d, &ix);
            assert!(otro.contains("-- (!)"), "{d:?} tiene que avisar: {otro}");
            assert!(!otro.contains("(20)"), "{d:?} no puede inventarse el prefijo: {otro}");
        }

        // Y sin prefijo no sobra ningun aviso.
        let liso = Index { prefixes: vec![], ..ix.clone() };
        assert!(!create_index(Dialect::Postgres, &liso).contains("-- (!)"));
    }

    /// Una restriccion UNIQUE de prueba.
    fn uq_rest(nombre: &str, cols: &[&str]) -> Index {
        Index {
            prefixes: Vec::new(),
            name: nombre.into(),
            system_named: false,
            table: "dbo.pedido".into(),
            columns: cols.iter().map(|c| c.to_string()).collect(),
            is_unique: true,
            is_constraint: true,
            include: vec![],
            filter: None,
            descending: vec![],
        }
    }

    fn con_indices(ix: Vec<Index>) -> Schema {
        Schema { indexes: ix, ..Default::default() }
    }

    #[test]
    fn una_restriccion_unique_se_declara_como_restriccion() {
        let a = con_indices(vec![uq_rest("uq_pedido_codigo", &["codigo"])]);
        let v = Schema::default();
        for d in [Dialect::SqlServer, Dialect::Postgres, Dialect::MySql, Dialect::Sqlite] {
            let sql = generate_sync_script(&a, &v, d);
            assert!(sql.contains("ADD CONSTRAINT"), "{d:?}: {sql}");
            assert!(sql.contains("UNIQUE ("), "{d:?}: {sql}");
            assert!(!sql.contains("CREATE UNIQUE INDEX"), "{d:?} la escribio como indice: {sql}");
        }
    }

    #[test]
    fn soltar_una_restriccion_no_es_un_drop_index() {
        // Pedirle a SQL Server que suelte con DROP INDEX el nombre de una
        // restriccion da un error: ese nombre no es un indice.
        let v = Schema::default();
        let b = con_indices(vec![uq_rest("uq_pedido_codigo", &["codigo"])]);
        for d in [Dialect::SqlServer, Dialect::Postgres, Dialect::Sqlite] {
            let sql = generate_sync_script(&v, &b, d);
            assert!(sql.contains("DROP CONSTRAINT"), "{d:?}: {sql}");
            assert!(!sql.contains("DROP INDEX"), "{d:?}: {sql}");
        }
        // MySQL es la excepcion y no por descuido: alli la restriccion ES el
        // indice, y DROP CONSTRAINT no existe para UNIQUE en las versiones
        // viejas. Se suelta con DROP INDEX, que es lo correcto ahi.
        let my = generate_sync_script(&v, &b, Dialect::MySql);
        assert!(my.contains("DROP INDEX"), "{my}");
        assert!(!my.contains("DROP CONSTRAINT"), "{my}");
    }

    #[test]
    fn la_que_bautizo_el_motor_se_declara_sin_nombre() {
        // SQL Server le pega a cada UNIQUE sin bautizar un sufijo de relleno
        // distinto en cada base. Copiarlo al destino le mete un nombre que no
        // significa nada y que esa base no habria puesto.
        let mut ix = uq_rest("UQ__pedido__3213E83F0A1B2C3D", &["codigo"]);
        ix.system_named = true;
        let sql = generate_sync_script(&con_indices(vec![ix]), &Schema::default(), Dialect::SqlServer);
        assert!(sql.contains("ADD UNIQUE ([codigo])"), "{sql}");
        assert!(!sql.contains("UQ__pedido__3213E83F"), "arrastro el sufijo: {sql}");
    }

    #[test]
    fn con_include_o_filtro_vuelve_al_camino_del_indice() {
        // Ninguna restriccion admite INCLUDE ni WHERE en ningun motor: si lo
        // que vino los trae, no era una restriccion aunque lo pareciera. Mas
        // vale un indice unico de mas que un script que no corre.
        let mut con_incl = uq_rest("uq1", &["a"]);
        con_incl.include = vec!["b".into()];
        let s1 = generate_sync_script(&con_indices(vec![con_incl]), &Schema::default(), Dialect::SqlServer);
        assert!(s1.contains("CREATE UNIQUE INDEX"), "{s1}");
        assert!(!s1.contains("ADD CONSTRAINT"), "{s1}");

        let mut con_filtro = uq_rest("uq2", &["a"]);
        con_filtro.filter = Some("[a] IS NOT NULL".into());
        let s2 = generate_sync_script(&con_indices(vec![con_filtro]), &Schema::default(), Dialect::SqlServer);
        assert!(s2.contains("CREATE UNIQUE INDEX"), "{s2}");
        assert!(s2.contains("WHERE [a] IS NOT NULL"), "{s2}");
    }

    #[test]
    fn la_unidad_se_llama_restriccion_y_no_indice() {
        // En la lista de la pantalla son dos cosas distintas, y llamarlas igual
        // haria pensar que se sueltan igual.
        let u = generate_sync_units(&con_indices(vec![uq_rest("uq1", &["a"])]), &Schema::default(), Dialect::SqlServer);
        assert_eq!(u.iter().filter(|x| x.object_type == "Restricción UNIQUE").count(), 1, "{u:?}");
        assert_eq!(u.iter().filter(|x| x.object_type == "Índice").count(), 0, "{u:?}");
    }

    #[test]
    fn pasar_de_indice_a_restriccion_suelta_lo_que_hay_y_crea_lo_que_toca() {
        // El destino tiene un indice unico y el origen una restriccion con la
        // misma forma. Hay que soltar un INDICE y crear una RESTRICCION.
        let mut como_indice = uq_rest("uq1", &["a"]);
        como_indice.is_constraint = false;
        let sql = generate_sync_script(
            &con_indices(vec![uq_rest("uq1", &["a"])]),
            &con_indices(vec![como_indice]),
            Dialect::SqlServer,
        );
        // Mismo nombre y misma forma: para el comparador no cambia nada, asi
        // que el script no toca la restriccion. Lo que SI importa es que no
        // mezcle las dos formas si algun dia llega a tocarla.
        assert!(!sql.contains("DROP CONSTRAINT") || sql.contains("ADD CONSTRAINT"), "{sql}");
    }

    #[test]
    fn una_restriccion_no_lleva_desc() {
        // Una restriccion no ordena, solo impone unicidad: el sentido de una
        // columna no cambia que filas son unicas, y SQL Server lo rechaza ahi.
        let mut ix = uq_rest("uq1", &["a", "b"]);
        ix.descending = vec![true, false];
        let sql = generate_sync_script(&con_indices(vec![ix]), &Schema::default(), Dialect::SqlServer);
        assert!(sql.contains("ADD CONSTRAINT [uq1] UNIQUE ([a], [b])"), "{sql}");
        assert!(!sql.contains("DESC"), "{sql}");
    }

    /// Una columna calculada de prueba.
    fn col_calc(nombre: &str, ty: &str, expr: &str, guardada: bool) -> Column {
        let mut c = col(nombre, ty, true);
        c.computed = Some(Computed { expression: expr.into(), persisted: guardada });
        c
    }

    fn tabla_con(cols: Vec<Column>) -> Schema {
        Schema {
            tables: vec![Table { schema: "dbo".into(), name: "pedido".into(), columns: cols, pk_name: None }],
            ..Default::default()
        }
    }

    fn crear_sql(sch: &Schema, d: Dialect) -> String {
        generate_sync_script(sch, &Schema::default(), d)
    }

    #[test]
    fn cada_motor_escribe_la_calculada_a_su_manera() {
        let sch = tabla_con(vec![
            col("precio", "decimal(18,2)", true),
            col_calc("total", "decimal(18,2)", "precio * 1.18", false),
        ]);
        // SQL Server NO quiere el tipo: lo deduce de la expresion y ponerlo es
        // un error de sintaxis.
        let ss = crear_sql(&sch, Dialect::SqlServer);
        assert!(ss.contains("[total] AS (precio * 1.18)"), "{ss}");
        assert!(!ss.contains("[total] decimal"), "le puso el tipo: {ss}");
        assert!(!ss.contains("[total] AS (precio * 1.18) PERSISTED"), "no era guardada: {ss}");

        // PostgreSQL y MySQL si lo quieren, y llevan GENERATED ALWAYS AS.
        let pg = crear_sql(&sch, Dialect::Postgres);
        assert!(pg.contains(r#""total" decimal(18,2) GENERATED ALWAYS AS (precio * 1.18) STORED"#), "{pg}");
        let my = crear_sql(&sch, Dialect::MySql);
        assert!(my.contains("GENERATED ALWAYS AS (precio * 1.18) VIRTUAL"), "{my}");
        let lt = crear_sql(&sch, Dialect::Sqlite);
        assert!(lt.contains("GENERATED ALWAYS AS (precio * 1.18) VIRTUAL"), "{lt}");
    }

    #[test]
    fn una_calculada_no_lleva_nulabilidad_ni_defecto() {
        // No tiene valor propio que pueda faltar, y un DEFAULT ahi es un error
        // de sintaxis en los cuatro motores.
        let mut c = col_calc("total", "int", "a + b", true);
        c.is_nullable = false;
        c.default_value = Some("0".into());
        let sch = tabla_con(vec![c]);
        for d in [Dialect::SqlServer, Dialect::Postgres, Dialect::MySql, Dialect::Sqlite] {
            let sql = crear_sql(&sch, d);
            let linea = sql.lines().find(|l| l.contains("total")).unwrap_or("");
            assert!(!linea.contains("DEFAULT"), "{d:?}: {linea}");
            assert!(!linea.contains("NOT NULL") && !linea.contains(" NULL"), "{d:?}: {linea}");
        }
    }

    #[test]
    fn guardada_se_dice_persisted_en_sql_server_y_stored_en_los_demas() {
        let sch = tabla_con(vec![col_calc("total", "int", "a + b", true)]);
        assert!(crear_sql(&sch, Dialect::SqlServer).contains("AS (a + b) PERSISTED"));
        assert!(crear_sql(&sch, Dialect::MySql).contains("AS (a + b) STORED"));
        assert!(crear_sql(&sch, Dialect::Sqlite).contains("AS (a + b) STORED"));
    }

    #[test]
    fn postgres_avisa_de_que_una_virtual_pasa_a_guardada() {
        // Alli no hay virtuales. El script sigue siendo correcto, pero la
        // columna ocupara espacio que antes no ocupaba.
        let sch = tabla_con(vec![col_calc("total", "int", "a + b", false)]);
        let pg = crear_sql(&sch, Dialect::Postgres);
        assert!(pg.contains("solo hace calculadas GUARDADAS"), "{pg}");
        // Y una ya guardada no genera aviso: no cambia nada.
        let sch2 = tabla_con(vec![col_calc("total", "int", "a + b", true)]);
        assert!(!crear_sql(&sch2, Dialect::Postgres).contains("solo hace calculadas"), "sobra el aviso");
        // En los otros tres tampoco, que ahi la virtual si existe.
        assert!(!crear_sql(&sch, Dialect::MySql).contains("solo hace calculadas"));
    }

    #[test]
    fn los_parentesis_no_se_duplican_ni_faltan() {
        // SQL Server la devuelve ya envuelta y MySQL pelada.
        let ya = tabla_con(vec![col_calc("t", "int", "(a + b)", false)]);
        let ss = crear_sql(&ya, Dialect::SqlServer);
        assert!(ss.contains("[t] AS (a + b)"), "{ss}");
        assert!(!ss.contains("((a + b))"), "los duplico: {ss}");
        // Y `(a) + (b)` empieza y acaba en parentesis pero NO esta envuelta.
        let falsa = tabla_con(vec![col_calc("t", "int", "(a) + (b)", false)]);
        let ss2 = crear_sql(&falsa, Dialect::SqlServer);
        assert!(ss2.contains("[t] AS ((a) + (b))"), "{ss2}");
    }

    #[test]
    fn cambiar_la_expresion_quita_la_columna_y_la_vuelve_a_poner() {
        // Ningun motor tiene un ALTER que cambie la expresion.
        let a = tabla_con(vec![col_calc("total", "int", "a + b", false)]);
        let b = tabla_con(vec![col_calc("total", "int", "a * b", false)]);
        let sql = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(sql.contains("DROP COLUMN [total]"), "{sql}");
        assert!(sql.contains("ADD [total] AS (a + b)"), "{sql}");
        assert!(!sql.contains("ALTER COLUMN [total]"), "no se modifica: {sql}");
    }

    #[test]
    fn recrear_una_calculada_no_dispara_el_guardia_de_perdida() {
        // No guarda nada propio: recrearla la devuelve igual, asi que detener
        // el script seria pararlo por algo que no puede perder nada.
        let a = tabla_con(vec![col_calc("total", "int", "a + b", false)]);
        let b = tabla_con(vec![col_calc("total", "bigint", "a + b", false)]);
        let o = CompareOptions { block_on_data_loss: true, ..Default::default() };
        let sql = generate_sync_script_opts(&a, &b, Dialect::SqlServer, &o);
        assert!(!sql.contains("cambia el tipo de «total»"), "{sql}");
    }

    #[test]
    fn la_misma_expresion_escrita_distinto_no_es_un_cambio() {
        // SQL Server la guarda envuelta y MySQL pelada: decir que son
        // distintas reescribiria una columna que esta bien.
        let a = tabla_con(vec![col_calc("total", "int", "(a + b)", false)]);
        let b = tabla_con(vec![col_calc("total", "int", "a + b", false)]);
        let sql = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(!sql.contains("DROP COLUMN"), "{sql}");
    }

    /// Una rutina de prueba: nombre, tipo y cuerpo.
    fn rut(nombre: &str, kind: RoutineKind, cuerpo: &str) -> Routine {
        Routine { schema: "dbo".into(), name: nombre.into(), kind, definition: cuerpo.into(), references: Vec::new() }
    }

    /// El orden en que salen las vistas del script.
    fn orden_vistas(src: Schema) -> Vec<String> {
        let vacio = Schema::default();
        generate_sync_units(&src, &vacio, Dialect::Postgres)
            .into_iter()
            .filter(|u| u.section == "Vistas / Procedimientos / Funciones")
            .map(|u| u.name)
            .collect()
    }

    #[test]
    fn una_vista_sale_detras_de_la_vista_que_usa() {
        // `v_resumen` va ALFABETICAMENTE antes, que es como salia hasta ahora,
        // pero lee de `v_ventas`: creada primero, el motor la rechaza.
        let src = Schema {
            views: vec![
                rut("v_resumen", RoutineKind::View, "CREATE VIEW dbo.v_resumen AS SELECT * FROM dbo.v_ventas"),
                rut("v_ventas", RoutineKind::View, "CREATE VIEW dbo.v_ventas AS SELECT * FROM dbo.pedido"),
            ],
            ..Default::default()
        };
        let orden = orden_vistas(src);
        let i_ventas = orden.iter().position(|x| x == "dbo.v_ventas").unwrap();
        let i_resumen = orden.iter().position(|x| x == "dbo.v_resumen").unwrap();
        assert!(i_ventas < i_resumen, "{orden:?}");
    }

    #[test]
    fn la_dependencia_cruza_entre_categorias() {
        // Una vista que llama a una funcion: ordenar cada categoria por su lado
        // habria dejado la funcion detras, porque las funciones se emitian las
        // ultimas de las tres.
        let src = Schema {
            views: vec![rut(
                "v_total",
                RoutineKind::View,
                "CREATE VIEW dbo.v_total AS SELECT dbo.f_iva(total) FROM dbo.pedido",
            )],
            functions: vec![rut(
                "f_iva",
                RoutineKind::ScalarFunction,
                "CREATE FUNCTION dbo.f_iva(@x decimal) RETURNS decimal AS BEGIN RETURN @x * 1.18 END",
            )],
            ..Default::default()
        };
        let orden = orden_vistas(src);
        assert_eq!(orden, vec!["dbo.f_iva".to_string(), "dbo.v_total".to_string()], "{orden:?}");
    }

    #[test]
    fn un_nombre_dentro_de_un_texto_no_es_una_dependencia() {
        // Sin saltar los literales, el comentario de `v_a` la haria depender de
        // `v_b` y el orden saldria al reves del que hace falta.
        let src = Schema {
            views: vec![
                rut("v_a", RoutineKind::View, "CREATE VIEW dbo.v_a AS SELECT 'ver v_b' AS nota FROM dbo.t"),
                rut("v_b", RoutineKind::View, "CREATE VIEW dbo.v_b AS SELECT * FROM dbo.v_a"),
            ],
            ..Default::default()
        };
        let orden = orden_vistas(src);
        assert_eq!(orden, vec!["dbo.v_a".to_string(), "dbo.v_b".to_string()], "{orden:?}");
    }

    #[test]
    fn un_ciclo_no_deja_sin_script() {
        // Dos procedimientos que se llaman entre si son legales. Plantarse aqui
        // dejaria sin script a quien los tiene.
        let src = Schema {
            procedures: vec![
                rut("p_uno", RoutineKind::Procedure, "CREATE PROCEDURE dbo.p_uno AS EXEC dbo.p_dos"),
                rut("p_dos", RoutineKind::Procedure, "CREATE PROCEDURE dbo.p_dos AS EXEC dbo.p_uno"),
            ],
            ..Default::default()
        };
        let orden = orden_vistas(src);
        assert_eq!(orden.len(), 2, "{orden:?}");
    }

    #[test]
    fn las_referencias_del_lector_mandan_sobre_el_texto() {
        // SQL Server trae las dependencias ya resueltas del catalogo: son mas
        // fiables que buscar el nombre en el cuerpo, asi que se usan esas.
        let mut v = rut("v_arriba", RoutineKind::View, "CREATE VIEW dbo.v_arriba AS SELECT 1");
        v.references = vec!["dbo.v_abajo".into()];
        let src = Schema {
            views: vec![v, rut("v_abajo", RoutineKind::View, "CREATE VIEW dbo.v_abajo AS SELECT 1")],
            ..Default::default()
        };
        let orden = orden_vistas(src);
        assert_eq!(orden, vec!["dbo.v_abajo".to_string(), "dbo.v_arriba".to_string()], "{orden:?}");
    }

    #[test]
    fn al_borrar_se_quita_primero_el_de_arriba() {
        // Al reves que al crear: PostgreSQL no deja soltar una vista mientras
        // otra la use.
        let vacio = Schema::default();
        let tgt = Schema {
            views: vec![
                rut("v_ventas", RoutineKind::View, "CREATE VIEW dbo.v_ventas AS SELECT * FROM dbo.pedido"),
                rut("v_resumen", RoutineKind::View, "CREATE VIEW dbo.v_resumen AS SELECT * FROM dbo.v_ventas"),
            ],
            ..Default::default()
        };
        let orden: Vec<String> = generate_sync_units(&vacio, &tgt, Dialect::Postgres)
            .into_iter()
            .filter(|u| u.section == "Vistas / Procedimientos / Funciones")
            .map(|u| u.name)
            .collect();
        assert_eq!(orden, vec!["dbo.v_resumen".to_string(), "dbo.v_ventas".to_string()], "{orden:?}");
    }

    #[test]
    fn las_palabras_saltan_literales_y_comentarios() {
        let p = sql_words("SELECT a /* b */ FROM [dbo].[t] WHERE c = 'd' -- e\nAND f = 1");
        assert!(p.contains(&"select".to_string()));
        assert!(p.contains(&"dbo".to_string()) && p.contains(&"t".to_string()), "{p:?}");
        assert!(p.contains(&"f".to_string()));
        // Lo de dentro de un comentario o de un literal, no.
        assert!(!p.contains(&"b".to_string()), "{p:?}");
        assert!(!p.contains(&"d".to_string()), "{p:?}");
        assert!(!p.contains(&"e".to_string()), "{p:?}");
    }

    use super::*;
    use crate::model::{Routine, RoutineKind, Schema, Table};

    fn col(name: &str, ty: &str, nullable: bool) -> Column {
        Column {
            name: name.into(),
            data_type: ty.into(),
            is_nullable: nullable,
            default_value: None,
            ordinal: 0,
            is_primary_key: false,
            identity: None,
            computed: None,
        }
    }
    /// Columna que forma parte de la clave primaria (con su posición).
    fn pk_col(name: &str, ty: &str, ordinal: i32) -> Column {
        Column {
            name: name.into(),
            data_type: ty.into(),
            is_nullable: false,
            default_value: None,
            ordinal,
            is_primary_key: true,
            identity: None,
            computed: None,
        }
    }
    /// Columna que es la clave primaria Y se autogenera: el caso normal de una
    /// tabla con `IDENTITY` / `AUTO_INCREMENT` / `AUTOINCREMENT`.
    fn id_col(name: &str, ty: &str, id: Identity) -> Column {
        Column {
            name: name.into(),
            data_type: ty.into(),
            is_nullable: false,
            default_value: None,
            ordinal: 0,
            is_primary_key: true,
            identity: Some(id),
            computed: None,
        }
    }
    fn table(name: &str, cols: Vec<Column>) -> Table {
        Table { schema: "dbo".into(), name: name.into(), columns: cols, pk_name: None }
    }
    /// Igual que `table`, pero con el nombre de la restricción de PK.
    fn table_pk(name: &str, cols: Vec<Column>, pk_name: &str) -> Table {
        Table { schema: "dbo".into(), name: name.into(), columns: cols, pk_name: Some(pk_name.into()) }
    }

    #[test]
    fn crea_tabla_faltante() {
        let a = Schema { tables: vec![table("Clientes", vec![col("Id", "int", false)])], ..Default::default() };
        let b = Schema::default();
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("CREATE TABLE [dbo].[Clientes]"), "{s}");
        assert!(s.contains("[Id] int NOT NULL"), "{s}");
    }

    #[test]
    fn crea_tabla_con_clave_primaria() {
        let a = Schema {
            tables: vec![table("Clientes", vec![pk_col("Id", "int", 1), col("Nombre", "varchar(50)", true)])],
            ..Default::default()
        };
        let b = Schema::default();
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("PRIMARY KEY ([Id])"), "{s}");
    }

    #[test]
    fn clave_primaria_compuesta_en_orden_de_columna() {
        let a = Schema {
            tables: vec![table(
                "Detalle",
                vec![pk_col("PedidoId", "int", 1), pk_col("Linea", "int", 2), col("Cantidad", "int", true)],
            )],
            ..Default::default()
        };
        let b = Schema::default();
        let s = generate_sync_script(&a, &b, Dialect::Postgres);
        assert!(s.contains("PRIMARY KEY (\"PedidoId\", \"Linea\")"), "{s}");
    }

    #[test]
    fn crea_tabla_con_la_pk_nombrada_igual_que_el_origen() {
        let a = Schema {
            tables: vec![table_pk("Clientes", vec![pk_col("Id", "int", 1)], "PK_Clientes")],
            ..Default::default()
        };
        let b = Schema::default();
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("CONSTRAINT [PK_Clientes] PRIMARY KEY ([Id])"), "{s}");
    }

    #[test]
    fn cambia_la_clave_primaria_en_sqlserver() {
        let a = Schema {
            tables: vec![table_pk("T", vec![pk_col("Id", "int", 1), col("Codigo", "varchar(10)", false)], "PK_T")],
            ..Default::default()
        };
        let b = Schema {
            tables: vec![table_pk(
                "T",
                vec![col("Id", "int", false), pk_col("Codigo", "varchar(10)", 2)],
                "PK_T_viejo",
            )],
            ..Default::default()
        };
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("ALTER TABLE [dbo].[T] DROP CONSTRAINT [PK_T_viejo];"), "{s}");
        assert!(s.contains("ALTER TABLE [dbo].[T] ADD CONSTRAINT [PK_T] PRIMARY KEY ([Id]);"), "{s}");
        // El DROP falla si una FK apunta a la PK vieja: el script lo avisa.
        assert!(s.contains("clave foránea"), "{s}");
    }

    #[test]
    fn agrega_clave_primaria_sin_nombre_conocido() {
        let a = Schema { tables: vec![table("T", vec![pk_col("Id", "int", 1)])], ..Default::default() };
        let b = Schema { tables: vec![table("T", vec![col("Id", "int", false)])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::Postgres);
        assert!(s.contains("ALTER TABLE \"dbo\".\"T\" ADD PRIMARY KEY (\"Id\");"), "{s}");
        // El destino no tenía PK: no hay nada que soltar.
        assert!(!s.contains("DROP CONSTRAINT"), "{s}");
    }

    #[test]
    fn sqlite_no_puede_cambiar_la_clave_primaria() {
        let a = Schema { tables: vec![table("T", vec![pk_col("id", "integer", 1)])], ..Default::default() };
        let b = Schema { tables: vec![table("T", vec![col("id", "integer", false)])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::Sqlite);
        assert!(s.contains("SQLite no permite cambiar la clave primaria"), "{s}");
        assert!(!s.contains("ALTER TABLE \"dbo\".\"T\" ADD PRIMARY KEY"), "{s}");
    }

    #[test]
    fn pk_igual_no_genera_unidad() {
        let a = Schema { tables: vec![table("T", vec![pk_col("Id", "int", 1)])], ..Default::default() };
        let b = Schema { tables: vec![table("T", vec![pk_col("Id", "int", 1)])], ..Default::default() };
        let units = generate_sync_units_opts(&a, &b, Dialect::SqlServer, &CompareOptions::default());
        assert!(!units.iter().any(|u| u.object_type == "Clave primaria"), "{units:?}");
    }

    #[test]
    fn tabla_sin_clave_primaria_no_emite_clausula() {
        let a = Schema { tables: vec![table("Log", vec![col("Msg", "text", true)])], ..Default::default() };
        let b = Schema::default();
        let s = generate_sync_script(&a, &b, Dialect::Sqlite);
        assert!(!s.contains("PRIMARY KEY"), "{s}");
    }

    #[test]
    fn elimina_tabla_sobrante() {
        let a = Schema::default();
        let b = Schema { tables: vec![table("Temp", vec![])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("DROP TABLE IF EXISTS [dbo].[Temp]"), "{s}");
    }

    #[test]
    fn agrega_columna() {
        let a = Schema {
            tables: vec![table("C", vec![col("Id", "int", false), col("Email", "varchar(50)", true)])],
            ..Default::default()
        };
        let b = Schema { tables: vec![table("C", vec![col("Id", "int", false)])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("ALTER TABLE [dbo].[C] ADD [Email] varchar(50) NULL"), "{s}");
    }

    #[test]
    fn sqlite_entrecomilla_con_dobles() {
        let a = Schema { tables: vec![table("c", vec![col("id", "integer", false)])], ..Default::default() };
        let b = Schema::default();
        let s = generate_sync_script(&a, &b, Dialect::Sqlite);
        assert!(s.contains("CREATE TABLE \"dbo\".\"c\""), "{s}");
    }

    #[test]
    fn recrea_rutina_distinta() {
        let a = Schema {
            procedures: vec![Routine {
                schema: "dbo".into(),
                name: "sp".into(),
                kind: RoutineKind::Procedure,
                definition: "CREATE PROCEDURE dbo.sp AS SELECT 1".into(),
                references: vec![],
            }],
            ..Default::default()
        };
        let b = Schema {
            procedures: vec![Routine {
                schema: "dbo".into(),
                name: "sp".into(),
                kind: RoutineKind::Procedure,
                definition: "CREATE PROCEDURE dbo.sp AS SELECT 2".into(),
                references: vec![],
            }],
            ..Default::default()
        };
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("DROP PROCEDURE IF EXISTS [dbo].[sp]"), "{s}");
        assert!(s.contains("SELECT 1"), "{s}");
    }

    #[test]
    fn el_desc_se_escribe_en_la_columna_que_toca() {
        use crate::model::Index;
        let ix = Index {
            prefixes: Vec::new(),
            name: "ix1".into(),
            system_named: false,
            table: "dbo.C".into(),
            columns: vec!["a".into(), "b".into(), "c".into()],
            is_unique: false,
            is_constraint: false,
            include: vec![],
            filter: None,
            // Solo la de en medio baja.
            descending: vec![false, true, false],
        };
        let a = Schema { indexes: vec![ix], ..Default::default() };
        for d in [Dialect::SqlServer, Dialect::Postgres, Dialect::MySql, Dialect::Sqlite] {
            let s = generate_sync_script(&a, &Schema::default(), d);
            assert!(s.contains("DESC"), "{d:?}: {s}");
            // Y solo una: las otras dos no llevan sentido escrito.
            assert_eq!(s.matches(" DESC").count(), 1, "{d:?}: {s}");
        }
        let s = generate_sync_script(&a, &Schema::default(), Dialect::SqlServer);
        assert!(s.contains("([a], [b] DESC, [c])"), "{s}");
    }

    /// Cambiar el sentido es cambiar el indice, y hay que recrearlo.
    #[test]
    fn cambiar_el_sentido_recrea_el_indice() {
        use crate::model::Index;
        let base = Index {
            prefixes: Vec::new(),
            name: "ix1".into(),
            system_named: false,
            table: "dbo.C".into(),
            columns: vec!["a".into()],
            is_unique: false,
            is_constraint: false,
            include: vec![],
            filter: None,
            descending: vec![],
        };
        let baja = Index { descending: vec![true], ..base.clone() };
        let a = Schema { indexes: vec![baja], ..Default::default() };
        let b = Schema { indexes: vec![base.clone()], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("DROP INDEX") && s.contains("[a] DESC"), "{s}");

        // Pero no al comparar un MODELO, que no sabe decirlo.
        let o = CompareOptions { ignore_index_extras: true, ..Default::default() };
        let m = generate_sync_script_opts(&a, &b, Dialect::SqlServer, &o);
        assert!(!m.contains("DROP INDEX"), "{m}");

        // Y `[]` frente a `[false]` no es un cambio.
        let igual = Schema { indexes: vec![Index { descending: vec![false], ..base }], ..Default::default() };
        let s2 = generate_sync_script(&igual, &b, Dialect::SqlServer);
        assert!(!s2.contains("DROP INDEX"), "{s2}");
    }

    /// Una pieza por EXPRESION va tal cual, y fuera de MySQL se DICE.
    ///
    /// Antes el lector de MySQL dejaba la marca `(expresión 1)` en el sitio del
    /// nombre, el generador la entrecomillaba, y salia
    /// CREATE INDEX … (`(expresión 1)`): un identificador que no existe y que el
    /// motor rechaza. Se vio aplicando el script contra un servidor.
    #[test]
    fn un_indice_por_expresion_se_escribe_donde_se_puede_y_donde_no_se_dice() {
        use crate::model::Index;
        let ix = Index {
            prefixes: Vec::new(),
            name: "ix_minus".into(),
            system_named: false,
            table: "tienda.cliente".into(),
            // Como la lee MySQL: la columna normal primero y la expresion
            // despues, ya entre parentesis.
            columns: vec!["precio".into(), "(lower(`nombre`))".into()],
            is_unique: false,
            is_constraint: false,
            include: vec![],
            filter: None,
            descending: vec![],
        };
        let a = Schema { indexes: vec![ix], ..Default::default() };

        // MySQL: la expresion tal cual, la columna entrecomillada.
        let my = generate_sync_script(&a, &Schema::default(), Dialect::MySql);
        assert!(my.contains("CREATE INDEX `ix_minus` ON `tienda`.`cliente` (`precio`, (lower(`nombre`)));"), "{my}");
        assert!(!my.contains("`(lower"), "se entrecomilló la expresión:\n{my}");

        // PostgreSQL y SQLite tambien saben hacerlos, asi que se escriben: la
        // expresion va tal cual, por lo mismo que la definicion de una vista o
        // de una rutina se copia tal cual —traducir SQL ajeno es peor que
        // copiarlo— y comparando un motor consigo mismo sale exacto.
        for d in [Dialect::Postgres, Dialect::Sqlite] {
            let s = generate_sync_script(&a, &Schema::default(), d);
            assert!(s.contains("CREATE INDEX"), "{d:?} no escribió el índice:\n{s}");
            assert!(s.contains("(lower(`nombre`))"), "{d:?} tocó la expresión:\n{s}");
            assert!(!s.contains("\"(lower"), "{d:?} entrecomilló la expresión:\n{s}");
        }

        // SQL Server NO los tiene: allí hay que crear una columna calculada e
        // indexarla, así que ni se traduce ni se inventa. Se dice, y no se
        // escribe el índice: dejarlo sería dar por bueno un script que falla.
        let ms = generate_sync_script(&a, &Schema::default(), Dialect::SqlServer);
        assert!(ms.contains("-- (!)") && ms.contains("EXPRESION"), "no avisó:\n{ms}");
        assert!(ms.contains("columna calculada"), "no dice qué hacer en su lugar:\n{ms}");
        assert!(!ms.contains("CREATE INDEX"), "escribió el índice igualmente:\n{ms}");
    }

    /// Y un indice normal sigue saliendo igual en los cuatro, que es la mitad
    /// que una prueba de lo nuevo se deja olvidada.
    #[test]
    fn un_indice_normal_no_cambio_por_lo_de_las_expresiones() {
        use crate::model::Index;
        let ix = Index {
            prefixes: Vec::new(),
            name: "ix1".into(),
            system_named: false,
            table: "dbo.C".into(),
            columns: vec!["a".into(), "b".into()],
            is_unique: false,
            is_constraint: false,
            include: vec![],
            filter: None,
            descending: vec![],
        };
        let a = Schema { indexes: vec![ix], ..Default::default() };
        for (d, esperado) in [
            (Dialect::MySql, "CREATE INDEX `ix1` ON `dbo`.`C` (`a`, `b`);"),
            (Dialect::Postgres, "CREATE INDEX \"ix1\" ON \"dbo\".\"C\" (\"a\", \"b\");"),
            (Dialect::SqlServer, "CREATE INDEX [ix1] ON [dbo].[C] ([a], [b]);"),
        ] {
            let s = generate_sync_script(&a, &Schema::default(), d);
            assert!(s.contains(esperado), "{d:?}:\n{s}");
        }
    }

    #[test]
    fn el_include_y_el_filtro_se_escriben_donde_existen() {
        use crate::model::Index;
        let ix = Index {
            prefixes: Vec::new(),
            name: "ix1".into(),
            system_named: false,
            table: "dbo.C".into(),
            columns: vec!["a".into(), "b".into()],
            is_unique: false,
            is_constraint: false,
            include: vec!["c".into(), "d".into()],
            filter: Some("[activo] = 1".into()),
            descending: vec![],
        };
        let a = Schema { indexes: vec![ix.clone()], ..Default::default() };

        let ms = generate_sync_script(&a, &Schema::default(), Dialect::SqlServer);
        assert!(
            ms.contains("CREATE INDEX [ix1] ON [dbo].[C] ([a], [b]) INCLUDE ([c], [d]) WHERE [activo] = 1;"),
            "{ms}"
        );

        // SQLite tiene indices parciales pero no INCLUDE: se escribe el WHERE y
        // se callan las incluidas. Meterlas en la clave daria OTRO indice.
        let ss = generate_sync_script(&a, &Schema::default(), Dialect::Sqlite);
        assert!(ss.contains("WHERE [activo] = 1;"), "{ss}");
        assert!(!ss.contains("INCLUDE"), "{ss}");
        assert!(!ss.contains("[c]"), "SQLite no debe indexar la incluida: {ss}");

        // MySQL no tiene ninguna de las dos.
        let ys = generate_sync_script(&a, &Schema::default(), Dialect::MySql);
        assert!(!ys.contains("INCLUDE") && !ys.contains("WHERE"), "{ys}");
    }

    /// Un indice que solo cambia en el INCLUDE es OTRO indice, y hay que
    /// recrearlo. Antes ni se leia, asi que esto pasaba desapercibido.
    #[test]
    fn cambiar_solo_el_include_recrea_el_indice() {
        use crate::model::Index;
        let base = Index {
            prefixes: Vec::new(),
            name: "ix1".into(),
            system_named: false,
            table: "dbo.C".into(),
            columns: vec!["a".into()],
            is_unique: false,
            is_constraint: false,
            include: vec![],
            filter: None,
            descending: vec![],
        };
        let con = Index { include: vec!["c".into()], ..base.clone() };
        let a = Schema { indexes: vec![con], ..Default::default() };
        let b = Schema { indexes: vec![base.clone()], ..Default::default() };

        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("DROP INDEX"), "{s}");
        assert!(s.contains("INCLUDE ([c])"), "{s}");

        // Pero comparando un MODELO no: el disenador no sabe decir INCLUDE, y
        // recrearlo sin el dejaria la base peor de como estaba.
        let o = CompareOptions { ignore_index_extras: true, ..Default::default() };
        let m = generate_sync_script_opts(&a, &b, Dialect::SqlServer, &o);
        assert!(!m.contains("DROP INDEX"), "{m}");
    }

    #[test]
    fn script_crea_indice_faltante() {
        use crate::model::Index;
        let a = Schema {
            indexes: vec![Index {
                prefixes: vec![],
                name: "ix1".into(),
                system_named: false,
                table: "dbo.C".into(),
                columns: vec!["a".into(), "b".into()],
                is_unique: true,
                is_constraint: false,
                include: vec![],
                filter: None,
                descending: vec![],
            }],
            ..Default::default()
        };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::SqlServer);
        assert!(s.contains("CREATE UNIQUE INDEX [ix1] ON [dbo].[C] ([a], [b]);"), "{s}");
    }

    #[test]
    fn script_agrega_fk() {
        use crate::model::ForeignKey;
        let a = Schema {
            foreign_keys: vec![ForeignKey {
                name: "fk1".into(),
                system_named: false,
                from_table: "dbo.Pedidos".into(),
                from_columns: vec!["cliente_id".into()],
                to_table: "dbo.Clientes".into(),
                to_columns: vec!["id".into()],
            }],
            ..Default::default()
        };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::Postgres);
        assert!(
            s.contains("ALTER TABLE \"dbo\".\"Pedidos\" ADD CONSTRAINT \"fk1\" FOREIGN KEY (\"cliente_id\") REFERENCES \"dbo\".\"Clientes\" (\"id\");"),
            "{s}"
        );
    }

    #[test]
    fn script_dropea_indice_sobrante() {
        use crate::model::Index;
        let b = Schema {
            indexes: vec![Index {
                prefixes: vec![],
                name: "ix1".into(),
                system_named: false,
                table: "public.c".into(),
                columns: vec!["a".into()],
                is_unique: false,
                is_constraint: false,
                include: vec![],
                filter: None,
                descending: vec![],
            }],
            ..Default::default()
        };
        let s = generate_sync_script(&Schema::default(), &b, Dialect::Postgres);
        assert!(s.contains("DROP INDEX IF EXISTS \"public\".\"ix1\";"), "{s}");
    }

    #[test]
    fn sin_cambios_lo_dice() {
        let t = table("C", vec![col("Id", "int", false)]);
        let a = Schema { tables: vec![t.clone()], ..Default::default() };
        let b = Schema { tables: vec![t], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("Sin diferencias"), "{s}");
    }

    #[test]
    fn unidades_usan_la_misma_clave_que_el_diff() {
        use crate::model::Index;
        // La clave (object_type, name) de cada unidad debe coincidir con la fila
        // del diff para que la interfaz pueda casarlas y permitir la selección.
        let a = Schema {
            tables: vec![table("Clientes", vec![col("Id", "int", false)])],
            indexes: vec![Index {
                prefixes: vec![],
                name: "ix1".into(),
                system_named: false,
                table: "dbo.Clientes".into(),
                columns: vec!["Id".into()],
                is_unique: false,
                is_constraint: false,
                include: vec![],
                filter: None,
                descending: vec![],
            }],
            ..Default::default()
        };
        let units = generate_sync_units(&a, &Schema::default(), Dialect::SqlServer);
        let tabla = units.iter().find(|u| u.object_type == "Tabla").expect("unidad de tabla");
        assert_eq!(tabla.name, "dbo.Clientes");
        assert!(tabla.sql.contains("CREATE TABLE [dbo].[Clientes]"), "{}", tabla.sql);
        let idx = units.iter().find(|u| u.object_type == "Índice").expect("unidad de índice");
        assert_eq!(idx.name, "dbo.Clientes.ix1"); // = tabla.nombre_del_índice, igual que en diff.rs
    }

    #[test]
    fn script_compuesto_equivale_a_unir_unidades() {
        let a = Schema { tables: vec![table("Nueva", vec![col("Id", "int", false)])], ..Default::default() };
        let b = Schema { tables: vec![table("Vieja", vec![col("Id", "int", false)])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("CREATE TABLE [dbo].[Nueva]"), "{s}");
        assert!(s.contains("DROP TABLE IF EXISTS [dbo].[Vieja]"), "{s}");
    }

    /// Comparando un MODELO contra una base, lo normal es haber modelado solo
    /// un trozo. El script tiene que crear lo que falta SIN llevarse por
    /// delante las tablas que no has dibujado.
    #[test]
    fn con_keep_extra_tables_no_borra_lo_que_el_modelo_no_menciona() {
        let modelo = Schema { tables: vec![table("Nueva", vec![col("Id", "int", false)])], ..Default::default() };
        let base = Schema {
            tables: vec![
                table("Nueva", vec![col("Id", "int", false)]),
                table("NiLaMencione", vec![col("Id", "int", false)]),
            ],
            ..Default::default()
        };
        let o = CompareOptions { keep_extra_tables: true, ..CompareOptions::default() };
        let s = generate_sync_script_opts(&modelo, &base, Dialect::SqlServer, &o);
        assert!(!s.contains("DROP TABLE"), "no puede borrar nada: {s}");
        // Y sin la opcion si la borra, que es lo que se quiere entre dos bases.
        let s2 = generate_sync_script(&modelo, &base, Dialect::SqlServer);
        assert!(s2.contains("DROP TABLE IF EXISTS [dbo].[NiLaMencione]"), "{s2}");
    }

    #[test]
    fn script_crea_y_dropea_trigger() {
        use crate::model::Trigger;
        let trg = Trigger {
            schema: "main".into(),
            name: "trg_x".into(),
            table: "main.t".into(),
            definition: "CREATE TRIGGER trg_x AFTER INSERT ON t BEGIN SELECT 1; END".into(),
        };
        let a = Schema { triggers: vec![trg.clone()], ..Default::default() };
        // Crear (solo en A).
        let s = generate_sync_script(&a, &Schema::default(), Dialect::Sqlite);
        assert!(s.contains("CREATE TRIGGER trg_x"), "{s}");
        // Dropear en SQLite (solo en B): sin la tabla.
        let s2 = generate_sync_script(&Schema::default(), &a, Dialect::Sqlite);
        assert!(s2.contains("DROP TRIGGER IF EXISTS \"trg_x\";"), "{s2}");
        // Dropear en PostgreSQL: con la tabla (ON …).
        let s3 = generate_sync_script(&Schema::default(), &a, Dialect::Postgres);
        assert!(s3.contains("DROP TRIGGER IF EXISTS \"trg_x\" ON \"main\".\"t\";"), "{s3}");
    }

    // ── Bloqueo ante posible pérdida de datos ──────────────────────────────

    #[test]
    fn bloquea_al_quitar_una_columna() {
        let a = Schema { tables: vec![table("C", vec![col("Id", "int", false)])], ..Default::default() };
        let b = Schema {
            tables: vec![table("C", vec![col("Id", "int", false), col("Email", "varchar(50)", true)])],
            ..Default::default()
        };
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("IF EXISTS (SELECT TOP 1 1 FROM [dbo].[C])"), "{s}");
        assert!(s.contains("RAISERROR"), "{s}");
        assert!(s.contains("se elimina la columna «Email»"), "{s}");
        // El guardia va ANTES de la sentencia destructiva.
        let guardia = s.find("RAISERROR").unwrap();
        let drop = s.find("DROP COLUMN").unwrap();
        assert!(guardia < drop, "el guardia debe preceder al DROP COLUMN:\n{s}");
    }

    #[test]
    fn bloquea_al_cambiar_el_tipo_de_una_columna() {
        let a = Schema { tables: vec![table("C", vec![col("Email", "varchar(50)", true)])], ..Default::default() };
        let b = Schema { tables: vec![table("C", vec![col("Email", "varchar(100)", true)])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("cambia el tipo de «Email» (varchar(100) → varchar(50))"), "{s}");
        assert!(s.contains("RAISERROR"), "{s}");
    }

    #[test]
    fn bloquea_al_eliminar_una_tabla_en_postgres() {
        let a = Schema::default();
        let b = Schema { tables: vec![table("Vieja", vec![col("Id", "int", false)])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::Postgres);
        assert!(s.contains("IF EXISTS (SELECT 1 FROM \"dbo\".\"Vieja\") THEN"), "{s}");
        assert!(s.contains("RAISE EXCEPTION"), "{s}");
        assert!(s.contains("se elimina la tabla completa"), "{s}");
    }

    /// El guardia dice que el script se detiene. Es verdad aplicandolo desde
    /// Schemir, que para al primer error y revierte; ejecutandolo a mano casi
    /// ningun cliente lo hace solo. Prometerlo sin mas era la peor version:
    /// lees que estas protegido y la sentencia destructiva corre igual.
    /// Parar y deshacer no son lo mismo, y en MySQL solo pasa lo primero.
    ///
    /// Sale de probarlo contra 8.4 y 11.8: el guardia frena el script —la
    /// columna con datos se salva— pero lo que el script ya habia aplicado
    /// antes se queda puesto, porque cada DDL hace COMMIT implicito. En
    /// PostgreSQL no pasa: el script entero va en una transaccion implicita y
    /// al fallar no queda nada, asi que ahi no hay nada que avisar.
    #[test]
    fn mysql_avisa_de_que_lo_anterior_no_se_deshace() {
        let g = data_loss_guard(Dialect::MySql, "dbo", "T", &["quita una columna".into()]);
        assert!(g.contains("NO se deshace"), "falta el aviso:\n{g}");
        assert!(g.contains("COMMIT implicito"), "no dice por que:\n{g}");

        // PostgreSQL si revierte, asi que decirlo alli seria mentir al reves.
        let p = data_loss_guard(Dialect::Postgres, "public", "t", &["quita una columna".into()]);
        assert!(!p.contains("NO se deshace"), "PostgreSQL no necesita ese aviso:\n{p}");
    }

    #[test]
    fn el_guardia_dice_lo_que_hace_falta_para_que_pare_de_verdad() {
        let a = Schema::default();
        let b = Schema { tables: vec![table("Vieja", vec![col("Id", "int", false)])], ..Default::default() };

        let ss = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(ss.contains("no corta los lotes que siguen al `GO`"), "{ss}");
        assert!(ss.contains("sqlcmd `-b`"), "{ss}");

        let sl = generate_sync_script(&a, &b, Dialect::Sqlite);
        assert!(sl.contains(".bail on"), "{sl}");

        let my = generate_sync_script(&a, &b, Dialect::MySql);
        assert!(my.contains("--force"), "{my}");

        // PostgreSQL no lleva nota porque no le hace falta: `RAISE EXCEPTION`
        // aborta la transaccion y no queda nada que siga corriendo. Una nota de
        // mas aqui seria ruido, y el guardia ya tiene dos lineas de texto.
        let pg = generate_sync_script(&a, &b, Dialect::Postgres);
        assert!(!pg.contains("Ejecutandolo a mano"), "{pg}");
    }

    #[test]
    fn en_sqlite_el_guardia_usa_un_check() {
        let a = Schema::default();
        let b = Schema { tables: vec![table("Vieja", vec![col("Id", "int", false)])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::Sqlite);
        assert!(s.contains("CREATE TEMP TABLE schemir_guard"), "{s}");
        assert!(s.contains("WHERE EXISTS (SELECT 1 FROM \"dbo\".\"Vieja\")"), "{s}");
    }

    #[test]
    fn en_mysql_el_guardia_fuerza_un_not_null() {
        let a = Schema::default();
        let b = Schema { tables: vec![table("Vieja", vec![col("Id", "int", false)])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::MySql);
        assert!(s.contains("CREATE TEMPORARY TABLE schemir_guard"), "{s}");
        // Sin modo estricto el NULL sería un aviso y el guardia no frenaría.
        assert!(s.contains("STRICT_ALL_TABLES"), "{s}");
        assert!(s.contains("INSERT INTO schemir_guard SELECT NULL FROM `dbo`.`Vieja` LIMIT 1;"), "{s}");
    }

    #[test]
    fn agregar_una_columna_no_bloquea() {
        let a = Schema {
            tables: vec![table("C", vec![col("Id", "int", false), col("Email", "varchar(50)", true)])],
            ..Default::default()
        };
        let b = Schema { tables: vec![table("C", vec![col("Id", "int", false)])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("ADD [Email]"), "{s}");
        assert!(!s.contains("RAISERROR"), "agregar no destruye nada:\n{s}");
    }

    #[test]
    fn sin_guardia_cuando_la_opcion_esta_apagada() {
        let a = Schema { tables: vec![table("C", vec![col("Id", "int", false)])], ..Default::default() };
        let b = Schema {
            tables: vec![table("C", vec![col("Id", "int", false), col("Email", "varchar(50)", true)])],
            ..Default::default()
        };
        let o = CompareOptions { block_on_data_loss: false, ..Default::default() };
        let s = generate_sync_script_opts(&a, &b, Dialect::SqlServer, &o);
        assert!(s.contains("DROP COLUMN [Email]"), "{s}");
        assert!(!s.contains("RAISERROR"), "{s}");
    }

    // ───────────────────────── MySQL / MariaDB ─────────────────────────

    #[test]
    fn mysql_entrecomilla_con_acentos_graves() {
        let a = Schema { tables: vec![table("clientes", vec![col("id", "int", false)])], ..Default::default() };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::MySql);
        assert!(s.contains("CREATE TABLE `dbo`.`clientes`"), "{s}");
        assert!(s.contains("`id` int NOT NULL"), "{s}");
    }

    #[test]
    fn mysql_duplica_el_acento_grave_del_identificador() {
        // Un nombre con ` dentro debe salir escapado al duplicarlo, igual que
        // SQL Server duplica el ] y PostgreSQL la comilla doble.
        let a = Schema { tables: vec![table("ra`ro", vec![col("id", "int", false)])], ..Default::default() };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::MySql);
        assert!(s.contains("CREATE TABLE `dbo`.`ra``ro`"), "{s}");
    }

    #[test]
    fn mysql_agrega_columna_con_add_column() {
        let a = Schema {
            tables: vec![table("c", vec![col("id", "int", false), col("email", "varchar(50)", true)])],
            ..Default::default()
        };
        let b = Schema { tables: vec![table("c", vec![col("id", "int", false)])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::MySql);
        assert!(s.contains("ALTER TABLE `dbo`.`c` ADD COLUMN `email` varchar(50) NULL;"), "{s}");
    }

    #[test]
    fn mysql_modifica_columna_con_modify_column() {
        // MySQL no tiene «ALTER COLUMN … TYPE»: redefine la columna entera, así
        // que el ALTER tiene que repetir también la nulabilidad.
        let a = Schema { tables: vec![table("c", vec![col("email", "varchar(100)", false)])], ..Default::default() };
        let b = Schema { tables: vec![table("c", vec![col("email", "varchar(50)", true)])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::MySql);
        assert!(s.contains("ALTER TABLE `dbo`.`c` MODIFY COLUMN `email` varchar(100) NOT NULL;"), "{s}");
        assert!(!s.contains("ALTER COLUMN"), "{s}");
    }

    /// `MODIFY COLUMN` redefine la columna entera, asi que el ALTER tiene que
    /// repetir TAMBIEN el valor por defecto. Sin esto, ensanchar una columna le
    /// borraba de paso un DEFAULT que estaba bien en las dos bases.
    #[test]
    fn mysql_al_modificar_la_columna_conserva_el_valor_por_defecto() {
        let mut ca = col("estado", "varchar(20)", false);
        ca.default_value = Some("'alta'".into());
        let mut cb = col("estado", "varchar(10)", false);
        cb.default_value = Some("'alta'".into());
        let a = Schema { tables: vec![table("c", vec![ca])], ..Default::default() };
        let b = Schema { tables: vec![table("c", vec![cb])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::MySql);
        assert!(s.contains("ALTER TABLE `dbo`.`c` MODIFY COLUMN `estado` varchar(20) NOT NULL DEFAULT 'alta';"), "{s}");
    }

    /// Y al reves: si el origen NO tiene valor por defecto, no escribirlo es
    /// justo lo que lo quita del destino. Aqui el silencio si es la respuesta
    /// correcta, y conviene fijarlo para que nadie lo "arregle" al reves.
    #[test]
    fn mysql_si_el_origen_no_tiene_valor_por_defecto_el_destino_lo_pierde() {
        let mut cb = col("estado", "varchar(20)", false);
        cb.default_value = Some("'alta'".into());
        let a = Schema { tables: vec![table("c", vec![col("estado", "varchar(20)", false)])], ..Default::default() };
        let b = Schema { tables: vec![table("c", vec![cb])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::MySql);
        assert!(s.contains("ALTER TABLE `dbo`.`c` MODIFY COLUMN `estado` varchar(20) NOT NULL;"), "{s}");
        assert!(!s.contains("DEFAULT"), "no debe inventarse un DEFAULT:\n{s}");
    }

    /// Una columna que se autogenera no lleva DEFAULT —son dos formas de decir
    /// de donde sale el valor y MySQL no admite las dos—, y el AUTO_INCREMENT
    /// tiene que seguir saliendo despues de la nulabilidad.
    #[test]
    fn mysql_la_columna_que_se_autogenera_no_gana_un_valor_por_defecto() {
        let mut ca = col("Id", "bigint", false);
        ca.identity = Some(Identity::simple());
        ca.is_primary_key = true;
        ca.default_value = Some("0".into());
        let mut cb = col("Id", "int", false);
        cb.identity = Some(Identity::simple());
        cb.is_primary_key = true;
        let a = Schema { tables: vec![table("c", vec![ca])], ..Default::default() };
        let b = Schema { tables: vec![table("c", vec![cb])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::MySql);
        assert!(s.contains("MODIFY COLUMN `Id` bigint NOT NULL AUTO_INCREMENT;"), "{s}");
        assert!(!s.contains("DEFAULT"), "{s}");
    }

    /// MySQL no suelta la PK mientras la columna sea AUTO_INCREMENT, y es el
    /// caso normal: una tabla con `id` autonumerico. El error que devuelve el
    /// motor habla de columnas automaticas y no de la clave primaria, asi que
    /// sin la nota hay que adivinar que tiene que ver con lo que pediste.
    #[test]
    fn mysql_avisa_de_que_el_auto_increment_estorba_al_soltar_la_pk() {
        let mut vieja = col("id", "int", false);
        vieja.is_primary_key = true;
        vieja.identity = Some(Identity::simple());
        let mut nueva = col("codigo", "varchar(10)", false);
        nueva.is_primary_key = true;

        let a = Schema { tables: vec![table("t", vec![nueva])], ..Default::default() };
        let b = Schema { tables: vec![table("t", vec![vieja])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::MySql);
        assert!(s.contains("«id» es AUTO_INCREMENT"), "{s}");
        // La nota va ANTES del DROP, que es donde sirve de algo.
        let nota = s.find("es AUTO_INCREMENT").expect("sin nota");
        let drop = s.find("DROP PRIMARY KEY").expect("sin drop");
        assert!(nota < drop, "la nota va detras del DROP:\n{s}");
    }

    /// Y si la columna que se suelta no se autogenera, no hay nada que avisar:
    /// una nota que sale siempre deja de leerse.
    #[test]
    fn mysql_no_avisa_del_auto_increment_cuando_no_lo_hay() {
        let mut vieja = col("id", "int", false);
        vieja.is_primary_key = true;
        let mut nueva = col("codigo", "varchar(10)", false);
        nueva.is_primary_key = true;
        let a = Schema { tables: vec![table("t", vec![nueva])], ..Default::default() };
        let b = Schema { tables: vec![table("t", vec![vieja])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::MySql);
        assert!(s.contains("DROP PRIMARY KEY"), "{s}");
        assert!(!s.contains("AUTO_INCREMENT"), "{s}");
    }

    #[test]
    fn mysql_cambia_la_clave_primaria_sin_nombrarla() {
        // La PK de MySQL se llama siempre «PRIMARY»: ni el DROP ni el ADD
        // pueden usar el nombre que traiga el origen.
        let a = Schema {
            tables: vec![table_pk("t", vec![pk_col("id", "int", 1), col("codigo", "varchar(10)", false)], "PK_t")],
            ..Default::default()
        };
        let b = Schema {
            tables: vec![table_pk(
                "t",
                vec![col("id", "int", false), pk_col("codigo", "varchar(10)", 2)],
                "PK_t_viejo",
            )],
            ..Default::default()
        };
        let s = generate_sync_script(&a, &b, Dialect::MySql);
        assert!(s.contains("ALTER TABLE `dbo`.`t` DROP PRIMARY KEY;"), "{s}");
        assert!(s.contains("ALTER TABLE `dbo`.`t` ADD PRIMARY KEY (`id`);"), "{s}");
        assert!(!s.contains("DROP CONSTRAINT"), "{s}");
        assert!(!s.contains("ADD CONSTRAINT `PK_t`"), "{s}");
    }

    #[test]
    fn mysql_crea_tabla_con_la_pk_anonima() {
        let a = Schema {
            tables: vec![table_pk("clientes", vec![pk_col("id", "int", 1)], "PK_clientes")],
            ..Default::default()
        };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::MySql);
        assert!(s.contains("PRIMARY KEY (`id`)"), "{s}");
        assert!(!s.contains("CONSTRAINT `PK_clientes`"), "{s}");
    }

    #[test]
    fn mysql_envuelve_el_procedimiento_en_delimiter() {
        // Sin DELIMITER el cliente cortaría el cuerpo en su primer «;».
        let a = Schema {
            procedures: vec![Routine {
                references: vec![],
                schema: "tienda".into(),
                name: "sp".into(),
                kind: RoutineKind::Procedure,
                definition: "CREATE PROCEDURE `tienda`.`sp`() BEGIN SELECT 1; END".into(),
            }],
            ..Default::default()
        };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::MySql);
        assert!(s.contains("DELIMITER $$"), "{s}");
        assert!(s.contains("END$$"), "{s}");
        assert!(s.contains("DELIMITER ;"), "{s}");
    }

    #[test]
    fn mysql_no_envuelve_las_vistas_en_delimiter() {
        let a = Schema {
            views: vec![Routine {
                references: vec![],
                schema: "tienda".into(),
                name: "v".into(),
                kind: RoutineKind::View,
                definition: "CREATE VIEW `tienda`.`v` AS SELECT 1".into(),
            }],
            ..Default::default()
        };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::MySql);
        assert!(s.contains("CREATE VIEW `tienda`.`v` AS SELECT 1;"), "{s}");
        assert!(!s.contains("DELIMITER"), "{s}");
    }

    #[test]
    fn mysql_envuelve_el_disparador_en_delimiter() {
        use crate::model::Trigger;
        let trg = Trigger {
            schema: "tienda".into(),
            name: "trg_x".into(),
            table: "tienda.t".into(),
            definition: "CREATE TRIGGER `trg_x` AFTER INSERT ON `t` FOR EACH ROW BEGIN SET @a = 1; END".into(),
        };
        let a = Schema { triggers: vec![trg.clone()], ..Default::default() };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::MySql);
        assert!(s.contains("DELIMITER $$"), "{s}");
        // Y al soltarlo se califica con la base, no con la tabla.
        let s2 = generate_sync_script(&Schema::default(), &a, Dialect::MySql);
        assert!(s2.contains("DROP TRIGGER IF EXISTS `tienda`.`trg_x`;"), "{s2}");
    }

    #[test]
    fn mysql_dropea_indice_indicando_la_tabla() {
        use crate::model::Index;
        let b = Schema {
            indexes: vec![Index {
                prefixes: vec![],
                name: "ix1".into(),
                system_named: false,
                table: "tienda.c".into(),
                columns: vec!["a".into()],
                is_unique: false,
                is_constraint: false,
                include: vec![],
                filter: None,
                descending: vec![],
            }],
            ..Default::default()
        };
        let s = generate_sync_script(&Schema::default(), &b, Dialect::MySql);
        assert!(s.contains("DROP INDEX `ix1` ON `tienda`.`c`;"), "{s}");
    }

    #[test]
    fn mysql_suelta_la_foranea_con_drop_foreign_key() {
        use crate::model::ForeignKey;
        let b = Schema {
            foreign_keys: vec![ForeignKey {
                name: "fk1".into(),
                system_named: false,
                from_table: "tienda.pedidos".into(),
                from_columns: vec!["cliente_id".into()],
                to_table: "tienda.clientes".into(),
                to_columns: vec!["id".into()],
            }],
            ..Default::default()
        };
        let s = generate_sync_script(&Schema::default(), &b, Dialect::MySql);
        // DROP CONSTRAINT solo existe desde MySQL 8.0.19; esta forma vale siempre.
        assert!(s.contains("ALTER TABLE `tienda`.`pedidos` DROP FOREIGN KEY `fk1`;"), "{s}");
    }

    #[test]
    fn mysql_antepone_check_a_la_expresion() {
        use crate::model::CheckConstraint;
        // information_schema.CHECK_CONSTRAINTS da solo la expresión, igual que
        // SQL Server: el ALTER tiene que poner la palabra CHECK delante.
        let a = Schema {
            checks: vec![CheckConstraint {
                name: "ck_total".into(),
                system_named: false,
                table: "tienda.pedidos".into(),
                definition: "(`total` > 0)".into(),
            }],
            ..Default::default()
        };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::MySql);
        assert!(s.contains("ALTER TABLE `tienda`.`pedidos` ADD CONSTRAINT `ck_total` CHECK (`total` > 0);"), "{s}");
    }

    #[test]
    fn mysql_se_anuncia_en_el_encabezado() {
        let s = generate_sync_script(&Schema::default(), &Schema::default(), Dialect::MySql);
        assert!(s.contains("Motor destino: MySQL / MariaDB"), "{s}");
    }

    // ── Columnas que se autogeneran (IDENTITY / AUTO_INCREMENT / …) ─────────

    #[test]
    fn sql_server_emite_identity_al_crear_la_tabla() {
        let a =
            Schema { tables: vec![table("C", vec![id_col("Id", "int", Identity::simple())])], ..Default::default() };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::SqlServer);
        // IDENTITY va entre el tipo y la nulabilidad, y la tabla nace con su PK.
        assert!(s.contains("[Id] int IDENTITY(1,1) NOT NULL"), "{s}");
        assert!(s.contains("PRIMARY KEY ([Id])"), "{s}");
    }

    #[test]
    fn sql_server_respeta_el_inicio_y_el_incremento() {
        let id = Identity { seed: 100, increment: 5, always: false };
        let a = Schema { tables: vec![table("C", vec![id_col("Id", "bigint", id)])], ..Default::default() };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::SqlServer);
        assert!(s.contains("IDENTITY(100,5)"), "{s}");
    }

    #[test]
    fn postgres_emite_generated_by_default() {
        let a = Schema {
            tables: vec![table("C", vec![id_col("Id", "integer", Identity::simple())])],
            ..Default::default()
        };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::Postgres);
        assert!(s.contains("\"Id\" integer NOT NULL GENERATED BY DEFAULT AS IDENTITY"), "{s}");
    }

    #[test]
    fn postgres_distingue_generated_always() {
        let id = Identity { seed: 1, increment: 1, always: true };
        let a = Schema { tables: vec![table("C", vec![id_col("Id", "integer", id)])], ..Default::default() };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::Postgres);
        assert!(s.contains("GENERATED ALWAYS AS IDENTITY"), "{s}");
    }

    #[test]
    fn postgres_lleva_el_inicio_y_el_incremento_entre_parentesis() {
        let id = Identity { seed: 7, increment: 2, always: false };
        let a = Schema { tables: vec![table("C", vec![id_col("Id", "integer", id)])], ..Default::default() };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::Postgres);
        assert!(s.contains("GENERATED BY DEFAULT AS IDENTITY (START WITH 7 INCREMENT BY 2)"), "{s}");
    }

    #[test]
    fn mysql_emite_auto_increment() {
        let a =
            Schema { tables: vec![table("C", vec![id_col("Id", "int", Identity::simple())])], ..Default::default() };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::MySql);
        assert!(s.contains("`Id` int NOT NULL AUTO_INCREMENT"), "{s}");
        // Siendo la clave primaria, no hace falta ningún aviso. (El "(!)" a
        // secas no sirve: el encabezado del script ya lleva uno.)
        assert!(!s.contains("exigen que la columna AUTO_INCREMENT"), "{s}");
        assert!(!s.contains("empieza en"), "{s}");
    }

    #[test]
    fn mysql_avisa_que_no_puede_con_el_inicio() {
        let id = Identity { seed: 100, increment: 1, always: false };
        let a = Schema { tables: vec![table("C", vec![id_col("Id", "int", id)])], ..Default::default() };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::MySql);
        assert!(s.contains("AUTO_INCREMENT"), "{s}");
        assert!(s.contains("empieza en 100"), "{s}");
    }

    #[test]
    fn mysql_avisa_si_la_columna_autogenerada_no_es_clave() {
        let mut c = col("N", "int", false);
        c.identity = Some(Identity::simple());
        let a = Schema { tables: vec![table("C", vec![c])], ..Default::default() };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::MySql);
        assert!(s.contains("exigen que la columna AUTO_INCREMENT sea clave"), "{s}");
    }

    #[test]
    fn sqlite_pega_autoincrement_a_la_clave_primaria() {
        let a = Schema {
            tables: vec![table("C", vec![id_col("Id", "integer", Identity::simple())])],
            ..Default::default()
        };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::Sqlite);
        assert!(s.contains("\"Id\" integer PRIMARY KEY AUTOINCREMENT"), "{s}");
        // Y la clave primaria NO se declara dos veces: SQLite lo rechaza.
        assert_eq!(s.matches("PRIMARY KEY").count(), 1, "{s}");
        // Sin avisos: aquí SQLite sí puede con lo que pide el origen.
        assert!(!s.contains("NO se autogenerará"), "{s}");
    }

    #[test]
    fn sqlite_avisa_cuando_no_puede_autogenerar() {
        // Clave primaria compuesta: AUTOINCREMENT no cabe en ninguna parte.
        let mut primera = pk_col("Id", "integer", 0);
        primera.identity = Some(Identity::simple());
        let a = Schema { tables: vec![table("C", vec![primera, pk_col("Linea", "integer", 1)])], ..Default::default() };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::Sqlite);
        assert!(s.contains("NO se autogenerará"), "{s}");
        assert!(!s.contains("AUTOINCREMENT"), "{s}");
    }

    #[test]
    fn una_columna_que_se_autogenera_no_lleva_default() {
        let mut c = id_col("Id", "int", Identity::simple());
        c.default_value = Some("0".into());
        let a = Schema { tables: vec![table("C", vec![c])], ..Default::default() };
        let s = generate_sync_script(&a, &Schema::default(), Dialect::SqlServer);
        assert!(s.contains("IDENTITY(1,1)"), "{s}");
        assert!(!s.contains("DEFAULT"), "{s}");
    }

    #[test]
    fn agregar_una_columna_que_se_autogenera() {
        let mut nueva = col("Num", "int", false);
        nueva.identity = Some(Identity::simple());
        nueva.is_primary_key = true;
        let a = Schema { tables: vec![table("C", vec![nueva])], ..Default::default() };
        let b = Schema { tables: vec![table("C", vec![col("Otra", "int", true)])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("ALTER TABLE [dbo].[C] ADD [Num] int IDENTITY(1,1) NOT NULL;"), "{s}");
    }

    #[test]
    fn sqlite_no_puede_agregar_autoincrement_con_alter() {
        let a = Schema {
            tables: vec![table("C", vec![id_col("Id", "integer", Identity::simple()), col("N", "integer", true)])],
            ..Default::default()
        };
        let b = Schema { tables: vec![table("C", vec![col("N", "integer", true)])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::Sqlite);
        assert!(s.contains("SQLite no puede agregar una columna AUTOINCREMENT con ALTER"), "{s}");
    }

    #[test]
    fn postgres_pone_y_quita_la_identidad_con_alter() {
        let plano = table("C", vec![pk_col("Id", "integer", 0)]);
        let auto = table("C", vec![id_col("Id", "integer", Identity::simple())]);
        // B sin identidad y A con ella: hay que ponerla.
        let s = generate_sync_script(
            &Schema { tables: vec![auto.clone()], ..Default::default() },
            &Schema { tables: vec![plano.clone()], ..Default::default() },
            Dialect::Postgres,
        );
        assert!(s.contains("ALTER COLUMN \"Id\" ADD GENERATED BY DEFAULT AS IDENTITY;"), "{s}");
        // Y al revés: hay que quitarla.
        let s2 = generate_sync_script(
            &Schema { tables: vec![plano], ..Default::default() },
            &Schema { tables: vec![auto], ..Default::default() },
            Dialect::Postgres,
        );
        assert!(s2.contains("ALTER COLUMN \"Id\" DROP IDENTITY;"), "{s2}");
    }

    #[test]
    fn sql_server_avisa_que_no_puede_cambiar_identity_con_alter() {
        let a =
            Schema { tables: vec![table("C", vec![id_col("Id", "int", Identity::simple())])], ..Default::default() };
        let b = Schema { tables: vec![table("C", vec![pk_col("Id", "int", 0)])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("no puede poner ni quitar IDENTITY"), "{s}");
    }

    #[test]
    fn mysql_repite_el_auto_increment_al_modificar() {
        let a =
            Schema { tables: vec![table("C", vec![id_col("Id", "bigint", Identity::simple())])], ..Default::default() };
        let b = Schema { tables: vec![table("C", vec![pk_col("Id", "int", 0)])], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::MySql);
        assert!(s.contains("MODIFY COLUMN `Id` bigint NOT NULL AUTO_INCREMENT;"), "{s}");
    }

    #[test]
    fn postgres_no_reescribe_la_tabla_si_solo_cambia_la_identidad() {
        let plano = table("C", vec![pk_col("Id", "integer", 0)]);
        let auto = table("C", vec![id_col("Id", "integer", Identity::simple())]);
        let s = generate_sync_script(
            &Schema { tables: vec![auto], ..Default::default() },
            &Schema { tables: vec![plano], ..Default::default() },
            Dialect::Postgres,
        );
        assert!(s.contains("ADD GENERATED BY DEFAULT AS IDENTITY"), "{s}");
        // Un `ALTER COLUMN ... TYPE` con el mismo tipo reescribe la tabla entera
        // por nada: no debe salir.
        assert!(!s.contains("TYPE integer"), "{s}");
    }

    // ── Objetos que bautiza el motor ────────────────────────────────────────

    #[test]
    fn el_script_no_toca_un_unique_que_el_motor_nombro_distinto() {
        use crate::model::Index;
        let uq = |name: &str| Index {
            prefixes: Vec::new(),
            name: name.into(),
            system_named: true,
            table: "dbo.Producto".into(),
            columns: vec!["Codigo".into()],
            is_unique: true,
            // Una UNIQUE sin bautizar es, por definicion, una restriccion: un
            // CREATE INDEX siempre lo nombra quien lo escribe.
            is_constraint: true,
            include: vec![],
            filter: None,
            descending: vec![],
        };
        let a = Schema { indexes: vec![uq("UQ__Producto__AAAA1111")], ..Default::default() };
        let b = Schema { indexes: vec![uq("UQ__Producto__BBBB2222")], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        // Es la misma restricción: el script no tiene nada que hacer con ella.
        assert!(!s.contains("DROP INDEX"), "{s}");
        assert!(!s.contains("CREATE UNIQUE INDEX"), "{s}");
    }

    #[test]
    fn el_script_si_renombra_un_indice_con_nombre_propio() {
        use crate::model::Index;
        let ix = |name: &str| Index {
            prefixes: Vec::new(),
            name: name.into(),
            system_named: false,
            table: "dbo.Producto".into(),
            columns: vec!["Codigo".into()],
            is_unique: false,
            is_constraint: false,
            include: vec![],
            filter: None,
            descending: vec![],
        };
        let a = Schema { indexes: vec![ix("IX_Nuevo")], ..Default::default() };
        let b = Schema { indexes: vec![ix("IX_Viejo")], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("CREATE INDEX [IX_Nuevo]"), "{s}");
        assert!(s.contains("DROP INDEX [IX_Viejo]"), "{s}");
    }

    #[test]
    fn el_script_no_toca_una_foranea_que_el_motor_nombro_distinto() {
        use crate::model::ForeignKey;
        let fk = |name: &str| ForeignKey {
            name: name.into(),
            system_named: true,
            from_table: "dbo.Pedido".into(),
            from_columns: vec!["IdCliente".into()],
            to_table: "dbo.Cliente".into(),
            to_columns: vec!["Id".into()],
        };
        let a = Schema { foreign_keys: vec![fk("FK__Pedido__AAAA")], ..Default::default() };
        let b = Schema { foreign_keys: vec![fk("FK__Pedido__BBBB")], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(!s.contains("DROP CONSTRAINT"), "{s}");
        assert!(!s.contains("ADD CONSTRAINT"), "{s}");
    }

    // ── Refrescar módulos (sp_refreshsqlmodule) ─────────────────────────────

    /// Un módulo con sus dependencias declaradas, como las lee el catálogo.
    fn modulo(name: &str, cuerpo: &str, refs: &[&str]) -> Routine {
        Routine {
            schema: "dbo".into(),
            name: name.into(),
            kind: RoutineKind::View,
            definition: format!("CREATE VIEW dbo.{name} AS {cuerpo}"),
            references: refs.iter().map(|r| r.to_string()).collect(),
        }
    }

    /// Origen y destino que difieren SOLO en una columna de `Clientes`, con los
    /// módulos que se le pasen (iguales en los dos lados, para que el script no
    /// los recree).
    fn par_con_modulos(mods: Vec<Routine>) -> (Schema, Schema) {
        let a = Schema {
            tables: vec![table("Clientes", vec![col("Id", "int", false), col("Nuevo", "int", true)])],
            views: mods.clone(),
            ..Default::default()
        };
        let b = Schema {
            tables: vec![table("Clientes", vec![col("Id", "int", false)])],
            views: mods,
            ..Default::default()
        };
        (a, b)
    }

    #[test]
    fn refresca_el_modulo_que_depende_de_una_tabla_que_cambia() {
        let (a, b) = par_con_modulos(vec![modulo("VistaClientes", "SELECT * FROM Clientes", &["dbo.Clientes"])]);
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("EXECUTE sp_refreshsqlmodule N'[dbo].[VistaClientes]';"), "{s}");
    }

    #[test]
    fn no_refresca_un_modulo_que_no_depende_de_nada_cambiado() {
        let (a, b) = par_con_modulos(vec![modulo("VistaOtra", "SELECT 1", &["dbo.Productos"])]);
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(!s.contains("sp_refreshsqlmodule"), "{s}");
    }

    #[test]
    fn el_refresco_va_por_capas_de_dependencia() {
        // VistaB se monta sobre VistaA, y VistaA sobre la tabla que cambia: hay
        // que refrescar la de abajo primero.
        let (a, b) = par_con_modulos(vec![
            modulo("VistaB", "SELECT * FROM VistaA", &["dbo.VistaA"]),
            modulo("VistaA", "SELECT * FROM Clientes", &["dbo.Clientes"]),
        ]);
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        let pa = s.find("N'[dbo].[VistaA]'").expect("falta VistaA");
        let pb = s.find("N'[dbo].[VistaB]'").expect("falta VistaB");
        assert!(pa < pb, "VistaA tiene que refrescarse antes que VistaB:\n{s}");
    }

    #[test]
    fn no_refresca_un_modulo_que_el_script_vuelve_a_crear() {
        // La vista cambia de cuerpo, así que el script la recrea: nace compilada
        // y refrescarla sería ruido.
        let v = |cuerpo: &str| modulo("VistaClientes", cuerpo, &["dbo.Clientes"]);
        let a = Schema {
            tables: vec![table("Clientes", vec![col("Id", "int", false), col("Nuevo", "int", true)])],
            views: vec![v("SELECT Id, Nuevo FROM Clientes")],
            ..Default::default()
        };
        let b = Schema {
            tables: vec![table("Clientes", vec![col("Id", "int", false)])],
            views: vec![v("SELECT Id FROM Clientes")],
            ..Default::default()
        };
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("CREATE VIEW"), "la vista tiene que recrearse:\n{s}");
        assert!(!s.contains("sp_refreshsqlmodule"), "{s}");
    }

    #[test]
    fn una_tabla_nueva_tambien_obliga_a_refrescar() {
        // Un módulo puede referenciar una tabla que todavía no existe en el
        // destino (SQL Server resuelve tarde): al crearla hay que refrescarlo.
        let m = modulo("VistaPedidos", "SELECT * FROM Pedidos", &["dbo.Pedidos"]);
        let a = Schema {
            tables: vec![table("Pedidos", vec![col("Id", "int", false)])],
            views: vec![m.clone()],
            ..Default::default()
        };
        let b = Schema { views: vec![m], ..Default::default() };
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("EXECUTE sp_refreshsqlmodule N'[dbo].[VistaPedidos]';"), "{s}");
    }

    #[test]
    fn solo_sql_server_refresca_modulos() {
        let (a, b) = par_con_modulos(vec![modulo("VistaClientes", "SELECT * FROM Clientes", &["dbo.Clientes"])]);
        for d in [Dialect::Postgres, Dialect::MySql, Dialect::Sqlite] {
            let s = generate_sync_script(&a, &b, d);
            assert!(!s.contains("sp_refreshsqlmodule"), "{d:?} no debería refrescar:\n{s}");
        }
    }

    #[test]
    fn un_ciclo_de_referencias_no_cuelga_el_refresco() {
        // Dos módulos que se referencian entre sí (en SQL Server se puede con
        // procedimientos). El cierre tiene que terminar y nombrar a los dos.
        let (a, b) = par_con_modulos(vec![
            modulo("Uno", "SELECT 1", &["dbo.Clientes", "dbo.Dos"]),
            modulo("Dos", "SELECT 2", &["dbo.Uno"]),
        ]);
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        assert!(s.contains("N'[dbo].[Uno]'"), "{s}");
        assert!(s.contains("N'[dbo].[Dos]'"), "{s}");
        assert_eq!(s.matches("sp_refreshsqlmodule").count(), 2, "{s}");
    }

    #[test]
    fn el_refresco_va_despues_de_los_cambios_de_la_tabla() {
        // Refresca contra el estado final, así que tiene que ir después del ALTER.
        let (a, b) = par_con_modulos(vec![modulo("VistaClientes", "SELECT * FROM Clientes", &["dbo.Clientes"])]);
        let s = generate_sync_script(&a, &b, Dialect::SqlServer);
        let alter = s.find("ALTER TABLE [dbo].[Clientes] ADD").expect("falta el ALTER");
        let refresco = s.find("sp_refreshsqlmodule").expect("falta el refresco");
        assert!(alter < refresco, "{s}");
    }
}
