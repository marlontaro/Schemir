//! Motor de comparación: dado un esquema "izquierdo" (origen) y uno "derecho"
//! (destino), reporta qué objetos sobran, cuáles faltan y cuáles difieren.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::model::{
    CheckConstraint, Column, Computed, ForeignKey, Grant, Identity, Index, Routine, Schema, Sequence, Table, Trigger,
    UserType,
};
use crate::Dialect;

/// Estado de un objeto al comparar los dos esquemas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiffStatus {
    /// Existe solo en el esquema izquierdo (origen).
    OnlyInLeft,
    /// Existe solo en el esquema derecho (destino).
    OnlyInRight,
    /// Existe en ambos pero con diferencias.
    Different,
    /// Existe en ambos y es idéntico.
    Equal,
}

/// Diferencia puntual dentro de un objeto (una columna, o el cuerpo de un SP).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldDiff {
    /// Qué cambió, p.ej. "columna: Email" o "definición".
    pub field: String,
    /// Valor en el esquema izquierdo (`None` = no existe de ese lado).
    pub left: Option<String>,
    /// Valor en el esquema derecho.
    pub right: Option<String>,
}

/// Resultado de comparar un objeto entre ambos esquemas.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectDiff {
    /// Tipo legible: "Tabla", "Vista", "Procedimiento", "Función".
    pub object_type: String,
    /// Nombre calificado, p.ej. "dbo.Clientes".
    pub name: String,
    pub status: DiffStatus,
    /// Detalle de las diferencias (vacío salvo cuando `status == Different`).
    pub details: Vec<FieldDiff>,
}

/// Resultado completo de comparar dos esquemas.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComparisonResult {
    pub objects: Vec<ObjectDiff>,
}

impl ComparisonResult {
    /// Conteo por estado, para el resumen de la interfaz.
    pub fn summary(&self) -> Summary {
        let mut s = Summary::default();
        for o in &self.objects {
            match o.status {
                DiffStatus::OnlyInLeft => s.only_in_left += 1,
                DiffStatus::OnlyInRight => s.only_in_right += 1,
                DiffStatus::Different => s.different += 1,
                DiffStatus::Equal => s.equal += 1,
            }
        }
        s
    }
}

/// Conteo de objetos por estado.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Summary {
    pub only_in_left: usize,
    pub only_in_right: usize,
    pub different: usize,
    pub equal: usize,
}

/// El valor por defecto de una opción que llega de una comparación guardada
/// antes de que la opción existiera: encendida.
///
/// Apagada por omisión habría sido peor: una comparación vieja dejaría de
/// mostrar objetos que SÍ está mirando, y el informe diría que las dos bases
/// son iguales cuando no lo son.
fn si() -> bool {
    true
}

/// Opciones de comparación (al estilo de SSDT): qué ignorar y qué tipos comparar.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct CompareOptions {
    /// Ignorar mayúsculas/minúsculas en definiciones y tipos de datos.
    pub ignore_case: bool,
    /// Colapsar los espacios en blanco de las definiciones.
    pub ignore_whitespace: bool,
    /// Quitar los comentarios SQL de las definiciones antes de comparar.
    pub ignore_comments: bool,
    /// Tratar las columnas como iguales aunque cambie su valor por defecto.
    pub ignore_column_default: bool,
    /// No quitar del destino las tablas que el origen no menciona.
    ///
    /// Es «DropObjectsNotInSource» de SSDT, que allí viene APAGADA por la misma
    /// razón: un origen parcial no debería borrar medio destino. Comparando dos
    /// bases, el origen es una base entera y quitar lo que sobra es justo lo
    /// que se quiere; comparando un MODELO, lo normal es haber modelado solo un
    /// trozo, y el script no puede llevarse por delante las 47 tablas que no
    /// has dibujado.
    pub keep_extra_tables: bool,
    /// Quitar los paréntesis que el motor pone alrededor de un DEFAULT antes de
    /// compararlo. Para comparar un MODELO contra una base; entre dos bases no
    /// hace falta, porque las dos vienen del mismo lector.
    pub normalize_defaults: bool,
    /// No mirar el `INCLUDE`, el `WHERE` ni el sentido (`DESC`) de un índice
    /// al compararlo.
    ///
    /// Para comparar un MODELO contra una base. El diseñador todavía no sabe
    /// decir ninguna de las tres cosas, así que sin esto un índice con
    /// `INCLUDE` saldría como diferencia y el script lo recrearía SIN él:
    /// dejaría la base peor de como estaba por algo que el modelo ni siquiera
    /// opina. Entre dos bases va apagada, porque ahí las dos lo saben decir.
    pub ignore_index_extras: bool,
    /// El motor del que vienen los datos de ORIGEN, cuando no es el mismo que
    /// el del destino.
    ///
    /// En `None` —que es lo normal y lo que hacia el programa hasta ahora— el
    /// tipo de cada columna se copia letra por letra. Con un motor aqui, se
    /// TRADUCE al del destino: comparar SQL Server contra PostgreSQL copiando
    /// el tipo da un script que se lee bien y no corre, porque alli no existe
    /// ni `nvarchar` ni `uniqueidentifier`.
    #[serde(default)]
    pub source_dialect: Option<Dialect>,
    /// Anteponer un guardia que detiene el script antes de una operación
    /// destructiva (quitar una columna o una tabla, cambiar el tipo de una
    /// columna) si la tabla afectada tiene filas. Es el equivalente de
    /// «bloquear la implementación incremental si se puede producir pérdida de
    /// datos» de SSDT, y como allí viene activado por defecto.
    pub block_on_data_loss: bool,
    // Qué tipos de objeto comparar.
    pub tables: bool,
    pub views: bool,
    pub procedures: bool,
    pub functions: bool,
    pub indexes: bool,
    pub foreign_keys: bool,
    pub checks: bool,
    pub primary_keys: bool,
    pub triggers: bool,
    /// Comparar secuencias y tipos definidos por el usuario.
    ///
    /// Una sola opción para los dos y no dos: quien no quiere ver secuencias
    /// tampoco quiere ver tipos, y son los dos objetos del esquema que no
    /// cuelgan de ninguna tabla.
    #[serde(default = "si")]
    pub objects: bool,
    /// Comparar permisos.
    ///
    /// Aparte de `objects` y no dentro, porque quien compara dos bases para
    /// igualarlas casi nunca quiere igualar también quién puede entrar en
    /// ellas: los usuarios de desarrollo y los de producción no son los mismos
    /// y no deben serlo.
    #[serde(default)]
    pub grants: bool,
}

impl Default for CompareOptions {
    fn default() -> Self {
        CompareOptions {
            ignore_case: true,
            ignore_whitespace: true,
            ignore_comments: false,
            ignore_column_default: false,
            keep_extra_tables: false,
            normalize_defaults: false,
            ignore_index_extras: false,
            source_dialect: None,
            block_on_data_loss: true,
            tables: true,
            views: true,
            procedures: true,
            functions: true,
            indexes: true,
            foreign_keys: true,
            checks: true,
            primary_keys: true,
            triggers: true,
            objects: true,
            // Apagado por omisión, al revés que los demás. Quien compara dos
            // bases para igualarlas casi nunca quiere igualar también quién
            // puede entrar en ellas, y encenderlo de serie llenaría el informe
            // de diferencias de usuarios que no deben coincidir.
            grants: false,
        }
    }
}

/// Compara dos esquemas completos y devuelve todas las diferencias de objetos.
pub fn compare_schemas(left: &Schema, right: &Schema) -> ComparisonResult {
    compare_schemas_opts(left, right, &CompareOptions::default())
}

/// Igual que `compare_schemas`, pero con opciones (qué ignorar y qué comparar).
pub fn compare_schemas_opts(left: &Schema, right: &Schema, o: &CompareOptions) -> ComparisonResult {
    let mut objects = Vec::new();

    if o.tables {
        diff_tables(&left.tables, &right.tables, o, &mut objects);
    }
    if o.views {
        diff_routines("Vista", &left.views, &right.views, o, &mut objects);
    }
    if o.procedures {
        diff_routines("Procedimiento", &left.procedures, &right.procedures, o, &mut objects);
    }
    if o.functions {
        diff_routines("Función", &left.functions, &right.functions, o, &mut objects);
    }
    if o.primary_keys {
        diff_primary_keys(&left.tables, &right.tables, &mut objects);
    }
    if o.indexes {
        diff_indexes(&left.indexes, &right.indexes, &mut objects, o);
    }
    if o.foreign_keys {
        diff_foreign_keys(&left.foreign_keys, &right.foreign_keys, &mut objects);
    }
    if o.checks {
        diff_checks(&left.checks, &right.checks, o, &mut objects);
    }
    if o.triggers {
        diff_triggers(&left.triggers, &right.triggers, o, &mut objects);
    }
    if o.objects {
        diff_sequences(&left.sequences, &right.sequences, &mut objects);
        diff_user_types(&left.user_types, &right.user_types, o, &mut objects);
    }
    if o.grants {
        diff_grants(&left.grants, &right.grants, &mut objects);
    }

    // Orden estable y predecible: primero por tipo, luego por nombre.
    objects.sort_by(|a, b| a.object_type.cmp(&b.object_type).then(a.name.cmp(&b.name)));
    ComparisonResult { objects }
}

