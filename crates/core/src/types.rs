//! Catálogo de tipos de datos de cada motor, con la versión en que apareció
//! cada uno.
//!
//! Para qué: el diseñador ofrece los tipos en una lista en vez de pedirlos
//! escritos a mano, sabe cuáles llevan longitud (`varchar(50)`), cuáles llevan
//! precisión y escala (`decimal(10,2)`) y cuáles no llevan nada (`int`), y puede
//! avisar cuando un tipo exige una versión del motor más nueva que la elegida.
//!
//! Sobre `since`: es la versión a partir de la cual el motor admite el tipo. Los
//! tipos que existen desde siempre llevan la versión MÁS ANTIGUA que cubre este
//! catálogo, que para cada motor es la más vieja que todavía recibe soporte del
//! fabricante. O sea: `since` igual al piso significa «desde esta y cualquiera
//! anterior», no «apareció justo aquí».
//!
//! El catálogo es curado, no exhaustivo: están los tipos con los que se modela
//! de verdad. Lo exótico (los rangos de PostgreSQL, el `cursor` de SQL Server,
//! los `enum` de MySQL que necesitan su lista de valores) se sigue pudiendo
//! escribir a mano en el diseñador.

use serde::{Deserialize, Serialize};

use crate::script::Dialect;

/// Una versión de un motor. Se ordena por número; `label` es cómo la escribe su
/// fabricante, que no se puede deducir del número: SQL Server usa el año
/// («2019»), MySQL escribe «8.0» y PostgreSQL, desde la 10, solo el mayor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub label: &'static str,
}

impl Version {
    const fn new(major: u32, minor: u32, label: &'static str) -> Self {
        Self { major, minor, label }
    }
}

// ─────────────────────────── SQL Server ──────────────────────────────────────
// El piso es 2008: es la más vieja cuyos tipos modernos (date, time, datetime2,
// datetimeoffset) ya existen, y todo lo anterior está fuera de soporte.
const SS_2008: Version = Version::new(2008, 0, "2008");
const SS_2012: Version = Version::new(2012, 0, "2012");
const SS_2014: Version = Version::new(2014, 0, "2014");
const SS_2016: Version = Version::new(2016, 0, "2016");
const SS_2017: Version = Version::new(2017, 0, "2017");
const SS_2019: Version = Version::new(2019, 0, "2019");
const SS_2022: Version = Version::new(2022, 0, "2022");
const SS_2025: Version = Version::new(2025, 0, "2025");

// ─────────────────────────── PostgreSQL ──────────────────────────────────────
const PG_96: Version = Version::new(9, 6, "9.6");
const PG_10: Version = Version::new(10, 0, "10");
const PG_12: Version = Version::new(12, 0, "12");
const PG_13: Version = Version::new(13, 0, "13");
const PG_14: Version = Version::new(14, 0, "14");
const PG_15: Version = Version::new(15, 0, "15");
const PG_16: Version = Version::new(16, 0, "16");
const PG_17: Version = Version::new(17, 0, "17");
const PG_18: Version = Version::new(18, 0, "18");

// ────────────────────────── MySQL / MariaDB ──────────────────────────────────
// Las versiones son las de MySQL. MariaDB numera aparte (10.x, 11.x) y para lo
// que hay aquí la equivalencia práctica es: MariaDB 10.2 ≈ MySQL 5.7.
const MY_56: Version = Version::new(5, 6, "5.6");
const MY_57: Version = Version::new(5, 7, "5.7");
const MY_80: Version = Version::new(8, 0, "8.0");
const MY_84: Version = Version::new(8, 4, "8.4");

// ──────────────────────────── SQLite ─────────────────────────────────────────
const LT_3: Version = Version::new(3, 0, "3.0");
const LT_331: Version = Version::new(3, 31, "3.31");
const LT_337: Version = Version::new(3, 37, "3.37");
const LT_345: Version = Version::new(3, 45, "3.45");

/// Qué lleva el tipo entre paréntesis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TypeArgs {
    /// Nada: `int`, `date`, `uniqueidentifier`.
    Plain,
    /// Una longitud: `varchar(50)`, `char(2)`.
    Length {
        /// Lo que se propone al elegir el tipo.
        default: i32,
        /// Lo máximo que acepta el motor.
        max: i32,
        /// Admite la palabra `MAX` en lugar de un número (solo SQL Server).
        supports_max: bool,
        /// Se puede dejar sin paréntesis y el motor pone su propio límite.
        optional: bool,
    },
    /// Un solo número que no es longitud, sino precisión de fracción de segundo
    /// o de coma flotante: `datetime2(3)`, `float(53)`.
    Precision { default: i32, max: i32, optional: bool },
    /// Precisión y escala, las dos cifras separadas por coma: `decimal(10,2)`.
    PrecisionScale { precision: i32, scale: i32, max_precision: i32 },
}

/// Para agrupar la lista en el desplegable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypeCategory {
    Number,
    Text,
    DateTime,
    Binary,
    Boolean,
    Other,
}

/// Un tipo de datos del catálogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataType {
    /// Como se escribe en el DDL.
    pub name: &'static str,
    pub category: TypeCategory,
    pub args: TypeArgs,
    /// Versión del motor desde la que está disponible (ver la nota del módulo).
    pub since: Version,
    /// El motor lo mantiene solo por compatibilidad: no conviene usarlo en algo
    /// nuevo.
    pub deprecated: bool,
    /// Qué usar en su lugar cuando está desaconsejado.
    pub instead: Option<&'static str>,
}

impl DataType {
    fn new(name: &'static str, category: TypeCategory, args: TypeArgs, since: Version) -> Self {
        Self { name, category, args, since, deprecated: false, instead: None }
    }
    /// Lo marca como desaconsejado y dice con qué reemplazarlo.
    fn old(mut self, instead: &'static str) -> Self {
        self.deprecated = true;
        self.instead = Some(instead);
        self
    }
}

// Atajos para que las listas de abajo se lean como una tabla.
fn plain(name: &'static str, c: TypeCategory, since: Version) -> DataType {
    DataType::new(name, c, TypeArgs::Plain, since)
}
fn length(name: &'static str, default: i32, max: i32, since: Version) -> DataType {
    DataType::new(
        name,
        TypeCategory::Text,
        TypeArgs::Length { default, max, supports_max: false, optional: false },
        since,
    )
}
/// Longitud que se puede omitir (el motor pone su límite).
fn length_opt(name: &'static str, default: i32, max: i32, since: Version) -> DataType {
    DataType::new(
        name,
        TypeCategory::Text,
        TypeArgs::Length { default, max, supports_max: false, optional: true },
        since,
    )
}
/// Longitud que además admite `MAX`.
fn length_max(name: &'static str, default: i32, max: i32, since: Version) -> DataType {
    DataType::new(
        name,
        TypeCategory::Text,
        TypeArgs::Length { default, max, supports_max: true, optional: false },
        since,
    )
}
fn bin(name: &'static str, args: TypeArgs, since: Version) -> DataType {
    DataType::new(name, TypeCategory::Binary, args, since)
}
fn prec(name: &'static str, c: TypeCategory, default: i32, max: i32, since: Version) -> DataType {
    DataType::new(name, c, TypeArgs::Precision { default, max, optional: true }, since)
}
fn dec(name: &'static str, precision: i32, scale: i32, max_precision: i32, since: Version) -> DataType {
    DataType::new(name, TypeCategory::Number, TypeArgs::PrecisionScale { precision, scale, max_precision }, since)
}
fn len_args(default: i32, max: i32, supports_max: bool, optional: bool) -> TypeArgs {
    TypeArgs::Length { default, max, supports_max, optional }
}

