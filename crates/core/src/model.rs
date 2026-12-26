//! Modelo normalizado de un esquema de base de datos.
//!
//! La idea clave: todos los motores (SQL Server hoy, PostgreSQL mañana) leen sus
//! catálogos del sistema y los traducen a estas mismas estructuras. El motor de
//! comparación trabaja solo sobre este modelo, sin importar de dónde vino.

use serde::{Deserialize, Serialize};

/// Motor de base de datos del que proviene un esquema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    SqlServer,
    Postgres,
}

/// Un esquema completo: todos los objetos leídos de una base de datos.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Schema {
    /// Etiqueta informativa para la interfaz, p.ej. "SQL Server · ventas".
    pub engine_label: String,
    pub tables: Vec<Table>,
    pub views: Vec<Routine>,
    pub procedures: Vec<Routine>,
    pub functions: Vec<Routine>,
    /// Relaciones de clave foránea del esquema (para el diagrama ER).
    #[serde(default)]
    pub foreign_keys: Vec<ForeignKey>,
    /// Índices (sin contar el de la clave primaria).
    #[serde(default)]
    pub indexes: Vec<Index>,
    /// Restricciones CHECK.
    #[serde(default)]
    pub checks: Vec<CheckConstraint>,
    /// Disparadores (triggers).
    #[serde(default)]
    pub triggers: Vec<Trigger>,
}

/// Una tabla con sus columnas.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Table {
    /// Esquema SQL del objeto, p.ej. "dbo".
    pub schema: String,
    pub name: String,
    pub columns: Vec<Column>,
    /// Nombre de la restricción de clave primaria, si el motor lo expone y la
    /// tabla tiene PK. Hace falta para poder emitir el `DROP CONSTRAINT` al
    /// cambiar la clave primaria del destino. `None` en SQLite (no la nombra)
    /// y en comparaciones guardadas antes de que existiera este campo.
    #[serde(default)]
    pub pk_name: Option<String>,
}

impl Table {
    /// Nombre calificado usado como clave para emparejar objetos, p.ej. "dbo.Clientes".
    pub fn qualified_name(&self) -> String {
        format!("{}.{}", self.schema, self.name)
    }
}

/// Una columna (campo) de una tabla.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Column {
    pub name: String,
    /// Tipo ya formateado al estilo SQL, p.ej. "varchar(50)" o "decimal(10,2)".
    pub data_type: String,
    pub is_nullable: bool,
    /// Expresión del valor por defecto, si existe.
    pub default_value: Option<String>,
    /// Posición de la columna (solo para mostrarla en orden; no se compara).
    pub ordinal: i32,
    /// ¿Forma parte de la clave primaria? (se usa para marcarla en el diagrama).
    #[serde(default)]
    pub is_primary_key: bool,
    /// Cómo se autogenera el valor de la columna, si el motor lo hace solo.
    /// `None` = la columna no se autogenera.
    #[serde(default)]
    pub identity: Option<Identity>,
    /// La expresión de la que sale su valor, si la columna se calcula.
    /// `None` = es una columna normal, con su valor guardado.
    #[serde(default)]
    pub computed: Option<Computed>,
}

/// Una columna cuyo valor no se escribe: lo calcula el motor a partir de otras
/// columnas de la misma fila.
///
/// No es lo mismo que una que se autogenera. Una de identidad recibe un valor
/// UNA vez, al insertar, y ahí se queda; una calculada no tiene valor propio
/// nunca: cambia sola en cuanto cambia aquello de lo que depende, y no se le
/// puede escribir. Por eso va en un campo aparte de `identity` y no en el mismo:
/// una columna no puede ser las dos cosas, pero tratarlas como una sola haría
/// que el generador emitiera `IDENTITY` donde toca `AS (...)`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Computed {
    /// La expresión, tal como la devuelve el catálogo del motor.
    pub expression: String,
    /// Si el motor GUARDA el resultado en la tabla en vez de recalcularlo en
    /// cada consulta.
    ///
    /// Guardarlo ocupa espacio y permite indexar la columna; recalcularlo no
    /// ocupa nada y cuesta en cada lectura. Cada motor lo llama a su manera
    /// —`PERSISTED` en SQL Server, `STORED` en los otros tres— y PostgreSQL
    /// solo sabe hacerlo guardado.
    #[serde(default)]
    pub persisted: bool,
}