/// Devuelve los nombres presentes en cualquiera de los dos lados, ordenados y sin repetir.
fn union_keys<'a, T>(left: &'a BTreeMap<String, T>, right: &'a BTreeMap<String, T>) -> Vec<String> {
    let mut names: Vec<String> = left.keys().chain(right.keys()).cloned().collect();
    names.sort();
    names.dedup();
    names
}

fn diff_tables(left: &[Table], right: &[Table], o: &CompareOptions, out: &mut Vec<ObjectDiff>) {
    let left_map: BTreeMap<String, &Table> = left.iter().map(|t| (t.qualified_name(), t)).collect();
    let right_map: BTreeMap<String, &Table> = right.iter().map(|t| (t.qualified_name(), t)).collect();

    for name in union_keys(&left_map, &right_map) {
        let diff = match (left_map.get(&name), right_map.get(&name)) {
            (Some(_), None) => {
                ObjectDiff { object_type: "Tabla".into(), name, status: DiffStatus::OnlyInLeft, details: vec![] }
            }
            (None, Some(_)) => {
                ObjectDiff { object_type: "Tabla".into(), name, status: DiffStatus::OnlyInRight, details: vec![] }
            }
            (Some(l), Some(r)) => {
                let details = diff_columns(&l.columns, &r.columns, o);
                let status = if details.is_empty() { DiffStatus::Equal } else { DiffStatus::Different };
                ObjectDiff { object_type: "Tabla".into(), name, status, details }
            }
            (None, None) => unreachable!("una clave de la unión siempre existe en algún lado"),
        };
        out.push(diff);
    }
}

fn diff_columns(left: &[Column], right: &[Column], o: &CompareOptions) -> Vec<FieldDiff> {
    let left_map: BTreeMap<String, &Column> = left.iter().map(|c| (c.name.clone(), c)).collect();
    let right_map: BTreeMap<String, &Column> = right.iter().map(|c| (c.name.clone(), c)).collect();

    let mut diffs = Vec::new();
    for name in union_keys(&left_map, &right_map) {
        match (left_map.get(&name), right_map.get(&name)) {
            (Some(l), None) => {
                diffs.push(FieldDiff { field: format!("columna: {name}"), left: Some(describe_column(l)), right: None })
            }
            (None, Some(r)) => {
                diffs.push(FieldDiff { field: format!("columna: {name}"), left: None, right: Some(describe_column(r)) })
            }
            (Some(l), Some(r)) if !columns_equal(l, r, o) => diffs.push(FieldDiff {
                field: format!("columna: {name}"),
                left: Some(describe_column(l)),
                right: Some(describe_column(r)),
            }),
            _ => {} // igual: no se reporta
        }
    }
    diffs
}

/// Dos columnas son "iguales" si coinciden tipo, nulabilidad, valor por defecto
/// y autogeneración.
/// La posición (`ordinal`) no se compara para no generar ruido por reordenamientos.
/// Las opciones permiten ignorar may/min del tipo y el valor por defecto.
///
/// La autogeneración entra en la comparación sin opción para apagarla: que una
/// columna la tenga o no cambia cómo se escribe en ella, y pasarla por alto era
/// justo lo que hacía que el destino se quedara sin `IDENTITY` en silencio.
/// Quita los paréntesis que el motor pone alrededor de un DEFAULT.
///
/// SQL Server guarda `DEFAULT 1` como `((1))` y `DEFAULT getdate()` como
/// `(getdate())`: esos paréntesis los pone él, no los escribió nadie.
/// Comparando un MODELO contra una base, el modelo dice `1` y la base dice
/// `((1))`, y sin esto CADA columna con valor por defecto saldría como
/// diferencia. Entre dos bases no hacía falta: las dos vienen del mismo lector
/// y dicen lo mismo, y por eso esto va detrás de una opción.
///
/// Solo se quitan los que envuelven la expresión ENTERA. En `(a) + (b)` el
/// primer paréntesis no envuelve más que la `a`, así que no se toca: quitarlos
/// ahí cambiaría la expresión. Y lo que va entre comillas no se mira, para que
/// un `'(hola'` con el paréntesis descompensado dentro no engañe al conteo.
pub(crate) fn strip_wrapping_parens(s: &str) -> &str {
    let mut t = s.trim();
    loop {
        if !(t.starts_with('(') && t.ends_with(')')) {
            return t;
        }
        let b: Vec<char> = t.chars().collect();
        let mut hondura = 0i32;
        let mut envuelve = true;
        let mut i = 0usize;
        while i < b.len() {
            match b[i] {
                '\'' => {
                    // Hasta el cierre de la cadena. La comilla se escapa
                    // repitiéndola, así que un par `''` se salta ENTERO: dar
                    // por cerrada la cadena en el segundo dejaría el resto
                    // contando paréntesis que están dentro del texto.
                    i += 1;
                    while i < b.len() {
                        if b[i] == '\'' {
                            if b.get(i + 1) == Some(&'\'') {
                                i += 2;
                                continue;
                            }
                            break;
                        }
                        i += 1;
                    }
                }
                '(' => hondura += 1,
                ')' => {
                    hondura -= 1;
                    if hondura == 0 && i + 1 < b.len() {
                        envuelve = false;
                        break;
                    }
                }
                _ => {}
            }
            i += 1;
        }
        if !envuelve || hondura != 0 {
            return t;
        }
        let dentro = &t[1..t.len() - 1];
        let recortado = dentro.trim();
        // Sin esto, un `()` daría vueltas para siempre.
        if recortado.len() >= t.len() {
            return t;
        }
        t = recortado;
    }
}

pub(crate) fn columns_equal(a: &Column, b: &Column, o: &CompareOptions) -> bool {
    let type_eq =
        if o.ignore_case { a.data_type.eq_ignore_ascii_case(&b.data_type) } else { a.data_type == b.data_type };
    let default_eq = o.ignore_column_default
        || if o.normalize_defaults {
            let limpio = |d: &Option<String>| {
                d.as_deref().map(|x| {
                    let y = strip_wrapping_parens(x);
                    if o.ignore_case {
                        y.to_lowercase()
                    } else {
                        y.to_string()
                    }
                })
            };
            limpio(&a.default_value) == limpio(&b.default_value)
        } else {
            a.default_value == b.default_value
        };
    // La expresion se compara SIN los parentesis de fuera y, si se pidio,
    // sin distinguir mayusculas: cada motor la devuelve a su manera —SQL Server
    // la guarda ya entre parentesis y MySQL no— y decir que `(precio*cantidad)`
    // y `precio*cantidad` son distintas haria que el script reescribiera una
    // columna que esta bien.
    let calculada_eq = {
        let limpio = |c: &Option<Computed>| {
            c.as_ref().map(|x| {
                let e = strip_wrapping_parens(&x.expression);
                (if o.ignore_case { e.to_lowercase() } else { e.to_string() }, x.persisted)
            })
        };
        limpio(&a.computed) == limpio(&b.computed)
    };
    type_eq && a.is_nullable == b.is_nullable && default_eq && a.identity == b.identity && calculada_eq
}

/// Cómo se autogenera una columna, para la vista de diferencias.
///
/// Va en vocabulario SQL y no en prosa: esta cadena se muestra tal cual en la
/// interfaz, que es bilingue, y `IDENTITY(1,1)` se lee igual en los dos idiomas
/// (es tambien la palabra que usa SSDT). `ALWAYS` marca la columna que el motor
/// no deja escribir a mano.
fn describe_identity(id: &Identity) -> String {
    let mut s = format!("IDENTITY({},{})", id.seed, id.increment);
    if id.always {
        s.push_str(" ALWAYS");
    }
    s
}