/// Todos los tipos que el diseñador ofrece para un motor, en el orden en que se
/// muestran.
pub fn data_types(d: Dialect) -> Vec<DataType> {
    use TypeCategory::{Boolean, DateTime, Number, Other, Text};
    match d {
        Dialect::SqlServer => vec![
            // Números
            plain("int", Number, SS_2008),
            plain("bigint", Number, SS_2008),
            plain("smallint", Number, SS_2008),
            plain("tinyint", Number, SS_2008),
            dec("decimal", 18, 0, 38, SS_2008),
            dec("numeric", 18, 0, 38, SS_2008),
            plain("money", Number, SS_2008),
            plain("smallmoney", Number, SS_2008),
            prec("float", Number, 53, 53, SS_2008),
            plain("real", Number, SS_2008),
            // Booleano
            plain("bit", Boolean, SS_2008),
            // Texto
            length_max("varchar", 50, 8000, SS_2008),
            length_max("nvarchar", 50, 4000, SS_2008),
            length("char", 10, 8000, SS_2008),
            length("nchar", 10, 4000, SS_2008),
            plain("text", Text, SS_2008).old("varchar(max)"),
            plain("ntext", Text, SS_2008).old("nvarchar(max)"),
            // Fecha y hora
            plain("date", DateTime, SS_2008),
            prec("time", DateTime, 7, 7, SS_2008),
            prec("datetime2", DateTime, 7, 7, SS_2008),
            prec("datetimeoffset", DateTime, 7, 7, SS_2008),
            plain("datetime", DateTime, SS_2008),
            plain("smalldatetime", DateTime, SS_2008),
            // Binario
            bin("varbinary", len_args(50, 8000, true, false), SS_2008),
            bin("binary", len_args(50, 8000, false, false), SS_2008),
            bin("image", TypeArgs::Plain, SS_2008).old("varbinary(max)"),
            // Otros
            plain("uniqueidentifier", Other, SS_2008),
            plain("xml", Other, SS_2008),
            plain("rowversion", Other, SS_2008),
            plain("hierarchyid", Other, SS_2008),
            plain("geography", Other, SS_2008),
            plain("geometry", Other, SS_2008),
            plain("sql_variant", Other, SS_2008),
            plain("json", Other, SS_2025),
            DataType::new("vector", Other, TypeArgs::Precision { default: 1536, max: 1998, optional: false }, SS_2025),
        ],
        Dialect::Postgres => vec![
            // Números
            plain("integer", Number, PG_96),
            plain("bigint", Number, PG_96),
            plain("smallint", Number, PG_96),
            dec("numeric", 18, 0, 1000, PG_96),
            dec("decimal", 18, 0, 1000, PG_96),
            plain("real", Number, PG_96),
            plain("double precision", Number, PG_96),
            plain("money", Number, PG_96),
            plain("serial", Number, PG_96).old("integer GENERATED BY DEFAULT AS IDENTITY"),
            plain("bigserial", Number, PG_96).old("bigint GENERATED BY DEFAULT AS IDENTITY"),
            plain("smallserial", Number, PG_96).old("smallint GENERATED BY DEFAULT AS IDENTITY"),
            // Booleano
            plain("boolean", Boolean, PG_96),
            // Texto
            plain("text", Text, PG_96),
            length_opt("varchar", 50, 10_485_760, PG_96),
            length_opt("char", 10, 10_485_760, PG_96),
            // Fecha y hora
            plain("date", DateTime, PG_96),
            prec("timestamptz", DateTime, 6, 6, PG_96),
            prec("timestamp", DateTime, 6, 6, PG_96),
            prec("time", DateTime, 6, 6, PG_96),
            prec("timetz", DateTime, 6, 6, PG_96),
            plain("interval", DateTime, PG_96),
            // Binario
            bin("bytea", TypeArgs::Plain, PG_96),
            // Otros
            plain("uuid", Other, PG_96),
            plain("jsonb", Other, PG_96),
            plain("json", Other, PG_96),
            plain("xml", Other, PG_96),
            plain("inet", Other, PG_96),
            plain("cidr", Other, PG_96),
            plain("macaddr", Other, PG_96),
            plain("macaddr8", Other, PG_10),
            DataType::new("bit", Other, len_args(1, 83_886_080, false, true), PG_96),
            DataType::new("varbit", Other, len_args(1, 83_886_080, false, true), PG_96),
            plain("tsvector", Other, PG_96),
        ],
        Dialect::MySql => vec![
            // Números
            plain("int", Number, MY_56),
            plain("bigint", Number, MY_56),
            plain("smallint", Number, MY_56),
            plain("mediumint", Number, MY_56),
            plain("tinyint", Number, MY_56),
            dec("decimal", 10, 0, 65, MY_56),
            dec("numeric", 10, 0, 65, MY_56),
            plain("double", Number, MY_56),
            prec("float", Number, 53, 53, MY_56),
            // Booleano
            plain("boolean", Boolean, MY_56),
            DataType::new("bit", Boolean, len_args(1, 64, false, true), MY_56),
            // Texto. En MySQL varchar EXIGE longitud, a diferencia de PostgreSQL.
            length("varchar", 50, 65_535, MY_56),
            length("char", 10, 255, MY_56),
            plain("text", Text, MY_56),
            plain("tinytext", Text, MY_56),
            plain("mediumtext", Text, MY_56),
            plain("longtext", Text, MY_56),
            // Fecha y hora
            plain("date", DateTime, MY_56),
            prec("datetime", DateTime, 6, 6, MY_56),
            prec("timestamp", DateTime, 6, 6, MY_56),
            prec("time", DateTime, 6, 6, MY_56),
            plain("year", DateTime, MY_56),
            // Binario
            bin("varbinary", len_args(50, 65_535, false, false), MY_56),
            bin("binary", len_args(1, 255, false, false), MY_56),
            bin("blob", TypeArgs::Plain, MY_56),
            bin("tinyblob", TypeArgs::Plain, MY_56),
            bin("mediumblob", TypeArgs::Plain, MY_56),
            bin("longblob", TypeArgs::Plain, MY_56),
            // Otros
            plain("json", Other, MY_57),
            plain("geometry", Other, MY_56),
            plain("point", Other, MY_56),
            plain("linestring", Other, MY_56),
            plain("polygon", Other, MY_56),
        ],
        // SQLite no tiene tipos propiamente: tiene AFINIDADES, y acepta
        // cualquier nombre que se le escriba. Se ofrecen las cinco afinidades
        // primero y después los alias que se usan por costumbre (y que SQLite
        // reduce a una de las cinco).
        Dialect::Sqlite => vec![
            plain("INTEGER", Number, LT_3),
            plain("REAL", Number, LT_3),
            plain("TEXT", Text, LT_3),
            bin("BLOB", TypeArgs::Plain, LT_3),
            plain("NUMERIC", Number, LT_3),
            length_opt("VARCHAR", 50, 1_000_000_000, LT_3),
            dec("DECIMAL", 10, 2, 1000, LT_3),
            plain("BOOLEAN", Boolean, LT_3),
            plain("DATE", DateTime, LT_3),
            plain("DATETIME", DateTime, LT_3),
        ],
    }
}

/// Las versiones del motor entre las que se puede elegir, de la más vieja a la
/// más nueva. La primera es el piso del catálogo.
pub fn engine_versions(d: Dialect) -> Vec<Version> {
    match d {
        Dialect::SqlServer => vec![SS_2008, SS_2012, SS_2014, SS_2016, SS_2017, SS_2019, SS_2022, SS_2025],
        Dialect::Postgres => vec![PG_96, PG_10, PG_12, PG_13, PG_14, PG_15, PG_16, PG_17, PG_18],
        Dialect::MySql => vec![MY_56, MY_57, MY_80, MY_84],
        Dialect::Sqlite => vec![LT_3, LT_331, LT_337, LT_345],
    }
}

/// La versión que el diseñador propone: una que esté en soporte y sea lo bastante
/// común para no obligar a nadie a cambiarla.
pub fn default_version(d: Dialect) -> Version {
    match d {
        Dialect::SqlServer => SS_2019,
        Dialect::Postgres => PG_14,
        Dialect::MySql => MY_80,
        Dialect::Sqlite => LT_337,
    }
}

/// ¿El motor agrupa las tablas en esquemas?
///
/// En MySQL/MariaDB «esquema» y «base de datos» son la misma cosa, así que no hay
/// un nivel intermedio que elegir; en SQLite tampoco (la base es un archivo).
pub fn supports_schemas(d: Dialect) -> bool {
    matches!(d, Dialect::SqlServer | Dialect::Postgres)
}

/// ¿El motor sabe arrastrar columnas en un índice sin indexarlas (`INCLUDE`)?
///
/// SQL Server desde siempre y PostgreSQL desde la 11. En MySQL y SQLite no
/// existe, y escribirlas como columnas de la clave daría OTRO índice, así que
/// el diseñador ni las ofrece.
pub fn supports_index_include(d: Dialect) -> bool {
    matches!(d, Dialect::SqlServer | Dialect::Postgres)
}

/// ¿El motor admite índices con `WHERE` (filtrados o parciales)?
///
/// Los tres menos MySQL, que no tiene nada equivalente.
pub fn supports_index_filter(d: Dialect) -> bool {
    !matches!(d, Dialect::MySql)
}