/// Cómo genera el motor, por sí solo, el valor de una columna: el `IDENTITY` de
/// SQL Server, el `AUTO_INCREMENT` de MySQL / MariaDB, el `AUTOINCREMENT` de
/// SQLite y las columnas de identidad (o `serial`) de PostgreSQL.
///
/// Solo SQL Server expone el inicio y el incremento columna por columna. En los
/// otros tres se leen como `1` porque el catálogo no los da ahí: en MySQL el
/// inicio es una opción de la tabla y el incremento una variable de sesión, y en
/// PostgreSQL viven en la secuencia, que este modelo todavía no lee. Para una
/// tabla que nace vacía en el destino, empezar en 1 es justo lo que se quiere.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Identity {
    /// Primer valor que entrega la secuencia.
    pub seed: i64,
    /// Cuánto avanza en cada fila.
    pub increment: i64,
    /// `true` cuando el motor PROHÍBE escribir el valor a mano
    /// (`GENERATED ALWAYS AS IDENTITY` de PostgreSQL). En SQL Server, MySQL y
    /// SQLite siempre es `false`: los tres permiten insertarlo.
    pub always: bool,
}

impl Identity {
    /// La forma habitual: empieza en 1, avanza de 1 en 1 y se puede escribir.
    /// Es lo único que saben decir MySQL, SQLite y PostgreSQL por columna.
    pub fn simple() -> Self {
        Self { seed: 1, increment: 1, always: false }
    }
}

/// Una relación de clave foránea entre dos tablas (para el diagrama ER).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForeignKey {
    pub name: String,
    /// `true` cuando el nombre lo puso el motor y no una persona. SQL Server
    /// bautiza solo las restricciones declaradas sin `CONSTRAINT <nombre>` y les
    /// pega un sufijo distinto en cada base, así que ese nombre no sirve para
    /// emparejar: ver `pair_objects` en `diff`. En PostgreSQL y MySQL los
    /// nombres automáticos son deterministas y aquí queda en `false`.
    #[serde(default)]
    pub system_named: bool,
    /// Tabla que contiene la FK, calificada ("schema.tabla").
    pub from_table: String,
    pub from_columns: Vec<String>,
    /// Tabla referenciada, calificada.
    pub to_table: String,
    pub to_columns: Vec<String>,
}

/// Un índice sobre una tabla (no incluye el que respalda la clave primaria).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Index {
    pub name: String,
    /// `true` cuando el nombre lo puso el motor y no una persona. SQL Server
    /// bautiza solo las restricciones declaradas sin `CONSTRAINT <nombre>` y les
    /// pega un sufijo distinto en cada base, así que ese nombre no sirve para
    /// emparejar: ver `pair_objects` en `diff`. En PostgreSQL y MySQL los
    /// nombres automáticos son deterministas y aquí queda en `false`.
    #[serde(default)]
    pub system_named: bool,
    /// Tabla del índice, calificada ("schema.tabla").
    pub table: String,
    pub columns: Vec<String>,
    pub is_unique: bool,
    /// Columnas que el índice ARRASTRA sin indexarlas: el `INCLUDE` de SQL
    /// Server y de PostgreSQL 11+.
    ///
    /// Van aparte de `columns` y no mezcladas con ellas porque no son lo
    /// mismo: por las de `columns` se busca, y las de aquí solo viajan de
    /// paquete para que una consulta no tenga que ir a la tabla. Un índice por
    /// `(a, b) INCLUDE (c)` y otro por `(a, b, c)` ocupan distinto, sirven para
    /// consultas distintas y no son el mismo índice.
    #[serde(default)]
    pub include: Vec<String>,
    /// El `WHERE` de un índice filtrado (SQL Server) o parcial (PostgreSQL,
    /// SQLite). `None` si cubre la tabla entera.
    ///
    /// Es parte de QUÉ es el índice, no un adorno: uno con `WHERE activo = 1`
    /// cubre otras filas que el mismo índice sin filtro, y donde el segundo
    /// impone unicidad en toda la tabla, el primero solo la impone entre las
    /// filas que pasan el filtro.
    #[serde(default)]
    pub filter: Option<String>,
    /// El sentido de cada columna de `columns`: `true` si es `DESC`.
    ///
    /// Paralela a `columns`, y **puede ser más corta o estar vacía**: lo que
    /// falta se lee como ascendente. Por eso nunca se compara ni se recorre
    /// directamente, sino con `key_columns`, que empareja las dos listas. Si
    /// se mirase a pelo, un motor que devuelve `[false, false]` y otro que
    /// devuelve `[]` dirían que el mismo índice es distinto.
    #[serde(default)]
    pub descending: Vec<bool>,
    /// `true` cuando esto no es un índice sino una **restricción** `UNIQUE` que
    /// el motor implementa con un índice único.
    ///
    /// El estado final de la base es el mismo por los dos caminos, pero no se
    /// manejan igual: una restricción se suelta con `ALTER TABLE ... DROP
    /// CONSTRAINT` y no con `DROP INDEX`, y se declara dentro del `CREATE
    /// TABLE`. Tratarla como un índice funcionaba hasta que había que soltarla:
    /// ahí el motor contesta que ese nombre no es un índice.
    ///
    /// Solo tiene sentido con `is_unique`: una restricción que no impone
    /// unicidad no existe.
    #[serde(default)]
    pub is_constraint: bool,
}

