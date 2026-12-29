# Schemir

> Cross-platform **database schema & data** comparator — multi-engine and open source.
> A free alternative to **SSDT Schema Compare**, built with **Rust + Tauri**.

[![CI](https://github.com/marlontaro/Schemir/actions/workflows/ci.yml/badge.svg)](https://github.com/marlontaro/Schemir/actions/workflows/ci.yml)
[![Latest version](https://img.shields.io/github/v/release/marlontaro/Schemir?label=version&color=blue)](https://github.com/marlontaro/Schemir/releases/latest)
![License](https://img.shields.io/badge/License-MIT-green.svg)
![Rust](https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri_2-24C8DB?logo=tauri&logoColor=white)
![Platforms](https://img.shields.io/badge/macOS_·_Windows_·_Linux-informational)

**Schemir** connects to two databases (A = source, B = target), compares their **objects**
(structure) and their **data**, and shows you what is extra, missing or different between A
and B. It generates the **sync script** to make B match A, draws an interactive
**entity-relationship diagram**, and includes a **designer** to build models and export them
to SQL and Prisma.

The name is **Schema + Mirror** — read two schemas, make one mirror the other.

---

## 📥 Download

Grab the installer for your OS from the [**latest release**](https://github.com/marlontaro/Schemir/releases/latest):

| OS | Files |
|---|---|
| 🍎 **macOS** (Apple Silicon) | `.dmg` |
| 🪟 **Windows** | `.msi` · `.exe` |
| 🐧 **Linux** | `.AppImage` · `.deb` · `.rpm` |

> The macOS build is currently unsigned — right-click → **Open** the first time.

---

## 📸 Screenshots

**Object comparison** — summary by status and per-object detail:

![Object comparison](docs/img/comparacion.png)

**Difference diagram** — colour-coded by status, interactive (zoom, pan, drag, fullscreen):

![ER difference diagram](docs/img/diagrama.png)

**ER designer** — build a model and export it to SQL / Prisma:

![ER diagram designer](docs/img/disenador.png)

> The two comparison shots are a **real** comparison: the schemas and the counts come from
> running Schemir's own readers, differ and script generator over two real SQLite databases.
> `scripts/capturas.py` and `src-tauri/examples/captura_comparacion.rs` rebuild all three from
> scratch, which is the point — the previous set went stale enough to still show the project's
> **former name**, because redoing them was manual work that was written down nowhere.

---

## ✨ Features

**Compare**
- 🔌 **Four engines:** SQL Server, PostgreSQL, MySQL / MariaDB and SQLite.
- 🔁 **Dependent modules are refreshed** (SQL Server). SQL Server resolves view and
  routine references lazily and caches their metadata, so reshaping a table leaves every view
  and procedure built on it announcing the old columns. Schemir reads the real dependency
  graph from `sys.sql_expression_dependencies` and emits `EXECUTE sp_refreshsqlmodule` for
  everything that depends on a reshaped table, directly or through other modules, in
  dependency order — skipping whatever the script already re-creates.
- 🏷️ **Constraints the engine named itself are matched by shape, not by name.** SQL Server
  bautizes an unnamed `UNIQUE`, `CHECK` or `FOREIGN KEY` with a per-database suffix
  (`UQ__Product__F25D9D35E79EE34A`), so two databases built from the same script would
  otherwise show differences that do not exist. Names a person chose are still compared as
  names: renaming your own index *is* a change.
- 🗂️ **Connect first, then pick the database.** **Test connection** reaches the *server*,
  not a database, and brings back the list of the ones your login can actually open
  (filtered by `HAS_DBACCESS` on SQL Server, `has_database_privilege` on PostgreSQL); the
  field turns into a real dropdown. Where the login cannot enumerate them, it falls back to a
  plain text box so you are never stuck.
- 🔌 **Connects to SQL Server the way SSMS does.** On Windows, Schemir goes through the
  Microsoft ODBC driver, which speaks **shared memory, named pipes *and* TCP** and resolves
  Windows authentication itself. Type the server name, leave the port alone, and it works
  against a local instance **even when TCP/IP is disabled** — which is how many local
  installs ship. No port to open, no server to reconfigure. Where no ODBC driver is
  installed, and on macOS and Linux, it falls back to a pure-Rust TCP driver; `Test
  connection` says which of the two it used.
- 🔐 **Windows authentication** on SQL Server, the way SSDT connects by default:
  Schemir enters as the Windows user of the current session, so there is no password to type
  and none to store.
- 🧱 **Every object:** tables and columns (type, nullability, *default*), views, procedures,
  functions, **primary & foreign keys, indexes, CHECK constraints and triggers**.
- 🎛️ **Comparison options** (SSDT-style): ignore case, whitespace, comments and column
  defaults; and choose **which object types** to compare.
- 📑 **The list is grouped by object type and folds.** A real comparison is not twelve
  rows, it is six hundred, and the first version spent **676 of the 1031 pixels of height**
  on summary cards, a phase strip and tabs before the first line of the list. The cards said
  exactly what the four filter chips said, so the count moved **into the chip** — said once,
  and clickable. Each type is a group you can fold, the two bars stay put as you scroll, and
  their height is **measured** rather than hard-coded, because the header changes height with
  the language and with the window width and a fixed offset would leave a gap through which
  the rows show.
- ⏱️ **The compare button counts the seconds.** Reading two real catalogs takes about half
  a minute, and a button that greys out and does not move reads as «it has hung». What
  disproves a hang is not a spinner — a CSS animation keeps spinning even if the program
  died — but **a number going up**.
- 🗂️ **Multi-schema:** reads and compares every schema (`dbo`, `public`, whatever you have).
  In MySQL / MariaDB the schema *is* the database, so that is what gets compared.
- 📊 **Row-data comparison on all four engines:** matches by primary key and reports rows
  only in A / only in B / different, with their DML (`INSERT` / `UPDATE` / `DELETE`). The
  conversion to text is done by the **server**, not by the reader: each driver decodes a
  different set of types and none covers them all, so asking for the value already as text
  means the reader needs to know none of them and two different readers return the same thing
  for the same row.
- 🔁 **Row data across *different* engines.** Each engine writes the same value its own way
  —a boolean is `t` in PostgreSQL and `1` in the other three, a `decimal(18,2)` comes out
  `1.50` in some and `1.5` in others— so this used to be refused outright: every row would
  have come back different, which is worse than not comparing, because it looks like an
  answer. Values are now normalized by kind before comparing, the **key** included — a row
  whose key was spelled differently would not pair up and the script would insert it again.
  **Text is left alone:** a trailing space in a `varchar` is data, not decoration, and
  trimming it would say two *different* rows are the same, which is the serious error here;
  the other one only costs a needless `UPDATE`. A number is cleaned up **as text**, never by
  going through floating point: a `decimal(38,10)` does not fit exactly in a `double`, and two
  values the engine distinguishes would end up the same.

**Synchronize**
- 📝 **Sync script** (`CREATE` / `ALTER` / `DROP`), dialect-aware, with **selective sync**:
  check/uncheck which objects go in. Copy or save as `.sql`.
- 🛡️ **Block on possible data loss** (on by default, as in SSDT): before dropping a column or
  a table, or changing a column's type, the script carries a guard that stops it if the
  affected table has rows. Each engine in its own way — `RAISERROR` in SQL Server,
  `RAISE EXCEPTION` in PostgreSQL, a violated CHECK in SQLite and a violated NOT NULL in
  MySQL / MariaDB. It now tells **widening** from **narrowing**: going from `varchar(400)` to
  `varchar(800)` cannot lose anything and no longer stops the script. It only says `true` where
  it is **safe**, and says `false` whenever in doubt — a wrong «widens» lets a truncation
  through in silence, which is the worst possible outcome. So `varchar(10)` → `char(10)` is
  *not* a widening (char pads with spaces), nor is `decimal(10,2)` → `decimal(10,4)`, which
  takes away a left-hand digit.
- 🔐 **The server's certificate is validated** — by default, and on a connection saved before
  this existed too. Encryption protects you from whoever **listens**, but not from whoever
  **answers** in the server's place, and validating is the only thing that tells those two
  apart. Trusting any certificate is now a box you tick on purpose, which does make a
  self-signed server fail — normal on a freshly installed SQL Server. That is annoying and it
  is correct: a connection that fails and **says why** is fixed by ticking a box, while one
  that trusts anything is never noticed. The error message says what to tick. For a company CA
  of your own there is a **PEM certificate** field, so validation stays on.
- 🔢 **Auto-generated columns** are read and re-emitted per engine: SQL Server's
  `IDENTITY` (seed and increment included), PostgreSQL identity columns *and* `serial`,
  MySQL / MariaDB's `AUTO_INCREMENT`, SQLite's `AUTOINCREMENT`. Where the target dialect
  cannot express what the source has, the script says so in a comment instead of dropping it
  in silence.
- 🔄 **Types are translated to the target engine** when the two sides are different engines.
  Not engine to engine: four engines would mean twelve directions and twelve tables to keep in
  step. Each type is reduced to **what it *is*** — a 32-bit integer, a variable-length string,
  a timestamp with an offset — and written back out the way the target spells it, which needs
  two tables per engine. Whatever the target **cannot** express is **said in a comment** rather
  than silently changed or dropped: a `datetimeoffset` becomes a MySQL `datetime` and the
  script says the offset is lost; a `uniqueidentifier` becomes `char(36)` and the script says
  MySQL has no UUID type.
- 🧮 **Computed / generated columns** on all four engines, each in its own shape: SQL Server
  takes no type at all and marks a stored one `PERSISTED`, PostgreSQL requires both the type
  and `STORED` (it has no virtual form, and the script says so), MySQL and SQLite take
  `VIRTUAL` or `STORED`. No engine can `ALTER` the expression, so a changed one is dropped and
  re-added — and it is left out of the data-loss guard, because a computed column holds no
  data of its own.
- 🔗 **Modules are ordered by what depends on what,** not by category. A view built on
  another view used to be able to come out first and fail; now they are created in dependency
  order and **dropped in reverse**, because the one that depends goes before the one depended
  on — otherwise PostgreSQL refuses, since the view above still exists. Dependency cycles are
  tolerated: the tangled ones come out last, in their original order.
- 🔑 **A `UNIQUE` constraint is emitted as a constraint,** not as a unique index — same end
  state, but now the same *shape* of script as SSDT. One the engine named itself is declared
  **without a name**, so the target gets its own. A unique index with `INCLUDE`, a `WHERE` or
  a `DESC` is still an index: a constraint cannot carry those.
- 🔢 **Sequences and user-defined types.** Types and sequences are emitted **first** in the
  whole script — a column of a type that does not exist yet cannot be created — and surplus
  ones are dropped **last**, in reverse and for the same reason. A sequence has **state**, so
  changing one is an `ALTER`, never `DROP` + `CREATE`: recreating it would send it back to its
  start and any table drawing on it would begin repeating numbers. A `RESTART WITH` is written
  **commented out**.
- 👤 **Permissions** (off by default). Whoever compares two databases to make them match
  rarely wants to match **who can get into them** as well. Missing `GRANT`s are written;
  `REVOKE`s come out **commented**, and not for lack of nerve: taking a permission away is the
  one operation in the whole script whose failure locks a **person** out of the database, and
  a surplus permission in the target may be there because somebody granted it by hand for a
  reason the source knows nothing about. It is written so it can be seen, and left commented
  so that whoever *does* know can uncomment it.
- ⚡ **Apply to target** from the app, with confirmation and — where the engine allows it —
  inside a **transaction** (only the checked objects). See the table below.

**Visualize & design**
- 🗺️ **ER diagram** with a custom renderer (dagre): **Field · Type · Key** headers, 🔑 PK /
  🔗 FK marks, relationships, and a **color-coded difference diagram**. Interactive (zoom,
  pan, drag tables, fullscreen) and **exportable to PNG / SVG**.
- 🎨 **ER designer**, the ERwin way: **pick the data type** from the engine's own
  catalogue instead of typing it, and the designer knows whether it takes a length
  (`varchar(50)`), the two figures of precision and scale (`decimal(18,2)`) or nothing
  at all. Tables belong to a **schema** you can create and assign, you drag them around,
  and you **draw a relationship by dragging** from one column onto another table — a
  dialog then names the foreign key and sets its `ON DELETE` / `ON UPDATE`.
- 🔗 **Relationships migrate the key, the way ERwin does:** drag from the parent’s
  key onto the child table. If the child has no such column, it is created for you — same
  name, inherits the parent column’s type (they must match or the engine refuses the
  foreign key), `NOT NULL`, outside the primary key, so the relationship is
  non-identifying. The default name reads as a sentence: `fkUserroleHasUser`. Nothing is
  created until you accept the dialog.
- 🗝️ **A composite primary key migrates whole:** the relationship carries every
  column of the parent's key, not one of them, because they are one key seen from the
  child and splitting it would mean nothing. The dialog shows a row per column, and the
  foreign key comes out as `FOREIGN KEY (a, b) REFERENCES t (a, b)`. Drag from a column
  that is *not* part of the key and only that one migrates.
- 🔁 **Change the parent's key and the key follows:** the parent's primary key and
  the one that migrated to the child are the same key seen twice, so moving a column into
  or out of the primary key moves the foreign key with it — a new one migrates down with
  its type, one that leaves stops being foreign, and reordering the key reorders
  `FOREIGN KEY (a, b)`. A column that leaves the key is never deleted from the child: it
  keeps its data. Relationships you pointed at some other column on purpose are left
  alone, and so is a table that references itself, where no automatic answer would do.
- 💬 **Verb phrases, so the diagram can be read out loud.** Two per relationship, one
  each way — «Pedido de venta *contiene* Línea del pedido» and «Línea del pedido *pertenece
  a* Pedido de venta» — drawn next to the end each one talks about. They show in the
  logical view, where the tree names a relationship by its sentence instead of by a
  constraint name that means nothing to the people reading it.
- 🏷️ **Domains: types with a name.** Define `Codigo = varchar(500)` once and point
  columns at it. Change the domain and every column follows, script included — the domain
  owns the type and the column keeps a copy that is refreshed before anything reads it.
  Deleting a domain never changes a type: the columns keep what they have and only lose
  the link. In the logical view a column reads `Sucursal: Codigo`, because a domain is a
  business concept and the only kind of type that belongs there.
- 🔀 **Logical and physical, one model seen twice.** Switch the view and the canvas
  reads `Pedido de venta · Fecha de emisión` instead of `dbo.pedido · fecha`. The physical
  name stays the model's identity — relations point at physical columns and the script is
  written with them — so a business name is a label and can never break anything. The
  logical view shows no engine types and no schema, because neither exists in a business
  model, and a column with no logical name falls back to its physical one.
- 🎨 **Colour your tables**, the way ERwin does, to group what belongs together. The
  model stores the *name* of the colour, not the pixel: a `#1b5e20` picked on a white
  canvas is black-on-black the moment you switch to the dark theme, so each theme tints
  its own surface with that hue instead. The tree shows the same dot as the card.
- 🧰 **A palette: pick the kind first, then drag.** Identifying, non-identifying or
  many-to-many, chosen before you draw, the way ERwin does it. Identifying puts the
  migrated key *inside* the child's primary key — solid line, rounded corners — and
  non-identifying leaves it out. The kind is never stored: it IS where the columns sit, so
  the label can't say one thing while the model says another. Many-to-many builds the
  bridge table with both keys. The palette fires once and hands the arrow back.
- 🗂️ **Design mode is a workspace, not a page.** It takes the whole window: an object
  tree on the left (tables, relations, schemas, each with its count), the canvas filling
  everything else, and a status bar that says what is selected — ERwin's Model Explorer,
  minus the 2005 chrome. Click in the tree to select, click a card and the tree follows;
  double-click either to open it. Compare mode stays the centred, scrolling page it was,
  because a report is read top to bottom.
- 📐 **Built for a real model: one column, one line.** An entity writes each column
  the way ERwin does — `Nombre: varchar(500) NOT NULL` — instead of a name on the left
  fighting a type on the right for the width. Fifteen columns fit in a small box and none
  of them is cut off. Relationship lines are **right-angled**, not diagonal: across fifteen
  tables a diagonal crosses everything in its way.
- ↕️ **Cards resize both ways.** Give a card a height and its column list scrolls
  inside it, with the primary key always on top: a thirty-column table fits in the box you
  give it instead of covering the diagram. Double-click the corner for its natural size.
- 🗃️ **The entity on the canvas is a view, not a form**, the way ERwin has it:
  primary key in the top compartment above a dividing line, `(FK)` marks, rounded corners
  on an entity that depends on another to identify itself. **Double-click** opens the
  table editor, where the columns have room. Relationship lines carry **crow’s foot**
  notation on the many end and go **dashed when the relationship is non-identifying** —
  all of it derived from the model, nothing to set by hand.
- 🔑 **Keys that fill themselves:** a counter (`IDENTITY(1,1)`, `AUTO_INCREMENT`,
  `GENERATED BY DEFAULT AS IDENTITY`, `AUTOINCREMENT`) or an engine-generated unique id
  (`NEWSEQUENTIALID()`, `gen_random_uuid()`). Each is offered only on the types that
  engine actually accepts, and a new table’s key starts as the engine’s own uuid type
  where there is one.
- 📌 **Minimum engine version**, worked out rather than assumed: every type carries the
  version it appeared in, you pick a target version, and the designer flags a type that
  is newer than it. The exported SQL states the version your model actually requires.
- 💾 **Save and open the model as XML** — shareable, diffable in git, and readable by
  hand; exports to **SQL** (SQL Server / PostgreSQL / MySQL / SQLite) and **Prisma**.
- 📥 **Import a `schema.prisma`** — the engine comes from the file's own `datasource`,
  native types (`@db.VarChar(200)`) are honoured, `@map` / `@@map` restore the real names,
  enums become a column with a `CHECK` that accepts the same values, and an implicit
  many-to-many gets the join table Prisma keeps to itself. Everything Prisma does **not**
  carry — lengths it never wrote, `@updatedAt` — is listed when the import finishes instead
  of being guessed at in silence. A model exported to Prisma and imported back comes out
  **identical**, checks and relationship verbs included, on every engine but SQLite, where
  Prisma accepts no native types and the lengths come back as the default (SQLite does not
  enforce them anyway).
- 📄 **Difference report** in HTML (printable to PDF) with summary, detail and script.

**Comfort**
- 💾 **Recent connections** and **save / open a comparison** (`.ddcmp`) — passwords are never
  stored.
- 🌐 **Bilingual ES / EN** (auto-detects your system language) and 🌗 **light / dark / system**
  theme.
- 🔒 Comparison is enabled only when **both connections** test OK; databases are opened
  **read-only** (never modified unless you press *Apply*).

## 🔌 Supported engines

| Engine | Driver | Schema | Data | Apply in a transaction | Data-loss guard | Computed | Sequences | Types | Permissions |
|---|---|:--:|:--:|:--:|:--:|:--:|:--:|:--:|:--:|
| **SQL Server** | `tiberius` / ODBC | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| **PostgreSQL** | `tokio-postgres` (TLS, validated) | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ (PG 10+) | ✅ | ✅ |
| **MySQL / MariaDB** | `mysql_async` (TLS, validated) | ✅ | ✅ | — | ✅ | ✅ | — | — | ✅ |
| **SQLite** | `rusqlite` (bundled) | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | — |

> A — in the last four columns is the engine, not a gap in Schemir: **MySQL and SQLite have
> no sequences and no user-defined types**, and faking a sequence with a counter table would
> give something that looks the same and does not behave the same under concurrency, which is
> exactly what a sequence is for. **SQLite has no users at all** — the permission on a SQLite
> database is the permission on the file, and that is the filesystem's business.

> **Schema reading is verified against a real server on all four engines** (see the
> roadmap below for what that did *not* cover): SQL Server against a 151-object schema in
> daily use, PostgreSQL against an **Azure Database for PostgreSQL and an Amazon RDS at the
> same time** — two clouds, so two certificates and two networks, which is what makes it a
> TLS test and not a `localhost` test — and MySQL **8.4 and MariaDB 11.8 at once**.

> **MySQL and MariaDB** speak the same protocol and expose the same `information_schema`,
> so a single reader covers both. One caveat worth knowing before you compare one against
> the other: MySQL reports `int` where MariaDB reports `int(11)`, so every integer column
> comes out as a difference. Between two MySQL servers, or two MariaDB servers, it does not
> happen.
>
> **Windows authentication** is available for **SQL Server** when Schemir itself runs on
> Windows. Tick the box and the user and password fields grey out; the flag is remembered
> with the connection, since there is no secret in it. The other three engines use user and
> password.
>
> **Two ways in for SQL Server.** With an ODBC driver installed (Windows), Schemir uses it and
> lets it pick the transport exactly as SSMS would — that is why the port can be left at its
> default: writing a port forces TCP. Otherwise it uses `tiberius` over TCP, which needs
> nothing installed but does need the server listening. Reading the same 151-object schema
> took **3.1 s over ODBC** against **1.1 s over TCP**: ODBC asks for every value as text and
> fetches row by row, which is the price of not needing a port.
>
> **No transaction in MySQL / MariaDB:** the engine commits implicitly on every DDL
> statement, so there is nothing to roll back. The data-loss guard still works there — it
> stops the script *before* the destructive statements run — but a failure halfway through
> leaves the earlier statements applied. On the other three engines the whole script is
> applied inside a transaction, so a failure leaves the database untouched.
>
> **Auto-generated columns:** only SQL Server reports the seed and the step column by
> column, so on the other three they are read as `(1, 1)` — which is what an empty target
> table wants anyway. The *current* value of the sequence is never carried over (SSDT does
> not either): the target starts from the declared seed. SQLite is the odd one out because
> `AUTOINCREMENT` only exists as `INTEGER PRIMARY KEY AUTOINCREMENT`; anything else (a
> composite key, a non-integer column, adding the column with `ALTER`) gets a warning
> comment rather than a silent loss.
>
> **Data** comparison now covers all four engines, **including between two different ones**.
> The conversion to text is done by the server rather than by the reader, so two different
> readers return the same thing for the same row; and values are normalized by kind before
> being compared, because each engine writes the same value its own way. Only the SQLite path
> has been exercised against a real database.

---

## 🚀 Getting started (development)

Requirements: **Rust** (recent, for Tauri 2) and **Node** (for the Tauri CLI).

```bash
rustup update stable
```
```bash
npm install
```
```bash
npm run tauri dev
```

> The first build takes a few minutes (it downloads and compiles Tauri and the drivers).
> You can also run the binary directly: `cargo run --manifest-path src-tauri/Cargo.toml`.

> [!IMPORTANT]
> **Use a release build against real databases.** `tauri dev` and a plain `cargo run` give
> you an unoptimised build, and reading a large catalogue in one is tens of times slower —
> measured at 141 s against a 1500-table database where the release build takes 3 s. That
> is not a Schemir bug, it is what an unoptimised build costs; it just happens to be very
> visible here, because reading a schema is millions of small conversions. Build with
> `npm run tauri build`, or run `cargo run --release --manifest-path src-tauri/Cargo.toml`.

### Quick test with SQLite (no server)

Create two sample databases with intentional differences and compare them (**SQLite** engine):

```bash
sqlite3 ejemplos/a.db "CREATE TABLE clientes(id INTEGER PRIMARY KEY, nombre TEXT NOT NULL, email VARCHAR(50)); CREATE TABLE pedidos(id INTEGER PRIMARY KEY, cliente_id INTEGER REFERENCES clientes(id), total REAL); CREATE INDEX ix_pedidos_cliente ON pedidos(cliente_id); CREATE VIEW v_resumen AS SELECT cliente_id, COUNT(*) n FROM pedidos GROUP BY cliente_id;"
sqlite3 ejemplos/b.db "CREATE TABLE clientes(id INTEGER PRIMARY KEY, nombre TEXT NOT NULL, email VARCHAR(100), activo INTEGER); CREATE TABLE pedidos(id INTEGER PRIMARY KEY, cliente_id INTEGER REFERENCES clientes(id), total REAL); CREATE UNIQUE INDEX ux_clientes_email ON clientes(email); CREATE TABLE auditoria(id INTEGER PRIMARY KEY, accion TEXT);"
```

---

## 🏗️ Architecture

The key to supporting several engines without duplicating logic: each engine reads its own
system catalogs and translates them into a **common model**. The diff, the script, the
diagram and the data comparison all work on that model alone.

```
  Driver (tiberius / tokio-postgres / mysql_async / rusqlite)
        │  reads the system catalogs
        ▼
  Introspection  →  Schema (normalized model, in schemir-core)
        │
        ├─▶ Diff engine        →  Only in A · Only in B · Different · Equal
        ├─▶ Sync script        →  CREATE / ALTER / DROP (per object, per dialect)
        ├─▶ Data comparison    →  INSERT / UPDATE / DELETE (by primary key)
        └─▶ Diagram model      →  entities + relationships
        ▼
  UI (Tauri + HTML/CSS/JS, bilingual and themeable)
```

### Project layout

```
Schemir/
├── crates/core/              # schemir-core: pure Rust logic (with tests)
│   └── src/
│       ├── model.rs          #   Schema, Table, Column, Routine, ForeignKey, Index, Trigger…
│       ├── diff.rs           #   compare_schemas_opts() + CompareOptions
│       ├── script.rs         #   generate_sync_units_opts() / generate_sync_script_opts()
│       ├── data.rs           #   compare_table_data() → row DML
│       └── diagram.rs        #   to_diagram_model() / to_diff_diagram_opts()
├── src-tauri/                # Tauri app (Rust backend)
│   └── src/
│       ├── main.rs           #   commands: compare_databases, compare_data, apply_script,
│       │                     #             test_connection, save/read_text_file, save_binary_file
│       └── db/
│           ├── mod.rs        #   ConnectionConfig + per-engine dispatch
│           ├── sqlserver.rs  #   SQL Server introspection (tiberius)
│           ├── postgres.rs   #   PostgreSQL introspection (tokio-postgres)
│           ├── mysql.rs      #   MySQL / MariaDB introspection (mysql_async)
│           └── sqlite.rs     #   introspection + data reading (rusqlite)
├── src/                      # frontend (HTML/CSS/JS, no framework)
│   ├── index.html · styles.css · main.js
│   └── vendor/dagre.min.js   #   diagram layout
└── .github/workflows/        # CI (build + tests) and Release (installers)
```

### Tests

The core (model, diff, script, data, diagram) is tested without any database, and there are
integration tests that read real SQLite. **CI** runs them on every push.

```bash
cargo test                                      # core (schemir-core)
cargo test --manifest-path src-tauri/Cargo.toml # app + integration (SQLite)
```

Formatting and lints are enforced too, as two separate CI jobs — `fmt` compiles nothing, so it
fails in seconds, while `clippy` needs a full build:

```bash
cargo fmt --check && cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --all-targets -- -D warnings
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

Dependencies are audited as well — known vulnerabilities and licences, in one pass:

```bash
cargo install cargo-deny --locked   # once
cargo deny --manifest-path Cargo.toml --config deny.toml check licenses advisories
cargo deny --manifest-path src-tauri/Cargo.toml --config deny.toml check licenses advisories
```

`deny.toml` carries the rules. Its `ignore` list is **empty**, and the aim is to keep it that
way: the six advisories that used to sit there — all from one chain, `tiberius 0.12` →
`rustls 0.21` — were not silenced but fixed, by dropping tiberius's `rustls` feature for the
system TLS stack. The feature still exists: `native-tls` was already tiberius's default, and
asking for `rustls` had been our own choice. Anything that does get waived carries its reason next to it.

The style lives in `rustfmt.toml`, with the measurements behind it written inside. One file
covers both workspaces, because rustfmt looks upward from each source file.

Adopting `cargo fmt` meant one bulk reformat. It sits in a commit of its own, listed in
`.git-blame-ignore-revs` so that `git blame` keeps pointing at whoever wrote each line. GitHub
honours that file on its own; locally, enable it once:

```bash
git config blame.ignoreRevsFile .git-blame-ignore-revs
```

---

## 🗺️ Roadmap & limitations

- **All four engines have now read a real server, and that first contact is what 0.2 is
  about.** SQL Server was read against a 151-object schema in daily use (25 tables, 21 views,
  22 procedures, 23 functions, 31 foreign keys, 30 indexes): both sides with Windows
  authentication in ~1.1 s, and every one of 17 deliberately introduced differences reported
  down to the column detail. **PostgreSQL** was read against an Azure Database for PostgreSQL
  and an Amazon RDS **at the same time**, 593 objects over TLS on both sides. **MySQL and
  MariaDB** were read against 8.4 and 11.8 simultaneously — the first proof that one reader
  really does cover both — with composite primary keys, single- and multi-column foreign
  keys, prefix and descending indexes, generated columns, CHECK, views, a procedure, a
  function and a trigger.

  What was in doubt and turned out right: `AUTO_INCREMENT` arrives as an identity, the
  `STORED` generated column arrives as persisted, the `DESC` of an index arrives marked —
  which this file used to list as unseen outside SQLite — and a procedure rebuilt from
  `ROUTINES` + `PARAMETERS` comes back with its parameters, their mode and their type.

  **And four things turned out wrong, which is what probing is for.** None of them could have
  been caught by a desk test, because every desk test starts from rows written by hand:

  - **PostgreSQL fell back to plaintext without saying so.** The SSL mode was never set, so
    it kept `tokio-postgres`'s default, `Prefer`: try to encrypt and, if the server says no,
    carry on in the clear and say nothing. You could tick «validate the certificate» and end
    up unencrypted. Validating now **requires** encryption.
  - **Two databases with the same foreign-key name merged into one.** The map was keyed by
    the constraint name alone, which in MySQL is only unique *within* its database, and the
    reader reads every database on the server. The result was
    `FOREIGN KEY (cliente_id, cliente_id) REFERENCES cliente (id, id)` — not valid SQL — and
    one of the two foreign keys vanished: the server had four, Schemir reported two.
  - **The prefix of an index was lost.** `KEY (nombre(20))` indexes twenty characters and
    arrived as if it covered the whole column. That did two things wrong at once: the script
    recreated the index wide (on a long column that is not a nuance, it is a different
    index), and two schemas differing *only* in the prefix compared as **equal** — the worst
    way for a comparator to be wrong, because nobody notices.
  - **The index MySQL creates by itself counted as yours.** The engine makes one for every
    foreign key that has no index to serve it and gives it the constraint's name; the catalog
    does not tell them apart. One database with the key covered and one without showed a
    difference that does not exist, and the script emitted a `CREATE INDEX` for something the
    engine puts there on its own.
- **How the ODBC path came to be,** because it is a useful story: the instance Schemir was
  verified against has **no ordinary TCP listener at all** — TCP/IP and named pipes are both
  disabled and only shared memory is on, which is how plenty of local installs ship. The one
  open port was 1434, the **DAC** (dedicated administrator connection), which SQL Server always
  opens locally and which accepts exactly *one* connection. Schemir's TCP driver found it and
  went in through it; since a comparison opens **one connection per side and holds both at
  once**, about half the runs died mid-read with `os error 10054`, and the server log named it
  (`Error 17810: the maximum number of '1' dedicated administrator connections already
  exists`). The fix was not to ask the user to open a port: it was to connect the way SSMS
  does. Over ODBC the same comparison now runs over shared memory, verified by asking the
  server itself (`sys.dm_exec_connections.net_transport` reports `Shared memory`, no TCP port),
  and both sides of the 151-object schema read in 3.1 s.
- **Measured against SSDT** on that same pair (`SqlPackage /Action:Script` and
  `/Action:DeployReport`, from a `.dacpac` of the source — SqlPackage refuses database against
  database, that lives only in the Visual Studio window). **The two tools now agree object for
  object**: the same 6 objects to drop, the same 3 objects to alter, and the same 7 to create.
  Three things are still worth knowing:
  - **Module refreshing is now covered, and Schemir casts a wider net than SSDT.** On the
    same pair, SSDT refreshed 18 modules and Schemir refreshes 37. Schemir's rule is the one
    it can state exactly: the transitive closure of the dependency graph over the reshaped
    tables (47 modules), minus the 10 the script already re-creates. SSDT prunes further —
    it skipped scalar functions and multi-statement table-valued functions, whose result
    shape is declared rather than inferred, and two procedures we cannot account for from a
    single sample. Rather than guess at a rule we only half understand, Schemir refreshes
    everything that could be stale: an unnecessary `sp_refreshsqlmodule` revalidates and
    moves on, whereas a missing one leaves a view lying about its own columns.
  - **The data-loss guard is still a little more cautious than SSDT's,** though it no longer
    flags a plain widening. It only says a change is safe where it is **certain**, and says
    nothing is safe whenever in doubt — a wrong «widens» lets a truncation through in
    silence, which is the worst possible outcome, so the cautious direction is the right one
    to be wrong in.
  Not a defect, just a different strategy: for a table whose columns change, **SSDT rebuilds
  the whole table** (temp table, `IDENTITY_INSERT`, copy, drop, rename) and therefore also
  drops and recreates every foreign key pointing at it, while Schemir emits in-place `ALTER`
  statements — four, against SSDT's ~90 lines. Schemir's script is far smaller; SSDT's
  survives changes that `ALTER` cannot express.
- **Large tables:** data comparison currently loads up to **100k rows** into memory. Comparing
  tables with **millions of rows** is planned via **streaming comparison by primary key + row
  hashing** (constant memory, minimal data transfer) — schema comparison is unaffected.
- In SQLite, adding or dropping a foreign key requires rebuilding the table, so the script
  marks it with a comment instead of emitting the `ALTER` (the other engines do emit it).
- In MySQL / MariaDB, routines and triggers are emitted wrapped in `DELIMITER` (their bodies
  contain `;`), and `Apply to target` runs the script **statement by statement without a
  transaction**: MySQL commits implicitly on every DDL, so a failure halfway leaves the
  earlier statements applied.
- The **data-loss guard** has been checked against a real database on **SQLite** and
  **SQL Server** (the script does abort and nothing is applied); on PostgreSQL and
  MySQL / MariaDB it is only covered by unit tests on the generated SQL.
- **Auto-generated columns** are read and emitted on all four engines, and verified against
  a real database on **SQL Server** (the DDL *and* the catalog query, including a
  `IDENTITY(100,5)` column and adding an `IDENTITY` column to a populated table) and on
  **SQLite**; on PostgreSQL and MySQL / MariaDB only by unit tests on the generated SQL.
  What is still out of reach, and said in a comment in the script rather than lost quietly:
  SQL Server cannot add or remove `IDENTITY` with `ALTER` (the table has to be rebuilt);
  SQLite can only express `AUTOINCREMENT` on an `integer` column that is the whole primary
  key, and no `ALTER` of its own can add one; MySQL / MariaDB require the `AUTO_INCREMENT`
  column to be a key, and cannot set a seed or a step per column. **Reading identity columns
  on PostgreSQL needs version 10 or later** (`pg_attribute.attidentity`); a `serial` column
  is translated into a real identity column, so the target no longer needs the separate
  sequence that used to make the script fail.
- **Computed columns read from SQLite are parsed out of the `CREATE TABLE` text.** SQLite is
  the only one of the four that does not give the expression in any catalog, so it is found by
  a hand-written paren-counting scan over the stored DDL. It returns **nothing** rather than a
  partial expression when it cannot be sure.
- **`DENY` on SQL Server is deliberately not read.** There a `DENY` beats any `GRANT`, and
  translating it into a missing permission would say something different from what it is.
  Until it can be expressed as itself, saying nothing about it is more honest than saying it
  wrong. Likewise left out: the owner's own permissions in PostgreSQL (the engine grants them
  on creation, nobody put them there) and MySQL's database-wide permissions, which
  `information_schema` does not give per table and which would need rights on the `mysql`
  database to read.
- **Row-data comparison still requires the table to be named the same on both sides.** It
  compares a table against the one with the same name; pairing `dbo.pedido` with
  `ventas.orders` is a different thing, and the user would have to say so table by table.
- **What reading a real server did NOT cover, and still has not.** Schema reading is
  verified on all four engines; everything that reads or writes *rows* is not. Specifically:
  the **row readers** on PostgreSQL and MySQL / MariaDB, the **data-loss guard** actually
  halting a script on those two, and **identity DDL actually applied** there. PostgreSQL
  servers older than 10 are also unseen (`pg_attribute.attidentity`, which is how identity
  columns are read, arrived in 10). These need a server with data in it, not just a server.
- **The MySQL / MariaDB tests against a real server live in the repository** and are run with
  `cargo test -- --ignored`, with the connection taken from the environment
  (`SCHEMIR_MYSQL_HOST`, `_PORT`, `_USER`, `_PASS`, `_DB`) so that no password is ever
  committed. Two throwaway containers are enough to reproduce them.

On the radar: streaming row comparison for tables of millions of rows, pairing tables whose
names differ between the two sides, and a signed macOS build.

---

## 🇪🇸 Español

**Schemir** es un comparador de **esquema y datos** de bases de datos, open source y
multiplataforma — una alternativa a SSDT Schema Compare hecha con **Rust + Tauri**. Compara
objetos (tablas, columnas, vistas, procedimientos, funciones, claves primarias/foráneas,
índices, restricciones CHECK y disparadores) en **SQL Server, PostgreSQL, MySQL / MariaDB y
SQLite**, con opciones de comparación estilo SSDT. Genera un **script de sincronización**
consciente del dialecto con **aplicación selectiva** y con **bloqueo ante posible pérdida de
datos** (el script se detiene si la tabla que va a perder una columna, un tipo o sus filas no
está vacía). Lee y vuelve a emitir las **columnas que se autogeneran** en los cuatro motores
(`IDENTITY`, `AUTO_INCREMENT`, `AUTOINCREMENT`, identidad y `serial`), y cuando el motor
destino no puede expresarlas lo dice en un comentario en vez de perderlas en silencio.
Compara **datos de filas en los cuatro motores** produciendo
`INSERT`/`UPDATE`/`DELETE`, dibuja un **diagrama ER interactivo** (exportable a PNG/SVG) e
incluye un **diseñador ER** con tablas, relaciones, **índices**, **valores por defecto**,
**comprobaciones** (`CHECK`) y **definiciones** que viajan al comentario de la base, que
**valida el modelo
contra el catálogo del motor** —tipos que ese motor no tiene, longitudes que no admite,
foráneas que no apuntan a una clave o que se quedaron sin índice, contadores de más o mal
puestos— antes de
exportar a **SQL** y **Prisma**, **importa un `schema.prisma`** y dice al acabar lo que ha supuesto. Trae **modelos de ejemplo** —seguridad, ventas y
contenido— que se arman contra el motor que tengas puesto, con nombres físicos en inglés y
claves uuid, **se trae una base de datos que ya existe** y la convierte en modelo, **compara el modelo contra una base real** y genera el script que la pone al día,
**describe los indices enteros** (columnas con su sentido, INCLUDE y WHERE), **exporta el diagrama como imagen** y **el modelo entero como informe** para un documento, **organiza el diagrama solo** poniendo los padres arriba, **marca varias tablas** para moverlas juntas y alinearlas, las **copia y las pega** en otro modelo, **deshace y rehace** lo que toques, **baja el detalle** de las tarjetas para ver el modelo entero de una vez, **busca** por tabla, columna o relación con Ctrl+F, **acerca y aleja** el lienzo con Ctrl
y la rueda, lo maneja desde una
**barra de menús** con sus submenús, recorta un modelo grande en
**áreas temáticas** —cada una
con su propia disposición— y **deriva los nombres físicos de los lógicos** con un glosario y
unas reglas de nomenclatura. Comparando **dos motores distintos**,
**traduce los tipos** al del destino por concepto y no motor a motor, y dice en un comentario
lo que el destino no puede expresar; y compara también **las filas** entre motores distintos,
normalizando cada valor por su clase —un booleano es `t` en PostgreSQL y `1` en los otros
tres—, aunque sin tocar el texto, porque un espacio al final de un `varchar` es un dato.
**Ordena los módulos por dependencias** y los borra al revés, lee y emite las **columnas
calculadas**, las **secuencias** y los **tipos definidos por el usuario**, emite una `UNIQUE`
como **restricción** y no como índice único, y compara los **permisos** si se lo pides —
apagado de serie, con los `REVOKE` comentados, porque quitarle un permiso a alguien lo deja
fuera de la base y eso no lo decide un generador—. **Valida el certificado del servidor** de
serie, con la opción de confiar a ciegas tildándola a propósito y un campo para la CA de tu
empresa. La interfaz es bilingüe
(ES/EN, autodetecta el idioma del sistema) con tema claro/oscuro/sistema.

**Los cuatro motores ya han leído un servidor de verdad**, y eso es lo que justifica la
0.2. En la 0.1, PostgreSQL y MySQL eran código que compilaba: sus consultas al catálogo no
se habían ejecutado nunca. Ahora PostgreSQL está probado contra un Azure y un Amazon RDS a
la vez —dos nubes, o sea dos certificados y dos redes— y MySQL y MariaDB contra 8.4 y 11.8
al mismo tiempo. Ese primer contacto destapó cuatro fallos que ninguna prueba de mesa podía
pillar, porque todas parten de filas escritas a mano: PostgreSQL caía en claro sin avisar;
dos bases con la misma foránea se fundían en una sola y salía SQL inválido; el prefijo de
un índice se perdía, y dos esquemas que solo se diferenciaban en él salían **iguales**; y el
índice que MySQL se crea solo para cubrir una foránea contaba como tuyo.

**Leer filas también está ya probado**, contra PostgreSQL 17, MySQL 8.4 y MariaDB 11.8, con
una tabla de los tipos que peor pasan a texto duplicada en dos copias idénticas: comparar
una copia con la otra tiene que decir «todo igual», así que cualquier diferencia delata la
lectura y no los datos. Salieron otros dos fallos. Un `BIT` de MySQL volvía como los bytes
crudos en vez del número, y cada motor lo perdía distinto —NULL en MySQL, `?` en MariaDB—,
así que la misma tabla en los dos se reportaba entera como diferente; peor aún, un error de
conversión se convertía en NULL en silencio, que en un comparador acaba en un
`SET columna = NULL` encima de un dato bueno. Y el `money` y los arrays de PostgreSQL
entraban como numéricos, o sea sin comillas en el INSERT, donde `$12` no es un precio sino
un parámetro posicional. Lo que sigue sin ver es lo que **escribe** filas en esos dos
motores. La **lista de diferencias**
va ahora agrupada por tipo y plegable —con 593 objetos delante, 676 de los 1031 píxeles de
alto se gastaban antes de la primera línea— y el botón de comparar **cuenta los segundos**,
porque tarda medio minuto y parecía colgado.

Descarga el instalador de tu sistema desde la [**última versión**](https://github.com/marlontaro/Schemir/releases/latest).

---

## 📄 License

[MIT](LICENSE) — © 2026 SOEN.