/// ¿El motor admite ordenar una columna del índice al revés (`DESC`)?
///
/// Los cuatro aceptan la sintaxis. En MySQL antes de la 8.0 se admite pero se
/// IGNORA, así que allí el índice se crea ascendente: es cosa de la versión,
/// no del motor, y por eso aquí dice que sí.
pub fn supports_index_desc(_d: Dialect) -> bool {
    true
}

/// El esquema al que van las tablas si no se dice otra cosa.
pub fn default_schema(d: Dialect) -> &'static str {
    match d {
        Dialect::SqlServer => "dbo",
        Dialect::Postgres => "public",
        Dialect::MySql | Dialect::Sqlite => "",
    }
}

// ───────────────── Valores que pone el motor por su cuenta ──────────────────
//
// Las dos maneras corrientes de dar valor a una clave primaria sin escribirlo:
// un contador que el motor incrementa, o un identificador único que el motor
// genera. Cuál conviene no lo decide este módulo —depende de si el id se genera
// dentro o fuera de la base, de si se fusionan datos de varias— y por eso aquí
// están las dos, y cada motor dice cuál admite y sobre qué tipos.

/// Un valor que el motor pone solo al insertar la fila.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AutoValue {
    /// Un contador que el motor incrementa: `IDENTITY`, `AUTO_INCREMENT`.
    Identity,
    /// Un identificador único que el motor genera.
    Uuid,
}

/// Los tipos del motor a los que se les puede poner un contador.
pub fn identity_types(d: Dialect) -> Vec<&'static str> {
    match d {
        // En SQL Server `decimal` y `numeric` también valen, con escala 0.
        Dialect::SqlServer => vec!["tinyint", "smallint", "int", "bigint", "decimal", "numeric"],
        Dialect::Postgres => vec!["smallint", "integer", "bigint"],
        Dialect::MySql => vec!["tinyint", "smallint", "mediumint", "int", "bigint"],
        // SQLite solo admite AUTOINCREMENT sobre `INTEGER PRIMARY KEY`: ni otro
        // tipo, ni una columna que no sea la clave primaria.
        Dialect::Sqlite => vec!["INTEGER"],
    }
}

/// Los tipos a los que el motor sabe generarles un identificador único.
pub fn uuid_types(d: Dialect) -> Vec<&'static str> {
    match d {
        Dialect::SqlServer => vec!["uniqueidentifier"],
        Dialect::Postgres => vec!["uuid"],
        // MySQL no tiene un tipo uuid: lo corriente es guardarlo en char(36).
        Dialect::MySql => vec!["char"],
        // SQLite no trae generador de uuid, así que no se ofrece: mejor no
        // ofrecerlo que emitir algo que no es un uuid de verdad.
        Dialect::Sqlite => vec![],
    }
}

/// Lo que va pegado al tipo para declarar el contador.
pub fn identity_suffix(d: Dialect) -> &'static str {
    match d {
        Dialect::SqlServer => "IDENTITY(1,1)",
        // `serial` está desaconsejado desde PostgreSQL 10 a favor de esto.
        Dialect::Postgres => "GENERATED BY DEFAULT AS IDENTITY",
        Dialect::MySql => "AUTO_INCREMENT",
        Dialect::Sqlite => "AUTOINCREMENT",
    }
}

/// Cuántas columnas con contador admite una tabla, o `None` si el motor no pone
/// tope.
///
/// Pasarse no es una mala práctica: es una tabla que el motor RECHAZA al
/// crearla, así que quien valide esto tiene que tratarlo como error y no como
/// consejo.
pub fn identity_max_per_table(d: Dialect) -> Option<u32> {
    match d {
        // «Only one identity column can be created per table.»
        Dialect::SqlServer => Some(1),
        // PostgreSQL es el raro de los cuatro: admite varias columnas de
        // identidad en la misma tabla, y por eso aquí no hay tope.
        Dialect::Postgres => None,
        // Error 1075: «there can be only one auto column and it must be defined
        // as a key».
        Dialect::MySql => Some(1),
        // AUTOINCREMENT solo cabe sobre `INTEGER PRIMARY KEY`, que es una sola.
        Dialect::Sqlite => Some(1),
    }
}

/// Si el contador tiene que encabezar un índice de la tabla.
pub fn identity_needs_key(d: Dialect) -> bool {
    // La otra mitad del error 1075 de MySQL. Y en InnoDB no basta con que la
    // columna aparezca en un índice: tiene que ser la PRIMERA de ese índice.
    matches!(d, Dialect::MySql)
}

/// Si el contador tiene que ser la clave primaria entera, él solo.
pub fn identity_requires_sole_pk(d: Dialect) -> bool {
    // SQLite: `INTEGER PRIMARY KEY AUTOINCREMENT` y nada más. Ni dentro de una
    // primaria compuesta, ni sobre una columna que no sea la primaria.
    matches!(d, Dialect::Sqlite)
}

/// La expresión del `DEFAULT` que genera el identificador único, o `None` si el
/// motor no trae ninguna.
pub fn uuid_default(d: Dialect) -> Option<&'static str> {
    match d {
        // NEWSEQUENTIALID y no NEWID a propósito: un GUID al azar como clave
        // agrupada parte las páginas del índice en cada inserción, y esa clave
        // se arrastra además a todos los índices no agrupados.
        Dialect::SqlServer => Some("NEWSEQUENTIALID()"),
        // Incorporado en PostgreSQL 13; antes hacía falta la extensión pgcrypto.
        Dialect::Postgres => Some("gen_random_uuid()"),
        // MySQL exige los paréntesis cuando el DEFAULT es una expresión, y solo
        // los admite desde 8.0.13.
        Dialect::MySql => Some("(UUID())"),
        Dialect::Sqlite => None,
    }
}

/// La expresión del `DEFAULT` que da la fecha y la hora de ahora.
///
/// Los cuatro motores saben hacerlo y cada uno lo escribe a su manera. Está
/// aquí y no en la pantalla porque es un hecho del motor, como el `uuid_default`
/// de arriba: la pantalla pregunta, no decide.
pub fn now_default(d: Dialect) -> &'static str {
    match d {
        // GETDATE y no SYSDATETIME: es la que lleva ahí desde siempre y la que
        // escribe la propia herramienta de Microsoft. SYSDATETIME tiene más
        // precisión, pero cambiarla por su cuenta sería cambiar el tipo del
        // valor por defecto sin que nadie lo haya pedido.
        Dialect::SqlServer => "GETDATE()",
        // `now()` y `CURRENT_TIMESTAMP` son la misma función en PostgreSQL;
        // `now()` es la forma nativa y la que devuelve el catálogo al leer.
        Dialect::Postgres => "now()",
        // MySQL admite `NOW()`, pero en un DEFAULT solo acepta la palabra
        // reservada, y sin paréntesis.
        Dialect::MySql => "CURRENT_TIMESTAMP",
        Dialect::Sqlite => "CURRENT_TIMESTAMP",
    }
}

// ───────────────────────── Tipos entre motores ──────────────────────────────
//
// Comparar dos bases del MISMO motor no pasa por aqui: el tipo se copia tal
// cual, que es lo correcto y lo que se venia haciendo. Esto es para comparar
// motores DISTINTOS, donde copiar el tipo produce un script que se lee bien y
// no corre: `nvarchar(50)` o `uniqueidentifier` no existen en PostgreSQL.
//
// Se traduce por CONCEPTO y no motor a motor. Cuatro motores dan doce
// direcciones y doce tablas que mantener; reduciendo cada tipo a lo que ES
// —un entero de 32 bits, un texto de longitud variable, una marca de tiempo
// con huso— hacen falta dos tablas por motor, una de ida y otra de vuelta, y
// anadir un quinto motor no toca las de los otros cuatro.

/// A lo que se reduce un tipo para poder cambiarlo de motor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Canon {
    Bool,
    Int8,
    Int16,
    Int32,
    Int64,
    Decimal,
    Float32,
    Float64,
    Char,
    VarChar,
    Text,
    Date,
    Time,
    DateTime,
    DateTimeTz,
    Binary,
    VarBinary,
    Blob,
    Uuid,
    Json,
    Xml,
    Money,
}

/// El tipo traducido a otro motor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MappedType {
    /// Como se escribe en el motor destino.
    pub name: String,
    /// Que se pierde o que cambia al traducirlo, si algo. Va al script como
    /// comentario: lo que no se puede expresar se DICE, no se calla.
    pub note: Option<String>,
    /// Si el tipo de origen no se reconocio. Entonces `name` es el original
    /// sin tocar: inventarse una traduccion seria peor que dejarlo y avisar.
    pub unknown: bool,
}