impl Index {
    /// La clave como pares `(columna, descendente)`.
    ///
    /// Es la única forma de leerla: `columns` y `descending` son dos listas
    /// que podrían descuadrarse, y esto las empareja siempre igual, tratando
    /// lo que falte en `descending` como ascendente.
    pub fn key_columns(&self) -> impl Iterator<Item = (&str, bool)> {
        self.columns
            .iter()
            .enumerate()
            .map(|(i, c)| (c.as_str(), self.descending.get(i).copied().unwrap_or(false)))
    }

    /// La clave escrita como texto, para compararla y para emparejar índices.
    /// Sale igual con `descending` vacía que con todo `false`, que es lo que
    /// significan las dos cosas.
    pub fn key_signature(&self) -> String {
        self.key_columns()
            .map(|(c, d)| if d { format!("{c} DESC") } else { c.to_string() })
            .collect::<Vec<_>>()
            .join(",")
    }
}

/// Una restricción CHECK sobre una tabla.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckConstraint {
    pub name: String,
    /// `true` cuando el nombre lo puso el motor y no una persona. SQL Server
    /// bautiza solo las restricciones declaradas sin `CONSTRAINT <nombre>` y les
    /// pega un sufijo distinto en cada base, así que ese nombre no sirve para
    /// emparejar: ver `pair_objects` en `diff`. En PostgreSQL y MySQL los
    /// nombres automáticos son deterministas y aquí queda en `false`.
    #[serde(default)]
    pub system_named: bool,
    pub table: String,
    /// Expresión de la restricción.
    pub definition: String,
}

/// Un disparador (trigger) asociado a una tabla.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trigger {
    pub schema: String,
    pub name: String,
    /// Tabla a la que pertenece, calificada ("schema.tabla").
    pub table: String,
    /// Cuerpo SQL completo (CREATE TRIGGER …) tal como lo da el catálogo.
    pub definition: String,
}

impl Trigger {
    /// Clave única para emparejar: "schema.tabla.disparador".
    pub fn key(&self) -> String {
        format!("{}.{}", self.table, self.name)
    }
}

/// Objeto cuyo cuerpo es código SQL: vistas, procedimientos y funciones.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Routine {
    pub schema: String,
    pub name: String,
    pub kind: RoutineKind,
    /// Cuerpo SQL completo del objeto (tal como lo devuelve el catálogo).
    pub definition: String,
    /// Nombres calificados de los objetos que este módulo referencia: las
    /// tablas de las que lee y los otros módulos que invoca.
    ///
    /// Sirve para saber a quién le quedan los metadatos viejos cuando una tabla
    /// cambia de forma. Hoy solo lo llena el lector de SQL Server, que es el
    /// único motor donde hace falta refrescarlos; en los demás queda vacío.
    #[serde(default)]
    pub references: Vec<String>,
}

impl Routine {
    pub fn qualified_name(&self) -> String {
        format!("{}.{}", self.schema, self.name)
    }
}

/// Subtipo de un objeto con cuerpo SQL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoutineKind {
    View,
    Procedure,
    ScalarFunction,
    TableFunction,
}