fn describe_column(c: &Column) -> String {
    let null = if c.is_nullable { "NULL" } else { "NOT NULL" };
    let mut s = match &c.default_value {
        Some(d) => format!("{} {} DEFAULT {}", c.data_type, null, d),
        None => format!("{} {}", c.data_type, null),
    };
    if let Some(id) = &c.identity {
        s.push_str(" · ");
        s.push_str(&describe_identity(id));
    }
    s
}

fn diff_routines(type_label: &str, left: &[Routine], right: &[Routine], o: &CompareOptions, out: &mut Vec<ObjectDiff>) {
    let left_map: BTreeMap<String, &Routine> = left.iter().map(|r| (r.qualified_name(), r)).collect();
    let right_map: BTreeMap<String, &Routine> = right.iter().map(|r| (r.qualified_name(), r)).collect();

    for name in union_keys(&left_map, &right_map) {
        let diff = match (left_map.get(&name), right_map.get(&name)) {
            (Some(_), None) => {
                ObjectDiff { object_type: type_label.into(), name, status: DiffStatus::OnlyInLeft, details: vec![] }
            }
            (None, Some(_)) => {
                ObjectDiff { object_type: type_label.into(), name, status: DiffStatus::OnlyInRight, details: vec![] }
            }
            (Some(l), Some(r)) => {
                let same = normalize_def(&l.definition, o) == normalize_def(&r.definition, o);
                let details = if same {
                    vec![]
                } else {
                    vec![FieldDiff {
                        field: "definición".into(),
                        left: Some(l.definition.clone()),
                        right: Some(r.definition.clone()),
                    }]
                };
                let status = if same { DiffStatus::Equal } else { DiffStatus::Different };
                ObjectDiff { object_type: type_label.into(), name, status, details }
            }
            (None, None) => unreachable!(),
        };
        out.push(diff);
    }
}

fn yesno(b: bool) -> String {
    if b {
        "sí".to_string()
    } else {
        "no".to_string()
    }
}

/// Compara índices por nombre calificado (tabla + nombre del índice).
/// Empareja los objetos de los dos lados. El nombre va primero, porque es la
/// señal más fuerte; después, y SOLO cuando el motor bautizó a alguno de los
/// dos, se empareja por la forma del objeto (su tabla, sus columnas, su
/// expresión).
///
/// Hace falta porque SQL Server nombra solo las restricciones que se declaran
/// sin nombre y les pone un sufijo distinto en cada base
/// (`UQ__Product__F25D9D35E79EE34A` frente a `UQ__Product__F25D9D356FD9DE35`).
/// Emparejando solo por nombre, dos bases creadas con el mismo script muestran
/// una restricción que se quita y otra que se crea, y ninguna de las dos es una
/// diferencia real: es la misma restricción con otro nombre de relleno.
///
/// Devuelve los pares en orden: primero los de la izquierda en su orden, y al
/// final los de la derecha que no encontraron pareja.
pub(crate) fn pair_objects<'a, T>(
    left: &'a [T],
    right: &'a [T],
    name_of: impl Fn(&T) -> String,
    shape_of: impl Fn(&T) -> String,
    engine_named: impl Fn(&T) -> bool,
) -> Vec<(Option<&'a T>, Option<&'a T>)> {
    let nombres: Vec<String> = right.iter().map(&name_of).collect();
    let formas: Vec<String> = right.iter().map(&shape_of).collect();
    let mut por_nombre: BTreeMap<&str, usize> = BTreeMap::new();
    for (i, n) in nombres.iter().enumerate() {
        por_nombre.entry(n.as_str()).or_insert(i);
    }
    let mut por_forma: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, f) in formas.iter().enumerate() {
        por_forma.entry(f.as_str()).or_default().push(i);
    }

    let mut usado = vec![false; right.len()];
    let mut pares: Vec<(Option<&T>, Option<&T>)> = Vec::with_capacity(left.len() + right.len());
    for l in left {
        if let Some(&i) = por_nombre.get(name_of(l).as_str()) {
            if !usado[i] {
                usado[i] = true;
                pares.push((Some(l), Some(&right[i])));
                continue;
            }
        }
        let por_estructura = por_forma.get(shape_of(l).as_str()).and_then(|cands| {
            cands.iter().copied().find(|&i| !usado[i] && (engine_named(l) || engine_named(&right[i])))
        });
        match por_estructura {
            Some(i) => {
                usado[i] = true;
                pares.push((Some(l), Some(&right[i])));
            }
            None => pares.push((Some(l), None)),
        }
    }
    for (i, r) in right.iter().enumerate() {
        if !usado[i] {
            pares.push((None, Some(r)));
        }
    }
    pares
}

/// Nombre con el que se empareja (y se muestra) un índice.
pub(crate) fn index_name_key(i: &Index) -> String {
    format!("{}.{}", i.table, i.name)
}

/// Clave con la que se empareja una foránea de un lado con la del otro.
///
/// Lleva la TABLA, no solo el nombre de la restricción, y eso no es un detalle:
/// el nombre de una restricción es único dentro de su esquema, no dentro del
/// servidor. Como Schemir lee todos los esquemas de la base —y en MySQL cada
/// base es un esquema—, dos copias del mismo diseño traen las dos su
/// `fk_pedido_cliente`, que es lo normal y no un descuido de nadie.
///
/// Emparejando solo por el nombre, las dos caían en la misma clave: una se
/// emparejaba y la otra se quedaba suelta, así que **comparar un esquema
/// consigo mismo** devolvía un ADD y un DROP de la misma foránea. En un
/// comparador eso es de lo peor que puede pasar, porque la respuesta
/// equivocada tiene la misma pinta que la buena; y el script que sale de ahí
/// quita una foránea que nadie pidió quitar.
///
/// `from_table` ya viene calificada («esquema.tabla»), así que basta con
/// anteponerla, igual que se hacía con los índices desde el principio.
pub(crate) fn fk_name_key(f: &ForeignKey) -> String {
    format!("{}.{}", f.from_table, f.name)
}

/// Lo mismo para un CHECK, y por lo mismo: `ck_cliente_saldo` existe en las dos
/// copias del esquema y el nombre a secas no las distingue.
pub(crate) fn check_name_key(c: &CheckConstraint) -> String {
    format!("{}.{}", c.table, c.name)
}

/// Forma de un índice: lo que lo hace ser el mismo índice aunque se llame de
/// otra manera. El `\u{1}` no puede aparecer en un identificador real, así que
/// separa los campos sin riesgo de que dos formas distintas coincidan.
pub(crate) fn index_shape(i: &Index, o: &CompareOptions) -> String {
    // El INCLUDE, el filtro y el sentido entran en la forma. Si no, dos
    // indices que se llaman igual por obra del motor y solo se diferencian en
    // eso se emparejarian como si fueran el mismo.
    //
    // Con `ignore_index_extras` se quitan los tres, y los tres a la vez: la
    // forma empareja y `same_index` decide si hay diferencia, asi que si
    // miraran cosas distintas un indice podria emparejarse y acto seguido
    // declararse diferente por algo que el emparejamiento ya habia perdonado.
    format!(
        "{}\u{1}{}\u{1}{}\u{1}{}\u{1}{}",
        i.table,
        i.is_unique,
        if o.ignore_index_extras { i.columns.join(",") } else { i.key_signature() },
        if o.ignore_index_extras { String::new() } else { i.include.join(",") },
        if o.ignore_index_extras { "" } else { i.filter.as_deref().unwrap_or("") }
    )
}

/// Forma de una restricción CHECK: su tabla y su expresión, normalizada con las
/// mismas opciones con las que se compara.
pub(crate) fn check_shape(c: &CheckConstraint, o: &CompareOptions) -> String {
    format!("{}\u{1}{}", c.table, normalize_def(&c.definition, o))
}