/// Que concepto es este tipo en su motor.
pub fn canon_of(d: Dialect, name: &str) -> Option<Canon> {
    use Canon::*;
    let n = name.trim().to_lowercase();
    // El nombre a secas, sin los argumentos: `varchar(50)` -> `varchar`.
    let base = n.split(['(', ' ']).next().unwrap_or(&n).trim();
    let c = match (d, base) {
        (_, "boolean") | (_, "bool") => Bool,
        (Dialect::SqlServer, "bit") => Bool,
        (Dialect::MySql, "tinyint") if n.starts_with("tinyint(1)") => Bool,

        (Dialect::SqlServer, "tinyint") => Int16, // el de SQL Server es 0..255 sin signo
        (Dialect::MySql, "tinyint") => Int8,
        // El `INTEGER` de SQLite guarda hasta 8 bytes, no 4: leerlo como de 32
        // bits haria que un valor por encima de 2^31 se desbordara al llevarlo
        // a otro motor. Va delante de los arcos genericos de abajo.
        (Dialect::Sqlite, "integer") | (Dialect::Sqlite, "int") => Int64,
        (_, "smallint") | (_, "int2") => Int16,
        (Dialect::MySql, "mediumint") => Int32,
        (_, "int") | (_, "integer") | (_, "int4") => Int32,
        (_, "bigint") | (_, "int8") => Int64,

        (_, "decimal") | (_, "numeric") | (_, "dec") => Decimal,
        (_, "real") if d == Dialect::Postgres => Float32,
        (Dialect::SqlServer, "real") => Float32,
        (Dialect::MySql, "float") => Float32,
        (_, "float") | (_, "double") | (_, "float8") | (_, "double precision") => Float64,
        (Dialect::MySql, "real") => Float64,

        (_, "money") | (_, "smallmoney") => Money,

        (_, "char") | (_, "nchar") | (_, "bpchar") | (_, "character") => Char,
        (_, "varchar") | (_, "nvarchar") | (_, "varchar2") | (_, "character varying") => VarChar,
        (_, "text") | (_, "ntext") | (_, "tinytext") | (_, "mediumtext") | (_, "longtext") | (_, "clob") => Text,

        (_, "date") => Date,
        (_, "time") | (_, "time without time zone") => Time,
        (_, "datetime")
        | (_, "datetime2")
        | (_, "smalldatetime")
        | (_, "timestamp")
        | (_, "timestamp without time zone") => DateTime,
        (_, "datetimeoffset") | (_, "timestamptz") | (_, "timestamp with time zone") => DateTimeTz,

        (_, "binary") => Binary,
        (_, "varbinary") | (_, "bytea") => VarBinary,
        (_, "blob") | (_, "tinyblob") | (_, "mediumblob") | (_, "longblob") | (_, "image") => Blob,

        (_, "uniqueidentifier") | (_, "uuid") => Uuid,
        (_, "json") | (_, "jsonb") => Json,
        (_, "xml") => Xml,
        _ => return None,
    };
    Some(c)
}

/// Los argumentos tal como vienen: `varchar(50)` -> `(50)`, `decimal(18,2)` ->
/// `(18,2)`. Viajan con el tipo porque son parte de el: traducir `varchar(50)`
/// a un `varchar` a secas cambiaria la columna.
fn type_args_of(name: &str) -> Option<String> {
    let abre = name.find('(')?;
    let cierra = name.rfind(')')?;
    if cierra <= abre {
        return None;
    }
    Some(name[abre..=cierra].replace(' ', ""))
}

/// Como se escribe ese concepto en el motor destino, con lo que se pierda.
fn canon_to(d: Dialect, c: Canon, args: Option<&str>) -> (String, Option<String>) {
    use Canon::*;
    use Dialect::*;
    // `con` pega los argumentos cuando el tipo destino los admite.
    let con = |base: &str| match args {
        Some(a) => format!("{base}{a}"),
        None => base.to_string(),
    };
    let nota = |s: &str| Some(s.to_string());
    match (d, c) {
        // ── SQL Server ──
        (SqlServer, Bool) => ("bit".into(), None),
        (SqlServer, Int8) => ("smallint".into(), nota("el `tinyint` de SQL Server es 0..255 sin signo, no -128..127")),
        (SqlServer, Int16) => ("smallint".into(), None),
        (SqlServer, Int32) => ("int".into(), None),
        (SqlServer, Int64) => ("bigint".into(), None),
        (SqlServer, Decimal) => (con("decimal"), None),
        (SqlServer, Float32) => ("real".into(), None),
        (SqlServer, Float64) => ("float".into(), None),
        (SqlServer, Money) => ("money".into(), None),
        (SqlServer, Char) => (con("nchar"), None),
        (SqlServer, VarChar) => (con("nvarchar"), None),
        (SqlServer, Text) => ("nvarchar(max)".into(), None),
        (SqlServer, Date) => ("date".into(), None),
        (SqlServer, Time) => ("time".into(), None),
        (SqlServer, DateTime) => ("datetime2".into(), None),
        (SqlServer, DateTimeTz) => ("datetimeoffset".into(), None),
        (SqlServer, Binary) => (con("binary"), None),
        (SqlServer, VarBinary) => (con("varbinary"), None),
        (SqlServer, Blob) => ("varbinary(max)".into(), None),
        (SqlServer, Uuid) => ("uniqueidentifier".into(), None),
        (SqlServer, Json) => ("nvarchar(max)".into(), nota("SQL Server no tiene tipo JSON: se guarda como texto y se consulta con las funciones JSON_")),
        (SqlServer, Xml) => ("xml".into(), None),

        // ── PostgreSQL ──
        (Postgres, Bool) => ("boolean".into(), None),
        (Postgres, Int8) => ("smallint".into(), nota("PostgreSQL no tiene entero de un byte: el mas pequeno es `smallint`")),
        (Postgres, Int16) => ("smallint".into(), None),
        (Postgres, Int32) => ("integer".into(), None),
        (Postgres, Int64) => ("bigint".into(), None),
        (Postgres, Decimal) => (con("numeric"), None),
        (Postgres, Float32) => ("real".into(), None),
        (Postgres, Float64) => ("double precision".into(), None),
        (Postgres, Money) => ("numeric(19,4)".into(), nota("el tipo `money` de PostgreSQL depende de la configuracion regional del servidor: se traduce a `numeric(19,4)`, que no")),
        (Postgres, Char) => (con("char"), None),
        (Postgres, VarChar) => (con("varchar"), None),
        (Postgres, Text) => ("text".into(), None),
        (Postgres, Date) => ("date".into(), None),
        (Postgres, Time) => ("time".into(), None),
        (Postgres, DateTime) => ("timestamp".into(), None),
        (Postgres, DateTimeTz) => ("timestamptz".into(), None),
        (Postgres, Binary) | (Postgres, VarBinary) | (Postgres, Blob) => ("bytea".into(), nota("PostgreSQL tiene un solo tipo binario y sin longitud: `bytea`")),
        (Postgres, Uuid) => ("uuid".into(), None),
        (Postgres, Json) => ("jsonb".into(), None),
        (Postgres, Xml) => ("xml".into(), None),

        // ── MySQL / MariaDB ──
        (MySql, Bool) => ("tinyint(1)".into(), None),
        (MySql, Int8) => ("tinyint".into(), None),
        (MySql, Int16) => ("smallint".into(), None),
        (MySql, Int32) => ("int".into(), None),
        (MySql, Int64) => ("bigint".into(), None),
        (MySql, Decimal) => (con("decimal"), None),
        (MySql, Float32) => ("float".into(), None),
        (MySql, Float64) => ("double".into(), None),
        (MySql, Money) => ("decimal(19,4)".into(), nota("MySQL no tiene tipo `money`")),
        (MySql, Char) => (con("char"), None),
        (MySql, VarChar) => (con("varchar"), nota("en MySQL un `varchar` necesita longitud y la fila entera cabe en 65.535 bytes: revisa las largas")),
        (MySql, Text) => ("longtext".into(), None),
        (MySql, Date) => ("date".into(), None),
        (MySql, Time) => ("time".into(), None),
        (MySql, DateTime) => ("datetime".into(), None),
        (MySql, DateTimeTz) => ("datetime".into(), nota("MySQL no guarda el huso horario en la columna: el desplazamiento se PIERDE. Guarda en UTC o anade una columna con el huso")),
        (MySql, Binary) => (con("binary"), None),
        (MySql, VarBinary) => (con("varbinary"), None),
        (MySql, Blob) => ("longblob".into(), None),
        (MySql, Uuid) => ("char(36)".into(), nota("MySQL no tiene tipo UUID: `char(36)` es la forma habitual, y ocupa el triple que los 16 bytes de un `binary(16)`")),
        (MySql, Json) => ("json".into(), None),
        (MySql, Xml) => ("longtext".into(), nota("MySQL no tiene tipo XML: se guarda como texto y se consulta con ExtractValue")),

        // ── SQLite ──
        // SQLite no tiene tipos, tiene AFINIDADES: cinco, y la columna acepta
        // cualquier cosa igualmente. Se escribe el nombre que da la afinidad
        // correcta, que es lo unico que el motor mira.
        (Sqlite, Bool) => ("INTEGER".into(), nota("SQLite no tiene booleano: 0 y 1 en un INTEGER")),
        // Un solo entero, de 8 bytes. No se pierde ningun valor al traerlo
        // aqui, pero SI el ANCHO: al volver a otro motor no hay forma de saber
        // si era de 2, 4 u 8 bytes, y sale el mas grande para no desbordar. Un
        // `int` que va a SQLite y vuelve es un `bigint`.
        (Sqlite, Int8) | (Sqlite, Int16) | (Sqlite, Int32) => ("INTEGER".into(), nota("SQLite tiene un solo tipo entero: el ancho original no se conserva y al volver a otro motor sale `bigint`")),
        (Sqlite, Int64) => ("INTEGER".into(), None),
        (Sqlite, Decimal) | (Sqlite, Money) => ("NUMERIC".into(), nota("SQLite no guarda la precision: un NUMERIC puede acabar en coma flotante y perder decimales en dinero")),
        (Sqlite, Float32) | (Sqlite, Float64) => ("REAL".into(), None),
        (Sqlite, Char) | (Sqlite, VarChar) | (Sqlite, Text) => ("TEXT".into(), nota("SQLite no limita la longitud del texto")),
        (Sqlite, Date) | (Sqlite, Time) | (Sqlite, DateTime) | (Sqlite, DateTimeTz) => ("TEXT".into(), nota("SQLite no tiene tipos de fecha: se guardan como texto ISO 8601")),
        (Sqlite, Binary) | (Sqlite, VarBinary) | (Sqlite, Blob) => ("BLOB".into(), None),
        (Sqlite, Uuid) => ("TEXT".into(), nota("SQLite no tiene tipo UUID")),
        (Sqlite, Json) => ("TEXT".into(), nota("SQLite guarda el JSON como texto; las funciones json_ lo leen igual")),
        (Sqlite, Xml) => ("TEXT".into(), nota("SQLite no tiene tipo XML")),
    }
}

/// Los argumentos de un tipo como numeros: `decimal(18,2)` -> `[18, 2]`.
///
/// El `max` de SQL Server y el `-1` que a veces devuelve el catalogo se leen
/// como «sin limite», que es lo que son, y aqui se representa con `i64::MAX`
/// para que comparar anchos no necesite un caso aparte.
fn type_nums(name: &str) -> Vec<i64> {
    let Some(args) = type_args_of(name) else { return Vec::new() };
    args.trim_matches(['(', ')'])
        .split(',')
        .map(|p| {
            let t = p.trim().to_lowercase();
            if t == "max" || t == "-1" {
                i64::MAX
            } else {
                t.parse::<i64>().unwrap_or(-1)
            }
        })
        .collect()
}

/// Lo ancho que es un entero, en bytes, para poder compararlos.
fn int_bytes(c: Canon) -> Option<i64> {
    Some(match c {
        Canon::Int8 => 1,
        Canon::Int16 => 2,
        Canon::Int32 => 4,
        Canon::Int64 => 8,
        _ => return None,
    })
}

/// Si cambiar de `viejo` a `nuevo` NO puede perder nada de lo ya guardado.
///
/// El guardia del script detiene la ejecucion antes de una operacion destructiva
/// si la tabla tiene filas. Hasta ahora consideraba destructivo CUALQUIER cambio
/// de tipo, y eso incluia los que solo ensanchan: pasar de `varchar(400)` a
/// `varchar(800)` no puede truncar nada —lo que cabia en 400 cabe en 800— y SSDT
/// no lo marca, pero Schemir detenia el script y obligaba a desactivar el
/// guardia entero para una columna que no corria ningun riesgo. Desactivarlo
/// entero es justo lo que no se quiere: se apaga para un cambio inofensivo y
/// queda apagado para el peligroso que venga detras.
///
/// Solo dice `true` donde es SEGURO, y ante la duda dice `false`. Un falso
/// «ensancha» deja pasar un truncamiento en silencio, que es el peor resultado
/// posible; un falso «no ensancha» solo molesta con un aviso de mas.
pub fn type_widens(d: Dialect, viejo: &str, nuevo: &str) -> bool {
    if viejo.trim().eq_ignore_ascii_case(nuevo.trim()) {
        return true;
    }
    let (Some(cv), Some(cn)) = (canon_of(d, viejo), canon_of(d, nuevo)) else {
        // Un tipo que no se reconoce no se declara seguro. Puede que lo sea,
        // pero no hay con que saberlo.
        return false;
    };
    let av = type_nums(viejo);
    let an = type_nums(nuevo);
    let ancho = |v: &[i64], i: usize| v.get(i).copied().unwrap_or(-1);

    use Canon::*;
    // Entre enteros, mas bytes nunca pierde: lo que entraba en 2 entra en 8.
    if let (Some(bv), Some(bn)) = (int_bytes(cv), int_bytes(cn)) {
        return bn >= bv;
    }
    match (cv, cn) {
        // El mismo concepto y el mismo ancho ya salio arriba por el nombre; aqui
        // queda el mismo concepto con ancho distinto.
        (Char, Char) | (VarChar, VarChar) | (Binary, Binary) | (VarBinary, VarBinary) => {
            ancho(&an, 0) >= ancho(&av, 0) && ancho(&av, 0) >= 0
        }
        // De longitud fija a variable del mismo ancho o mas: lo que habia cabe.
        // Al reves NO, aunque el ancho de: un `char(10)` rellena con espacios
        // hasta 10 y un `varchar(10)` no, asi que el valor cambia de forma.
        (Char, VarChar) | (Binary, VarBinary) => ancho(&an, 0) >= ancho(&av, 0) && ancho(&av, 0) >= 0,
        // A texto sin limite siempre cabe.
        (Char, Text) | (VarChar, Text) | (Text, Text) => true,
        (Binary, Blob) | (VarBinary, Blob) | (Blob, Blob) => true,
        // De decimal a decimal: hacen falta MAS enteros y MAS decimales. Subir
        // la escala sin subir la precision quita digitos por la izquierda, que
        // es donde estan los que importan.
        (Decimal, Decimal) => {
            let (pv, sv) = (ancho(&av, 0), ancho(&av, 1).max(0));
            let (pn, sn) = (ancho(&an, 0), ancho(&an, 1).max(0));
            pv >= 0 && pn >= pv && sn >= sv && (pn - sn) >= (pv - sv)
        }
        // Un decimal a coma flotante NO: un `decimal(38,10)` no cabe exacto en
        // un `double`, y el valor cambia sin que nadie lo pida.
        (Float32, Float64) => true,
        // Una fecha cabe en una marca de tiempo; al reves se pierde la hora.
        (Date, DateTime) | (Date, DateTimeTz) | (DateTime, DateTimeTz) => true,
        // Un entero a decimal con parte entera suficiente. Se mide en digitos y
        // tirando por lo alto: 8 bytes necesitan 19.
        (_, Decimal) if int_bytes(cv).is_some() => {
            let digitos = match cv {
                Int8 => 3,
                Int16 => 5,
                Int32 => 10,
                _ => 19,
            };
            ancho(&an, 0) - ancho(&an, 1).max(0) >= digitos
        }
        _ => false,
    }
}