fn diff_indexes(left: &[Index], right: &[Index], out: &mut Vec<ObjectDiff>, o: &CompareOptions) {
    for (izq, der) in pair_objects(left, right, index_name_key, |i| index_shape(i, o), |i| i.system_named) {
        let diff = match (izq, der) {
            (Some(l), None) => ObjectDiff {
                object_type: "Índice".into(),
                name: index_name_key(l),
                status: DiffStatus::OnlyInLeft,
                details: vec![],
            },
            (None, Some(r)) => ObjectDiff {
                object_type: "Índice".into(),
                name: index_name_key(r),
                status: DiffStatus::OnlyInRight,
                details: vec![],
            },
            (Some(l), Some(r)) => {
                let name = index_name_key(l);
                let mut details = vec![];
                // Por la firma y no por `columns`: asi el sentido de cada
                // columna cuenta, y una lista de sentidos vacia vale igual
                // que una toda ascendente. Comparando un MODELO se mira solo
                // el nombre, igual que hacen `index_shape` y `same_index`: los
                // tres tienen que mirar LO MISMO, o un indice se emparejaria
                // por un criterio y se declararia diferente por otro.
                let clave = |i: &Index| {
                    if o.ignore_index_extras {
                        i.columns.join(",")
                    } else {
                        i.key_signature()
                    }
                };
                if clave(l) != clave(r) {
                    details.push(FieldDiff {
                        field: "columnas".into(),
                        left: Some(clave(l).replace(',', ", ")),
                        right: Some(clave(r).replace(',', ", ")),
                    });
                }
                if !o.ignore_index_extras && l.include != r.include {
                    details.push(FieldDiff {
                        field: "incluidas".into(),
                        left: Some(l.include.join(", ")),
                        right: Some(r.include.join(", ")),
                    });
                }
                if !o.ignore_index_extras && l.filter != r.filter {
                    details.push(FieldDiff { field: "filtro".into(), left: l.filter.clone(), right: r.filter.clone() });
                }
                if l.is_unique != r.is_unique {
                    details.push(FieldDiff {
                        field: "único".into(),
                        left: Some(yesno(l.is_unique)),
                        right: Some(yesno(r.is_unique)),
                    });
                }
                let status = if details.is_empty() { DiffStatus::Equal } else { DiffStatus::Different };
                ObjectDiff { object_type: "Índice".into(), name, status, details }
            }
            (None, None) => unreachable!(),
        };
        out.push(diff);
    }
}

pub(crate) fn fk_sig(f: &ForeignKey) -> String {
    format!("{}({}) -> {}({})", f.from_table, f.from_columns.join(","), f.to_table, f.to_columns.join(","))
}

/// Compara claves foráneas por nombre, y por su forma cuando el nombre lo puso
/// el motor.
fn diff_foreign_keys(left: &[ForeignKey], right: &[ForeignKey], out: &mut Vec<ObjectDiff>) {
    for (izq, der) in pair_objects(left, right, fk_name_key, fk_sig, |f| f.system_named) {
        let diff = match (izq, der) {
            (Some(l), None) => ObjectDiff {
                object_type: "Clave foránea".into(),
                name: l.name.clone(),
                status: DiffStatus::OnlyInLeft,
                details: vec![],
            },
            (None, Some(r)) => ObjectDiff {
                object_type: "Clave foránea".into(),
                name: r.name.clone(),
                status: DiffStatus::OnlyInRight,
                details: vec![],
            },
            (Some(l), Some(r)) => {
                let name = l.name.clone();
                let (ls, rs) = (fk_sig(l), fk_sig(r));
                let details = if ls != rs {
                    vec![FieldDiff { field: "definición".into(), left: Some(ls), right: Some(rs) }]
                } else {
                    vec![]
                };
                let status = if details.is_empty() { DiffStatus::Equal } else { DiffStatus::Different };
                ObjectDiff { object_type: "Clave foránea".into(), name, status, details }
            }
            (None, None) => unreachable!(),
        };
        out.push(diff);
    }
}

/// Compara restricciones CHECK por nombre, y por su forma cuando el nombre lo
/// puso el motor.
fn diff_checks(left: &[CheckConstraint], right: &[CheckConstraint], o: &CompareOptions, out: &mut Vec<ObjectDiff>) {
    for (izq, der) in pair_objects(left, right, check_name_key, |c| check_shape(c, o), |c| c.system_named) {
        let diff = match (izq, der) {
            (Some(l), None) => ObjectDiff {
                object_type: "Restricción".into(),
                name: l.name.clone(),
                status: DiffStatus::OnlyInLeft,
                details: vec![],
            },
            (None, Some(r)) => ObjectDiff {
                object_type: "Restricción".into(),
                name: r.name.clone(),
                status: DiffStatus::OnlyInRight,
                details: vec![],
            },
            (Some(l), Some(r)) => {
                let name = l.name.clone();
                let same = normalize_def(&l.definition, o) == normalize_def(&r.definition, o);
                let details = if same {
                    vec![]
                } else {
                    vec![FieldDiff {
                        field: "definición".into(),
                        left: Some(l.definition.clone()),
                        right: Some(r.definition.clone()),
                    }]
                };
                let status = if same { DiffStatus::Equal } else { DiffStatus::Different };
                ObjectDiff { object_type: "Restricción".into(), name, status, details }
            }
            (None, None) => unreachable!(),
        };
        out.push(diff);
    }
}

/// Compara disparadores por tabla + nombre; "iguales" si su definición coincide.
fn diff_triggers(left: &[Trigger], right: &[Trigger], o: &CompareOptions, out: &mut Vec<ObjectDiff>) {
    let lm: BTreeMap<String, &Trigger> = left.iter().map(|t| (t.key(), t)).collect();
    let rm: BTreeMap<String, &Trigger> = right.iter().map(|t| (t.key(), t)).collect();
    for name in union_keys(&lm, &rm) {
        let diff = match (lm.get(&name), rm.get(&name)) {
            (Some(_), None) => {
                ObjectDiff { object_type: "Disparador".into(), name, status: DiffStatus::OnlyInLeft, details: vec![] }
            }
            (None, Some(_)) => {
                ObjectDiff { object_type: "Disparador".into(), name, status: DiffStatus::OnlyInRight, details: vec![] }
            }
            (Some(l), Some(r)) => {
                let same = normalize_def(&l.definition, o) == normalize_def(&r.definition, o);
                let details = if same {
                    vec![]
                } else {
                    vec![FieldDiff {
                        field: "definición".into(),
                        left: Some(l.definition.clone()),
                        right: Some(r.definition.clone()),
                    }]
                };
                let status = if same { DiffStatus::Equal } else { DiffStatus::Different };
                ObjectDiff { object_type: "Disparador".into(), name, status, details }
            }
            (None, None) => unreachable!(),
        };
        out.push(diff);
    }
}

/// Compara secuencias.
///
/// El `cache` queda fuera a propósito: es una decisión de rendimiento del
/// servidor, no parte de lo que la secuencia es, y dos bases iguales pueden
/// tenerlo distinto sin que nada esté mal. Compararlo llenaría el informe de
/// diferencias que nadie quiere arreglar.
fn diff_sequences(left: &[Sequence], right: &[Sequence], out: &mut Vec<ObjectDiff>) {
    let lm: BTreeMap<String, &Sequence> = left.iter().map(|x| (x.qualified_name(), x)).collect();
    let rm: BTreeMap<String, &Sequence> = right.iter().map(|x| (x.qualified_name(), x)).collect();
    for name in union_keys(&lm, &rm) {
        let diff = match (lm.get(&name), rm.get(&name)) {
            (Some(_), None) => {
                ObjectDiff { object_type: "Secuencia".into(), name, status: DiffStatus::OnlyInLeft, details: vec![] }
            }
            (None, Some(_)) => {
                ObjectDiff { object_type: "Secuencia".into(), name, status: DiffStatus::OnlyInRight, details: vec![] }
            }
            (Some(l), Some(r)) => {
                let mut details = Vec::new();
                let mut campo = |n: &str, a: Option<String>, b: Option<String>| {
                    if a != b {
                        details.push(FieldDiff { field: n.into(), left: a, right: b });
                    }
                };
                campo("tipo", Some(l.data_type.clone()), Some(r.data_type.clone()));
                campo("inicio", Some(l.start.clone()), Some(r.start.clone()));
                campo("incremento", Some(l.increment.clone()), Some(r.increment.clone()));
                campo("mínimo", l.min_value.clone(), r.min_value.clone());
                campo("máximo", l.max_value.clone(), r.max_value.clone());
                campo("ciclo", Some(l.cycle.to_string()), Some(r.cycle.to_string()));
                let status = if details.is_empty() { DiffStatus::Equal } else { DiffStatus::Different };
                ObjectDiff { object_type: "Secuencia".into(), name, status, details }
            }
            (None, None) => unreachable!(),
        };
        out.push(diff);
    }
}