/// Traduce un tipo del motor `from` al motor `to`.
///
/// Si los dos motores son el mismo NO se toca nada: comparar una base contra
/// otra del mismo motor es el uso real de hoy y el tipo tiene que salir tal
/// como lo reporto el catalogo, letra por letra. Traducir ahi solo podria
/// estropear lo que ya funciona.
pub fn map_type(from: Dialect, to: Dialect, name: &str) -> MappedType {
    if from == to {
        return MappedType { name: name.to_string(), note: None, unknown: false };
    }
    match canon_of(from, name) {
        None => MappedType {
            name: name.to_string(),
            note: Some(format!(
                "`{name}` no se reconocio como tipo de {}: va tal cual y puede que el motor destino no lo admita",
                from.label()
            )),
            unknown: true,
        },
        Some(c) => {
            let (n, nota) = canon_to(to, c, type_args_of(name).as_deref());
            MappedType { name: n, note: nota, unknown: false }
        }
    }
}

/// Busca un tipo por nombre, sin distinguir mayúsculas.
pub fn find_type(d: Dialect, name: &str) -> Option<DataType> {
    let n = name.trim().to_lowercase();
    data_types(d).into_iter().find(|t| t.name.to_lowercase() == n)
}

/// Compone el tipo tal como va en el DDL. Los argumentos van como texto para que
/// el `MAX` de SQL Server pase igual que un número.
pub fn format_type(name: &str, a: Option<&str>, b: Option<&str>) -> String {
    let a = a.map(str::trim).filter(|s| !s.is_empty());
    let b = b.map(str::trim).filter(|s| !s.is_empty());
    match (a, b) {
        (Some(x), Some(y)) => format!("{name}({x},{y})"),
        (Some(x), None) => format!("{name}({x})"),
        _ => name.to_string(),
    }
}

/// La versión MÍNIMA del motor que exige un modelo, mirando los tipos que usa.
///
/// Es la más nueva de las versiones en que apareció cada tipo, con el piso del
/// catálogo como respuesta cuando ninguno exige nada en particular. Los nombres
/// que no están en el catálogo (escritos a mano) no cuentan: de esos no se sabe.
pub fn required_version(d: Dialect, type_names: &[String]) -> Version {
    let catalog = data_types(d);
    let floor = engine_versions(d)[0];
    type_names
        .iter()
        .filter_map(|n| {
            let base = n.split('(').next().unwrap_or(n).trim().to_lowercase();
            catalog.iter().find(|t| t.name.to_lowercase() == base).map(|t| t.since)
        })
        .max()
        .unwrap_or(floor)
}

#[cfg(test)]
mod tests {
    use crate::types::type_widens;

    #[test]
    fn ensanchar_un_texto_no_pierde_nada() {
        let ss = |a: &str, b: &str| type_widens(Dialect::SqlServer, a, b);
        assert!(ss("varchar(400)", "varchar(800)"));
        assert!(ss("nvarchar(50)", "nvarchar(max)"));
        assert!(ss("varchar(50)", "text"));
        assert!(ss("char(10)", "varchar(10)"));
        assert!(ss("char(10)", "varchar(20)"));
        // El mismo tipo escrito igual: nada que hacer.
        assert!(ss("varchar(50)", "varchar(50)"));
        assert!(ss("VARCHAR(50)", "varchar(50)"));
    }

    #[test]
    fn estrechar_un_texto_si_puede_truncar() {
        let ss = |a: &str, b: &str| type_widens(Dialect::SqlServer, a, b);
        assert!(!ss("varchar(800)", "varchar(400)"));
        assert!(!ss("nvarchar(max)", "nvarchar(50)"));
        assert!(!ss("text", "varchar(50)"));
        // De variable a fija NO, aunque el ancho de: un `char(10)` rellena con
        // espacios hasta 10 y un `varchar(10)` no, asi que el valor cambia.
        assert!(!ss("varchar(10)", "char(10)"));
    }

    #[test]
    fn un_entero_mas_grande_cabe_siempre() {
        let ss = |a: &str, b: &str| type_widens(Dialect::SqlServer, a, b);
        assert!(ss("smallint", "int"));
        assert!(ss("int", "bigint"));
        assert!(ss("tinyint", "bigint"));
        assert!(!ss("bigint", "int"));
        assert!(!ss("int", "smallint"));
    }

    #[test]
    fn en_un_decimal_hacen_falta_mas_enteros_y_mas_decimales() {
        let ss = |a: &str, b: &str| type_widens(Dialect::SqlServer, a, b);
        assert!(ss("decimal(10,2)", "decimal(18,2)"));
        assert!(ss("decimal(10,2)", "decimal(18,4)"));
        // Subir la escala sin subir la precision quita digitos por la IZQUIERDA,
        // que es donde estan los que importan: 99999999.99 no cabe en (10,4).
        assert!(!ss("decimal(10,2)", "decimal(10,4)"));
        assert!(!ss("decimal(18,2)", "decimal(10,2)"));
        assert!(!ss("decimal(10,4)", "decimal(10,2)"));
    }

    #[test]
    fn un_decimal_a_coma_flotante_no_es_ensanchar() {
        // Un `decimal(38,10)` no cabe exacto en un `float`, y el valor cambiaria
        // sin que nadie lo pida.
        assert!(!type_widens(Dialect::SqlServer, "decimal(38,10)", "float"));
        assert!(!type_widens(Dialect::SqlServer, "decimal(10,2)", "real"));
        // Entre flotantes si.
        assert!(type_widens(Dialect::SqlServer, "real", "float"));
        assert!(!type_widens(Dialect::SqlServer, "float", "real"));
    }

    #[test]
    fn una_fecha_cabe_en_una_marca_de_tiempo_y_no_al_reves() {
        let ss = |a: &str, b: &str| type_widens(Dialect::SqlServer, a, b);
        assert!(ss("date", "datetime2"));
        assert!(ss("datetime2", "datetimeoffset"));
        assert!(!ss("datetime2", "date"));
        assert!(!ss("datetimeoffset", "datetime2"));
    }

    #[test]
    fn ante_la_duda_dice_que_no() {
        // Un falso «ensancha» deja pasar un truncamiento en silencio, que es el
        // peor resultado posible.
        assert!(!type_widens(Dialect::SqlServer, "hierarchyid", "nvarchar(100)"));
        assert!(!type_widens(Dialect::SqlServer, "nvarchar(100)", "hierarchyid"));
        assert!(!type_widens(Dialect::SqlServer, "uniqueidentifier", "nvarchar(36)"));
        assert!(!type_widens(Dialect::SqlServer, "int", "nvarchar(50)"));
        assert!(!type_widens(Dialect::SqlServer, "nvarchar(50)", "int"));
    }

    use crate::types::{canon_of, map_type, Canon};

    #[test]
    fn el_mismo_motor_no_se_toca() {
        // Lo mas importante de todo esto: el uso real de hoy no cambia. El tipo
        // sale letra por letra como lo reporto el catalogo.
        for d in [Dialect::SqlServer, Dialect::Postgres, Dialect::MySql, Dialect::Sqlite] {
            let m = map_type(d, d, "nvarchar(50)");
            assert_eq!(m.name, "nvarchar(50)");
            assert!(m.note.is_none());
            assert!(!m.unknown);
        }
    }

    #[test]
    fn los_tipos_de_sql_server_se_escriben_como_los_quiere_postgres() {
        let m = |t: &str| map_type(Dialect::SqlServer, Dialect::Postgres, t).name;
        assert_eq!(m("nvarchar(50)"), "varchar(50)");
        assert_eq!(m("nvarchar(max)"), "varchar(max)");
        assert_eq!(m("uniqueidentifier"), "uuid");
        assert_eq!(m("bit"), "boolean");
        assert_eq!(m("datetime2"), "timestamp");
        assert_eq!(m("datetimeoffset"), "timestamptz");
        assert_eq!(m("int"), "integer");
        assert_eq!(m("decimal(18,2)"), "numeric(18,2)");
        assert_eq!(m("varbinary(max)"), "bytea");
    }

    #[test]
    fn los_argumentos_viajan_con_el_tipo() {
        // Traducir `varchar(50)` a un `varchar` a secas cambiaria la columna.
        assert_eq!(map_type(Dialect::Postgres, Dialect::SqlServer, "varchar(80)").name, "nvarchar(80)");
        assert_eq!(map_type(Dialect::Postgres, Dialect::MySql, "numeric(12, 4)").name, "decimal(12,4)");
        assert_eq!(map_type(Dialect::MySql, Dialect::Postgres, "char(2)").name, "char(2)");
    }

    #[test]
    fn lo_que_se_pierde_se_dice() {
        // Un `datetimeoffset` en MySQL pierde el huso. Callarlo seria dar por
        // bueno un script que guarda otra hora.
        let m = map_type(Dialect::SqlServer, Dialect::MySql, "datetimeoffset");
        assert_eq!(m.name, "datetime");
        assert!(m.note.as_deref().unwrap_or("").contains("PIERDE"), "{m:?}");

        let u = map_type(Dialect::Postgres, Dialect::MySql, "uuid");
        assert_eq!(u.name, "char(36)");
        assert!(u.note.is_some());

        // Y lo que no se pierde, no se comenta: un script lleno de avisos de
        // nada es un script que nadie lee.
        assert!(map_type(Dialect::SqlServer, Dialect::Postgres, "int").note.is_none());
    }

    #[test]
    fn un_tipo_desconocido_va_tal_cual_y_lo_dice() {
        // Inventarse una traduccion seria peor que dejarlo: el usuario puede
        // mirar un tipo que no entendimos, pero no uno que cambiamos mal.
        let m = map_type(Dialect::SqlServer, Dialect::Postgres, "hierarchyid");
        assert_eq!(m.name, "hierarchyid");
        assert!(m.unknown);
        assert!(m.note.is_some());
    }

    #[test]
    fn sqlite_reduce_todo_a_sus_cinco_afinidades() {
        let m = |t: &str| map_type(Dialect::SqlServer, Dialect::Sqlite, t).name;
        assert_eq!(m("nvarchar(50)"), "TEXT");
        assert_eq!(m("int"), "INTEGER");
        assert_eq!(m("bigint"), "INTEGER");
        assert_eq!(m("float"), "REAL");
        assert_eq!(m("varbinary(max)"), "BLOB");
        assert_eq!(m("datetime2"), "TEXT");
        assert_eq!(m("decimal(18,2)"), "NUMERIC");
    }

    #[test]
    fn el_tinyint_de_cada_motor_no_es_el_mismo() {
        // El de SQL Server es 0..255 sin signo; el de MySQL es -128..127. No
        // son el mismo concepto y traducirlos cruzados perderia valores.
        assert_eq!(canon_of(Dialect::SqlServer, "tinyint"), Some(Canon::Int16));
        assert_eq!(canon_of(Dialect::MySql, "tinyint"), Some(Canon::Int8));
        // Y `tinyint(1)` de MySQL es como se escribe un booleano.
        assert_eq!(canon_of(Dialect::MySql, "tinyint(1)"), Some(Canon::Bool));
    }

    /// La nota NO es decoracion: marca exactamente donde el viaje de vuelta ya
    /// no recupera el tipo.
    ///
    /// Sin nota, el concepto tiene que aguantar ir y volver —no el nombre,
    /// que `nvarchar` y `varchar` no son la misma palabra, pero si lo que la
    /// columna ES—. Con nota, se admite que no vuelva: un `uniqueidentifier`
    /// que pasa por MySQL se convierte en `char(36)` y al volver es texto,
    /// porque alli dejo de haber un UUID. Esa perdida es la que la nota avisa,
    /// y por eso no puede faltar donde ocurre.
    #[test]
    fn sin_nota_el_tipo_aguanta_la_ida_y_la_vuelta() {
        let motores = [Dialect::SqlServer, Dialect::Postgres, Dialect::MySql, Dialect::Sqlite];
        let tipos = ["int", "bigint", "smallint", "date", "boolean", "uuid", "varchar(50)", "decimal(18,2)", "json"];
        let mut con_nota = 0;
        for a in motores {
            for b in motores {
                for t in tipos {
                    if a == b || canon_of(a, t).is_none() {
                        continue;
                    }
                    let ida = map_type(a, b, t);
                    assert!(!ida.unknown, "{a:?}->{b:?} {t}: {ida:?}");
                    let vuelta = map_type(b, a, &ida.name);
                    assert!(!vuelta.unknown, "{a:?}->{b:?}->{a:?} {t}: {vuelta:?}");
                    // Cualquiera de las dos piernas puede ser la que pierde, y
                    // a veces es la de VUELTA: un `json` hacia PostgreSQL gana
                    // —se vuelve `jsonb` de verdad— y lo pierde al regresar a
                    // un motor que no lo tiene. Avisa esa.
                    if ida.note.is_some() || vuelta.note.is_some() {
                        con_nota += 1;
                        continue;
                    }
                    assert_eq!(
                        canon_of(a, t),
                        canon_of(a, &vuelta.name),
                        "{a:?}->{b:?} {t}: volvio como «{}» SIN avisar de la perdida",
                        vuelta.name
                    );
                }
            }
        }
        // Y que de verdad hubo casos con nota: si no, la prueba se estaria
        // saltando lo unico que comprueba.
        assert!(con_nota > 0, "ningun caso con nota: la prueba no mira nada");
    }

    use super::*;

    const MOTORES: [Dialect; 4] = [Dialect::SqlServer, Dialect::Postgres, Dialect::MySql, Dialect::Sqlite];

    #[test]
    fn cada_motor_trae_sus_tipos_y_ninguno_repetido() {
        for d in MOTORES {
            let ts = data_types(d);
            assert!(ts.len() >= 10, "{d:?} trae muy pocos tipos");
            let mut nombres: Vec<String> = ts.iter().map(|t| t.name.to_lowercase()).collect();
            nombres.sort();
            let antes = nombres.len();
            nombres.dedup();
            assert_eq!(antes, nombres.len(), "{d:?} tiene tipos repetidos");
        }
    }

    #[test]
    fn los_tipos_llevan_los_argumentos_que_les_toca() {
        // varchar pide longitud; int no pide nada; decimal pide las dos cifras.
        let v = find_type(Dialect::SqlServer, "varchar").unwrap();
        assert!(matches!(v.args, TypeArgs::Length { supports_max: true, .. }));
        let i = find_type(Dialect::SqlServer, "int").unwrap();
        assert_eq!(i.args, TypeArgs::Plain);
        let d = find_type(Dialect::SqlServer, "decimal").unwrap();
        assert!(matches!(d.args, TypeArgs::PrecisionScale { precision: 18, scale: 0, .. }));
    }

    #[test]
    fn solo_sql_server_admite_max() {
        // El `varchar(max)` es de SQL Server. En PostgreSQL el varchar sin
        // longitud es ilimitado, y en MySQL la longitud es obligatoria.
        let ss = find_type(Dialect::SqlServer, "varchar").unwrap();
        assert!(matches!(ss.args, TypeArgs::Length { supports_max: true, optional: false, .. }));
        let pg = find_type(Dialect::Postgres, "varchar").unwrap();
        assert!(matches!(pg.args, TypeArgs::Length { supports_max: false, optional: true, .. }));
        let my = find_type(Dialect::MySql, "varchar").unwrap();
        assert!(matches!(my.args, TypeArgs::Length { supports_max: false, optional: false, .. }));
    }

    #[test]
    fn cada_motor_tiene_lo_suyo_y_no_lo_ajeno() {
        assert!(find_type(Dialect::SqlServer, "nvarchar").is_some());
        assert!(find_type(Dialect::Postgres, "nvarchar").is_none());
        assert!(find_type(Dialect::Postgres, "jsonb").is_some());
        assert!(find_type(Dialect::SqlServer, "jsonb").is_none());
        assert!(find_type(Dialect::MySql, "longtext").is_some());
        assert!(find_type(Dialect::SqlServer, "longtext").is_none());
    }

    #[test]
    fn version_minima_sale_del_tipo_mas_nuevo() {
        let d = Dialect::SqlServer;
        // Tipos de siempre: el piso del catálogo.
        let viejos = vec!["int".to_string(), "varchar(50)".to_string()];
        assert_eq!(required_version(d, &viejos).label, "2008");
        // El json de SQL Server es de 2025 y manda sobre el resto.
        let con_json = vec!["int".to_string(), "json".to_string()];
        assert_eq!(required_version(d, &con_json).label, "2025");
        // En MySQL el json es de 5.7.
        let my = vec!["int".to_string(), "json".to_string()];
        assert_eq!(required_version(Dialect::MySql, &my).label, "5.7");
    }

    #[test]
    fn version_minima_ignora_lo_que_no_conoce() {
        // Un tipo escrito a mano no sube ni baja la exigencia: no se sabe de él.
        let names = vec!["int".to_string(), "mi_tipo_raro".to_string()];
        assert_eq!(required_version(Dialect::SqlServer, &names).label, "2008");
    }