/// Compara tipos definidos por el usuario.
fn diff_user_types(left: &[UserType], right: &[UserType], o: &CompareOptions, out: &mut Vec<ObjectDiff>) {
    let lm: BTreeMap<String, &UserType> = left.iter().map(|x| (x.qualified_name(), x)).collect();
    let rm: BTreeMap<String, &UserType> = right.iter().map(|x| (x.qualified_name(), x)).collect();
    for name in union_keys(&lm, &rm) {
        let diff = match (lm.get(&name), rm.get(&name)) {
            (Some(_), None) => {
                ObjectDiff { object_type: "Tipo".into(), name, status: DiffStatus::OnlyInLeft, details: vec![] }
            }
            (None, Some(_)) => {
                ObjectDiff { object_type: "Tipo".into(), name, status: DiffStatus::OnlyInRight, details: vec![] }
            }
            (Some(l), Some(r)) => {
                let mut details = Vec::new();
                let mut campo = |n: &str, a: Option<String>, b: Option<String>| {
                    if a != b {
                        details.push(FieldDiff { field: n.into(), left: a, right: b });
                    }
                };
                campo("clase", Some(format!("{:?}", l.kind)), Some(format!("{:?}", r.kind)));
                campo("tipo base", Some(l.base_type.clone()), Some(r.base_type.clone()));
                campo("nulable", l.is_nullable.map(|x| x.to_string()), r.is_nullable.map(|x| x.to_string()));
                // La regla se compara normalizada, como cualquier definición: un
                // espacio de más no es una diferencia.
                let norma = |x: &Option<String>| x.as_deref().map(|e| normalize_def(e, o));
                campo("regla", norma(&l.check), norma(&r.check));
                campo("por defecto", l.default_value.clone(), r.default_value.clone());
                // Los valores EN SU ORDEN: en PostgreSQL una enumeración se
                // ordena por él, así que dos con los mismos valores en distinto
                // orden no son el mismo tipo.
                campo("valores", Some(l.values.join(", ")), Some(r.values.join(", ")));
                let status = if details.is_empty() { DiffStatus::Equal } else { DiffStatus::Different };
                ObjectDiff { object_type: "Tipo".into(), name, status, details }
            }
            (None, None) => unreachable!(),
        };
        out.push(diff);
    }
}

/// Compara permisos.
///
/// El nombre que se muestra junta a quién y qué: «ventas_app: SELECT» sobre un
/// objeto. Sin el a quién, la lista diría tres veces «SELECT» y no se sabría de
/// quién se habla.
fn diff_grants(left: &[Grant], right: &[Grant], out: &mut Vec<ObjectDiff>) {
    let lm: BTreeMap<String, &Grant> = left.iter().map(|g| (g.key(), g)).collect();
    let rm: BTreeMap<String, &Grant> = right.iter().map(|g| (g.key(), g)).collect();
    for clave in union_keys(&lm, &rm) {
        let g = lm.get(&clave).or_else(|| rm.get(&clave)).copied().expect("la clave sale de uno de los dos");
        let name = if g.object.is_empty() {
            format!("{}: {}", g.grantee, g.privilege)
        } else {
            format!("{}: {} ON {}", g.grantee, g.privilege, g.object)
        };
        let diff = match (lm.get(&clave), rm.get(&clave)) {
            (Some(_), None) => {
                ObjectDiff { object_type: "Permiso".into(), name, status: DiffStatus::OnlyInLeft, details: vec![] }
            }
            (None, Some(_)) => {
                ObjectDiff { object_type: "Permiso".into(), name, status: DiffStatus::OnlyInRight, details: vec![] }
            }
            (Some(l), Some(r)) => {
                let same = l.with_grant == r.with_grant;
                let details = if same {
                    vec![]
                } else {
                    vec![FieldDiff {
                        field: "puede concederlo".into(),
                        left: Some(l.with_grant.to_string()),
                        right: Some(r.with_grant.to_string()),
                    }]
                };
                let status = if same { DiffStatus::Equal } else { DiffStatus::Different };
                ObjectDiff { object_type: "Permiso".into(), name, status, details }
            }
            (None, None) => unreachable!(),
        };
        out.push(diff);
    }
}

/// Columnas que forman la clave primaria, ordenadas por `(ordinal, nombre)`.
/// La comparte `script.rs` para que el DDL use exactamente la misma convención
/// que el diff (si no, una tabla podría crearse con la PK en otro orden).
pub(crate) fn pk_columns(t: &Table) -> Vec<String> {
    let mut v: Vec<(i32, &str)> =
        t.columns.iter().filter(|c| c.is_primary_key).map(|c| (c.ordinal, c.name.as_str())).collect();
    v.sort();
    v.into_iter().map(|(_, n)| n.to_string()).collect()
}

/// Compara la clave primaria de cada tabla presente en ambos esquemas.
fn diff_primary_keys(left: &[Table], right: &[Table], out: &mut Vec<ObjectDiff>) {
    let lm: BTreeMap<String, &Table> = left.iter().map(|t| (t.qualified_name(), t)).collect();
    let rm: BTreeMap<String, &Table> = right.iter().map(|t| (t.qualified_name(), t)).collect();
    for name in union_keys(&lm, &rm) {
        if let (Some(l), Some(r)) = (lm.get(&name), rm.get(&name)) {
            let (lpk, rpk) = (pk_columns(l), pk_columns(r));
            if lpk.is_empty() && rpk.is_empty() {
                continue;
            }
            let same = lpk == rpk;
            let details = if same {
                vec![]
            } else {
                vec![FieldDiff {
                    field: "columnas PK".into(),
                    left: Some(if lpk.is_empty() { "(sin PK)".into() } else { lpk.join(", ") }),
                    right: Some(if rpk.is_empty() { "(sin PK)".into() } else { rpk.join(", ") }),
                }]
            };
            let status = if same { DiffStatus::Equal } else { DiffStatus::Different };
            out.push(ObjectDiff {
                object_type: "Clave primaria".into(),
                name: format!("PK · {name}"),
                status,
                details,
            });
        }
    }
}

/// Normaliza una definición SQL para compararla según las opciones activas
/// (quitar comentarios, colapsar espacios e ignorar may/min).
pub(crate) fn normalize_def(sql: &str, o: &CompareOptions) -> String {
    let mut s = if o.ignore_comments { strip_sql_comments(sql) } else { sql.to_string() };
    s = if o.ignore_whitespace { s.split_whitespace().collect::<Vec<_>>().join(" ") } else { s.trim().to_string() };
    if o.ignore_case {
        s = s.to_lowercase();
    }
    s
}

/// Quita los comentarios SQL (`-- …` de línea y `/* … */` de bloque), respetando
/// las cadenas entre comillas simples para no borrar texto dentro de ellas.
fn strip_sql_comments(sql: &str) -> String {
    let mut out = String::with_capacity(sql.len());
    let mut chars = sql.chars().peekable();
    let mut in_str = false;
    while let Some(c) = chars.next() {
        if in_str {
            out.push(c);
            if c == '\'' {
                in_str = false;
            }
        } else if c == '\'' {
            in_str = true;
            out.push(c);
        } else if c == '-' && chars.peek() == Some(&'-') {
            // Comentario de línea: salta hasta el fin de línea (conserva el salto).
            for n in chars.by_ref() {
                if n == '\n' {
                    out.push('\n');
                    break;
                }
            }
        } else if c == '/' && chars.peek() == Some(&'*') {
            // Comentario de bloque: salta hasta "*/".
            chars.next();
            let mut prev_star = false;
            for n in chars.by_ref() {
                if prev_star && n == '/' {
                    break;
                }
                prev_star = n == '*';
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    fn idx(nombre: &str, cols: &[&str], incl: &[&str], filtro: Option<&str>) -> Index {
        Index {
            prefixes: Vec::new(),
            name: nombre.into(),
            system_named: false,
            table: "dbo.C".into(),
            columns: cols.iter().map(|c| c.to_string()).collect(),
            is_unique: false,
            is_constraint: false,
            include: incl.iter().map(|c| c.to_string()).collect(),
            filter: filtro.map(str::to_string),
            descending: vec![],
        }
    }

    /// La trampa de tener dos listas paralelas: un motor puede devolver
    /// `[false, false]` y otro `[]`, y las dos cosas significan lo mismo. Si
    /// se compararan a pelo, el mismo indice saldria distinto cada vez.
    #[test]
    fn la_lista_de_sentidos_vacia_vale_igual_que_toda_ascendente() {
        let vacia = Index { descending: vec![], ..idx("ix1", &["a", "b"], &[], None) };
        let explicita = Index { descending: vec![false, false], ..idx("ix1", &["a", "b"], &[], None) };
        assert_eq!(vacia.key_signature(), explicita.key_signature());
        let o = CompareOptions::default();
        assert_eq!(index_shape(&vacia, &o), index_shape(&explicita, &o));

        let r = compare_schemas(
            &Schema { indexes: vec![vacia], ..Default::default() },
            &Schema { indexes: vec![explicita], ..Default::default() },
        );
        let ix = r.objects.iter().find(|x| x.object_type == "Índice").unwrap();
        assert_eq!(ix.status, DiffStatus::Equal, "{:?}", ix.details);

        // Y una mas corta que `columns` se completa con ascendentes, no falla.
        let corta = Index { descending: vec![true], ..idx("ix1", &["a", "b"], &[], None) };
        assert_eq!(corta.key_signature(), "a DESC,b");
    }

    /// Un indice por (a DESC) y otro por (a) no son el mismo indice: recorren
    /// al reves, y eso cambia para que consultas sirven.
    #[test]
    fn el_sentido_de_la_columna_cuenta_como_diferencia() {
        let baja = Index { descending: vec![true], ..idx("ix1", &["a"], &[], None) };
        let sube = idx("ix1", &["a"], &[], None);
        let r = compare_schemas(
            &Schema { indexes: vec![baja.clone()], ..Default::default() },
            &Schema { indexes: vec![sube.clone()], ..Default::default() },
        );
        let ix = r.objects.iter().find(|x| x.object_type == "Índice").unwrap();
        assert_eq!(ix.status, DiffStatus::Different, "{:?}", ix);
        let d = ix.details.iter().find(|d| d.field == "columnas").expect("sin detalle");
        assert_eq!(d.left.as_deref(), Some("a DESC"));
        assert_eq!(d.right.as_deref(), Some("a"));

        // La forma tambien lo distingue, para que no se emparejen a ciegas.
        let o = CompareOptions::default();
        assert_ne!(index_shape(&baja, &o), index_shape(&sube, &o));

        // Comparando un MODELO se calla: el disenador no sabe decir DESC.
        let m = CompareOptions { ignore_index_extras: true, ..Default::default() };
        assert_eq!(index_shape(&baja, &m), index_shape(&sube, &m));
        let r2 = compare_schemas_opts(
            &Schema { indexes: vec![baja], ..Default::default() },
            &Schema { indexes: vec![sube], ..Default::default() },
            &m,
        );
        let ix2 = r2.objects.iter().find(|x| x.object_type == "Índice").unwrap();
        assert_eq!(ix2.status, DiffStatus::Equal, "{:?}", ix2.details);
    }

    /// Un indice por (a) INCLUDE (c) y otro por (a) no son el mismo indice:
    /// ocupan distinto y sirven para consultas distintas.
    #[test]
    fn el_include_y_el_filtro_cuentan_como_diferencia() {
        let izq = Schema { indexes: vec![idx("ix1", &["a"], &["c"], None)], ..Default::default() };
        let der = Schema { indexes: vec![idx("ix1", &["a"], &[], None)], ..Default::default() };
        let r = compare_schemas(&izq, &der);
        let ix = r.objects.iter().find(|o| o.object_type == "Índice").expect("sin indice");
        assert_eq!(ix.status, DiffStatus::Different, "{:?}", ix);
        assert!(ix.details.iter().any(|d| d.field == "incluidas"), "{:?}", ix.details);

        let con = Schema { indexes: vec![idx("ix1", &["a"], &[], Some("activo = 1"))], ..Default::default() };
        let r2 = compare_schemas(&con, &der);
        let ix2 = r2.objects.iter().find(|o| o.object_type == "Índice").unwrap();
        assert_eq!(ix2.status, DiffStatus::Different);
        assert!(ix2.details.iter().any(|d| d.field == "filtro"), "{:?}", ix2.details);
    }

    /// Comparando un MODELO se callan, porque el disenador no sabe decirlas y
    /// la diferencia no seria del modelo sino de lo que no sabe expresar.
    #[test]
    fn comparando_un_modelo_el_include_no_cuenta() {
        let izq = Schema { indexes: vec![idx("ix1", &["a"], &[], None)], ..Default::default() };
        let der = Schema { indexes: vec![idx("ix1", &["a"], &["c"], Some("activo = 1"))], ..Default::default() };
        let o = CompareOptions { ignore_index_extras: true, ..Default::default() };
        let r = compare_schemas_opts(&izq, &der, &o);
        let ix = r.objects.iter().find(|x| x.object_type == "Índice").unwrap();
        assert_eq!(ix.status, DiffStatus::Equal, "{:?}", ix.details);
    }

    /// Un indice guardado ANTES de que existieran estos campos —en un .ddcmp
    /// de hace dos versiones, o el que manda el disenador— tiene que seguir
    /// leyendose. Sin `serde(default)` reventaria al abrirlo.
    #[test]
    fn un_indice_sin_los_campos_nuevos_se_sigue_leyendo() {
        let viejo = r#"{"name":"ix1","table":"dbo.C","columns":["a"],"is_unique":true}"#;
        let ix: Index = serde_json::from_str(viejo).expect("no se pudo leer el indice antiguo");
        assert_eq!(ix.columns, vec!["a".to_string()]);
        assert!(ix.is_unique);
        assert!(ix.include.is_empty(), "sin INCLUDE es lista vacia, no un fallo");
        assert_eq!(ix.filter, None, "sin filtro es None, no cadena vacia");
        assert!(!ix.system_named);

        // Y las opciones de comparacion de un fichero antiguo tampoco traen la
        // marca nueva: debe quedarse apagada, que es lo que hacia antes.
        let o: CompareOptions = serde_json::from_str(r#"{"ignore_case":true}"#).unwrap();
        assert!(!o.ignore_index_extras);
        assert!(o.ignore_case);
    }

    /// La forma se usa para emparejar los indices que bautizo el motor. Si el
    /// INCLUDE no entrara en ella, dos indices distintos se emparejarian como
    /// si fueran el mismo y la diferencia se perderia.
    #[test]
    fn la_forma_distingue_el_include_y_el_filtro() {
        let o = CompareOptions::default();
        let base = idx("x", &["a"], &[], None);
        assert_ne!(index_shape(&base, &o), index_shape(&idx("x", &["a"], &["c"], None), &o));
        assert_ne!(index_shape(&base, &o), index_shape(&idx("x", &["a"], &[], Some("w")), &o));
        // Y con la opcion del modelo, los tres se ven iguales a proposito.
        let m = CompareOptions { ignore_index_extras: true, ..Default::default() };
        assert_eq!(index_shape(&base, &m), index_shape(&idx("x", &["a"], &["c"], Some("w")), &m));
    }

    use super::*;
    use crate::model::{RoutineKind, Schema, Table};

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

    fn table(name: &str, columns: Vec<Column>) -> Table {
        Table { schema: "dbo".into(), name: name.into(), columns, pk_name: None }
    }

    fn proc(name: &str, body: &str) -> Routine {
        Routine {
            references: vec![],
            schema: "dbo".into(),
            name: name.into(),
            kind: RoutineKind::Procedure,
            definition: body.into(),
        }
    }

    #[test]
    fn tabla_solo_en_izquierda() {
        let left = Schema { tables: vec![table("Clientes", vec![col("Id", "int", false)])], ..Default::default() };
        let right = Schema::default();
        let r = compare_schemas(&left, &right);
        assert_eq!(r.objects.len(), 1);
        assert_eq!(r.objects[0].status, DiffStatus::OnlyInLeft);
        assert_eq!(r.objects[0].name, "dbo.Clientes");
    }

    #[test]
    fn columna_con_tipo_distinto() {
        let left = Schema {
            tables: vec![table("Clientes", vec![col("Id", "int", false), col("Email", "varchar(50)", true)])],
            ..Default::default()
        };
        let right = Schema {
            tables: vec![table("Clientes", vec![col("Id", "int", false), col("Email", "varchar(100)", true)])],
            ..Default::default()
        };
        let r = compare_schemas(&left, &right);
        assert_eq!(r.objects[0].status, DiffStatus::Different);
        assert_eq!(r.objects[0].details.len(), 1);
        assert!(r.objects[0].details[0].field.contains("Email"));
    }

    #[test]
    fn tablas_identicas_son_equal() {
        let t = table("Clientes", vec![col("Id", "int", false)]);
        let left = Schema { tables: vec![t.clone()], ..Default::default() };
        let right = Schema { tables: vec![t], ..Default::default() };
        let r = compare_schemas(&left, &right);
        assert_eq!(r.objects[0].status, DiffStatus::Equal);
    }

    #[test]
    fn procedimiento_ignora_espacios_y_mayusculas() {
        let left = Schema { procedures: vec![proc("sp_x", "SELECT   1")], ..Default::default() };
        let right = Schema { procedures: vec![proc("sp_x", "select 1")], ..Default::default() };
        let r = compare_schemas(&left, &right);
        assert_eq!(r.objects[0].status, DiffStatus::Equal);
    }

    #[test]
    fn resumen_cuenta_por_estado() {
        let left = Schema { tables: vec![table("A", vec![]), table("B", vec![])], ..Default::default() };
        let right = Schema { tables: vec![table("B", vec![]), table("C", vec![])], ..Default::default() };
        let s = compare_schemas(&left, &right).summary();
        assert_eq!(s.only_in_left, 1); // A
        assert_eq!(s.only_in_right, 1); // C
        assert_eq!(s.equal, 1); // B
        assert_eq!(s.different, 0);
    }

    #[test]
    fn indice_solo_en_izquierda() {
        use crate::model::Index;
        let left = Schema {
            indexes: vec![Index {
                prefixes: vec![],
                name: "ix1".into(),
                system_named: false,
                table: "dbo.C".into(),
                columns: vec!["a".into()],
                is_unique: true,
                is_constraint: false,
                include: vec![],
                filter: None,
                descending: vec![],
            }],
            ..Default::default()
        };
        let r = compare_schemas(&left, &Schema::default());
        let ix = r.objects.iter().find(|o| o.object_type == "Índice").unwrap();
        assert_eq!(ix.status, DiffStatus::OnlyInLeft);
    }

    #[test]
    fn clave_foranea_diferente() {
        use crate::model::ForeignKey;
        let mk = |to: &str| ForeignKey {
            name: "fk".into(),
            system_named: false,
            from_table: "dbo.P".into(),
            from_columns: vec!["cid".into()],
            to_table: to.into(),
            to_columns: vec!["id".into()],
        };
        let left = Schema { foreign_keys: vec![mk("dbo.Clientes")], ..Default::default() };
        let right = Schema { foreign_keys: vec![mk("dbo.Otros")], ..Default::default() };
        let r = compare_schemas(&left, &right);
        let fk = r.objects.iter().find(|o| o.object_type == "Clave foránea").unwrap();
        assert_eq!(fk.status, DiffStatus::Different);
    }

    /// Dos esquemas con una foránea del MISMO nombre no son la misma foránea.
    ///
    /// Esto salió comparando una base consigo misma contra un MySQL de verdad:
    /// el escenario de pruebas tiene `tienda` y `tienda_dst`, las dos con su
    /// `fk_pedido_cliente` —que es lo normal entre dos copias de un diseño—, y
    /// el emparejamiento era solo por el nombre. Las dos caían en la misma
    /// clave: una se emparejaba y la otra quedaba suelta, así que comparar un
    /// esquema CONSIGO MISMO devolvía diferencias. Aquí se fija con una prueba
    /// de mesa, que no necesita servidor y cuesta microsegundos.
    #[test]
    fn dos_esquemas_con_la_misma_foranea_no_se_confunden() {
        use crate::model::ForeignKey;
        let fk = |esquema: &str| ForeignKey {
            name: "fk_pedido_cliente".into(),
            system_named: false,
            from_table: format!("{esquema}.pedido"),
            from_columns: vec!["cliente_id".into()],
            to_table: format!("{esquema}.cliente"),
            to_columns: vec!["id".into()],
        };
        let uno = Schema { foreign_keys: vec![fk("tienda"), fk("tienda_dst")], ..Default::default() };
        // Comparado consigo mismo no puede salir NADA distinto.
        let r = compare_schemas(&uno, &uno.clone());
        let raras: Vec<_> = r
            .objects
            .iter()
            .filter(|o| o.object_type == "Clave foránea" && o.status != DiffStatus::Equal)
            .map(|o| format!("{} ({:?})", o.name, o.status))
            .collect();
        assert!(raras.is_empty(), "un esquema comparado consigo mismo trajo cambios: {raras:?}");
        // Y siguen siendo DOS, no una: emparejar bien no es fundirlas.
        assert_eq!(
            r.objects.iter().filter(|o| o.object_type == "Clave foránea").count(),
            2,
            "las dos foráneas tienen que seguir contándose aparte"
        );
    }

    /// Lo mismo para un CHECK: `ck_cliente_saldo` está en las dos copias.
    #[test]
    fn dos_esquemas_con_el_mismo_check_no_se_confunden() {
        use crate::model::CheckConstraint;
        let ck = |esquema: &str| CheckConstraint {
            name: "ck_cliente_saldo".into(),
            system_named: false,
            table: format!("{esquema}.cliente"),
            definition: "(saldo >= 0)".into(),
        };
        let uno = Schema { checks: vec![ck("tienda"), ck("tienda_dst")], ..Default::default() };
        let r = compare_schemas(&uno, &uno.clone());
        let raras: Vec<_> = r
            .objects
            .iter()
            .filter(|o| o.object_type == "Restricción" && o.status != DiffStatus::Equal)
            .map(|o| format!("{} ({:?})", o.name, o.status))
            .collect();
        assert!(raras.is_empty(), "un esquema comparado consigo mismo trajo cambios: {raras:?}");
    }

    #[test]
    fn opcion_ignorar_mayusculas_en_tipos() {
        let left = Schema { tables: vec![table("C", vec![col("Id", "INT", false)])], ..Default::default() };
        let right = Schema { tables: vec![table("C", vec![col("Id", "int", false)])], ..Default::default() };
        // Con ignore_case (por defecto) son iguales; sin él, distintas.
        assert_eq!(compare_schemas(&left, &right).objects[0].status, DiffStatus::Equal);
        let strict = CompareOptions { ignore_case: false, ..Default::default() };
        assert_eq!(compare_schemas_opts(&left, &right, &strict).objects[0].status, DiffStatus::Different);
    }

    #[test]
    fn opcion_ignorar_comentarios() {
        let a = Schema { procedures: vec![proc("sp", "CREATE PROC sp AS SELECT 1 -- activo")], ..Default::default() };
        let b = Schema { procedures: vec![proc("sp", "CREATE PROC sp AS SELECT 1 -- inactivo")], ..Default::default() };
        // Por defecto el comentario cuenta → distintas; ignorándolos → iguales.
        assert_eq!(compare_schemas(&a, &b).objects[0].status, DiffStatus::Different);
        let o = CompareOptions { ignore_comments: true, ..Default::default() };
        assert_eq!(compare_schemas_opts(&a, &b, &o).objects[0].status, DiffStatus::Equal);
    }

    #[test]
    fn opcion_filtra_tipos_de_objeto() {
        let left = Schema { tables: vec![table("Solo", vec![])], ..Default::default() };
        // Sin comparar tablas, no debe reportar ningún objeto de tipo "Tabla".
        let o = CompareOptions { tables: false, ..Default::default() };
        let r = compare_schemas_opts(&left, &Schema::default(), &o);
        assert!(r.objects.iter().all(|x| x.object_type != "Tabla"));
    }

    #[test]
    fn disparador_solo_en_izquierda_y_distinto() {
        use crate::model::Trigger;
        let trg = |body: &str| Trigger {
            schema: "main".into(),
            name: "trg_x".into(),
            table: "main.t".into(),
            definition: body.into(),
        };
        // Solo en A → OnlyInLeft, con la clave tabla.nombre.
        let left = Schema { triggers: vec![trg("CREATE TRIGGER trg_x ...")], ..Default::default() };
        let r = compare_schemas(&left, &Schema::default());
        let d = r.objects.iter().find(|o| o.object_type == "Disparador").unwrap();
        assert_eq!(d.status, DiffStatus::OnlyInLeft);
        assert_eq!(d.name, "main.t.trg_x");
        // Definición distinta → Different.
        let a = Schema { triggers: vec![trg("CREATE TRIGGER trg_x BEGIN SELECT 1; END")], ..Default::default() };
        let b = Schema { triggers: vec![trg("CREATE TRIGGER trg_x BEGIN SELECT 2; END")], ..Default::default() };
        assert_eq!(compare_schemas(&a, &b).objects[0].status, DiffStatus::Different);
    }

    #[test]
    fn la_autogeneracion_cuenta_como_diferencia() {
        // Mismo nombre, mismo tipo, misma nulabilidad: lo único distinto es que
        // en A la columna se autogenera. Antes esto pasaba desapercibido y el
        // destino se quedaba sin IDENTITY en silencio.
        let mut auto = col("Id", "int", false);
        auto.identity = Some(Identity::simple());
        let left = Schema { tables: vec![table("Clientes", vec![auto])], ..Default::default() };
        let right = Schema { tables: vec![table("Clientes", vec![col("Id", "int", false)])], ..Default::default() };
        let r = compare_schemas(&left, &right);
        assert_eq!(r.objects[0].status, DiffStatus::Different);
        assert_eq!(r.objects[0].details.len(), 1);
        let d = &r.objects[0].details[0];
        assert!(d.field.contains("Id"), "{d:?}");
        assert!(d.left.as_deref().unwrap_or("").contains("IDENTITY(1,1)"), "{d:?}");
        assert!(!d.right.as_deref().unwrap_or("").contains("IDENTITY"), "{d:?}");
    }

    // ── Objetos que bautiza el motor ────────────────────────────────────────

    /// La misma restricción UNIQUE, con el nombre de relleno que le pone el
    /// motor. `system_named` dice quién lo nombró.
    fn uq(name: &str, system_named: bool) -> Index {
        Index {
            prefixes: Vec::new(),
            name: name.into(),
            system_named,
            table: "dbo.Producto".into(),
            columns: vec!["Codigo".into()],
            is_unique: true,
            is_constraint: false,
            include: vec![],
            filter: None,
            descending: vec![],
        }
    }

    #[test]
    fn un_unique_autonombrado_distinto_en_cada_base_no_es_una_diferencia() {
        // Dos bases creadas con el mismo script: SQL Server le pega a cada una
        // un sufijo distinto. Antes salía una restricción que se quita y otra
        // que se crea, y ninguna de las dos era real.
        let left = Schema { indexes: vec![uq("UQ__Producto__AAAA1111", true)], ..Default::default() };
        let right = Schema { indexes: vec![uq("UQ__Producto__BBBB2222", true)], ..Default::default() };
        let s = compare_schemas(&left, &right).summary();
        assert_eq!((s.only_in_left, s.only_in_right, s.different), (0, 0, 0));
        assert_eq!(s.equal, 1);
    }

    #[test]
    fn un_indice_con_nombre_propio_si_cuenta_como_diferencia() {
        // Si los nombres los puso una persona, cambiar el nombre ES un cambio:
        // el emparejamiento por forma no debe tragárselo.
        let left = Schema { indexes: vec![uq("IX_Producto_Codigo", false)], ..Default::default() };
        let right = Schema { indexes: vec![uq("IX_Codigo", false)], ..Default::default() };
        let s = compare_schemas(&left, &right).summary();
        assert_eq!((s.only_in_left, s.only_in_right), (1, 1));
    }

    #[test]
    fn basta_que_el_motor_haya_nombrado_a_uno_de_los_dos() {
        // Autonombrada en el origen y con nombre propio en el destino: es la
        // misma restricción, así que no hay nada que sincronizar.
        let left = Schema { indexes: vec![uq("UQ__Producto__AAAA1111", true)], ..Default::default() };
        let right = Schema { indexes: vec![uq("UQ_Producto_Codigo", false)], ..Default::default() };
        let s = compare_schemas(&left, &right).summary();
        assert_eq!((s.only_in_left, s.only_in_right), (0, 0));
    }

    #[test]
    fn un_unique_autonombrado_sobre_otra_columna_si_es_una_diferencia() {
        // Misma marca, pero otra forma: son dos restricciones distintas y las dos
        // tienen que aparecer.
        let mut otra = uq("UQ__Producto__BBBB2222", true);
        otra.columns = vec!["Nombre".into()];
        let left = Schema { indexes: vec![uq("UQ__Producto__AAAA1111", true)], ..Default::default() };
        let right = Schema { indexes: vec![otra], ..Default::default() };
        let s = compare_schemas(&left, &right).summary();
        assert_eq!((s.only_in_left, s.only_in_right), (1, 1));
    }

    #[test]
    fn un_check_autonombrado_se_empareja_por_su_expresion() {
        let mk = |name: &str| CheckConstraint {
            name: name.into(),
            system_named: true,
            table: "dbo.Pedido".into(),
            definition: "([Total]>(0))".into(),
        };
        let left = Schema { checks: vec![mk("CK__Pedido__Total__AAAA")], ..Default::default() };
        let right = Schema { checks: vec![mk("CK__Pedido__Total__BBBB")], ..Default::default() };
        let s = compare_schemas(&left, &right).summary();
        assert_eq!((s.only_in_left, s.only_in_right), (0, 0));
    }

    #[test]
    fn una_foranea_autonombrada_se_empareja_por_lo_que_apunta() {
        let mk = |name: &str| ForeignKey {
            name: name.into(),
            system_named: true,
            from_table: "dbo.Pedido".into(),
            from_columns: vec!["IdCliente".into()],
            to_table: "dbo.Cliente".into(),
            to_columns: vec!["Id".into()],
        };
        let left = Schema { foreign_keys: vec![mk("FK__Pedido__IdClie__AAAA")], ..Default::default() };
        let right = Schema { foreign_keys: vec![mk("FK__Pedido__IdClie__BBBB")], ..Default::default() };
        let s = compare_schemas(&left, &right).summary();
        assert_eq!((s.only_in_left, s.only_in_right), (0, 0));
    }

    #[test]
    fn dos_autonombradas_iguales_en_el_origen_no_se_emparejan_con_una_sola() {
        // Dos restricciones con la misma forma en el origen y una en el destino:
        // una encuentra pareja y la otra tiene que quedar reportada.
        let left = Schema {
            indexes: vec![uq("UQ__Producto__AAAA1111", true), uq("UQ__Producto__CCCC3333", true)],
            ..Default::default()
        };
        let right = Schema { indexes: vec![uq("UQ__Producto__BBBB2222", true)], ..Default::default() };
        let s = compare_schemas(&left, &right).summary();
        assert_eq!((s.only_in_left, s.only_in_right, s.equal), (1, 0, 1));
    }
    #[test]
    fn quita_los_parentesis_que_pone_el_motor() {
        // Lo que de verdad devuelve SQL Server.
        assert_eq!(strip_wrapping_parens("((1))"), "1");
        assert_eq!(strip_wrapping_parens("(getdate())"), "getdate()");
        assert_eq!(strip_wrapping_parens("('hola')"), "'hola'");
        assert_eq!(strip_wrapping_parens("  ( ( 0 ) )  "), "0");
        // Lo que ya viene limpio no se toca.
        assert_eq!(strip_wrapping_parens("1"), "1");
        assert_eq!(strip_wrapping_parens("now()"), "now()");
        assert_eq!(strip_wrapping_parens(""), "");
    }

    #[test]
    fn no_rompe_una_expresion_al_quitarlos() {
        // El primer parentesis NO envuelve la expresion entera: quitar los de
        // los extremos aqui daria `a) + (b`, que no es ni SQL.
        assert_eq!(strip_wrapping_parens("(a) + (b)"), "(a) + (b)");
        assert_eq!(strip_wrapping_parens("(1) * (2)"), "(1) * (2)");
        // Este si envuelve, aunque lleve otros dentro.
        assert_eq!(strip_wrapping_parens("((a) + (b))"), "(a) + (b)");
        // Descompensado: no se toca nada.
        assert_eq!(strip_wrapping_parens("(a"), "(a");
        assert_eq!(strip_wrapping_parens("((a)"), "((a)");
    }

    #[test]
    fn lo_que_va_entre_comillas_no_cuenta() {
        // Un parentesis descompensado DENTRO de una cadena engania al conteo si
        // no se salta lo entrecomillado.
        assert_eq!(strip_wrapping_parens("('a)b')"), "'a)b'");
        assert_eq!(strip_wrapping_parens("('(hola)')"), "'(hola)'");
        // Y la comilla escapada repitiendola no cierra la cadena.
        assert_eq!(strip_wrapping_parens("('O''Brien)')"), "'O''Brien)'");
    }

    /// El caso entero: un modelo que dice `1` contra una base que dice `((1))`.
    #[test]
    fn el_modelo_y_la_base_dicen_lo_mismo_de_otra_forma() {
        let col = |def: &str| Column {
            name: "activo".into(),
            data_type: "int".into(),
            is_nullable: false,
            default_value: Some(def.to_string()),
            ordinal: 0,
            is_primary_key: false,
            identity: None,
            computed: None,
        };
        let modelo = col("1");
        let base = col("((1))");
        let o = CompareOptions::default();
        assert!(!columns_equal(&modelo, &base, &o), "sin la opcion, distintas");
        let o2 = CompareOptions { normalize_defaults: true, ..CompareOptions::default() };
        assert!(columns_equal(&modelo, &base, &o2), "con la opcion, iguales");
        // Pero una diferencia DE VERDAD sigue saliendo.
        assert!(
            !columns_equal(&col("1"), &col("((2))"), &o2),
            "quitar parentesis no puede tapar que uno vale 1 y el otro 2"
        );
    }
}