    #[test]
    fn el_tipo_se_compone_con_sus_argumentos() {
        assert_eq!(format_type("int", None, None), "int");
        assert_eq!(format_type("varchar", Some("50"), None), "varchar(50)");
        assert_eq!(format_type("varchar", Some("max"), None), "varchar(max)");
        assert_eq!(format_type("decimal", Some("10"), Some("2")), "decimal(10,2)");
        // Vacíos: como si no estuvieran.
        assert_eq!(format_type("int", Some(""), Some("")), "int");
        assert_eq!(format_type("varchar", Some(" 50 "), Some("")), "varchar(50)");
    }

    #[test]
    fn los_esquemas_son_de_sql_server_y_postgres() {
        assert!(supports_schemas(Dialect::SqlServer));
        assert!(supports_schemas(Dialect::Postgres));
        // En MySQL el esquema ES la base; en SQLite no hay.
        assert!(!supports_schemas(Dialect::MySql));
        assert!(!supports_schemas(Dialect::Sqlite));
        assert_eq!(default_schema(Dialect::SqlServer), "dbo");
        assert_eq!(default_schema(Dialect::Postgres), "public");
        assert_eq!(default_schema(Dialect::MySql), "");
    }

    #[test]
    fn la_version_por_defecto_es_una_de_las_ofrecidas() {
        for d in MOTORES {
            let vs = engine_versions(d);
            assert!(vs.contains(&default_version(d)), "{d:?}");
            // Y la lista va de la más vieja a la más nueva.
            let mut ordenadas = vs.clone();
            ordenadas.sort();
            assert_eq!(vs, ordenadas, "{d:?} no está ordenada");
        }
    }

    #[test]
    fn ningun_tipo_exige_una_version_que_no_se_puede_elegir() {
        // Si un tipo dijera «desde la 2030», el aviso de versión no tendría
        // forma de dejar de saltar: no habría versión que lo satisfaga.
        for d in MOTORES {
            let ultima = *engine_versions(d).last().unwrap();
            for t in data_types(d) {
                assert!(t.since <= ultima, "{d:?}: {} exige {}", t.name, t.since.label);
            }
        }
    }

    /// El diseñador lee este JSON campo por campo (`args.kind`, `since.label`,
    /// `category`), así que renombrar algo aquí rompe la interfaz sin que el
    /// compilador diga nada. Esta prueba es ese contrato.
    #[test]
    fn el_json_del_catalogo_trae_los_nombres_que_espera_la_interfaz() {
        let j = |d, n| serde_json::to_value(find_type(d, n).unwrap()).unwrap();

        let v = j(Dialect::SqlServer, "varchar");
        assert_eq!(v["name"], "varchar");
        assert_eq!(v["category"], "text");
        assert_eq!(v["args"]["kind"], "length");
        assert_eq!(v["args"]["default"], 50);
        assert_eq!(v["args"]["max"], 8000);
        assert_eq!(v["args"]["supports_max"], true);
        assert_eq!(v["args"]["optional"], false);
        assert_eq!(v["since"]["label"], "2008");
        assert_eq!(v["since"]["major"], 2008);
        assert_eq!(v["deprecated"], false);

        let d = j(Dialect::SqlServer, "decimal");
        assert_eq!(d["args"]["kind"], "precision_scale");
        assert_eq!(d["args"]["precision"], 18);
        assert_eq!(d["args"]["scale"], 0);
        assert_eq!(d["args"]["max_precision"], 38);

        assert_eq!(j(Dialect::SqlServer, "int")["args"]["kind"], "plain");

        let dt = j(Dialect::SqlServer, "datetime2");
        assert_eq!(dt["args"]["kind"], "precision");
        assert_eq!(dt["args"]["optional"], true);
        assert_eq!(dt["category"], "date_time");

        let txt = j(Dialect::SqlServer, "text");
        assert_eq!(txt["deprecated"], true);
        assert_eq!(txt["instead"], "varchar(max)");

        // Y el dialecto viaja con el nombre que usan los desplegables.
        assert_eq!(serde_json::to_value(Dialect::SqlServer).unwrap(), "sqlserver");
        assert_eq!(serde_json::to_value(Dialect::MySql).unwrap(), "mysql");
        assert_eq!(serde_json::to_value(Dialect::Postgres).unwrap(), "postgres");
        assert_eq!(serde_json::to_value(Dialect::Sqlite).unwrap(), "sqlite");
    }

    /// Si un nombre de aquí estuviera mal escrito, el diseñador nunca ofrecería
    /// el contador para ese tipo y nadie se enteraría.
    #[test]
    fn los_tipos_que_se_autogeneran_existen_en_su_motor() {
        for d in MOTORES {
            for n in identity_types(d) {
                assert!(find_type(d, n).is_some(), "{d:?}: contador sobre {n}, que no está en el catálogo");
            }
            for n in uuid_types(d) {
                assert!(find_type(d, n).is_some(), "{d:?}: uuid sobre {n}, que no está en el catálogo");
            }
        }
    }

    #[test]
    fn cada_motor_autogenera_a_su_manera() {
        assert_eq!(identity_suffix(Dialect::SqlServer), "IDENTITY(1,1)");
        assert_eq!(identity_suffix(Dialect::MySql), "AUTO_INCREMENT");
        assert_eq!(identity_suffix(Dialect::Postgres), "GENERATED BY DEFAULT AS IDENTITY");
        assert_eq!(identity_suffix(Dialect::Sqlite), "AUTOINCREMENT");

        assert_eq!(uuid_default(Dialect::SqlServer), Some("NEWSEQUENTIALID()"));
        assert_eq!(uuid_default(Dialect::Postgres), Some("gen_random_uuid()"));
        // SQLite no trae generador de uuid y no se inventa ninguno.
        assert_eq!(uuid_default(Dialect::Sqlite), None);
    }

    #[test]
    fn cada_motor_escribe_ahora_a_su_manera() {
        assert_eq!(now_default(Dialect::SqlServer), "GETDATE()");
        assert_eq!(now_default(Dialect::Postgres), "now()");
        // Sin paréntesis: en un DEFAULT, MySQL solo acepta la palabra reservada.
        assert_eq!(now_default(Dialect::MySql), "CURRENT_TIMESTAMP");
        assert_eq!(now_default(Dialect::Sqlite), "CURRENT_TIMESTAMP");
        assert!(uuid_types(Dialect::Sqlite).is_empty());
    }

    #[test]
    fn el_contador_va_sobre_enteros_y_no_sobre_texto() {
        for d in MOTORES {
            for n in identity_types(d) {
                let ty = find_type(d, n).unwrap();
                assert!(
                    matches!(ty.category, TypeCategory::Number),
                    "{d:?}: {n} no es un número y no debería admitir contador"
                );
            }
        }
        // Y el de SQLite es solo el INTEGER, porque AUTOINCREMENT no vale sobre
        // ningún otro tipo ni fuera de la clave primaria.
        assert_eq!(identity_types(Dialect::Sqlite), vec!["INTEGER"]);
    }

    #[test]
    fn el_contador_dice_cuantos_caben_y_donde() {
        // PostgreSQL es el único de los cuatro que admite varias columnas de
        // identidad en la misma tabla; los otros tres aceptan una.
        assert_eq!(identity_max_per_table(Dialect::Postgres), None);
        for d in [Dialect::SqlServer, Dialect::MySql, Dialect::Sqlite] {
            assert_eq!(identity_max_per_table(d), Some(1));
        }
        // Dónde tiene que ir el contador: encabezando un índice en MySQL
        // (error 1075) y siendo la primaria entera en SQLite.
        assert!(identity_needs_key(Dialect::MySql));
        assert!(identity_requires_sole_pk(Dialect::Sqlite));

        for d in [Dialect::SqlServer, Dialect::Postgres, Dialect::MySql, Dialect::Sqlite] {
            // Un motor que no admitiera contadores no tendría dónde ponerlos.
            assert!(!identity_types(d).is_empty(), "{d:?} se quedó sin tipos con contador");
            // Y si el motor manda DÓNDE va, manda también CUÁNTOS caben: no hay
            // motor que coloque el contador y a la vez admita infinitos.
            if identity_needs_key(d) || identity_requires_sole_pk(d) {
                assert!(identity_max_per_table(d).is_some(), "{d:?} coloca el contador pero no lo cuenta");
            }
        }
    }

    #[test]
    fn lo_desaconsejado_dice_con_que_reemplazarlo() {
        for d in MOTORES {
            for t in data_types(d) {
                assert_eq!(t.deprecated, t.instead.is_some(), "{d:?}: {}", t.name);
            }
        }
        assert_eq!(find_type(Dialect::SqlServer, "text").unwrap().instead, Some("varchar(max)"));
    }
}
