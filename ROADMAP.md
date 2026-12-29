# Roadmap de Schemir

Estado honesto del proyecto: qué está hecho, qué falta y qué está sin probar.
_Última actualización: diciembre 2026._

## ✅ Hecho

- **Cuatro motores:** SQL Server (`tiberius`), PostgreSQL (`tokio-postgres`, con TLS),
  MySQL / MariaDB (`mysql_async`, con TLS si el servidor lo ofrece) y SQLite (`rusqlite`).
  MySQL y MariaDB hablan el mismo protocolo y publican los mismos catálogos, así que un solo
  lector cubre los dos; en ellos el esquema ES la base de datos.
- **Comparación de objetos:** tablas, columnas, vistas, procedimientos, funciones,
  claves primarias, claves foráneas, índices, restricciones CHECK y **disparadores (triggers)**.
- **Multiesquema:** lee y compara todos los esquemas de la base.
- **Opciones de comparación** (estilo SSDT): ignorar mayúsculas/minúsculas, espacios,
  comentarios y el valor por defecto de columnas, elegir qué tipos de objeto comparar y
  bloquear ante posible pérdida de datos.
- **Script de sincronización** (`CREATE` / `ALTER` / `DROP`) por dialecto, con
  **sincronización selectiva** (marcar/desmarcar qué objetos entran). Copiar y guardar `.sql`.
- **Bloquear ante posible pérdida de datos** (activado por defecto, como en SSDT): antes de
  quitar una columna o una tabla, o de cambiar el tipo de una columna, el script lleva
  delante un guardia que lo detiene si la tabla afectada tiene filas. Cada motor a su manera:
  `RAISERROR` en SQL Server, `RAISE EXCEPTION` en PostgreSQL, un CHECK violado en SQLite y un
  NOT NULL violado en MySQL / MariaDB (con `STRICT_ALL_TABLES` forzado, porque sin modo
  estricto el aviso no frenaría nada).
- **Aplicar al destino:** ejecutar el script (solo lo marcado) contra la base B desde la
  app, con confirmación y dentro de una transacción en SQL Server, PostgreSQL y SQLite
  (comprobado contra una base real en SQLite y en SQL Server). En MySQL / MariaDB va
  sentencia a sentencia y SIN transacción: el motor hace *commit* implícito en cada DDL, así
  que allí el guardia impide el daño pero no lo deshace.
- **Columnas que se autogeneran**, en los cuatro motores: el `IDENTITY` de SQL Server (con
  su inicio y su incremento), las columnas de identidad y las `serial` de PostgreSQL, el
  `AUTO_INCREMENT` de MySQL / MariaDB y el `AUTOINCREMENT` de SQLite. Se leen del catálogo,
  se comparan y se vuelven a emitir en el dialecto del destino; cuando el motor destino no
  puede expresar lo que trae el origen, el script lo dice en un comentario `-- (!)` en vez de
  perderlo en silencio, que es lo que pasaba antes.
- **Conectar primero y elegir la base después**, como SSMS y SSDT. `Probar conexión` conecta
  al SERVIDOR (ignorando lo que haya en el campo de base de datos, que es justo lo que no se
  sabe todavía) y trae la lista de las que el login puede ABRIR de verdad, no solo ver:
  `HAS_DBACCESS` en SQL Server, `has_database_privilege` en PostgreSQL y sin los esquemas de
  sistema en MySQL. El campo pasa a ser un desplegable; si el login no puede enumerarlas,
  vuelve a ser un campo de texto para no dejar a nadie atrapado. En SQLite no aplica: ahí la
  base es un archivo.
- **La interfaz habla de ORIGEN y DESTINO, no de A y B.** Las tarjetas de conexión ya decían
  origen y destino y los resultados decían A y B, obligando a traducir mentalmente.
- **Conectarse a SQL Server como se conecta SSMS**, por ODBC. El lector quedó partido en tres:
  las consultas, un parseo puro sobre un tipo de fila propio (`db::row::Row`) y dos transportes
  que traducen a ese tipo. Por un lado ODBC (`odbc-api`, dependencia solo de `cfg(windows)`),
  que habla memoria compartida, canalizaciones con nombre y TCP, y resuelve él mismo la
  autenticación de Windows; por otro tiberius sobre TCP, en Rust puro, que es el que queda
  fuera de Windows o cuando no hay controlador instalado. Se elige el controlador entre los
  instalados de verdad (`Environment::drivers()`), de 18 a «SQL Server», y el puerto solo se
  escribe en la cadena si NO es el 1433: escribirlo forzaría TCP, que es justo lo que se quiere
  evitar. `Probar conexión` dice por cuál de los dos entró. El refactor trajo de regalo las
  PRIMERAS pruebas del lector de SQL Server (el `Row` y la cadena de conexión), que antes no
  se podían escribir sin un servidor delante.
- **Refrescar los módulos que dependen de una tabla que cambia** (SQL Server). El motor
  resuelve las referencias de vistas y rutinas de forma diferida y les guarda los metadatos en
  caché: al cambiar la forma de una tabla, toda vista montada sobre ella sigue anunciando las
  columnas de antes. El modelo gana `Routine.references`, que el lector de SQL Server llena
  desde `sys.sql_expression_dependencies` resolviendo el nombre por `referenced_id` (y no por
  `referenced_entity_name`, que trae el nombre tal como lo escribió quien programó la vista).
  El generador emite `EXECUTE sp_refreshsqlmodule` para el cierre transitivo sobre las tablas
  que cambian de forma, por capas —primero las de abajo, porque una vista montada sobre otra
  tiene que refrescarse después—, saltándose los módulos que el propio script recrea, que
  nacen compilados. El cierre se itera hasta que una capa no agrega nada, así un ciclo de
  referencias entre procedimientos no lo cuelga. Medido contra una base real: el catálogo da
  47 módulos alcanzados, 10 los recrea el script y Schemir emite los 37 restantes, sin ninguno
  de más.
- **Emparejar por estructura lo que bautiza el motor.** SQL Server le pone nombre a las
  restricciones declaradas sin nombre y les pega un sufijo distinto en cada base
  (`UQ__Product__F25D9D35E79EE34A` frente a `UQ__Product__F25D9D356FD9DE35`), de modo que dos
  bases creadas con el mismo script mostraban «diferencias» que no existían. Ahora el modelo
  guarda `system_named` —lo dice el catálogo: `is_system_named` de `sys.key_constraints`,
  `sys.check_constraints` y `sys.foreign_keys`—, y el emparejamiento va primero por nombre y
  después, solo para esos, por la forma del objeto (tabla, columnas, expresión). Basta que el
  motor haya nombrado a uno de los dos lados. Lo que nombró una persona se sigue comparando
  por nombre: renombrar un índice propio SÍ es un cambio. Medido contra una base real, el
  comparador bajó de 21/9 a 18/6 objetos y el script perdió las 6 sentencias que sobraban.
  PostgreSQL y MySQL no lo necesitan: sus nombres automáticos son deterministas.
- **Autenticación de Windows en SQL Server**, que es como se conecta SSDT por defecto:
  la bandera `winauth` de tiberius y su `AuthMethod::Integrated`. Dentro de tiberius es una
  dependencia opcional y solo de `cfg(windows)`, así que encenderla no añade nada al build de
  macOS ni de Linux, y en los demás sistemas la función devuelve un error legible en vez de
  no compilar. La casilla de la interfaz apaga usuario y contraseña, y la bandera se recuerda
  con la conexión: no hay ninguna contraseña que guardar.
- **Comparar datos de filas** (los cuatro motores): por tabla, empareja por clave primaria
  y reporta filas solo en A / solo en B / distintas, con su DML (`INSERT` / `UPDATE` /
  `DELETE`). Exige que los dos lados sean el mismo motor, porque las filas se comparan como
  texto y cada motor escribe los valores a su manera.
- **Diagrama ER** con renderizador propio (dagre): vista por esquema y **diagrama de
  diferencias** a color. Interactivo (zoom, desplazamiento, arrastrar, pantalla completa)
  y **exportable a PNG/SVG**.
- **Informe del modelo**: un HTML de un solo archivo, con el diagrama dentro, las tablas con
  sus columnas, índices, comprobaciones y relaciones dichas con palabras, y los dominios.
  Se abre en cualquier parte y se imprime a PDF desde el navegador.
- **Informe de diferencias** en HTML (imprimible a PDF) con resumen, detalle y script.
- **Modelador al estilo de ERwin:** el tipo de dato se **elige** del catálogo del motor
  (`crates/core/src/types.rs`) y el diseñador sabe si lleva longitud (`varchar(50)`), las
  dos cifras de precisión y escala (`decimal(18,2)`) o nada. Las tablas pertenecen a un
  **esquema** que se puede crear y asignar, se arrastran por el lienzo, y **la relación se
  tira arrastrando** de una columna a otra tabla: al soltar sale el diálogo que la nombra
  y le pone `ON DELETE` / `ON UPDATE`.
- **La relación migra la clave, como en ERwin:** se arrastra del punto de la clave del
  PADRE a la tabla hija. Si la hija no tiene esa columna, se crea sola: mismo nombre,
  hereda el tipo de la columna del padre —si no coincidieran, el motor no dejaría crear
  la clave foránea—, `NOT NULL` y fuera de la clave primaria, o sea una relación NO
  identificadora. El nombre por defecto se lee como una frase: `fkUserroleHasUser`. Si la
  hija ya tiene esa columna se usa la suya y no se le toca el tipo, y nada se crea hasta
  que se acepta el diálogo: cancelar no deja columnas sueltas.
- **La clave compuesta migra entera:** la relación se lleva TODAS las columnas de la clave
  del padre y no una, porque son la misma clave vista desde la hija y partirla no
  significa nada. El diálogo enseña una fila por columna y la foránea sale
  `FOREIGN KEY (a, b) REFERENCES t (a, b)`. Arrastrando de una columna que NO es parte de
  la clave migra solo esa. La relación identifica a la hija cuando la clave ENTERA entra
  en su primaria: con una parte dentro y otra fuera la fila todavía necesita algo más, y
  eso no es identificar.
- **Si cambia la clave del padre, la foránea la sigue:** la primaria del padre y la que
  migró a la hija son la misma clave vista dos veces, así que meter o sacar una columna de
  la primaria mueve la foránea con ella —la que entra baja a la hija con su tipo, la que
  sale deja de ser foránea, y reordenar la clave reordena el `FOREIGN KEY (a, b)`—. Lo que
  sale de la clave NO se borra de la hija: la columna sigue ahí con sus datos. Se respetan
  las relaciones puestas a propósito sobre otra columna, y las de una tabla consigo misma,
  donde no hay respuesta automática que valga. Si el padre se queda sin clave ninguna no se
  toca nada, porque eso casi siempre es un paso intermedio mientras se edita.
- **Borrar una columna la saca de las relaciones.** Antes la relación seguía nombrándola:
  la marca `(FK)` se perdía y el script salía con una foránea sobre un nombre inventado.
  La relación que se queda sin ningún par se va con ellos.
- **Un contador por tabla, y donde el motor lo deja.** El modelo admitia dos columnas
  generadas en la misma tabla, y SQL Server rechaza esa tabla al crearla: «only one identity
  column can be created per table». Ahora es un **error**, no un consejo, y por tanto viaja
  en la cabecera del script, que es la regla de la casa: lo que el motor va a rechazar tiene
  que ir escrito en el propio `.sql`, para que quien lo copie y le falle sepa por que sin
  volver al programa.
    - **El dato es del motor, asi que vive en el catalogo de Rust** y no en el JavaScript:
      `identity_max_per_table`, `identity_needs_key` e `identity_requires_sole_pk`, con su
      prueba. El validador pregunta; no sabe de motores.
    - **PostgreSQL es el raro y no se le avisa de nada**, porque de verdad admite varias
      columnas de identidad en una misma tabla. Dar el aviso «correcto» de SQL Server en los
      cuatro motores habria sido mentir en uno de cada cuatro modelos.
    - **MySQL ademas exige que el contador encabece un indice** (error 1075), y en InnoDB no
      basta con que la columna aparezca dentro del indice: tiene que ser la PRIMERA. Es eso
      lo que se mira. **SQLite** lo quiere sobre la primaria entera, ella sola, que es lo
      unico que admite `INTEGER PRIMARY KEY AUTOINCREMENT`.
- **Los ejemplos hablan como hablan las bases de datos.** Los nombres fisicos pasan a
  ingles —`app_user`, `role`, `permission`, `sales_order`, `order_line`— porque un nombre
  fisico es codigo: acaba en un script que ejecuta y lee cualquiera. Lo que sigue el idioma
  de la interfaz es la capa de encima, el **nombre logico** y la **definicion**, que es
  exactamente para lo que esa capa esta: `app_user` es «Usuario» en espanol y «User» en
  ingles, y la misma tabla explica para que sirve en los dos.
    - `app_user` y no `user`, `sales_order` y no `order`: son palabras reservadas. Schemir
      las entrecomilla y el script corre igual, pero una tabla que hay que entrecomillar
      siempre es una tabla incomoda de por vida, y el ejemplo esta para ensenar eso tambien.
    - **Las claves son uuid y no contadores**, con el tipo y el generador que ponga cada
      motor: `uniqueidentifier` con `NEWSEQUENTIALID()`, `uuid` con `gen_random_uuid()`,
      `char(36)` con `(UUID())`. **SQLite no tiene tipo uuid ni generador**, asi que ahi la
      clave es texto y el valor lo pone quien inserta: es lo que se hace de verdad, y
      fingir un contador habria sido mentirle al modelo.
    - **Ni una clave es un entero**, tampoco dentro de una compuesta. La linea del pedido
      tiene `(order_id, line_id)`, las dos uuid, y el **numero de linea sobrevive como lo
      que siempre fue**: una columna normal que ORDENA y no identifica, con su indice unico
      por pedido para que no se repita. Un «numero de linea» que fuese un uuid no seria un
      numero de linea, y quitarlo habria dejado el pedido sin orden de lectura.
    - La foranea lleva el MISMO tipo que la primaria del padre, pero **no genera nada**: su
      valor viene de arriba. En una tabla de cruce eso no se puede decidir mirando si la
      columna es clave, porque ahi la foranea TAMBIEN es parte de la primaria; hay que
      mirar las relaciones.
- **El disenador ya sabe decir `INCLUDE`, `WHERE` y `DESC`**, y con eso se ha quitado la
  salvaguarda que los callaba al comparar un modelo. Era deuda recien contraida: el nucleo
  sabia leerlos pero el modelo no sabia expresarlos, asi que habia que taparlos.
    - **Que parte ofrece el editor lo decide el CATALOGO, no la pantalla.** `DialectInfo`
      trae `index_include`, `index_filter` e `index_desc`, y el editor solo pinta lo que
      valga en el motor de ahora. Ofrecer un `INCLUDE` donde no existe seria dejarte
      escribir algo que luego no se puede generar.
    - El sentido va como **palabra** (`ASC`/`DESC`) y no como flecha, porque en ese mismo
      cuadro las columnas de la tabla ya usan ↑ y ↓ para cambiarse de sitio: la misma
      flecha en el indice se habria leido como «mover esta columna», que ademas suena a
      algo que podria existir.
    - En el modelo, `ix.desc` es paralela a `ix.cols` igual que en el nucleo, y se maneja
      solo con `ixDesc` / `ixSetDesc`. Al quitar una columna se quita tambien su sentido:
      sin eso la lista quedaba corrida y la siguiente columna heredaba un sentido ajeno.
    - La salvaguarda **ya no se fuerza**, pero la opcion sigue existiendo y ahora se puede
      marcar a mano en las opciones de comparacion. Es para un modelo de antes de esto, que
      no lleva esos datos: sin ella el script recrearia el indice sin ellos. Es el mismo
      tipo de opcion granular que trae SSDT.

- **Y el orden por columna (`DESC`)**, que era lo ultimo que faltaba del indice. Un indice
  por `(a DESC)` se leia como `(a)`: recorre al reves, sirve para otras consultas y el
  script creaba el que no era.
    - El sentido va en `descending`, **paralela a `columns`**, y ahi estaba la trampa: una
      lista paralela se puede descuadrar, y ademas un motor puede devolver `[false, false]`
      donde otro devuelve `[]` — que significan lo mismo. Comparandolas a pelo, el mismo
      indice habria salido distinto segun quien lo leyera.
    - Por eso **nunca se miran las dos listas por separado**. `key_columns()` las empareja
      tratando lo que falte como ascendente, y `key_signature()` escribe la clave como
      texto. Comparar, emparejar y generar el script pasan los tres por ahi, asi que no hay
      ningun sitio desde el que se pueda hacer mal. Hay una prueba que fija que `[]`,
      `[false, false]` y una lista mas corta dan todas el mismo resultado.
    - Las columnas del `INCLUDE` **no llevan sentido**: no son parte de la clave y no se
      ordenan. Apuntarles uno habria descuadrado la lista.
    - En SQLite hubo que cambiar `PRAGMA index_info` por `index_xinfo`, que es el unico que
      trae el sentido. A cambio lista tambien las columnas que SQLite pega por dentro (el
      rowid), que vienen con `key = 0` y se filtran. Probado contra una base de verdad.
    - Los tres —`INCLUDE`, `WHERE` y sentido— caen bajo la misma salvaguarda al comparar un
      MODELO, y **los tres a la vez**: la forma empareja y `same_index` decide, asi que si
      miraran cosas distintas un indice podria emparejarse y acto seguido declararse
      diferente por algo que el emparejamiento ya habia perdonado. Escribiendo las pruebas
      salio justo ese descuido en la comparacion, que miraba el sentido cuando no debia.

- **Los indices se leen enteros: `INCLUDE` y `WHERE`.** Esto empezo como una funcion que
  faltaba y resulto ser un FALLO.
    - En SQL Server, `key_ordinal` vale **0** en las columnas `INCLUDE`, y la consulta
      ordenaba solo por el. Asi que las incluidas se colaban **delante** de la clave: un
      indice por `(a, b) INCLUDE (c, d)` se leia como si fuese por `(c, d, a, b)`. No era
      que faltara informacion, es que la que habia estaba mal, y el script de
      sincronizacion creaba **otro indice**. En PostgreSQL pasaba algo parecido pero mas
      benigno: `indkey` trae las incluidas detras de la clave, asi que se pegaban al final.
    - Ahora `Index` tiene `include` y `filter` aparte de `columns`. Van **aparte y no
      mezcladas** porque no son lo mismo: por las de `columns` se busca, las de `include`
      solo viajan de paquete, y el `WHERE` cambia **que filas** cubre el indice. Un indice
      por `(a, b) INCLUDE (c)` y otro por `(a, b, c)` ocupan distinto y sirven para
      consultas distintas.
    - Entran tambien en la **forma** con la que se emparejan los indices que bautizo el
      motor. Si no, dos indices distintos con el mismo nombre automatico se habrian
      emparejado como si fueran el mismo y la diferencia se habria perdido.
    - SQLite no tiene `INCLUDE` pero si indices parciales, y `PRAGMA index_list` solo dice
      **si** lo es, no con que condicion. Se saca del DDL con el mismo cuidado que los
      CHECK: fuera de comillas, de comentarios y de parentesis.
    - En PostgreSQL, `indnkeyatts` no existe antes de la 11. Se pide por `to_jsonb` para
      que alli devuelva NULL en vez de romper la lectura entera, y se cae a `indnatts`,
      que en esas versiones es lo correcto porque `INCLUDE` todavia no existia.
    - **Cuarta salvaguarda en `compare_model`:** comparando un MODELO no se miran. El
      disenador todavia no sabe decir ni `INCLUDE` ni `WHERE`, asi que sin esto un indice
      con `INCLUDE` saldria como diferencia y el script lo recrearia **sin** el, dejando la
      base peor de como estaba por algo que el modelo ni siquiera opina. **El dia que el
      disenador aprenda a decirlo, hay que quitar esa salvaguarda**, o seguira callando
      diferencias de verdad.
    - El **orden por columna** (`DESC`) faltaba tambien, y se arreglo justo despues: ver la
      entrada de arriba.

- **Exportar el diagrama como imagen (SVG)**, que es lo que hace falta para meter el
  modelo en un documento, un ticket o un correo. Esta en Base de datos ▸ Exportar diagrama.
    - **Se MIDE el lienzo en vez de volver a calcular donde va cada cosa.** El disenador ya
      coloco las tarjetas, las filas y las lineas; re-deducirlo en el exportador seria
      escribir por segunda vez una maquetacion que ya existe, las dos copias se separarian
      al primer cambio en el CSS y la imagen dejaria de parecerse a lo que tienes delante.
      Asi que las posiciones se leen con `offset*` y los colores y tipografias con
      `getComputedStyle`.
    - Eso ademas resuelve el zoom solo: `offsetLeft` es maquetacion y no lo toca la
      transformacion CSS, asi que al 50 % sale **el mismo SVG byte a byte** que al 100 %.
      Comprobado.
    - **Los controles no salen.** El lapiz, la equis y el asa de arrastre estan ahi para
      manejar la tarjeta; en una imagen que va a un documento solo serian ruido, porque
      nadie puede pulsarlos.
    - Sale **lo que se ve**: el recorte de lo que hay, el area tematica que tengas puesta,
      la vista logica con sus frases verbales o la fisica con tipos, y el tema claro u
      oscuro. Es mas predecible que adivinar lo que querias.

- **Comparar datos de filas en SQL Server**, que hasta ahora solo sabia SQLite. Es la
  misma pestania de siempre; lo que faltaba era el lector de filas.
    - **La conversion a texto la hace el motor, no nosotros**, y es la decision de la
      entrada. Por TCP, tiberius solo sabe decodificar los pocos tipos que salen en las
      consultas del catalogo —enteros, `bit` y cadenas—, asi que un `decimal`, una fecha o
      un `GUID` habrian llegado como NULL y el comparador habria visto diferencias donde
      no las hay. Por ODBC, en cambio, TODO llega ya como texto. Pidiendo
      `CONVERT(nvarchar(max), …)` los dos transportes devuelven exactamente lo mismo y el
      codigo de aqui en adelante es uno solo.
    - Y de paso el formato lo elegimos nosotros. Los estilos no son decorativos: **126 y
      127 son ISO 8601**, que ordena bien y no depende del idioma del servidor; el **1**
      escribe los binarios como `0xABCD`, que es como se vuelven a escribir en el script; y
      el **2** da el float con digitos fijos, para que dos servidores no discrepen por el
      ultimo decimal.
    - El esquema y la tabla van **pegados al texto de la consulta, escapados**, y no como
      parametros: tiberius los escribe `@P1` y ODBC los escribe `?`, y tener dos variantes
      del mismo SQL romperia justo lo que se buscaba. La comilla se duplica, que es como se
      escapa en SQL Server, y hay una prueba con `'; DROP TABLE x --` para que siga siendo
      verdad.
    - El tope de filas es el mismo del nucleo: por encima, la tabla se marca y no se
      compara, porque comparar media tabla es peor que no compararla.
    - **PostgreSQL y MySQL siguen sin leer filas.** Leen esquemas; esto les falta. Se dice
      en el mensaje en vez de prometerlo.

- **Comparar el modelo contra una base de datos real.** Es el caso de uso central de SSDT
  y la razon de que Schemir tenga a la vez comparador y disenador: el modelo es lo que
  QUIERES y la base es lo que HAY, asi que el script sale en la direccion de dejar la base
  como dice el modelo. Base de datos → «Comparar el modelo con una base», y cae en la
  pantalla de comparacion de siempre, con su resumen, su script y su «Sincronizar todo».
    - Por dentro es `compare_databases` con el origen cambiado: en vez de leerlo de un
      servidor, lo manda el disenador. La pantalla de resultados no se toco: el comando
      devuelve lo mismo.
    - **Tres salvaguardas, y van en el comando y no en la pantalla.** Son lo que separa un
      script util de uno que destroza una base, y no pueden depender de que nadie se
      acuerde de marcar una casilla:
        1. **Ni vistas, ni procedimientos, ni funciones, ni disparadores.** El disenador no
           los modela, asi que compararlos diria que TODOS los que tiene la base sobran y
           el script los borraria. No es que no haya diferencia: es que el modelo no opina.
        2. **No borra las tablas que el modelo no menciona** (`keep_extra_tables`). Es
           «DropObjectsNotInSource» de SSDT, que alli viene apagada por lo mismo: lo normal
           es haber dibujado un trozo de la base, y el script no puede llevarse por delante
           las 47 tablas que no has dibujado. Entre dos bases si se borra, que es lo que se
           quiere, y eso no ha cambiado.
        3. **Los parentesis del DEFAULT** (`normalize_defaults`). SQL Server guarda
           `DEFAULT 1` como `((1))`: los pone el, no los escribio nadie. El modelo dice `1`,
           y sin esto CADA columna con valor por defecto saldria como diferencia. Solo se
           quitan los que envuelven la expresion entera —en `(a) + (b)` quitarlos daria
           `a) + (b)`— y lo que va entre comillas no se mira, para que un `'(hola'` no
           descuadre el conteo.
    - Lo otro que podia llenar la pantalla de diferencias falsas era **como se escribe cada
      cosa**: el comparador compara CADENAS. El tipo se compone con `fullType`, que ya era
      el espejo del `format_type` del nucleo. Y el nombre del esquema se pone como lo pone
      el lector de cada motor: `main` en SQLite y el nombre de la base en MySQL, donde el
      esquema ES la base. Sin eso, todas las tablas pareceria que estan solo en un lado.
    - Los indices, foraneas y CHECK sin nombre viajan con `system_named`, y el comparador
      entonces los empareja por su FORMA y no por el nombre. Asi que no hay que inventar
      ninguno, y mejor, porque el inventado no seria el que el motor acabo poniendo.
    - Una columna `uuid` viaja como DEFAULT y no como contador, que es como esta en la base.
    - **Dentro de un area tematica se compara solo esa area**, porque es lo que se esta
      mirando. Es util —desplegar un trozo del modelo— y con la salvaguarda 2 no borra
      nada, pero se escribe en la cabecera para que se vea.
    - La pestania de datos se esconde: un modelo no tiene filas que comparar.

- **Copiar y pegar tablas, tambien de un modelo a otro.** Ctrl+C se lleva las marcadas y
  Ctrl+V las deja en el modelo que tengas abierto, con ids nuevos, nombres que no chocan y
  un poco corridas para que se vean.
    - **No viaja solo la tabla: viaja lo que necesita.** Las relaciones con LOS DOS
      extremos dentro, los dominios a los que apunten sus columnas y el esquema. Una
      columna que apunta a un dominio que en el otro modelo no existe llega coja.
    - Una relacion con un pie fuera no se puede pegar —en el otro modelo no hay a quien
      agarrarla, y recrear la tabla de enfrente seria traerse medio modelo sin que nadie
      lo pidiera—, asi que **se dice al copiar**: «3 tablas copiadas · 1 relacion se queda
      fuera». Enterarse al pegar, viendo que faltan lineas, es enterarse tarde y sin saber
      de que.
    - Vive en `localStorage` y no en una variable, porque entre abrir un modelo y abrir el
      otro cabe perfectamente un cierre del programa.
    - **Un dominio que ya existe con ese nombre no se pisa.** Pegar unas tablas no puede
      cambiarle el tipo a columnas de otras que no has tocado; si los dos no dicen lo
      mismo, manda el del modelo que recibe, y se avisa.
    - Los nombres se desduplican por ESQUEMA, con sufijo `_2`: dos tablas que se llaman
      igual en esquemas distintos no chocan, y el sufijo tiene que seguir siendo un
      identificador porque se escribe tal cual en el `CREATE TABLE`. El nombre de una
      relacion que estaba VACIO se deja vacio, para que se vuelva a calcular con los
      nombres nuevos.
    - **Pegar de un motor a otro no convierte los tipos**, igual que cambiar de motor
      tampoco los convierte: un `uuid` de PostgreSQL no se vuelve `uniqueidentifier` solo
      porque el modelo sea ahora de SQL Server, porque eso seria cambiar las columnas sin
      decirlo. El validador ya lo marca, y ademas se avisa al pegar, que es cuando toca
      enterarse.
    - Lo pegado queda marcado, que casi siempre lo primero que se hace es moverlo, y un
      Ctrl+Z lo quita entero de un golpe.

- **Marcar varias tablas, moverlas juntas y alinearlas.** Ctrl+clic suma y resta,
  Ctrl+E marca todas las que se ven, y arrastrando sobre el lienzo vacio sale un
  recuadro. En el menu Editar: alinear a izquierda, derecha, arriba, abajo y centrar en
  los dos ejes, mas repartir el hueco a lo ancho y a lo alto.
    - **El recuadro se queda con lo que TOCA, no con lo que rodea.** Exigir rodear la
      tabla entera obliga a barridos enormes en un modelo apretado; en ERwin basta rozar.
    - **Pulsar una que ya esta marcada no deshace el grupo**, solo le pasa el mando. Si no,
      arrastrar cinco tablas seria imposible: el propio clic de agarrar dejaria una sola.
    - Al arrastrar en bloque, cada tabla guarda de donde salio y el desplazamiento se
      aplica a SU sitio, no al de la agarrada: asi el grupo conserva su forma.
    - **La referencia al alinear es el borde del grupo, no la tabla principal.** Marcando
      con el recuadro no hay ninguna que sea «la buena», y tomar la ultima pulsada haria
      que el mismo boton diera resultados distintos segun el orden en que se marcaron.
      Alinear a la derecha iguala los BORDES derechos, que con tarjetas de anchos
      distintos no es lo mismo que igualar las esquinas.
    - Repartir deja el mismo hueco entre BORDES y no entre esquinas: con anchos distintos,
      repartir las esquinas deja huecos desiguales a la vista, que es lo que se queria
      arreglar. Los extremos no se mueven, porque son los que marcan el hueco.
    - Se mide con `offsetWidth`, no con `getBoundingClientRect`: el zoom no toca al
      primero y si al segundo, y alinear al 50 % con medidas de pantalla dejaria las
      tablas a mitad de camino.
    - La cuenta de abajo se refresca MIENTRAS se barre, que es cuando dice cuantas te vas
      a llevar. El arbol no: rehacerlo en cada movimiento del raton cuesta demasiado.
    - Ctrl+E y no Ctrl+A, porque Ctrl+A es «seleccionar todo el texto» en cualquier caja.
    - **Dos fallos que salieron al probarlo:**
        - Una tabla en x=0 valia como «sin colocar» (`tbl.x || 20`) y saltaba sola a 20.
          Se veia al arrastrar una hasta el borde izquierdo. Cero es un sitio como otro;
          lo que no es un sitio es `undefined`.
        - Al cargar otro modelo la marca se quedaba pegada, porque los ids se reparten por
          orden (t1, t2…) y el modelo nuevo los reutiliza. Ahora se suelta al CAMBIAR de
          modelo, pero no al deshacer: ahi es el mismo modelo un paso atras, y perder la
          seleccion en cada Ctrl+Z seria perder el sitio donde estabas trabajando.

- **Los CHECK de SQLite.** SQLite no los expone por ningun pragma: el unico sitio donde
  estan es el texto del `CREATE TABLE`, en `sqlite_master.sql`. Asi que se lee.
    - **No es un analizador de SQL** ni lo pretende: busca la palabra CHECK fuera de
      comillas y de comentarios, y se lleva el parentesis que le sigue contando aperturas
      y cierres. Basta, porque lo unico que hace falta es la expresion entera y tal cual
      —el disenador la guarda como texto y la vuelve a escribir igual—, no entenderla.
    - Solo cuenta el CHECK que esta al nivel de la lista de columnas. Mas adentro ya es
      parte de una expresion y mas afuera no hay nada que sea una restriccion de la tabla.
    - Lo que hunde a un buscador ingenuo son los casos raros, y por eso hay once pruebas
      para ellos: un parentesis DENTRO de una cadena (`CHECK (s <> ')')`), que si no se
      salta descuadra el conteo y se lleva por delante todos los CHECK que vengan detras;
      la palabra CHECK dentro de una cadena; la comilla escapada repitiendola
      (`'O''Brien)'`); un identificador entre comillas con un parentesis en el nombre;
      los comentarios `--` y `/* */`; y un DDL sin cerrar, que no debe colgar ni inventar.
    - Tambien el nombre: `CONSTRAINT ck_x CHECK (...)` lo conserva, y una coma por medio
      lo corta, porque ese nombre ya era de otra cosa.
    - **Esto cambia tambien el comparador**, que usa el mismo lector: antes dos bases
      SQLite que solo se diferenciaban en un CHECK salian iguales, porque por los dos
      lados llegaba la lista vacia. Queda fijado en su propia prueba.

- **Traerse una base de datos al disenador** (lo que en ERwin es la ingenieria inversa).
  Modelo → «Leer de una base de datos», y el esquema entero entra como modelo: tablas,
  columnas con su tipo y su nulabilidad, claves primarias, foraneas como relaciones,
  indices y CHECK. Al terminar lo coloca con dagre y lo ajusta a la ventana, porque lo que
  llega de una base no trae posiciones y si no caeria todo en la misma esquina.
    - **La conexion no se vuelve a pedir: son las del comparador.** Montar aqui un segundo
      formulario seria un segundo sitio donde escribir la contrasena y dos sitios donde
      equivocarse de servidor. El submenu ensena a que apunta cada lado y sale apagado el
      que no apunte a nada.
    - El lector ya existia y sabe de los cuatro motores; lo nuevo es un comando que lee
      UNA base —`compare_databases` leia dos— y la traduccion al modelo del disenador.
    - **Los sinonimos se reconocen; los modificadores no se tocan.** PostgreSQL responde
      con `format_type`, que da la grafia del estandar: `varchar(200)` vuelve como
      «character varying(200)». No es otro tipo, es el mismo con su nombre largo. Igual
      `tinyint(1)`, que es como MySQL ESCRIBE `BOOLEAN` —misma declaracion, mismo
      almacenamiento—, y sin reconocerlo cada booleano de una base MySQL entraba con
      error. En cambio «int unsigned» se deja TAL CUAL: quitarle el `unsigned` para que
      encajara con `int` cambiaria la columna sin avisar. Sale con su texto exacto, que es
      SQL correcto, y el validador dice que no lo conoce, que es verdad y se ve.
    - Un sinonimo solo se aplica **si el catalogo del motor de ahora tiene de verdad** el
      tipo al que apunta, asi que nunca puede meter uno que ese motor no tenga.
    - Lo que el motor bautizo solo —indices, foraneas y CHECK con nombre automatico—
      entra **sin nombre**: ese nombre no dice nada y al exportar el destino pondra el
      suyo.
    - Deshacer alcanza a la importacion: un Ctrl+Z devuelve el modelo que habia.
    - De SQLite los CHECK tampoco venian, y **ya vienen** (ver la entrada de arriba).
    - Una prueba en Rust monta una base SQLite de verdad, la lee y comprueba **los valores
      y los nombres de los campos del JSON**: el disenador los lee por su nombre, asi que
      renombrar uno en Rust le romperia el importador sin que nada mas se enterara.
- **Zoom del lienzo.** Ctrl y la rueda, Ctrl+`+` / Ctrl+`-` / Ctrl+`0`, y en el menu Ver
  acercar, alejar, tamano real y **ajustar el modelo**. De 25 % a 200 %, y el porcentaje
  sale en la barra de estado SOLO cuando no esta al 100 %.
    - **Se escala el envoltorio, no cada cosa.** Por eso las lineas no hay que
      recalcularlas: `cardBox` mide con `offsetLeft`/`offsetWidth`, que son medidas de
      maquetacion y a las que una transformacion CSS no toca. El SVG se dibuja en las
      coordenadas de siempre y la escala se lo lleva todo junto.
    - **Son dos capas y no una.** La de dentro lleva la transformacion y mide en
      coordenadas del modelo; la de fuera no lleva ninguna y mide ya en pixeles de
      pantalla. Hizo falta porque el navegador **no encoge la zona por la que se desplaza
      el lienzo** al escalar lo de dentro: con una sola capa, un modelo al 60 % se veia
      entero y aun asi dejaba quinientos pixeles de desplazamiento hacia un hueco vacio.
    - **Lo que si hay que dividir por la escala es el raton**, y son cuatro sitios: mover
      una tarjeta, redimensionarla, tirar una relacion y hacer nacer una tabla donde se
      pulsa. Los tres primeros van por diferencias de pixeles; el cuarto por un punto, y
      ese sale ahora de `dzPunto`, que resta la esquina del envoltorio y divide. Probado a
      50 %, 100 % y 200 %: cien pixeles de raton mueven doscientos al 50 % y cincuenta al
      200 %, y la tabla nace donde se pulsa en las tres.
    - De paso se arreglo **el auto-layout, que media con `getBoundingClientRect`**
      —pixeles de pantalla, que la escala encoge—: con el lienzo al 50 % colocaba con
      tarjetas de la mitad de ancho. Ahora mide con `offsetWidth` y da el mismo resultado
      a cualquier escala.
    - La rueda **deja quieto el punto que hay debajo del raton**. Sin eso, acercar aleja de
      lo que estabas mirando: la esquina se queda fija y lo que tenias delante se va.
    - «Ajustar» **nunca agranda** —un modelo de dos tablas al 300 % se lee peor, no mejor—
      y redondea **hacia abajo**: medio punto porcentual de mas basta para que deje de
      caber, que es lo unico que ese boton promete.
- **Buscar en el modelo (Ctrl+F).** Una caja encima del arbol que lo filtra: tablas,
  columnas, relaciones, dominios, areas y problemas. Pulsar un resultado lo selecciona, y
  de llevar el lienzo hasta el ya se encargaba `dzSelect`, asi que **buscar y llegar son
  el mismo gesto** y no hizo falta una lista de resultados aparte.
    - **El filtro vive en `treeItem`**, no en cada grupo. Hay seis grupos, y cada uno
      filtrando por su cuenta serian seis sitios donde el filtro puede acabar siendo
      distinto.
    - Una tabla se encuentra **por el nombre de sus columnas** aunque ella no se llame asi:
      buscar `email` lleva a la tabla que la tiene.
    - **Sin tildes y sin mayusculas**: quien busca «articulo» encuentra «Articulo», porque
      quien escribe deprisa no pone la tilde.
    - Mientras se busca **todos los grupos salen abiertos** —uno cerrado esconderia justo
      lo que se busca— sin tocar lo que estaba guardado, y la cuenta de cada grupo pasa a
      ser la de lo encontrado: decir «Tablas 40» y ensenar dos es decir dos cosas a la vez.
    - El lienzo NO se filtra: esconder tablas al escribir dejaria relaciones colgando de
      cajas que no estan.
- **Los ejemplos, bien escritos y bien traducidos.** El texto en espanol iba sin tildes
  («Articulo», «Codigo», «Numero de linea») al reves que el resto del programa, y la frase
  de la relacion no se traducia: en un modelo cargado en ingles las tablas se llamaban
  «Author» y «Article» pero la linea entre ellas se leia «lo escribe». Ahora la frase pasa
  por `ejTexto` como el resto del texto.
- **Que una base enorme no tumbe el programa.** Dos arreglos en la capa de datos, de los
  que salieron al mirar que pasaria con una tabla de millones de filas.
    - **El tope de filas sube al nucleo** (`DATA_ROW_CAP`). Vivia en el lector de SQLite,
      que es el unico escrito, pero el tope no es un detalle de SQLite: es lo que impide
      cargar una tabla entera en memoria DOS VECES, una por cada lado. El dia que se
      escriba el lector de PostgreSQL, quien lo escriba no tiene por que saber que en otro
      fichero habia un numero. Va con `DataTable::too_big`, que devuelve la tabla con sus
      columnas y su clave y sin filas: comparar contra cero filas diria que sobra todo lo
      del otro lado, que es peor que no comparar.
    - **El script deja de crecer sin tope** (`DML_STMT_CAP`, 20 000 sentencias). Un millon
      de diferencias daba un texto de cientos de megas que se serializa ENTERO para cruzar
      hacia la interfaz, y ahi es donde el programa se cae. Las **cuentas siguen siendo
      exactas** —se cuentan todas las diferencias—; lo que se corta es el texto.
    - Se corta **por sentencias enteras**, nunca a mitad de un `INSERT`, y el script lo
      dice en su propia cabecera, como los errores del disenador: quien copie el texto y lo
      ejecute lee ahi por que su destino se quedo a medias. En pantalla el aviso sale junto
      al boton de aplicar, porque quien lo pulsa no ha leido la cabecera.
- **Nivel de detalle, como el de ERwin.** Un diagrama de veinte tablas no se lee con todas
  las columnas a la vista. Tres niveles en el menu Ver: **Todo**, **Solo las claves** y
  **Solo el nombre**.
    - Clave es la primaria **y la foranea**. Esconder las foraneas dejaria una linea entre
      dos tablas sin decir por que columna va, que es justo lo que se mira al bajar el
      detalle.
    - **Se esconde con CSS y no quitando filas**: las agarraderas de las relaciones cuelgan
      de la fila, y una tarjeta que pierde sus columnas pierde por donde se tira para
      unirla con otra. Escondidas siguen ahi en cuanto se vuelve a subir el detalle.
    - El **alto puesto a mano solo manda cuando se ensena todo**: guardado para una tabla
      de quince columnas, dejaria la tarjeta igual de alta ensenando solo el nombre.
    - Es una preferencia de la VENTANA y no del modelo: no viaja en el XML, porque el nivel
      al que uno mira un diagrama no es parte de lo que el diagrama dice.
- **Deshacer y rehacer (Ctrl+Z, Ctrl+Y).** Hasta ahora un arrastre mal dado o una tabla
  borrada sin querer no tenian vuelta atras, y eso en un modelador se nota enseguida.
    - La historia guarda **estados enteros del modelo y no las acciones** que lo cambiaron.
      Hay sesenta y pico sitios que tocan el modelo; pedirle a cada uno que sepa deshacerse
      a si mismo serian sesenta y pico oportunidades de olvidarse, y la que se olvidara
      romperia la pila para todas las demas. En cambio todos pasan por `saveDesign`, asi
      que la fotografia se hace ahi y no hay nada que recordar al anadir la proxima accion.
    - **Los cambios seguidos cuentan como uno.** Escribir un nombre guarda una vez por
      tecla; si no se juntaran, deshacer iria letra a letra, que no es deshacer sino volver
      a escribir. Se juntan los que se pisan dentro de 600 ms: en cuanto hay una pausa,
      empieza un paso nuevo.
    - Lo que se restaura **pasa por `migrateDesign`** como cualquier modelo que entra de
      fuera: un estado guardado antes de anadir un campo no lo trae, y el resto del
      programa da por hecho que esta.
    - El atajo **no suena mientras se escribe en una caja ni con un dialogo abierto**: ahi
      Ctrl+Z es el de la caja, que es lo que uno espera, y deshacer el modelo por debajo de
      un dialogo lo dejaria ensenando una tabla que ya no existe.
    - Comprobado: borrar una tabla se lleva por delante sus dos relaciones, y un solo
      deshacer devuelve el modelo **identico** al que habia.
- **Organizar automaticamente.** Un modelo que llega de un XML ajeno, o uno al que se le
  han ido anadiendo tablas, acaba con las cajas donde cayeron. El boton pone las tablas en
  capas con dagre, **los padres arriba**, que es el sentido en que se leen las
  dependencias. Comprobado en los tres ejemplos: de dos solapes a cero.
    - **Se MIDEN las tarjetas pintadas** en vez de fiarse del tamano guardado: lo alta que
      es una tabla depende de cuantas columnas se esten ensenando, y eso cambia entre la
      vista logica y la fisica. Colocar con el alto de la otra vista deja huecos o solapes.
    - **Solo mueve lo que se esta viendo.** Dentro de un area la posicion se guarda EN EL
      AREA, asi que organizar «Ventas» no descoloca «Almacen»: cada area tiene su propia
      disposicion, que es justo para lo que estan.
    - Al terminar lleva el lienzo arriba a la izquierda. Sin eso uno organiza el modelo y
      se queda mirando el hueco donde estaban las tablas antes.
- **Barra de menus y fila de iconos, como ERwin.** El menu Modelo de antes se queda
  corto en cuanto hay mas de media docena de cosas que colgar, asi que la parte de arriba
  pasa a tener las dos filas que tiene un modelador de verdad: **menus arriba** (Modelo,
  Insertar, Ver, Base de datos) y **debajo los iconos** de lo que se pulsa a cada rato
  —tabla nueva, esquema nuevo, logico/fisico, dialecto, version y exportar—, cada uno
  diciendo su nombre al posarse encima.
    - **Solo hay un menu abierto en todo el programa**, y vive en una variable de modulo y
      no dentro de cada boton. Es lo que permite que, con uno abierto, pasar por encima de
      otro lo cambie —que es como se comporta una barra de menus de verdad— sin que los
      botones tengan que conocerse entre si.
    - **Los submenus salen de la misma funcion que pinta el menu**, llamandose a si misma,
      asi que un submenu puede tener otro sin que haya nada que anadir. Se cuelgan de la
      caja del padre, que ya esta posicionada, de modo que su sitio se calcula con el
      `offsetTop` de la opcion y no hay que arrastrar coordenadas de pantalla de un nivel
      al siguiente.
    - **Las opciones se piden al ABRIR y no al montar.** Por eso «Guardar» sale apagado
      cuando no hay tablas, y por eso el dialecto y la version que estan puestos salen con
      su marca de visto, sin que haya que acordarse de refrescar el menu desde los diez
      sitios que tocan el modelo.
    - **El submenu de dialecto y el de version se leen del propio desplegable de la barra**
      en vez de rehacer la lista. Quien sabe de motores los llena una vez; copiar esa
      logica en el menu seria tener dos sitios donde equivocarse.
    - Las etiquetas de los menus llevan `data-i18n` y las opciones se piden con `t()` cada
      vez, asi que el cambio de idioma las alcanza a todas sin codigo aparte.
- **Un menu Modelo, y la barra en una fila.** Eran diez controles y se partia en dos filas.
  Vaciar, abrir, guardar y los tres ejemplos —lo que no se toca mientras se modela— entran
  en **Modelo ▾**, con un separador entre el archivo y los ejemplos. **Exportar ▾** se queda
  fuera porque es lo que mas se pulsa, y meterlo dentro habria costado un gesto cada vez.
  Sin submenus a proposito: todo se ve de un vistazo y nada queda a dos niveles.
- **Ejemplos: el programa se explica con un modelo delante.** Un diseñador vacío no se
  entiende: hay que dibujar media hora para ver de qué es capaz. El botón **Ejemplos** trae
  tres modelos hechos —**seguridad** (usuario, rol, permiso y sus dos tablas de cruce),
  **ventas** (cliente, pedido, línea y producto) y **contenido** (autor, artículo,
  etiquetas)— con sus relaciones dibujadas, sus claves compuestas, sus índices, sus valores
  por defecto, sus comprobaciones y sus definiciones escritas.
    - **No traen motor dentro.** Un ejemplo guardado con `uniqueidentifier` y abierto en
      PostgreSQL no es un ejemplo, es un modelo con cinco errores, y lo primero que uno ve
      al probar el programa no puede ser la rama de problemas en rojo. Así que el ejemplo
      se arma contra el catálogo del motor que esté puesto: el contador sale
      `IDENTITY(1,1)` en SQL Server, `GENERATED BY DEFAULT AS IDENTITY` en PostgreSQL,
      `AUTO_INCREMENT` en MySQL y `AUTOINCREMENT` en SQLite, y la fecha de hoy se escribe
      `GETDATE()`, `now()` o `CURRENT_TIMESTAMP` según toque.
    - El sí/no se escribe según el TIPO que salga y no según el motor: un `boolean` quiere
      `true` y un `bit` quiere `1`. Y `boolean` se busca ANTES que `bit`, porque en
      PostgreSQL `bit` es una cadena de bits y no un sí/no.
    - Los tres modelos pasan la validación sin un solo error en los cuatro motores. Las
      tablas de cruce llevan índice en la segunda columna de la clave, que la clave no
      cubre: es lo que hace falta para ir de la otra punta sin recorrer la tabla entera, y
      el ejemplo está para enseñar eso también.
- **Un solo botón de Exportar, con lo que hay dentro.** Eran dos botones en la barra, uno
  por formato, y cada formato nuevo era un botón más en una barra que ya se partía en dos
  filas. Ahora es **Exportar ▾** con SQL y Prisma dentro, cada uno con una línea que dice
  qué es. Sin tablas las dos salen apagadas y explicando por qué, en vez de no hacer nada
  al pulsarlas, que es lo que hacían antes.
- **El panel del modelo se puede estrechar, y ya no se ensancha solo.** La hoja de estilo
  le daba 236 píxeles, pero sin `min-width: 0` manda la regla automática de los elementos
  flexibles y es el CONTENIDO el que decide: bastaba un problema largo —«serial está
  desaconsejado; mejor integer GENERATED BY DEFAULT AS IDENTITY»— para que el árbol se
  llevara 686 píxeles y el lienzo se quedara sin sitio. Con el mínimo a cero manda el ancho
  dado y el texto que no cabe se corta con puntos suspensivos, que ya estaban puestos en la
  hoja y no llegaban a usarse nunca. Encima el borde es ahora una agarradera: se arrastra
  para darle el ancho que uno quiera, doble clic lo devuelve al de siempre y el ancho se
  recuerda. Se guarda aparte del modelo, porque quien lo abra en otra pantalla querrá el
  ancho de SU pantalla.
- **Definiciones: el modelo explica para qué sirve cada cosa.** Un modelo que solo dice
  cómo se llaman las tablas sirve para crearlas y no para entenderlas, que es el problema
  real seis meses después. Cada tabla y cada columna llevan la suya.
  - La de la **columna** es una pista más de la rejilla, y **en las dos vistas**. Es lo único
    del editor que no es ni del negocio ni del motor sino de los dos: en lógico explica el
    concepto, al lado del nombre de negocio, que es justo el par que se lee junto —cómo se
    llama esto y qué es—; en físico viaja al comentario de la base. De **una línea**, porque
    es una pista de rejilla y porque un comentario de columna de verdad es una frase.
  - La de la **tabla** es un recuadro de varias líneas debajo del nombre: es un párrafo, no
    una pista, y es lo primero que alguien quiere leer de una tabla que no conoce. También
    en las dos vistas, porque explicar qué es una tabla no es ni cosa del negocio ni cosa
    del motor.
  - En el lienzo no caben escritas, así que salen en el **aviso emergente**: al pasar por
    encima de una tabla se lee su definición, y al pasar por una columna, su tipo y su
    definición. Es lo que se quiere saber de una tabla que no se conoce, y no obliga a abrir
    el editor para averiguarlo.
  - **Cada motor las guarda en un sitio distinto**, y ahí está casi todo el trabajo.
    PostgreSQL tiene `COMMENT ON TABLE` / `COMMENT ON COLUMN`, sentencias aparte que van al
    final porque necesitan la tabla ya creada. SQL Server las guarda como **propiedad
    extendida** (`sp_addextendedproperty` con `MS_Description`), que es larga de escribir
    pero es donde la va a buscar SSMS y lo que escribe SSDT. MySQL las lleva **dentro** del
    `CREATE TABLE`: `COMMENT '…'` pegado a la columna y `COMMENT='…'` detrás del paréntesis.
    SQLite **no tiene dónde guardarlas**, pero conserva el texto del `CREATE TABLE` tal cual
    en `sqlite_master`, así que un comentario de SQL sobrevive ahí: es lo más parecido a
    documentar que ese motor permite. Va **delante** de la columna y en su propia línea, no
    detrás, porque las columnas se unen con una coma al final y un `-- …` al final de la
    línea se comería esa coma y partiría el `CREATE TABLE` en dos.
  - En **Prisma** salen como `///`, con tres barras: `//` es un comentario del archivo y
    `///` viaja al cliente generado, que es donde lo tiene delante quien escribe la consulta.
  - En el XML la de la tabla va en un **elemento** `<note>` y no en un atributo, porque
    puede llevar saltos de línea y un atributo de XML los convierte en espacios al leerlo.
    La de la columna es de una línea y sigue cabiendo en su atributo.
  - La validación añade el único tope que merece avisarse: **MySQL corta** la definición de
    la tabla a 2048 caracteres y la de la columna a 1024, al crear y sin decir nada.
- **Valores por defecto y comprobaciones.** Una tabla sin ellos es la mitad de una tabla:
  el tipo dice qué cabe en la columna y el `DEFAULT` y el `CHECK` dicen qué vale de verdad,
  que es donde se queda un diseñador que solo sabe de tipos y claves.
  - El **valor por defecto** es una pista más de la rejilla del editor, entre el generador
    y `PK`. Se escribe **tal cual va al SQL** —`0`, `'A'`, `GETDATE()`—, como el tipo libre:
    la función que da la fecha de hoy se llama distinto en los cuatro motores y traducirla
    sería inventar un dialecto propio que no conoce nadie. Lo que sí se vigila es que el
    valor tenga **un solo dueño**, así que la casilla no se deja escribir en dos casos y en
    los dos enseña lo que va a salir: con **generador** —el contador y el uuid ponen ellos
    el valor— y con **dominio**, porque el valor por defecto viaja con el tipo. Un dominio
    `Dinero` que es `decimal(18,2)` y empieza en 0 lo es entero, y partirlo obligaría a
    repetir el 0 en cada columna que lo use; se cambia en el dominio y lo siguen todas, por
    el mismo camino que ya seguían el tipo y el generador.
  - Las **comprobaciones** van en una lista **de la tabla**, debajo de los índices, y no una
    por columna: en SQL un `CHECK` es una restricción de la tabla aunque se escriba pegada a
    una columna, y `alta <= baja` nombra dos y no es de ninguna de las dos. Tenerlo también
    por columna sería el mismo concepto en dos sitios, y entonces habría que explicar en
    cuál de los dos mirar. Cada fila es un nombre y una condición; el **nombre no hace
    falta** —sin él sale `ck_pedido_1`, por su sitio en la tabla y no por lo que diga la
    condición, que se reescribe— pero sale **siempre nombrada**: una restricción sin nombre
    la bautiza el motor con uno distinto en cada base, y entonces no hay forma de soltarla
    desde un script. Salen dentro del `CREATE TABLE`, detrás de la primaria y delante de las
    foráneas, que es el orden en que se leen: quién es la fila, qué valores admite y a quién
    apunta.
  - En **Prisma** el literal tiene que cuadrar con el tipo que Prisma le da a la columna, no
    con cómo está escrito: `DEFAULT 1` en un `bit` es correcto en SQL Server y `@default(1)`
    en un `Boolean` no compila, así que sale `@default(true)`. `GETDATE()` pasa a `now()`,
    pero las formas en **UTC** —`SYSUTCDATETIME()`, `GETUTCDATE()`— se quedan en
    `dbgenerated`, porque el `now()` de Prisma es la hora de la base y cambiarles el huso por
    el camino sería mentir. Un texto **sin comillas** tampoco se entrecomilla aquí: en SQL
    `DEFAULT pendiente` no guarda la palabra —el motor busca una columna con ese nombre—, y
    arreglarlo solo en Prisma dejaría a los dos exportadores contando cosas distintas del
    mismo modelo. Para eso está el aviso. Las comprobaciones Prisma no las modela: se
    escriben como comentario, para que quien lea el schema sepa que la regla existe y que
    tiene que ponerla él, en vez de descubrirlo con los datos ya malos.
  - La validación añade cinco cosas: una comprobación con el **nombre repetido** —error, que
    esa sí la rechaza el motor: dos restricciones no pueden llamarse igual en el mismo
    esquema—, una **vacía** —aviso y no error, porque una comprobación sin condición no se
    escribe en el script y el motor no llega a verla: lo que pasa es que la fila está ahí
    sin hacer nada—, una que **no nombra ninguna columna de su tabla** —la condición no se
    interpreta, que es de cada motor, pero una que no menciona nada de la tabla es casi
    siempre un nombre mal escrito—, el valor por defecto **con dos dueños** —solo llega por
    un XML de fuera, porque en pantalla la casilla no se deja— y el descuido clásico, el
    **texto sin comillas**. Y una nota del motor, **una vez por modelo y no por tabla**:
    MySQL hace cumplir las comprobaciones desde 8.0.16 y MariaDB desde 10.2.1, y antes las
    acepta sin aplicarlas, que es peor que no tenerlas porque el modelo dice una cosa y la
    base hace otra.
- **Índices**, que es lo que separa un dibujo de un modelo físico: hasta ahora el diseñador
  sabía poner claves y foráneas y nada más, y un esquema real necesita índices desde la
  primera tabla. Van **debajo de las columnas, en el mismo diálogo** —un índice es una
  propiedad física de la tabla y se decide mirando sus columnas, no en otra ventana— y no
  se enseñan en lógico, igual que el esquema y el tipo del motor. Una fila por índice: el
  nombre, `único`, y las columnas **en orden**, porque en un índice el orden es la mitad
  del índice. El **nombre se puede escribir pero no hace falta**: sin él sale
  `ix_pedido_fecha`, y el marcador de posición lo enseña para que se vea que dejarlo vacío
  no es dejarlo sin nombre. `CREATE [UNIQUE] INDEX x ON t (a, b)` se escribe igual en los
  cuatro motores, así que no hay nada que ramificar; lo que cada uno añade por su cuenta
  —el `INCLUDE` de SQL Server, los parciales de PostgreSQL, el `DESC` por columna— no se
  modela todavía. En Prisma salen como `@@index` / `@@unique`. Borrar o renombrar una
  columna **arrastra a sus índices**, igual que a sus relaciones, y el índice que se queda
  sin ninguna se va con ellas. La validación añade tres cosas: dos índices con el mismo
  nombre (error), un índice que **repite la clave primaria** —que ya trae el suyo, y el
  motor mantendría los dos— y, sobre todo, **la foránea sin índice**: el padre tiene el
  suyo porque es su clave y la hija no tiene ninguno, así que cada join y cada borrado del
  padre recorren la tabla entera. Vale cualquier índice que **empiece** por esas columnas
  —lo que venga detrás no estorba, pero uno por `(b, a)` no sirve— y también la primaria
  si empieza por ellas, que es lo que pasa en una relación identificadora.
- **El nombre físico se deriva del lógico**, el estándar de nomenclatura de ERwin. El
  modelo lógico se escribe en el idioma del negocio —«Pedido de venta»— y la base lo
  quiere en el suyo —`pedido_venta`—; escribirlo dos veces a mano es de donde salen las
  incoherencias de un modelo grande: `cod_cliente` en una tabla y `codigocli` en la
  siguiente, sin que nadie lo decidiera. Se elige la **forma** (`pedido_venta`,
  `PEDIDO_VENTA`, `pedidoVenta`, `PedidoVenta`, `pedidoventa` — la etiqueta ES el
  ejemplo, porque «snake_case» no le dice nada a casi nadie) y un **largo máximo**. Los
  **acentos se caen** (`Año de alta` → `ano_alta`): nadie que escribe «Año» en el modelo
  lógico está pidiendo entrecomillar la tabla para siempre. Un nombre que empezara por
  cifra lleva `_` delante, porque ningún motor lo acepta. El **glosario** traduce palabra
  a palabra (`identificador` → `id`) y, **sin abreviatura, la palabra se cae**: así las
  vacías —`de`, `del`, `la`— son entradas normales del glosario y no una lista escondida,
  se ven, se quitan y se les añaden las de cada casa. Se siembran solas en el idioma de la
  interfaz, para que «Pedido de venta» dé `pedido_venta` sin configurar nada. **Todo se
  calcula y se enseña antes de tocar nada**, con el nombre de ahora y el propuesto
  enfrentados: renombrar media docena de tablas es de las pocas cosas que no se deshacen
  mirando el lienzo. Lo que **choca** con otro nombre se marca y NO se aplica —ponerle un
  `2` detrás sería inventar un nombre que no eligió nadie, y el choque casi siempre dice
  que los dos nombres lógicos son el mismo—. Al aplicar, **las relaciones siguen a las
  columnas**: renombrar `pedido.id` a `numero` reescribe el `REFERENCES`. Las columnas de
  una tabla se renombran todas a la vez y las relaciones se arreglan después con el mapa
  entero, porque de una en una dos columnas que se intercambian el nombre se pisarían a
  mitad de camino. Las reglas viajan en el XML: el glosario de una casa no se vuelve a
  escribir en cada equipo.
- **Áreas temáticas: un recorte del modelo**, las *subject areas* de ERwin. Con cuarenta
  tablas en el lienzo, la conversación de hoy es sobre seis; un área guarda una lista de
  tablas y **nada más**, así que no es una copia ni un modelo aparte: borrar un área no
  borra ninguna tabla, y una tabla puede estar en varias a la vez. **Cada área coloca sus
  tablas a su manera**, como los diagramas de ERwin —en «Ventas» pones seis donde se lean
  y en «Almacén» la misma `producto` cae en otro sitio—; con una sola posición global,
  abrir un área de seis tablas dejaba la pantalla llena de los huecos de las otras
  treinta y cuatro, y entonces el recorte no servía para lo único que sirve: leerse. La
  primera vez que una tabla aparece en un área se cae a su sitio del modelo entero, así
  que el área empieza como ya estaba menos lo que no se ve. El **tamaño** sí es uno solo:
  lo ancha que tiene que ser una tabla para que se lean sus columnas es igual en todas
  partes. **El script NO cambia:** el SQL se genera siempre del modelo entero, porque un
  script que dependiera de dónde estás mirando sería una trampa —la foránea a una tabla
  que quedó fuera fallaría al ejecutarlo— y es la misma regla que ya siguen lógico y
  físico. Lo mismo la validación: un problema en una tabla que ahora no se ve rompe el
  script igual, así que se sigue listando, y pulsarlo **sale del recorte** para llevarte a
  ella. Dentro de un área la ✕ **quita del área**, no borra del modelo: lo que se quita de
  una vista no se borra de lo que la vista mira. Una tabla creada con un área delante
  entra en ella sola, porque si no nacería fuera de lo que estás viendo. Las relaciones
  con un extremo fuera no se pueden dibujar, así que **la barra las cuenta**: no verlas se
  parece demasiado a que no existan. El editor enseña el modelo completo con una casilla
  por tabla, un filtro, y **«+ las relacionadas»**, que trae las que tienen una relación
  directa con las marcadas —un salto y no todos, porque encadenando se acaba trayendo el
  modelo entero, que es justo lo que el área venía a evitar—.
- **El modelo se valida contra el catálogo del motor.** La lista que ERwin saca al validar,
  con la diferencia que es la razón de ser de Schemir: aquí el motor y su versión forman
  parte de la pregunta. `varchar` sin longitud se escribe igual de bien en cualquier parte y
  SQL Server lo acepta dándole UNO, así que la tabla se crea sin una queja y el error
  aparece meses después al guardar el primer nombre; en PostgreSQL ese mismo `varchar` es
  legítimo y significa «sin límite». Eso no lo ve quien lee el script: lo ve quien conoce el
  catálogo, y el catálogo ya está cargado. Encuentra tipos que el motor no tiene, tipos que
  exigen una versión más nueva que la elegida —y dice **cuál** columna, que es lo que la
  nota de la barra no decía—, longitudes que faltan o que pasan del máximo, precisión y
  escala imposibles, columnas repetidas, tablas sin nombre, sin columnas o sin primaria, y
  foráneas con los dos lados de distinto tipo, apuntando a media clave o a una tabla que no
  tiene ninguna. Dos niveles y no cinco: **error** es lo que el motor va a rechazar,
  **aviso** es lo que funcionará pero probablemente no es lo que se quería. Nada de esto
  BLOQUEA generar el script —un diseñador que no deja mirar el SQL hasta que todo esté
  perfecto estorba justo cuando más falta hace ver por dónde va la cosa—: los errores se
  escriben en la cabecera del script, así que si alguien lo copia y el motor lo rechaza, el
  propio script dice por qué. En el árbol salen al final y **solo si hay alguno**, porque una
  rama que anuncia cero problemas en todos los modelos deja de leerse, y entonces tampoco se
  lee el día que marca tres. Un clic lleva al objeto y dos lo abren para arreglarlo.
- **Frases verbales: el diagrama se puede leer en voz alta.** Dos por relación, una por
  sentido, porque las dos se leen y no dicen lo mismo: «Pedido de venta contiene Línea del
  pedido» y «Línea del pedido pertenece a Pedido de venta». Cada una va pegada al extremo
  del que habla —en medio no se sabría cuál es cuál— y con un borde del color del lienzo
  por debajo, que es lo que las deja legibles cuando cruzan otra línea. Salen en lógico,
  donde el árbol nombra la relación por su frase y no por un nombre de restricción que no
  le dice nada a quien la está leyendo. El diálogo las pide solo en lógico, y aceptar el
  de físico —que no las trae— no las borra.
- **Dominios: tipos con nombre, reutilizables.** Se define `Codigo = varchar(500)` una vez
  y las columnas apuntan a él; se cambia el dominio y lo siguen todas, el script incluido.
  El dominio es el dueño del tipo y la columna guarda una copia que se refresca antes de
  que nadie la lea —como `normalizeAuto`—, porque `col.type` lo leen el exportador de SQL,
  el de Prisma, el cálculo de la versión mínima y la tarjeta, y dejar la copia al día
  cuesta una pasada en vez de acordarse del dominio en cada uno de esos sitios. Quitar un
  dominio no cambia el tipo de nadie: las columnas se quedan con el que tienen y solo
  pierden el vínculo, porque ordenar no es tirar trabajo. En lógico la columna se lee
  `Sucursal: Codigo`, que es la única forma de tipo que significa algo en esa vista.
- **La clave primaria lleva su llave**, dibujada y no un emoji: a diez píxeles un emoji
  sale borroso, de un color que no se puede cambiar y distinto en cada sistema. Las filas
  que no son clave llevan el mismo hueco vacío, para que los nombres empiecen todos en la
  misma columna.
- **Lógico y físico: el mismo modelo visto dos veces**, como el conmutador de ERwin. Se
  cambia de vista y el lienzo pone `Pedido de venta · Fecha de emisión` donde ponía
  `dbo.pedido · fecha`. Lo físico sigue siendo la identidad: las relaciones apuntan a
  columnas por su nombre físico y el script se escribe con él, así que un nombre de
  negocio es un rótulo y no puede romper nada —comprobado: escribir uno no mueve ni una
  letra del SQL—. En lógico no se enseñan tipos de motor ni esquemas, porque ninguna de
  las dos cosas existe en un modelo de negocio, y una columna sin nombre lógico se cae al
  físico para que un modelo al que nunca se le pusieron nombres de negocio se vea igual en
  las dos vistas.
- **La vista manda qué nombre se ve Y cuál se escribe.** En lógico el editor escribe el
  nombre lógico y esconde el tipo y el generador; en físico es exactamente el de siempre.
  Si se vieran los dos nombres a la vez habría que explicar cuál es cuál en cada caja.
- **La vista no viaja en el XML**: es de quien mira, no del modelo. Un archivo que se pasa
  a otra persona no debe decidir por ella en qué vista lo abre.
- **La tabla lleva color**, como las entidades de ERwin, para agrupar lo que va junto. El
  modelo guarda el NOMBRE del color y no el píxel: un `#1b5e20` elegido sobre fondo blanco
  es texto negro sobre negro en cuanto se pasa al tema oscuro, así que cada tema tiñe su
  propia superficie con ese tono y se lee en los dos. La cabecera lleva la carga y el
  cuerpo un velo, porque un relleno saturado detrás de quince líneas de texto no se lee en
  ninguno. La lista es corta a propósito: el color sirve para agrupar, y dieciocho verdes
  distintos no agrupan nada. El árbol enseña el mismo punto que la tarjeta.
- **La paleta: se elige el tipo antes de arrastrar**, como en ERwin. Identificadora, no
  identificadora o muchos a muchos. La identificadora mete la clave heredada DENTRO de la
  primaria de la hija —línea continua y esquinas redondeadas— y la otra la deja fuera. El
  tipo no se guarda en ninguna parte: ES dónde están las columnas, así que el rótulo no
  puede decir una cosa mientras el modelo dice otra. Cambiarlo en el diálogo mueve las
  columnas de verdad. La herramienta se usa una vez y vuelve la flecha, para no tener que
  acordarse de desarmarla antes de mover una tabla.
- **El muchos a muchos crea la tabla puente**, que es como se escribe en una base de
  datos: clave sustituta propia y las dos foráneas fuera de la primaria, la forma que
  tienen las demás tablas del diseñador. Marcar PK en las dos columnas la convierte en la
  otra forma, la de primaria compuesta.
- **La clave heredada no pisa la de la hija.** Con la clave sustituta que pone el
  diseñador todas las tablas tienen una columna `id`, y heredar `id` sobre `id` habría
  convertido la propia clave de la hija en foránea; ahora se propone `idRol`, con el
  nombre del padre detrás. Es el «rolename» de ERwin.
- **El modo diseño es un sitio de trabajo, no una página.** Se queda con la ventana
  entera: árbol de objetos a la izquierda —tablas, relaciones y esquemas, cada rama con su
  cuenta—, el lienzo llenando el resto y una barra abajo que dice qué hay seleccionado.
  Es el Model Explorer de ERwin sin las barras grises de 2005. El árbol y el lienzo son
  dos vistas de lo mismo: señalar en una se ve en la otra, un clic selecciona y dos abren.
  El modo comparar sigue siendo la página centrada de siempre, que es lo que le va a un
  informe que se lee de arriba abajo.
- **El editor de la tabla es una rejilla y usa el ancho de la pantalla.** Cada tipo trae
  controles distintos —`varchar` tiene longitud y MAX, `uniqueidentifier` no, `decimal`
  tiene precisión y escala—, así que con filas flexibles cada una salía de un ancho y
  nada quedaba en columna. Con pistas fijas y una cabecera, lo que a una fila no le toca
  deja su hueco y el resto no se mueve: se lee como la tabla que es.
- **Pensado para un modelo de verdad: una columna, una línea.** La entidad escribe cada
  columna como la escribe ERwin —`Nombre: varchar(500) NOT NULL`— y no el nombre a un lado
  peleando con el tipo al otro por el ancho de la caja. Quince columnas —que es lo que
  tiene una tabla de verdad— caben en una caja pequeña y no se recorta ninguna. El orden
  es el del DDL, para que lo que se lee en el diagrama sea lo que va a salir en el script.
- **Las líneas van en ángulo recto**, no en diagonal. Una diagonal entre dos cajas cruza
  por encima de todo lo que haya en medio, y con quince tablas en medio hay siempre algo.
- **La tarjeta se estira también a lo alto.** Con un alto puesto, la lista de columnas se
  desplaza dentro y la clave primaria se queda siempre a la vista: una tabla de treinta
  columnas cabe en la caja que uno le dé en vez de taparlo todo. Doble clic en la esquina
  y vuelve a su tamaño natural. El alto viaja en el XML como el ancho.
- **La entidad del lienzo es una vista, no un formulario**, como en ERwin: la clave
  primaria en el compartimento de arriba separada por una línea, marcas `(FK)`, y esquinas
  redondeadas cuando la entidad depende de otra para identificarse. **Doble clic** abre el
  editor de la tabla, que es donde se escribe y donde las columnas tienen sitio. Las
  líneas llevan **pata de gallo** en el lado «muchos» y van **discontinuas cuando la
  relación no identifica** a la hija. Todo eso se deduce del modelo: quitarle la clave a
  una columna foránea cambia sola la línea y las esquinas.
- **Claves que se rellenan solas:** un contador (`IDENTITY(1,1)`, `AUTO_INCREMENT`,
  `GENERATED BY DEFAULT AS IDENTITY`, `AUTOINCREMENT`) o un identificador único que genera
  el motor (`NEWSEQUENTIALID()`, `gen_random_uuid()`). Cada uno se ofrece solo sobre los
  tipos que ese motor admite de verdad, y la clave de una tabla nueva nace con el tipo
  uuid propio del motor donde lo hay —en SQL Server, `uniqueidentifier`— y con contador
  donde no (MySQL lo guardaría en `char(36)` y SQLite no trae generador). SQLite recibe
  además su trato aparte: el `AUTOINCREMENT` va dentro de la columna, pegado a
  `INTEGER PRIMARY KEY`, que es lo único que ese motor acepta.
- **Versión mínima del motor, calculada y no supuesta:** cada tipo guarda la versión en que
  apareció, se elige una versión objetivo y el diseñador avisa del tipo que es más nuevo
  que ella. El SQL exportado declara la versión que el modelo exige de verdad.
- **El modelo se guarda y se abre en XML**, así que se comparte, entra en git y se lee a
  ojo; y se exporta a **SQL** (SQL Server / PostgreSQL / MySQL / SQLite) y **Prisma**.
- **Conexiones recientes** y **guardar / abrir una comparación** (`.ddcmp`), ambas sin
  guardar contraseñas.
- **Interfaz por fases** (Conexión → Comparación), **bilingüe ES/EN** y con
  **tema claro / oscuro / sistema**.
- **Instalador para macOS** (`.dmg`) generado con `tauri build`.
- **Pruebas:** 109 unitarias en `schemir-core` + 23 en la app: 9 del lector MySQL
  (entrecomillado, valores por defecto, troceo del script), 6 del tipo de fila común, 6 de la
  cadena de conexión ODBC y 2 de integración del lector SQLite. Entre las del núcleo, 12
  cubren el catálogo de tipos: que cada motor traiga los suyos y no los ajenos, que el
  `MAX` sea solo de SQL Server, que la versión mínima salga del tipo más nuevo, y una que
  fija el JSON que la interfaz recibe (renombrar un campo ahí rompe el diseñador sin que
  el compilador diga nada).

## 📌 Lo último

### El TLS de SQL Server deja de ser el eslabón flojo

La auditoría de dependencias dejó una sola deuda, y era la que importaba: **seis avisos de
seguridad vivos**, todos de `rustls 0.21` y `rustls-webpki 0.101`, que entraban por
`tiberius 0.12`. No era código muerto — pedíamos la característica `rustls`, así que ése era el
TLS de las conexiones a SQL Server por TCP. Ya no.

**`tiberius` 0.12 → 0.13, y `rustls` fuera.** Fuera *por decisión*, que no es lo mismo que fuera
porque desapareciera: la característica sigue existiendo en la 0.13. Lo que pasaba es que
`native-tls` **ya era el valor por defecto de tiberius en la 0.12** y `rustls` lo pedíamos nosotros,
al escribir `default-features = false` y listarlo; el arreglo fue dejar de pedirlo.
Daba respeto por ser un salto con API rota, y resultó que **no rompió nada**: compiló a la primera
sin un solo error, porque nuestra superficie de uso es pequeña (`Config::new`, `host`, `port`,
`database`, `authentication`, `trust_cert`, `trust_cert_ca`, `AuthMethod`, `Row`, `ColumnData`).

Del árbol salieron `rustls`, `rustls-webpki`, `tokio-rustls` y `sct` **enteros**, y con ellos las
seis. La auditoría pasó de 12 vulnerabilidades a **cero**, y la lista `ignore` de `deny.toml` quedó
**vacía**: no se silenciaron, se arreglaron.

De paso queda lo que ya buscaba el comentario del `Cargo.toml`: los **tres motores de red hablan
ahora por la misma pila de TLS**, la del sistema, que se actualiza con el sistema en vez de con
nuestro `Cargo.lock`.

**Había un segundo camino, y lo enseñó Dependabot.** Recién encendido, abrió su propia versión del
mismo salto: `tiberius` 0.13 **conservando** la característica `rustls`. Funciona igual de bien para
los avisos —rustls pasa de 0.21 a 0.23.49 y `rustls-webpki` de 0.101 a 0.103.17, ambos ya
parcheados—, y sirve para dejar claro que esto no era «la 0.13 lo arregló sola», sino una elección
entre dos pilas que arreglan lo mismo. Se queda `native-tls` por dos motivos concretos, no por
gusto:

| | `native-tls` (lo elegido) | `rustls 0.23` (lo de Dependabot) |
|---|---|---|
| Avisos de seguridad | 0 | 0 |
| Misma pila que PostgreSQL y MySQL | sí | no |
| Quién la actualiza | el sistema operativo | nuestro `Cargo.lock` |
| Lo que añade al árbol | nada | `aws-lc-rs` + `aws-lc-sys` (C, pide `cmake`) |

La fila que decide es la última: `rustls 0.23` trae por defecto `aws-lc-sys`, una biblioteca de
criptografía en C que necesita `cmake` para compilarse. Meterla significa que construir Schemir
deja de depender solo de Rust en los tres sistemas del CI. Para un comparador de esquemas eso es
coste sin beneficio: la pila del sistema ya está ahí, ya la usan los otros dos motores, y la
parchea Windows Update en vez de nosotros.

**Lo que había que demostrar, y no solo compilar.** Cambiarle la pila de TLS a un motor entero
obliga a probar que la validación del certificado *sigue rechazando*, que es lo único que separa
«cifrado» de «cifrado Y hablando con quien dice ser». No había ninguna prueba de eso, así que
ahora la hay: un contenedor de SQL Server se autofirma el certificado, y la prueba comprueba las
dos mitades — tildando «confiar en el servidor» entra, y **validando no entra**:

> `Error forming TLS connection: Se procesó correctamente una cadena de certificados, pero termina
> en un certificado de raíz no compatible con el proveedor de confianza. (os error -2146762487)`

Ese error lo da **schannel**, la pila de TLS de Windows: la validación no es nuestra, es la del
sistema, y está viva. Es además la clase de cosa que se rompe en silencio —un `trust_cert()` de
más y todo «funciona»—, así que la prueba vale por sí sola.

**Medido contra un SQL Server de verdad** (2022, 16.0.4335.5, en Docker), con las cuatro pruebas de
SQL Server en verde, la de los dos transportes incluida:

| tabla | filas | resultado | `release` |
|---|---|---|---|
| `dbo.movimiento` | 1 000 000 | 5 / 3 / 7 / 999 988 | 12,5 s |
| `dbo.etiqueta` | 150 000 | 0 / 0 / 3 / 149 997 | 1,5 s |
| `dbo.huella` | 150 000 | 2 / 1 / 4 / 149 994 | 1,7 s |
| `dbo.clave_unicode` | 150 000 | 3 / 2 / 5 / 149 992 | 1,8 s |

Las cuatro exactas, y las cuatro comprobaciones de «tras aplicar» en 0 / 0 / 0.

Y una nota sobre velocidad, porque el primer número asustó: en *debug* el millón tardó **45,1 s**
contra los 12,5 de *release*. Antes de culpar a `native-tls` conviene mirar al lado: **SQLite, que
no usa TLS ni red, pasó de 2,1 s a 3,5 s (1,7×) mientras SQL Server pasó de 8,6 a 12,5 (1,45×)**.
Si la pila nueva fuera más lenta, el orden sería el contrario. Es carga de máquina, no el cambio.

### Auditoría de dependencias: 12 vulnerabilidades, 6 arregladas el mismo día

Clippy mira nuestro código. Esto mira el de los demás, que son 585 paquetes contra los 17 600
renglones nuestros. La primera pasada de `cargo audit` encontró **12 vulnerabilidades conocidas**
y ninguna era teórica.

**Seis se fueron con un `cargo update`**, porque el arreglo ya estaba publicado y era compatible:

| paquete | de | a | qué era |
|---|---|---|---|
| `serde_json` | 1.0.154 | 1.0.157 | desbordamiento de pila al analizar entrada no confiable, y dos más |
| `url` | 2.5.8 | 2.5.9 | desbordamiento de pila en `Url::origin()` |
| `cookie` | 0.18.2 | 0.18.4 | los *nonces* se podían repetir tras un `fork` |

Y de paso salieron del árbol cinco paquetes **retirados** (*yanked*), `serde` entre ellos.

**La séptima pedía un salto mayor, y se hizo:** `rusqlite` **0.31 → 0.44**, que arrastra
`libsqlite3-sys` de 0.28 a 0.41 y con ello el CVE-2026-119375 del SQLite en C. Daba respeto —son
trece versiones menores— pero nuestra superficie de uso es estrecha (`Connection::open`,
`prepare`, `query_map`, `query_row`, `execute_batch`, `ValueRef`) y **compiló a la primera, sin un
solo error**. Las 19 pruebas de SQLite pasan, las cuatro que abren bases de verdad incluidas.

**Las seis que quedan son todas la misma historia**, y es la que importa:

```
tiberius 0.12  ->  tokio-rustls 0.24  ->  rustls 0.21      (2 avisos)
                                      ->  rustls-webpki 0.101  (4 avisos)
```

No es código muerto: pedimos la característica `rustls` de tiberius, así que **ese es el TLS vivo
de las conexiones a SQL Server por TCP**. Y una de las seis es `RUSTSEC-2026-0382`, «la
verificación puede aceptar intermedios no confiables» — justo lo que Schemir hace ahora al validar
el certificado del servidor.

Lo llamativo es que **el arreglo ya existe y es limpio**: basta dejar de pedir la característica
`rustls` y quedarse con `native-tls` —que ya era el valor por defecto de tiberius—, que es *el
mismo TLS que ya usan aquí PostgreSQL y MySQL*. O sea que
no solo quita los seis avisos de golpe: deja los tres motores de red hablando por la misma
pila, que es lo que el comentario del `Cargo.toml` ya decía que se buscaba. Pero es un salto con
API rota y cambia el TLS de un motor entero, así que **no entra de rebote en un cambio de
herramientas**: fue en el suyo y probado contra un SQL Server de verdad. *(Ya está hecho; está
contado arriba, en «El TLS de SQL Server deja de ser el eslabón flojo».)*

Mientras duró, los seis estuvieron en `deny.toml` **nombrados uno a uno y con su motivo escrito al
lado**, no con un comodín. La diferencia es la que importa: si hubiera salido un aviso *nuevo* en
rustls, el CI se habría puesto rojo.

**Y de licencias, que era la otra mitad de la pregunta:** de 585 paquetes, **ninguno es GPL, AGPL
ni SSPL**. Siete son MPL-2.0 (`cssparser`, `selectors`, de Tauri), que es copyleft *débil* —obliga
por fichero, no contagia el programa—, así que distribuir una app MIT con ellos no da problema
mientras no modifiquemos esos ficheros. `r-efi` aparece como LGPL en un *grep*, pero su licencia
real es `MIT OR Apache-2.0 OR LGPL-2.1-or-later` y con el *OR* se toma MIT; en `deny.toml` el LGPL
**no** está permitido a propósito, para que si algún día una dependencia pasa a ser LGPL a secas
salte en vez de entrar callando.

El que sí tenía un hueco era el nuestro: **de los 585, el único paquete sin licencia declarada era
`schemir`**, teniendo un `LICENSE` MIT en la raíz. Pasaba porque `src-tauri` es su propio
workspace y no hereda el `license` de la raíz como sí hace `schemir-core`. Ya está declarado.

En CI va como un trabajo más, `Dependencias`, y **sin las dependencias de Tauri**, porque
`cargo deny` tampoco compila: lee `Cargo.lock` y `cargo metadata`, que solo resuelve. Se añadió
además `.github/dependabot.yml` para los cuatro frentes —los dos workspaces de cargo, npm y las
propias acciones del flujo, que también son código de terceros con permiso sobre el repositorio—,
porque las dos piezas hacen cosas distintas: `cargo deny` **impide que entre** una vulnerabilidad,
y Dependabot **propone la subida** que la saca.

### `cargo fmt` y `clippy` en CI, medido antes de meterlo

El punto pendiente decía: «hace falta pasarlos una vez, ver el estropicio y decidir». Eso es lo
que se hizo, y las dos mitades salieron muy distintas.

**Clippy valió la pena el primer día.** 36 avisos, ningún error, casi todo pelusa — pero tres
eran un defecto de verdad: un comentario de documentación huérfano, a cientos de líneas de la
función que describe.

| fichero | el doc estaba en | la función que describe |
|---|---|---|
| `postgres.rs` | 112 | `read_schema`, en 642 |
| `mysql.rs` | 121 | `read_schema`, en 414 |
| `types.rs` | 511 | `find_type`, en 857 |

Y no es solo que sobrara donde estaba. Rustdoc pega un comentario de documentación al
**siguiente** elemento, así que `quote_ident` salía documentada como «Lee el esquema completo».
Tres funciones mal documentadas y otras tres sin la descripción que alguien les había escrito.
Ninguna de las dos mitades la ve el compilador ni una prueba, y en un caso venía del primer
commit del proyecto. Los tres docs vuelven a su función.

Lo demás fue ordenar: nueve `let mut x = T::default(); x.campo = …` a `T { campo: …,
..Default::default() }` —que es lo que el propio fichero ya usaba en otros sitios—, dos bucles
de MySQL a `enumerate()`, dos `as i64` sobre algo que ya era `i64`, y media docena de nimiedades
más. Los dos `assert!` sobre `DATA_ROW_CAP` **se quedan**, con un `allow` y el motivo al lado:
clippy tiene razón en que se resuelven al compilar, pero de eso se trata — lo que se quiere es
que al editar la constante salte algo.

**`fmt` fue otra historia, y hubo que medirla.** De fábrica reescribía **1035 sitios** de un
código de 17 600 líneas: prácticamente todo, que no es adoptar un formato sino tirar el que hay.
Así que se probaron anchos contra el código existente:

| ancho | sitios que reescribe |
|---|---|
| 100, el de fábrica | 691 |
| **120** | **501** |
| 130 | 512 |
| 140 | 546 |

120 es el mínimo real y encaja con el código: el percentil 99 de largo de línea era 121
caracteres. Más ancho no mejora, porque entonces rustfmt empieza a **juntar** cosas que estaban
partidas a mano. Y `use_small_heuristics = "Max"` pesa tanto como el ancho: sin ella rustfmt
parte un `DataTable { … }` de 95 caracteres, que cabe de sobra, porque `struct_lit_width` vale
18 por defecto.

Ni aun así reproduce el formato que había. Así que **el reformateo se aceptó una vez**, con las
dos precauciones que lo hacen barato: va en un commit aparte con **solo eso** dentro, y su SHA
está en `.git-blame-ignore-revs`, que GitHub respeta solo y en local se activa con
`git config blame.ignoreRevsFile .git-blame-ignore-revs`. Así `git blame` sigue señalando a
quien escribió cada línea y no al commit del formato.

Lo comprobado después de reformatear, que era la duda de verdad: **la alineación a mano de las
columnas SQL sigue intacta**. Rustfmt no toca el contenido de un literal de cadena, y
`wrap_comments` está apagado por defecto, así que los comentarios tampoco.

**En CI son dos trabajos y no uno.** `fmt` va aparte porque **no compila nada**: no necesita ni
las dependencias de Tauri ni la caché, y falla en segundos. `clippy` sí compila, así que lleva
webkit como el trabajo de la app. Los dos con `-D warnings` en el caso de clippy, que es la
única forma de que sirva: un aviso que no tumba nada es un aviso que nadie lee.

### La clave Unicode no contaba mal: no terminaba nunca

Quedaba un punto por ver de punta a punta, y resultó que el fallo era peor de lo que estaba
escrito aquí.

**Lo que decían las dos entradas de abajo.** Que un literal del corte de página escrito sin `N`
devolvía 2 filas donde hay 1 — o sea, que paginar «se saltaba o repetía filas». Eso se midió con
tres filas de juguete. Con una tabla de 150 000 y el cursor en un corte de verdad, lo medido es
otra cosa:

| consulta | filas |
|---|---|
| `WHERE codigo > N'clave-😀-ñ-020000'` | 130 000, que es lo correcto |
| `WHERE codigo > 'clave-😀-ñ-020000'` | **150 000: la tabla entera** |

El literal llega como `clave-??-ñ-020000` y **ordena por debajo de todas las claves**. Así que
tras leer la primera página el lector pide «lo que sea mayor que la fila 20 000» y recibe las
150 000 desde el principio. El cursor no avanza, y la comparación **no termina nunca**. No son
cuentas mal: es un cuelgue. Está comprobado dejando correr la prueba sin el arreglo: a los 9
minutos seguía dando vueltas.

**La tabla nueva.** `dbo.clave_unicode`, 150 000 filas, y **todas** las claves llevan el emoji a
propósito. Las páginas son de 20 000 filas, así que hay siete cortes y los siete lo pisan; con
una sola clave rara habría que acertar a ponerla justo en un corte. Las diferencias van pegadas a
los cortes —20 000, 40 000, 60 000, 100 000, 120 000, 140 000—, que es donde más duele si uno se
escribiera mal. Sale 3/2/5/149 992, exacto, y tras aplicar 0/0/0.

La `ñ` está ahí por contraste: **sí** cabe en la página de códigos de fábrica, así que sobrevive
aunque el literal salga mal. Es lo que hacía el fallo difícil de ver — el texto parecía casi
bien.

### Y una guardia, porque un cuelgue no se puede leer

El arreglo del `N` ya estaba hecho, pero lo que esto destapó no es ese fallo: es que **el lector
por pasadas puede quedarse dando vueltas**. Cualquier cosa que haga que el literal del corte no
viaje igual que el dato —otra intercalación, otro tipo raro, otro motor— lo repite.

Así que los tres motores que paginan comprueban ahora que el cursor haya **avanzado**: si una
página vuelve a terminar en el mismo sitio por el que se pidió, se corta con un error que dice
qué tabla es y que el fallo es de Schemir y no de la base. Está en un solo sitio y se llama desde
los tres, que es la regla de esta casa: un `assert` copiado en tres sitios es un `assert` que
algún día estará en dos.

Medido las dos veces, con el arreglo del `N` quitado a propósito:

| | sin guardia | con guardia |
|---|---|---|
| qué hace | da vueltas | corta |
| cuánto tarda | se agotaron los 9 min | **22 s** |
| qué dice | nada | la tabla y el porqué |

Se prefiere el error por una razón práctica: un fallo que para y dice qué pasa se arregla; uno
que cuelga se queda esperando, y en CI se come el tiempo entero sin decir nada.

**Las cuentas**, con los tres servidores: **86 pruebas, 0 fallos**. Sin servidor: 220 en el
núcleo y 69 en la app.

### SQLite, el que no tenía ningún fallo

Era el último que quedaba sin comprobar, y el resumen es corto: **pasó las dos pruebas a la
primera**. Conviene decirlo tal cual, porque de los otros tres cada uno soltó un fallo en cuanto
se le aplicó el guion de verdad, y era razonable esperar un cuarto.

**Lo que había.** `compara_datos_sqlite_end_to_end` miraba que el INSERT llevara `'Ana'`
entrecomillado y `10.5` sin comillas, y ahí se quedaba: el SQL que SALE. De las dos pruebas que
sus tres hermanos tienen —los tipos difíciles aplicados, y el recorrido de millones de filas—
SQLite no tenía ninguna.

**Lo que hay ahora.** Las dos, con dos semillas nuevas:

| prueba | qué mide | resultado |
|---|---|---|
| `el_script_de_datos_aplicado_deja_las_dos_tablas_iguales` | `BLOB`, `REAL`, `NUMERIC`, `BOOLEAN` y texto con comilla, contrabarra, salto de línea y emoji | pasó |
| `main.movimiento`, 1 000 000 de filas | 5/3/7/999 988, exacto | 3,3 s |
| `main.etiqueta`, 150 000 | 0/0/3/149 997, exacto | 0,4 s |
| las dos, tras aplicar | 0/0/0 | — |

**Por qué no falló.** Los tres sitios donde los demás tropezaron, en SQLite ya estaban bien, y
por motivos que vale la pena anotar:

- **El hexadecimal de un blob** sale pelado (`{x:02X}`, sin `0x`), que es justo lo que el núcleo
  espera para envolverlo en `X'…'`. En SQL Server salía con el `0x` puesto y el núcleo le añadía
  otro.
- **La contrabarra** no se dobla, y es lo correcto: en SQLite no es un escape. En MySQL sí, y no
  doblarla guardaba un tabulador.
- **El emoji** viaja entero porque SQLite es UTF-8 y no hay dos tipos de literal entre los que
  elegir. El fallo de SQL Server —un literal sin `N` es `varchar`, o sea página de códigos— aquí
  no puede darse.

**Y es el más rápido de los cuatro**, por una razón sin mérito: no hay red. 1 000 000 de filas en
3,3 s, contra los 6,6 s de MySQL y los 13,5 s de SQL Server con esa misma cantidad. También es
el único que **no pagina**: su lector ya devolvía las filas de una en una, y lo que las juntaba
todas era el `collect()` del final. Así que lo que esta prueba mide no es el corte entre páginas
—no hay cortes— sino que el recorrido aguante el volumen.

Una cosa más, que no es poca: esta es la **única** de las cuatro pruebas de «aplicar los tipos
difíciles» que no lleva `#[ignore]`. SQLite no necesita servidor, así que corre en cada
`cargo test` y **en CI**. Las otras tres solo corren cuando hay servidores a mano.

Y con esto se cierra una corrección: la entrada de abajo se titula «en los cuatro» y hubo que
decir que eran tres, porque SQLite no tenía ninguna de las dos pruebas. Ahora las tiene, así que
aquel título ya es cierto.

### Aplicar el guion en los cuatro: el emoji que se convertía en `??`

Se trataba de extender a los demás motores el paso que **aplica** el guion generado y vuelve a
comparar. Eso fue lo de menos: siete llamadas, y las siete pasaron a la primera. Lo que valió la
pena fue mirar dónde NO llegaba ese paso.

**El hueco.** `el_script_de_datos_aplicado_deja_las_dos_tablas_iguales` —la prueba que siembra
los tipos que peor pasan a texto, genera el guion, lo aplica y exige que las dos tablas queden
idénticas— existía para PostgreSQL y MySQL, y **no para SQL Server**. Justo el motor donde la
semana pasada apareció el fallo del `0x`. Así que se escribió `sqlserver-sincro.sql` con
`money`, `datetimeoffset`, `float`, `uniqueidentifier`, `varbinary`, `bit` y un `nvarchar(max)`
con comillas, saltos de línea y un emoji.

**Falló a la primera**, y así:

| | texto de la fila 4 |
|---|---|
| en A | `solo en A: hay que INSERTARla en B — ñ 😀` |
| en B, tras aplicar | `solo en A: hay que INSERTARla en B — ñ ??` |

El literal salía sin el prefijo `N`. Un literal sin `N` en SQL Server es `varchar`, o sea la
página de códigos de la base: con la de fábrica (CP1252) la `ñ` pasa y el emoji se queda en
`??`. **Sin un error.** El SQL es válido, el motor lo acepta, y encima del dato bueno queda otra
cosa.

Es el **tercero** de la misma familia, y los tres aparecieron igual —aplicando contra un
servidor, nunca leyendo el SQL—: la contrabarra de MySQL que guardaba un tabulador, el `money` y
los arrays de PostgreSQL sin comillas, y ahora esto. El comentario que hay al lado del arreglo
de la contrabarra lo decía ya: «Se vio aplicando el script contra un servidor de verdad;
leyendo el SQL generado no se ve».

Y ninguna de las 218 pruebas del núcleo fijaba la forma de ese literal. La de la contrabarra lo
mira con `contains("'C:\tmp\n'")`, y `N'C:\tmp\n'` también lo contiene: pasaba igual de verde
con la `N` y sin ella.

**El segundo sitio, que parecía una elección entre correcto y rápido.** El corte de página del
lector de SQL Server escribe sus literales aparte y a propósito **sin** `N`, para no obligar a
convertir la columna. Pero entonces una clave de texto Unicode viaja mutilada. Medido, con tres
filas y el corte en la del emoji:

| consulta | filas |
|---|---|
| `WHERE codigo > 'emoji-😀'` | **2** |
| `WHERE codigo > N'emoji-😀'` | **1** |
| `WHERE codigo = 'emoji-😀'` | **0** |

O sea que paginar una tabla con esa clave se saltaba o repetía filas en el corte. La salida no
es elegir: las dos cosas solo chocan cuando los tipos **no coinciden**. Ahora la `N` va si y
solo si la columna ya es Unicode, y con los planes delante:

| columna | literal | plan |
|---|---|---|
| `nvarchar` | `N'…'` | Clustered Index Seek, limpio |
| `varchar` | `'…'` | Clustered Index Seek, limpio |
| `varchar` | `N'…'` | **CONVERT_IMPLICIT** + Index Seek |

Conviene decir que en ese último caso SQL Server todavía logró el *seek*, porque la
intercalación era binaria: «se pierde el índice», que es lo que decía el comentario de antes, es
más de lo que se ha visto. Lo que se ha visto es la conversión.

**Y un precio que no estaba escrito.** Al pasar el `datetimeoffset` por el guion, el desfase
guardado se normaliza a UTC: la fila que copió la semilla conserva su `+05:30` y la que escribió
Schemir pasó de `-08:00` a `+00:00`. Mismo instante, otro desfase. No se ha cambiado nada —el
estilo 126 conservaría el desfase pero sacaría como distintas filas que son el mismo instante, y
eso es peor para un comparador— pero ahora está dicho en «Pendiente de verificar», con las dos
mitades del compromiso y dónde se tocaría.

**Las cuentas**, con los tres servidores: **84 pruebas, 0 fallos**. Sin servidor: 220 en el
núcleo y 67 en la app.

### SQL Server también lee por pasadas, y por el camino salió un fallo

La comparación por pasadas llevaba desde que se escribió sin correr **ni una vez** contra un
SQL Server. El motivo que figuraba aquí era que la instancia local de desarrollo no acepta
TCP, y ese motivo **estaba mal**: en Windows `consulta()` prefiere ODBC, y ODBC contra una
instancia local entra por memoria compartida igual que SSMS. Nunca hizo falta TCP. Lo que
hacía falta era escribir la semilla y el tramo de la prueba, que es código, no configuración.

**Medido**, con un SQL Server 2022 en Docker y las cuentas exigidas al número:

| Tabla | Filas | Resultado | Tiempo |
|---|---|---|---|
| `dbo.movimiento` | 1 000 000 | 5 / 3 / 7 / 999 988, exacto | 13,5 s |
| `dbo.etiqueta` | 150 000 | 0 / 0 / 3 / 149 997, exacto | 1,6 s |
| `dbo.huella` (clave binaria) | 150 000 | 2 / 1 / 4 / 149 994, exacto | 1,8 s |

Y los otros dos motores, vueltos a medir en la misma pasada porque el cambio toca código
compartido: PostgreSQL 17 con 3 000 000 de filas en 17,5 s y MySQL 8.4 con 1 000 000 en 6,6 s,
los dos exactos. La suite entera contra los tres servidores: **82 pruebas, 0 fallos**.

**El fallo.** El lector pedía los binarios con `CONVERT(…, 1)`, que devuelve el hexadecimal
**con `0x` delante**. Pero el `0x` lo pone ya el generador del núcleo —está dicho en el
comentario de la propia función, tres líneas más arriba—, así que el prefijo salía dos veces.
Dos consecuencias muy distintas:

- **Al aplicar**, el guion se cae entero: `Msg 102, Incorrect syntax near 'xECCBC87E…'`. Una
  tabla con clave binaria no se podía sincronizar. Ruidoso, pero roto.
- **Al comparar contra otro motor**, no se entera nadie. PostgreSQL devuelve
  `upper(encode(…,'hex'))` y MySQL `UPPER(HEX())`, los dos sin prefijo, así que filas
  idénticas salían como **distintas** sin un solo error. Esa es la mitad callada.

La cura es el estilo 2, que da el mismo hexadecimal sin prefijo. Dos pruebas fijaban el estilo
viejo; una de ellas con el comentario «el binario como `0x…`, que es como se vuelve a escribir
en el script», que es exactamente el contrato que el código rompía.

**Lo que de verdad lo cazó.** Las cuentas no bastaban: con el fallo puesto de vuelta a
propósito, las tres comprobaciones de cuentas **pasaban** —5/3/7, 0/0/3 y 2/1/4, exactas— y el
único que saltaba era un paso nuevo que aplica el guion a B y vuelve a comparar exigiendo
0/0/0. Leer bien y volver a escribir bien son dos cosas distintas, y hasta ahora solo se
comprobaba la primera.

**Y una mina quitada.** `prepara_escenario` y `siembra` echan a todo el mundo de la base y la
tiran (`SET SINGLE_USER WITH ROLLBACK IMMEDIATE` + `DROP DATABASE`). El servidor lo dicen unas
variables de entorno, así que nada impedía apuntar las pruebas a una máquina con bases de
verdad —en la de desarrollo de este proyecto conviven las dos cosas— y lo único que separaba
una siembra de un desastre era que el nombre estuviera bien escrito. Ahora los dos caminos
exigen el prefijo `schemir_` y fallan **antes** de mandar nada. Tiene prueba, y a propósito sin
`#[ignore]`: salta sin servidor, así que el día que alguien la quite se pone rojo en cualquier
máquina.

De paso, los tres motores de la prueba grande van ahora en bloques independientes. Antes el
primero que faltara hacía `return` y se llevaba por delante a los otros dos, así que con solo
SQL Server a mano no había forma de probar SQL Server.

### Las tablas de millones de filas ya se comparan

Hasta ahora, pasar de 100 000 filas era rendirse: el lector devolvía la tabla marcada y la
pantalla decía que no se podía comparar. La tabla grande era justo la que no se podía mirar.

**Cómo.** Dos pasadas. Primero se recorre el lado B entero y de cada fila se guardan dos
cosas: su clave y un resumen de 128 bits de sus valores. Después se recorre A y cada fila se
busca por su clave: si no está, sobra en A; si está, se comparan los resúmenes. Lo que quede
sin visitar de B es lo que sobra en B. Hay una prueba que exige que este camino devuelva las
MISMAS cuentas y el MISMO script que la comparación de siempre, en los cuatro dialectos.

**Por qué 128 bits.** El error grave de un comparador no es decir que algo cambió cuando no
cambió —eso se ve al mirar—, es decir que dos filas son IGUALES cuando no lo son: esa fila no
entra en el script y nadie se entera. Con 64 bits, sobre un millón de filas, la probabilidad
de una colisión es de una entre treinta y siete millones; con 128 es de una entre 10²⁷. No es
cero, y queda dicho.

**Cómo se lee sin tener la tabla entera.** Por páginas sobre la clave primaria: se ordena por
las columnas de la clave y cada página arranca donde acabó la anterior, con una cadena de `OR`
—`(a > A) OR (a = A AND b > B) OR …`— y no con `(a, b) > (A, B)`, que SQL Server no tiene.

El valor por el que se corta viaja como TEXTO, porque es lo que devolvió la página anterior, y
se escribe como un literal **sin decir de qué tipo es**: `WHERE t."id" > '1500000'`. El motor
lo convierte al tipo de la columna, y al convertir el literal —y no la columna— el índice de la
clave sigue sirviendo. Así no hay que acertar con cómo se escribe un literal de cada tipo en
cada motor, que era el problema de partida.

Dos detalles que cuestan una medición cada uno y están contados abajo: la columna de la
`ORDER BY` va **calificada** con un alias de tabla, porque si no se resuelve contra la columna
de salida, que es el texto; y no hace falta forzar ninguna intercalación, porque el orden total
lo garantiza la propia clave primaria.

SQLite no pagina, y no por descuido: `query_map` ya devuelve las filas según se consumen. Lo
que las juntaba todas era el `.collect()` del final.

**Lo que NO es.** El apartado de «Funcionalidad grande» prometía *memoria constante*, y esto
no lo es: se guarda una entrada por fila del lado B —su clave y dieciséis bytes—, así que la
memoria es proporcional al NÚMERO DE CLAVES, no al tamaño de las filas. Para diez millones de
filas con clave corta son unos cientos de megas. Constante de verdad pedía un merge join por
orden de clave, que exige que los dos servidores ordenen IGUAL, y no lo hacen: el orden del
texto depende de la intercalación, y un `uniqueidentifier` de SQL Server no ordena por sus
bytes en el orden en que se escriben.

**Medido, contra servidores de verdad.** Hay una prueba que siembra dos bases con una tabla
de millones de filas y diferencias contadas a mano —cinco que faltan, tres de más, siete
cambiadas— y exige las cuentas al número exacto: si el corte entre dos páginas se saltara o
repitiera **una sola fila**, no cuadrarían.

| | filas | resultado | antes | ahora |
|---|---|---|---|---|
| PostgreSQL 17 | 3 000 000 | 5 / 3 / 7 / 2 999 988, exacto | 93 s | **17 s** |
| MySQL 8.4 | 1 000 000 | 5 / 3 / 7 / 999 988, exacto | 95 s | **5,7 s** |
| Claves que solo cambian en mayúsculas | 150 000 | exacto en los dos | 1 s | 0,6 s |

El «antes» es la primera versión, que ordenaba por el texto de la clave; el «ahora», la que
ordena por la columna. Por qué cambió está justo abajo, y merece leerse porque lo lento no
estaba donde parecía.

Memoria máxima del proceso: **700 MB** para los tres millones, unos 230 bytes por fila del
lado B. Se guardan dos copias de la clave —la normalizada, que empareja, y el texto crudo, que
es lo que se escribe en el `DELETE`—, y eso no se puede ahorrar sin dejar de poder generar el
`DELETE`.

**La primera versión era correcta y lenta, y lo lento estaba donde no se veía.** Ordenaba por
el TEXTO de la clave para no tener que acertar con el tipo del literal, y un `ORDER BY id::text`
no puede usar el índice de la clave: el `EXPLAIN` de una página enseñaba un `Sort` sobre un
recorrido **completo** de la tabla, 350 ms, y eso una vez por página. El coste no crecía con las
filas, crecía con filas × páginas.

Arreglarlo era ordenar por la columna en vez de por su texto, y escribir el corte como un
literal **sin decir de qué tipo es** —`WHERE t."id" > '1500000'`—: el motor lo convierte al tipo
de la columna, y al convertir el LITERAL y no la columna el índice sigue sirviendo. De 350 ms a
8 ms por página.

Pero el arreglo no funcionó a la primera, y esa es la parte que valía la pena aprender. Con
`ORDER BY "id"` el plan seguía diciendo `Sort Key: ((id)::text)`: ordenaba por el texto aunque
el SQL pidiera la columna. El motivo es que la lista del `SELECT` devuelve `"id"::text AS "id"`,
así que la columna de SALIDA se llama igual que la de la tabla, y un `ORDER BY` sin calificar se
resuelve contra la SALIDA. Hace falta `FROM … AS t` y `t."id"` para que no haya ambigüedad
posible. Pasa igual en MySQL, que además prefiere el alias del `SELECT`. Es de esos fallos que
no dan error: el resultado sigue siendo correcto y solo el plan delata que se hace otra cosa.

Y con eso se cayó solo lo de forzar una intercalación binaria. Se forzaba para que el orden
fuera TOTAL —si `'a'` y `'A'` empatan, el corte entre dos páginas se salta o repite una fila—,
pero era resolver algo que la **clave primaria ya resuelve**: una clave única compara con la
intercalación de su columna, así que dos filas distintas se diferencian en alguna columna de la
clave bajo esa misma intercalación. Ordenar por la clave con su propia intercalación es, por
definición, un orden total. MySQL lo enseña sin lugar a dudas: con la intercalación por defecto
**no deja ni insertar** `'COD1'` y `'cod1'` en la misma clave. Así que forzarla no hacía falta,
y era justo lo que rompía el índice.

Después del arreglo los dos motores tardan **lo mismo por fila** —5,7 µs—, que es la señal de
que ya no manda recorrer la tabla sino transportar y resumir las filas. Ese es el suelo de este
diseño.

Y una pérdida que se nota en la pantalla: de una fila que cambió, la cuadrícula no puede
enseñar los valores ANTERIORES, porque de ese lado solo se guardó el resumen. Por eso las
tablas que caben siguen yendo por el camino de siempre, que sí los tiene; lo que cambia es
que pasarse ya no significa rendirse. El aviso va en azul y no en ámbar: no hay nada que
corregir, solo algo que saber.


- **La 0.2.1 recoge todo lo que entró después de la 0.2.0**, que es bastante más de lo que
  el número sugiere. El salto de número se decidió así; lo que lleva dentro es esto:

  **Fallos que corrompían o impedían el trabajo**, los cinco encontrados **aplicando** lo que
  el programa genera, no leyéndolo:

  - El script de datos apuntaba a la tabla de **origen**, `UPDATE` y `DELETE` incluidos.
  - En MySQL la contrabarra no se doblaba, así que `C:\tmp` se guardaba con un **tabulador**
    donde iba la contrabarra y la `t`. Sin error ninguno.
  - El `CREATE FUNCTION` rearmado llevaba `IN` en los parámetros y el motor lo rechazaba:
    **nunca se había podido aplicar**.
  - Los índices por expresión se leían con una marca inventada en MySQL, y en PostgreSQL
    **se leían como otro índice** —`(precio, lower(nombre))` quedaba en `(precio)`—.
  - Leyendo SQL Server por ODBC **se perdían los acentos**, y de paso se ponían a cero 64 KiB
    por celda en cada lectura, que era la causa real de la lentitud.

  **Motores que antes no se podían leer:** un PostgreSQL anterior a la 10 tumbaba la lectura
  entera, y no por una columna del catálogo sino por tres. Ahora un 9.6 se lee completo.

  **Lo que ya estaba hecho pero esperaba número:** los tres avisos del script (`1ff5098`) y
  las descripciones de los manifiestos pasadas a inglés (`9e05fa4`), que quedaron fuera de
  los instaladores de la 0.2.0.

  **Y tres cosas de la pantalla** que estorbaban al usarla.

  Todo ello probado contra servidores de verdad: PostgreSQL 17 y 9.6, MySQL 8.4, MariaDB
  11.8, SQL Server y SQLite.

- **En PostgreSQL un índice por expresión se leía como OTRO índice.** Salió al arreglar el de
  MySQL, en la entrada de abajo, y era peor que lo de allí. Allí quedaba una marca que al
  menos se veía; aquí la consulta filtraba por `k.attnum > 0`, una pieza por expresión lleva
  `attnum = 0`, y la pieza **desaparecía sin decir nada**:

  ```
    indice   | ord | attnum |   pg_get_indexdef
   ix_minus  |   1 |      0 | lower(nombre)
   ix_mixto  |   1 |      3 | precio
   ix_mixto  |   2 |      0 | lower(nombre)
  ```

  Así que `CREATE INDEX ix_mixto ON t (precio, lower(nombre))` se leía como un índice sobre
  `(precio)` a secas —uno que existe y sirve para otra cosa— y uno solo por expresión se
  leía **sin ninguna columna**. Para un comparador eso es más grave que no leerlo, porque
  parece una respuesta: el que compare dos bases iguales no ve diferencia, y el que las
  sincronice se lleva un índice que no es el que había.

  Ahora la pieza se pide con `pg_get_indexdef` y el número de pieza, que da la expresión de
  esa posición y existe desde la 7.4 —aquí no hay versión que mirar—. Para las columnas de
  verdad se sigue usando `attname`, que viene sin comillas, que es como viajan los nombres;
  `pg_get_indexdef` las entrecomillaría cuando hiciera falta y eso ya es otro formato.

  Y el filtro pasó a `attnum >= 0`, no a quitarse: los negativos son columnas de sistema y
  esos sí sobran.

  De paso, **el generador ya no se calla fuera de MySQL**. La entrada de abajo dejó la regla
  en «solo MySQL escribe expresiones», que valía mientras MySQL fuera el único motor del que
  se leían. Ahora la escriben los tres que saben hacerlas —MySQL, PostgreSQL y SQLite— y solo
  SQL Server se lleva el `-- (!)`, porque allí hay que crear una columna calculada e
  indexarla. Que el texto venga en el dialecto de su motor se acepta por lo mismo que se
  acepta en las vistas y en las rutinas, cuya definición también se copia tal cual.

  Probado contra un PostgreSQL 17: se leen los cinco índices de la semilla, se tiran los
  cuatro por expresión, se aplica el script que Schemir genera y vuelven **idénticos**,
  incluido el que es único y el que indexa una expresión de dos columnas.

  **Y contra un 9.6.24 también**, con la misma prueba y sin tocar nada —`SCHEMIR_PG_*`
  apuntando allí—: sale el mismo script letra por letra y vuelven igual de idénticos. Eso
  hubo que esperarlo a que entrara lo del PostgreSQL viejo, la entrada de debajo, porque
  hasta entonces `read_schema` pedía `attidentity` y contra un 9.6 ni llegaba a los índices.

  Diez pasadas de todas las pruebas contra los cuatro servidores a la vez —PostgreSQL 17 y
  9.6, MySQL 8.4, MariaDB 11.8— sin un fallo.

- **El `CREATE FUNCTION` que Schemir rearmaba no se había podido aplicar nunca.** Eran los
  dos puntos de MySQL que quedaban sin ver con un servidor delante, y los dos tenían algo
  debajo.

  **Las rutinas.** No se leen con `SHOW CREATE PROCEDURE` sino rearmando el encabezado desde
  `information_schema.ROUTINES` y `PARAMETERS` —dos consultas para todas en vez de una por
  rutina—, así que el `CREATE` que sale no es el que dio el motor: es uno que Schemir
  compone. Al aplicarlo por primera vez, `ERROR 1064`: los parámetros de las **funciones**
  salían con `IN` delante. El código daba por hecho que `PARAMETER_MODE` venía vacío para
  ellas, y no: tanto MySQL 8.4 como MariaDB 11.8 publican `IN` igual que para un
  procedimiento. Lo que manda es la clase de rutina, no lo que diga la columna. El texto
  generado se leía perfectamente bien, que es por lo que la prueba que lo miraba no veía
  nada.

  Ahora la prueba no se conforma con que el motor acepte el texto: tira las tres rutinas, le
  pide a Schemir el script que las repone, lo aplica y luego **las llama**. Que el `CREATE`
  entre no basta —un encabezado que pierda el `OUT` de un parámetro se aplica igual de
  bien—, así que se comprueba que `fn_con_igv(100, 0.18)` sigue dando `118.00` y que el
  procedimiento sigue devolviendo por `OUT` e `INOUT`.

  **Los índices por expresión.** Se leían con una marca de relleno, `(expresión 1)`, en el
  sitio del nombre de columna. Como marca se veía —el índice no parecía igual que otro—,
  pero el modelo se quedaba con un nombre de columna **inventado**, y lo que salía del
  generador era ``CREATE INDEX … (`(expresión 1)`)``: un identificador entrecomillado que no
  existe y que el motor rechaza. O sea que estos índices no se podían reproducir y nada lo
  decía. Ahora va la expresión de verdad, que MySQL publica en `EXPRESSION`, y se escribe
  entre paréntesis y **sin comillas**, que es como la distingue el propio SQL.

  Esa columna MariaDB no la tiene, y no es que vaya con retraso: allí los índices por
  expresión no existen —se hace una columna virtual y se indexa esa—. Así que se le pregunta
  al catálogo si la publica, en vez de deducirlo de `VERSION()`: ir por la versión obliga a
  saber de antemano qué motores y qué números la tienen, y eso envejece mal. Pedirla a secas
  habría roto la lectura entera contra MariaDB, igual que `attidentity` contra un 9.6.

  Y fuera de MySQL no se traduce ni se inventa: **se dice**. El texto de la expresión viene
  en el dialecto de su motor, con sus comillas invertidas dentro, así que soltarlo en otro
  daría un script que no corre. Sale un `-- (!)` diciendo qué índice es y qué expresión
  tenía, que es la regla de siempre de este programa.

  Probado contra MySQL 8.4 y MariaDB 11.8. Doce pasadas seguidas de todas las pruebas, sin
  un fallo; en MariaDB la de expresiones **se salta diciéndolo**, que no es lo mismo que
  pasar sin mirar.

  Y la tercera vez que la misma lección cuesta dinero: las dos pruebas nuevas compartían la
  base `rutinas` y las dos semillas empiezan por `DROP DATABASE`, así que una le tiraba el
  escenario a la otra —10 pasadas rojas de 10 en cuanto se corrieron juntas, y el rojo caía
  en la de los índices aunque la culpa fuera de la de las rutinas—. Cada una tiene ya su
  base. Pasó en MySQL con las del guardia, pasó en PostgreSQL con los esquemas, y ha vuelto a
  pasar aquí.
- **No era una consulta la que moría en un PostgreSQL viejo: eran tres.** Lo apuntado era
  detectar la versión antes de leer la identidad, porque `pg_attribute.attidentity` no existe
  antes de la 10. Al levantar un 9.6 de verdad y probar las consultas una a una resultó que
  faltaban **tres** columnas del catálogo, no una: `attidentity` (llega en la 10),
  `attgenerated` (12) y `pg_proc.prokind` (11). Y una columna que no existe no devuelve
  vacío: es un error de sintaxis que tumba la consulta entera. Contra un 9.6 Schemir no se
  quedaba sin identidades, se quedaba sin **tablas**, sin funciones y sin procedimientos.

  Ahora la versión se pregunta **una vez** por lectura —`current_setting('server_version_num')`,
  que existe desde la 8.2, así que la pregunta no necesita a su vez saber la versión— y las
  consultas se arman con lo que esa versión puede dar. Antes de la 11 las funciones se
  filtran con `proisagg` y `proiswindow`, que son las dos banderas que `prokind` vino a
  sustituir.

  Devolver vacío en esos casos no esconde nada, y conviene decirlo porque parece lo
  contrario: antes de la 10 una columna de identidad **no existe**. Lo que en un 9.6 hace de
  autoincremento es un `serial`, y el lector ya lo traducía a identidad, así que un `serial`
  de un 9.6 y uno de un 17 dan el mismo modelo. Eso es lo que la prueba comprueba al final:
  la **misma** semilla, leída de los dos servidores, da columna por columna lo mismo. Sin eso,
  comparar una base vieja con una nueva diría que son distintas por la versión del servidor y
  no por el esquema, que es la peor respuesta posible porque parece una respuesta.

  De paso, las secuencias. Antes se leían con un `match` que se tragaba **cualquier** error y
  devolvía la lista vacía —no solo el de la versión: también un permiso que falta o una
  conexión que se cae—. Ahora el único caso que se calla es el que de verdad lo merece, y en
  un servidor anterior a la 10 las secuencias **sí se leen**, consultándolas como lo que
  entonces eran, tablas de una fila. Van en dos viajes y no en uno por secuencia: un `UNION
  ALL` las junta todas.

  Y una cosa que la prueba nueva destapó de rebote: en PostgreSQL **la unidad que aísla una
  prueba de otra es la base, no el esquema**. Parece lo contrario, porque el escenario de las
  dos pruebas de DDL es un esquema; pero `read_schema` lee TODOS los esquemas de la base, así
  que sembrar en el propio mientras otra prueba lee el catálogo de la misma base da `could
  not open relation with OID …` —un objeto que se desvanece entre que la consulta lo lista y
  `pg_get_functiondef` lo abre—. Y el rojo cae en **la otra** prueba, que no hizo nada, que es
  la peor forma de verlo. Medido antes y después: **18 pasadas rojas de 25** con la base
  compartida, **0 de 25** con una base por prueba, y 0 de 25 también sin la prueba nueva, que
  es lo que señaló de quién era la culpa. De paso, las dos pruebas de DDL pasan a tener cada
  una su esquema y a buscar sus tablas DENTRO de él: compartían el nombre `guardia` y se lo
  rehacían la una a la otra.

  Lo que queda sin arreglar es lo de fondo, y está apuntado: al programa le pasaría lo mismo
  leyendo una base viva que alguien esté cambiando.

  Probado contra PostgreSQL 9.6.24 y 17 a la vez. Veinticinco pasadas seguidas de todas las
  pruebas contra los tres servidores, sin un solo fallo.

- **El script de datos apuntaba a la tabla de ORIGEN, y en MySQL guardaba un tabulador
  donde había una contrabarra.** La tarea era la que quedaba apuntada aquí mismo como
  pendiente: coger los `INSERT`, `UPDATE` y `DELETE` que Schemir genera para igualar dos
  tablas y **aplicarlos** contra un servidor, en vez de mirar solo el SQL que sale. Los dos
  fallos salieron a la primera pasada, y ninguno de los dos se ve leyendo ese SQL.

  **El primero es el grave.** Las sentencias se calificaban con la tabla del origen:
  comparando el esquema `sincro_a` con `sincro_b`, lo que se generaba era
  `DELETE FROM "sincro_a"."sincro"` —la **fuente**—. Con los dos lados llamándose igual, que
  es el caso corriente (la misma `dbo.cliente` en dos bases, y el script se ejecuta contra la
  conexión del destino), acierta; en cuanto los nombres se separan —dos esquemas de la misma
  base, o dos bases de MySQL, donde el esquema **es** la base— el script borraba y
  actualizaba en el lado que había que respetar. Ninguna de las pruebas que había lo pillaba
  porque todas comparaban `dbo.pedido` contra `dbo.pedido`.

  **El segundo no da error, que es lo que lo hace peor.** En MySQL la contrabarra es un
  escape dentro de una cadena, al revés que en los otros tres motores. Una ruta
  `C:\tmp` se escribía tal cual en el literal, el motor aceptaba el SQL sin rechistar, y lo
  que quedaba guardado encima del dato bueno era un **tabulador**. Para el DDL ya había un
  `q_lit` que dobla la contrabarra, con su prueba; el camino de los datos iba por otro sitio
  y no lo hacía. La prueba comprueba los cuatro motores a la vez, porque doblarla en los
  otros tres sería el mismo fallo al revés.

  Ahora la cabecera del script dice **a qué tabla va a escribir** cuando los dos lados se
  llaman distinto (`Origen: … → DESTINO (se escribe aquí): …`). Es donde el primer fallo se
  habría visto a simple vista, y quien copie ese texto para ejecutarlo tiene derecho a leerlo
  sin volver al programa a preguntarlo.

  Las dos semillas nuevas —`postgres-sincro.sql` y `mysql-sincro.sql`— montan un escenario
  con **una fila de cada clase**: igual, distinta, solo en A y solo en B. Van en esquemas
  propios y no en los de la prueba de lectura: las pruebas corren a la vez y las semillas
  empiezan por un `DROP`, así que compartirlos sería una prueba tirando el escenario de la
  otra a media carrera. Ya pasó con las dos del guardia en MySQL, y se veía como un rojo que
  cambiaba de prueba en cada pasada: parece cosa del motor y es cosa de las pruebas.

  Probado contra PostgreSQL 17 y MySQL 8.4, tres pasadas seguidas, 11 de 11 cada vez.

- **Al escribir la semilla que faltaba, el comparador resultó decir que una base es
  distinta de sí misma.** La tarea era pequeña y conocida: la prueba de esquema de MySQL
  esperaba un escenario «tienda» sembrado a mano que nunca entró al repositorio, así que
  solo corría en una máquina —y contra un servidor limpio no se saltaba, **fallaba**—. Lo
  que apareció al hacerla fue bastante peor que lo que se iba a arreglar.

  **La semilla.** `scripts/semillas/mysql-tienda.sql` arma el escenario entero: dos bases,
  columna generada y persistida, clave primaria compuesta, foránea compuesta, índice por
  prefijo, índice descendente, disparador, función y procedimiento con `IN`/`OUT`. Cada
  pieza lleva escrito al lado qué prueba la exige y por qué, porque lo que no se explica
  acaba borrado por quien no sabe para qué era. Se rehace desde cero en cada pasada
  —`DROP DATABASE`, no «créala si falta»—, que es lo que hace que la segunda vez signifique
  algo: en MySQL un DDL no se deshace, así que un escenario a medio aplicar se queda a
  medias para siempre.

  **Y entonces la prueba se puso roja por otro sitio.** El escenario tiene `tienda` y
  `tienda_dst`, las dos con su `fk_pedido_cliente` —lo normal entre dos copias de un
  diseño, no un descuido—. Comparando una base **consigo misma**, Schemir devolvía esto:

  ```sql
  ALTER TABLE `tienda_dst`.`pedido` ADD CONSTRAINT `fk_pedido_cliente` FOREIGN KEY ...
  ALTER TABLE `tienda_dst`.`pedido` DROP FOREIGN KEY `fk_pedido_cliente`;
  ```

  Añadir y quitar la misma foránea, con el origen siendo una copia literal del destino. El
  emparejamiento entre un lado y el otro se hacía **solo por el nombre de la restricción**,
  y el nombre de una restricción es único dentro de su esquema, no dentro del servidor. Las
  dos caían en la misma clave: una se emparejaba y la otra quedaba suelta. Los índices ya
  llevaban la tabla en su clave desde el principio; las foráneas y los CHECK no, en el
  comparador y en el generador de scripts, cuatro sitios en total. En un comparador este es
  de los peores fallos posibles, porque la respuesta equivocada tiene la misma pinta que la
  buena, y el script que sale de ahí quita una foránea que nadie pidió quitar.

  Queda fijado con dos pruebas de mesa que comparan un esquema consigo mismo y exigen que
  no salga nada: sin servidor y en microsegundos. Devolviendo el fallo a mano se ponen
  rojas y dicen el síntoma exacto —la misma foránea suelta en los dos lados—.

  **Y un tercer fallo, este de las pruebas.** Con dos bases en juego salió que las dos
  pruebas del guardia compartían una sola, y `cargo test` las corre a la vez: una tiraba el
  escenario mientras la otra lo usaba. Se veía como un rojo que cambiaba de prueba en cada
  pasada, que es la peor forma de verlo, porque parece cosa del motor y es cosa de las
  pruebas. Ahora cada una tiene su base, y las búsquedas de tabla filtran por esquema: sin
  eso, una prueba leía la tabla de la vecina y concluía que el motor había revertido algo
  que nadie había aplicado allí.

  Comprobado corriendo las nueve de servidor **tres veces seguidas** contra MySQL 8.4, en
  verde las tres, y las cuatro de MySQL también contra MariaDB 11.8 —índice descendente
  incluido—.

  La lección, que es la tercera vez que aparece en este proyecto: **lo que no se puede
  repetir no está probado**. Una prueba que depende de algo sembrado fuera, o de que nadie
  más toque su escenario, dice algo la primera vez y nada las siguientes.

- **Buscando por qué SQL Server tardaba, apareció que se estaba comiendo los acentos.**
  La queja era de tiempo: comparar dos bases locales marcaba **84 s** y el usuario pensaba
  que se había colgado. La sospecha de partida era el transporte —Schemir entra por ODBC y
  ODBC se había medido más lento que TCP— y resultó ser falsa. Lo que había era otra cosa,
  y peor.

  **Medir primero, y medir lo que de verdad pasa.** Para tener con qué comparar se armó una
  base sintética de 1500 tablas, 19 499 columnas, 1200 módulos, 1499 foráneas y 4541
  índices, con cuerpos de vista y de procedimiento del tamaño que tienen los de verdad. Con
  ella se cronometró cada tramo por separado: traer las filas del catálogo, `read_schema`
  entero, `compare_schemas`, generar el guion, los diagramas y serializar la respuesta. Y
  después lo mismo contra las bases reales de la máquina. La conclusión fue que **ninguna
  de las piezas que se sospechaban tardaba nada**: comparar dos bases de verdad eran unos
  200 ms de Rust, y pintar once mil objetos en la interfaz, 79 ms. Los 84 s no estaban en
  el sitio donde se estaban buscando.

  **El lector de ODBC ponía a cero 64 KiB en cada celda.** `get_text` de odbc-api empieza
  por `buf.resize(buf.capacity(), 0)`: borra TODA la capacidad reservada, no el valor que
  va a leer. Así que la capacidad del buffer no es «lo que cabe», es **lo que se borra en
  cada celda**. Aquí se reservaban 64 KiB con un comentario que decía que así se ahorraban
  viajes al controlador. Era verdad a medias: ahorra viajes en la celda larga, que es una
  de cada mil, y cobra el borrado en las otras novecientas noventa y nueve. Leer una base
  de 2482 filas por 17 columnas eran cuarenta y dos mil celdas por 64 KiB = **2,7 GiB de
  ceros escritos** para traer unos pocos megabytes de catálogo.

  Con el buffer corto —256 elementos, y devuelto a ese tamaño después de cada celda, porque
  un `Vec` no encoge solo y el primer procedimiento de 200 KiB dejaba el buffer grande para
  todas las demás— `read_schema` de la base sintética pasó de **141 s a 3,0 s** en compilado
  de desarrollo, y de 1,58 s a 1,32 s en compilado de publicación. Sobre una base real de
  317 tablas: de 28,1 s a 1,8 s.

  **Y de ahí salió el fallo de verdad: «añadido» volvía como «a?adido».** Al escribir la
  prueba que fija el buffer corto —un cuerpo de procedimiento de 150 000 caracteres y una
  celda de 68 000, que no caben en 256 y obligan a leer en varios viajes— se le pusieron
  acentos y emoji para que un corte a mitad de carácter se notara. No se notó ningún corte;
  se notó que los acentos no llegaban. `get_text` pide la celda como `SQL_C_CHAR`, o sea
  que el controlador convierte el `nvarchar` a la página ANSI del cliente: en Windows en
  español, Windows-1252, donde «ñ» es el byte `0xF1`, que **no es UTF-8 válido**, y
  `from_utf8_lossy` lo cambiaba por el carácter de reemplazo.

  O sea que Schemir leía mal **todo** el texto no ASCII de un SQL Server: nombres con
  acentos, comentarios dentro de los procedimientos, `DEFAULT` de texto y las propias filas.
  Y lo hacía en silencio, porque sustituye un carácter por un carácter: **el largo
  cuadraba**. Si la prueba hubiera comprobado solo que el valor llega con el tamaño
  correcto, habría pasado en verde. Se arregla pidiendo `get_wide_text`, que es `SQL_C_WCHAR`
  —UTF-16, que es lo que un `nvarchar` es por dentro— y no hay conversión que perder.

  **Lo peor no era perder los acentos: era que los dos transportes no coincidían.** El
  camino TCP (`tiberius`) sí sabe UTF-16 y leía bien lo que ODBC rompía. Como ODBC es el
  preferido cuando hay controlador, la misma base leída por un camino y por el otro daba
  textos distintos, así que **comparar una base consigo misma podía reportar diferencias
  según por dónde se hubiera entrado**. En un comparador ese es el peor fallo posible,
  porque la respuesta equivocada tiene exactamente la misma pinta que la buena. Hay una
  prueba nueva dedicada solo a eso: leer la misma base por los dos caminos y exigir que
  traigan lo mismo.

  **Y se ha visto en verde.** La instancia de la máquina de desarrollo tiene TCP/IP
  deshabilitado y rechaza el 1433 —que es justamente por lo que ODBC es el camino por
  defecto—, así que la prueba se saltaba sola con su motivo escrito. Se levantó un SQL
  Server 2022 en contenedor para tener los dos caminos a la vez, mapeado al **14333 y no al
  1433 a propósito**: con el puerto por defecto `connection_string` manda el nombre del
  servidor a secas para que el controlador elija transporte como SSMS, y en esta máquina eso
  habría entrado por memoria compartida **a la instancia local de verdad** en vez de al
  contenedor. La prueba pasa, y reintroduciendo el fallo a mano se pone roja diciendo dónde:
  «se separan en el carácter 92 — ODBC `a?adido`, TCP `añadido`». Que es lo que se le pide a
  una prueba: que falle cuando toca y que diga por qué.

  Lo que queda fuera: contra el contenedor los dos lectores van por TCP, porque un
  contenedor de Linux no tiene memoria compartida ni canalizaciones que ofrecerle a un
  cliente de Windows. No importa para lo que esta prueba vigila —la conversión que se perdía
  la hace la biblioteca cliente, no el cable—, pero conviene decirlo en vez de dejar creer
  que se compararon los dos protocolos.

  **Por qué el usuario vio 84 s y no 2 s: estaba usando un compilado de desarrollo.** En el
  proyecto solo existía `target/debug`, y el README manda arrancar con `npm run tauri dev`,
  que es exactamente eso. El fallo del buffer era 47 veces peor sin optimizar que con ella,
  así que lo mismo que en publicación costaba 1,6 s costaba 141 s. El README ahora lo dice.

  Dos cosas que llevarse de aquí. Una: **cuando el tiempo no cuadra, medir cada tramo antes
  de tocar nada** —la hipótesis de partida, ODBC contra TCP, era razonable y era falsa, y
  perseguirla habría roto las conexiones a instancias sin TCP sin arreglar nada—. Y dos:
  **una prueba que comprueba el tamaño no comprueba el contenido**; este fallo cuadraba
  carácter por carácter y solo se cayó al mirar lo que ponía.

- **Lo que ESCRIBE filas, probado también — y el guardia prometía de más.** Tras el lector,
  la otra mitad: que el guardia de pérdida de datos pare de verdad y que el DDL de identidad
  se aplique de verdad, contra PostgreSQL 17, MySQL 8.4 y MariaDB 11.8.

  *(Este título promete de más, y se corrige aquí en vez de reescribirlo: lo que se probó es
  el DDL —el guardia y la identidad—, no el script de DATOS. El README nunca lo dio por
  hecho; esta entrada sí. Los datos se probaron después, y ahí salieron otros dos fallos:
  está en la entrada de arriba del todo.)* Hasta ahora las dos
  cosas estaban cubiertas solo por pruebas del SQL generado, que es comprobar que el freno
  está puesto sin pisarlo nunca.

  **El DDL de identidad: bien en los tres.** El `MODIFY COLUMN … AUTO_INCREMENT` de MySQL y
  MariaDB y el `ADD GENERATED BY DEFAULT AS IDENTITY` de PostgreSQL se aplican, el catálogo
  los ve después, y —que es lo que de verdad prueba algo— insertando sin dar el `id` el
  motor numera solo. Una columna puede quedar marcada como identidad y aun así no servir
  para nada si el DDL se aplicó a medias; por eso la prueba inserta.

  **El guardia frena en los tres**, con el error que está diseñado para eso en cada motor, y
  la columna con datos sobrevive. Pero salió una diferencia que no estaba dicha en ninguna
  parte: **parar y deshacer no son lo mismo**. PostgreSQL recibe el script entero en un solo
  mensaje (`batch_execute`) y eso va en una transacción implícita, así que al saltar el
  guardia no queda NADA, ni siquiera lo que ya se había aplicado antes. MySQL y MariaDB
  hacen COMMIT implícito en cada DDL, y `apply_script` manda las sentencias una a una sin
  transacción ninguna: **lo anterior se queda puesto y no hay vuelta atrás**. El comentario
  del guardia decía «para al primer error y revierte», a secas, y esa segunda mitad era
  falsa en dos de los cuatro motores. En un comparador la diferencia importa: un script que
  toca diez tablas y se detiene en la cuarta deja tres cambiadas.

  No se arregla envolviéndolo en una transacción, porque MySQL no sabe deshacer un DDL. Se
  arregla **diciéndolo**, que es la regla de la casa: el guardia de MySQL / MariaDB ahora
  lleva su propia línea avisando de que lo anterior no se deshace, y el comentario del
  código separa las dos promesas en vez de dar una por la otra.

  **Y una lección sobre las propias pruebas.** La primera versión no se podía repetir: como
  en MySQL no hay vuelta atrás, la segunda pasada encontraba el escenario a medio aplicar y
  fallaba. Ahora cada prueba se prepara su escenario, y las de filas leen la semilla de
  `scripts/semillas/` en vez de llevar una copia, para que no haya dos definiciones que se
  separen en silencio. Comprobado corriéndolas dos veces seguidas contra los tres motores.

  Eso destapó además que **`lee_de_un_servidor_de_verdad_lo_que_dice_que_lee` nunca estuvo
  en condiciones de correr fuera de la máquina donde se escribió**: necesita un escenario
  «tienda» —dos bases, columna generada, foráneas cruzadas, índice por prefijo, disparador,
  procedimiento con IN/OUT— que se sembró a mano y jamás entró al repositorio. Una prueba
  que solo corre en un sitio no es una prueba, es un recuerdo. Por ahora avisa y se sale en
  vez de reventar; la semilla queda pendiente.

- **El lector de FILAS, por fin contra servidores de verdad — y traía dos fallos.** Era lo
  último que el propio README seguía admitiendo como no visto: el esquema ya estaba probado
  contra Azure, AWS y contenedores, pero las filas no las había leído nunca un servidor de
  verdad. Ahora sí, contra PostgreSQL 17, MySQL 8.4 y MariaDB 11.8.

  La forma de probarlo importa tanto como el resultado. Una tabla con los tipos que peor
  pasan a texto —`BIT`, binarios, `DECIMAL`, `JSON`, `ENUM`, `SET`, fechas, `money`,
  arrays, intervalos, `uuid`, texto con acentos y emoji— **duplicada en dos copias
  idénticas**. Comparar una copia con la otra tiene que decir «todo igual», así que
  cualquier diferencia que salga es un fallo de LECTURA y no un cambio de datos. Las
  pruebas de mesa no pueden encontrar esto porque parten de valores escritos a mano: el
  servidor nunca llega a opinar.

  **Un `BIT` de MySQL no llegaba, y cada motor lo perdía a su manera.** `CAST(col AS CHAR)`
  sobre un `BIT` devuelve los BYTES crudos, no el número: `b'10101010'` es el byte `0xAA`,
  que no es UTF-8 válido. MySQL no podía convertirlo y la celda acababa en **NULL**;
  MariaDB devolvía `"?"`; y un bit que sí cabía en ASCII salía como un carácter de control.
  O sea que la misma tabla en los dos motores se reportaba entera como diferente. Ahora se
  pide `CAST(col + 0 AS CHAR)`, que es el valor numérico —lo que un `BIT` significa— y lo
  que los dos motores escriben igual: `170` y `170`.

  **Y lo que lo hacía peor: un error de conversión se convertía en NULL en silencio.** El
  lector hacía `.and_then(Result::ok).flatten()`, así que la celda que no se sabía leer se
  mostraba vacía. En un comparador de datos eso es de lo peor que puede pasar: las dos
  bases parecen iguales en esa columna, y si solo falla un lado el script emite
  `SET col = NULL` encima de un dato bueno. Ahora se reporta el error con el nombre de la
  columna. Negarse a comparar es recuperable; decir que está vacío, no.

  **`money` y los arrays de PostgreSQL entraban como numéricos.** Un `integer[]` se lee como
  `{1,2,3}` y un `money` como `$12.34`, y lo numérico se escribe SIN comillas en el INSERT:
  `VALUES ({1,2,3})` no es SQL, y `VALUES ($12.34)` es todavía peor, porque `$12` es un
  PARÁMETRO posicional en PostgreSQL. Los arrays entraban ahí porque el nombre del tipo se
  partía también por `[` y quedaba «integer». Ahora van como texto, que es la misma forma
  literal que PostgreSQL acaba de devolver y acepta de vuelta.

  **Una lección sobre cómo probar, que casi cuesta un diagnóstico falso.** El primer intento
  dijo que Schemir destrozaba el texto con acentos: `dos líneas … 😀` volvía como
  `dos lÃ­neas … ðŸ˜€`. Parecía un fallo grave del lector. No lo era: el cliente `mysql` de
  la imagen usa **latin1** por defecto, había leído el archivo de siembra UTF-8 como latin1
  y guardado el texto ya doblemente codificado. Los bytes de la propia base lo dijeron
  (`C3 83 C2 AD` donde tocaba `C3 AD`). Schemir lo estaba leyendo bien. La regla que queda:
  **ante un valor raro, mirar primero los bytes guardados, no el código que los lee** — y
  sembrar siempre con `--default-character-set=utf8mb4`.

  Las semillas y el cómo correrlo quedan en `scripts/semillas/`, para que esto se repita sin
  volver a armarlo. Las pruebas van marcadas `#[ignore]` y el servidor se dice por variables
  de entorno, así que en el repositorio no hay ninguna contraseña.

  Lo que NO se arregla porque no tiene arreglo, pero queda dicho: **MySQL normaliza el JSON
  y le ordena las claves, MariaDB lo guarda tal cual**. El mismo `{"b":2,"a":1}` sale
  `{"a": 1, "b": 2}` en uno y `{"b": 2, "a": 1}` en el otro, así que comparar un motor
  contra el otro marca como distinta cada columna JSON. Es de los motores, no de Schemir, y
  va junto a lo ya conocido de `int` contra `int(11)`.

- **La 0.2.0 ya está publicada, y lo que vino después no va dentro.** La etiqueta `v0.2.0`
  se puso sobre `f77749e` y el workflow de Release compiló los tres sistemas: siete
  instaladores —`.msi` y `.exe`, `.dmg` y `.app.tar.gz`, `.AppImage`, `.deb` y `.rpm`—.

  Queda apuntado lo que costó entender, porque va a volver a pasar. El workflow crea el
  Release **en borrador**, y GitHub esconde los borradores a quien no tiene permiso de
  escritura en el repositorio. Desde una sesión sin ese permiso, la página de releases
  enseñaba solo la 0.1.0; la página del tag enseñaba «Source code» y nada más —que es lo
  que GitHub muestra cuando NO hay Release—; y el contador «Releases» de la barra lateral
  seguía en 1, porque ese contador no cuenta borradores nunca, ni siendo el dueño. Tres
  señales coincidiendo en que el workflow había terminado en verde sin publicar nada, y
  las tres falsas. Lo zanjó el registro crudo del trabajo: `Found draft release with tag
  v0.2.0` seguido de los `Uploading`. **La regla para la próxima: ante un Release que «no
  aparece», el registro del workflow manda sobre lo que enseñe la web.**

  Después de la etiqueta entraron dos cambios que **no están en esos instaladores** y
  esperaban a la versión siguiente: los tres avisos de aquí abajo (`1ff5098`) y las
  descripciones de los manifiestos pasadas a inglés (`9e05fa4`, que además decían «SQL
  Server, SQLite y luego PostgreSQL», de cuando el plan era tener dos motores). Entonces no
  se renumeró a 0.2.1 porque ninguno arreglaba nada roto; **van dentro de la 0.2.1**, que es
  la que recoge todo esto y está arriba del todo.

  Y una limitación que el registro deja clara: `Signature not found for the updater JSON`
  —los instaladores no van firmados para actualización automática—. La 0.1.0 hacía lo
  mismo, así que no es una regresión, pero mejor escrito que redescubierto.

- **Tres cosas que el script hacía a medias y no decía.** Salieron de revisar la 0.2.
  Ninguna generaba SQL equivocado; las tres incumplían la regla de la casa de decir en un
  comentario lo que no se puede hacer.

  **El guardia prometía más de lo que cumple.** Imprimía «el script se detiene si la tabla
  tiene filas», cierto cuando lo aplica Schemir —que para al primer error y revierte— y
  falso cuando lo ejecutas tú: en SSMS el `RAISERROR` no corta los lotes que vienen tras
  el `GO`, y el siguiente es justo el destructivo. Leías que estabas protegido y el `DROP`
  corría igual. No se arregla cambiando el SQL, y conviene que quede escrito por qué:
  `THROW` termina el lote pero tampoco los que vienen tras el `GO`, y `SET NOEXEC ON` sí
  cortaría el resto pero también se tragaría el `ROLLBACK` que manda `apply_script`, que
  es el camino donde más importa. Así que lo que se arregló es la promesa: cada motor dice
  ahora qué hace falta para que pare de verdad —`sqlcmd -b`, `.bail on`, no usar
  `--force`—. PostgreSQL no lleva nota porque no la necesita, `RAISE EXCEPTION` aborta la
  transacción, y un aviso donde no hace falta es ruido.

  **MySQL no suelta la clave primaria mientras la columna sea `AUTO_INCREMENT`**, y es el
  caso normal: una tabla con `id` autonumérico. El error del motor habla de columnas
  automáticas y no de la clave, así que sin la nota hay que adivinar qué tiene que ver con
  lo que pediste. Va aparte del aviso de las foráneas aunque los dos hablen del mismo
  `DROP`, porque se arreglan distinto: allí se sueltan las foráneas, aquí se quita el
  `AUTO_INCREMENT` y se devuelve después del `ADD`.

  **Quitar `WITH GRANT OPTION` se marcaba como diferencia y el script no decía ni mu.** No
  se puede sin revocar, y revocar en cascada puede llevarse por delante todo lo que esa
  cuenta haya concedido, así que Schemir no lo hace —igual que no revoca nada—. Pero
  callarse no vale cuando la pantalla **sí** enseña la diferencia: un script que no la
  arregla ni la menciona deja creyendo que la arregló. Ahora sale el `REVOKE GRANT OPTION`
  comentado, con lo que puede arrastrar.

- **MySQL y MariaDB, leídos por fin contra servidores de verdad.** Hasta ahora el lector
  se apoyaba en el catálogo y en pruebas con filas armadas a mano, y nunca había hablado
  con un motor. Se levantaron los dos a la vez en contenedores —MySQL 8.4 y MariaDB
  11.8— con un esquema que lleva a propósito todo lo que estaba en duda. Salió bien lo
  que se esperaba: `AUTO_INCREMENT` llega como identidad, la clave primaria compuesta
  marca sus dos columnas, la columna generada `STORED` llega como persistida, **el `DESC`
  de un índice llega marcado** —que el ROADMAP daba por sin ver fuera de SQLite— y el
  procedimiento rearmado desde `ROUTINES` + `PARAMETERS` saca sus parámetros con modo y
  tipo. Y salió también lo que no se esperaba, que es para lo que sirve probar:

  **Dos bases con la misma foránea se fundían en una sola.** El mapa de claves foráneas se
  indexaba solo por el NOMBRE de la restricción, que en MySQL solo es único dentro de su
  base; y como el lector lee todas las bases del servidor, `tienda.fk_pedido_cliente` y
  `tienda_dst.fk_pedido_cliente` caían en la misma entrada y apilaban sus columnas allí.
  Salía `FOREIGN KEY (cliente_id, cliente_id) REFERENCES cliente (id, id)`, que no es SQL
  válido, y además una de las dos foráneas desaparecía: el servidor tenía cuatro y Schemir
  reportaba dos. Con una sola base en el servidor no se ve nunca, y por eso ninguna prueba
  de mesa lo pilló: todas parten de filas escritas a mano, donde a nadie se le ocurre
  repetir un nombre.

  **El prefijo de un índice se perdía.** `KEY ix_cliente_nombre (nombre(20))` indexa veinte
  caracteres, y llegaba como si cubriera la columna entera. Eso hacía dos cosas mal a la
  vez: el script recreaba el índice ancho —en una columna larga eso no es un matiz, es
  otro índice— y dos esquemas que solo se diferenciaban en el prefijo salían **iguales**,
  que es la peor forma de equivocarse en un comparador porque no se nota. `Index` gana
  `prefixes`, alineada con `columns` y leída por el mismo accesor que ya emparejaba columna
  y sentido, y el prefijo entra en la firma que se compara. Al generar, solo MySQL lo
  escribe; los otros tres hacen la columna entera, que es lo único que saben, y lo dicen
  con un `-- (!)` encima en vez de cambiarlo en silencio.

  **El índice que MySQL se hace solo contaba como tuyo.** El motor crea uno por cada foránea
  que no tenga ya un índice que le sirva, y le pone el nombre de la restricción; el
  catálogo no los distingue. Así que una base con la foránea cubierta por un índice propio y
  otra sin cubrir daban una diferencia que no existe, y el script emitía un `CREATE INDEX`
  de algo que el motor pone por su cuenta.

  Lo que queda sin tocar: MySQL dice `int` donde MariaDB dice `int(11)`, así que comparar
  uno contra otro marca como distinta cada columna entera. Entre dos MySQL no pasa.

- **PostgreSQL exige el cifrado en vez de caer en claro sin avisar.** El modo SSL no se
  fijaba en ninguna parte, así que se quedaba en el valor por omisión de `tokio-postgres`,
  que es `Prefer`: intenta cifrar y, si el servidor contesta que no, **sigue en claro sin
  decir nada**. O sea que se podía dejar la casilla sin tildar —pidiendo expresamente que se
  validara el certificado— y acabar en una conexión sin cifrar, sin certificado que validar
  y sin un solo aviso. Es la peor forma de fallar en seguridad: no da error, no sale en
  pantalla y no se nota nunca. Ahora el trato es el mismo que en MySQL: validando se exige
  cifrado y no hay vuelta atrás; confiando en cualquiera se admite el retroceso a texto
  plano, que es lo que hace falta para un PostgreSQL local con `ssl = off`. El armado de la
  `Config` salió a su propia función para poder mirarlo sin un servidor delante, con una
  prueba que fija las dos correspondencias: un valor por omisión que nadie toca no se
  arregla teniendo cuidado, se arregla con que algo lo compruebe. De paso, el comentario de
  cabecera del módulo decía que «para el MVP conecta sin TLS», cosa que dejó de ser verdad
  cuando se añadió el conector; un comentario que miente sobre seguridad es peor que no
  tener ninguno, porque el que lo lee ya no mira el código.

- **Dos fallos que solo salieron con la aplicación delante.** El primero es feo y era
  reciente: `.rows-g-body` lleva `display: flex`, y eso gana al atributo `hidden`, así que
  plegar un grupo desde JS no ocultaba nada. La flecha decía «plegado» y las quinientas
  filas seguían debajo —**la lista medía 27161 píxeles en vez de 684**—, de modo que el
  agrupado recién hecho no estaba plegando nada. Lo grave no es el fallo sino que se dio
  por comprobado: en el banco se midió la propiedad `hidden`, que sí cambiaba, en lugar del
  alto que ocupa en pantalla. Se comprobó la intención en vez del resultado, que es
  justamente lo que un banco de pruebas no debe dejar pasar. Ahora la comprobación barre el
  documento entero buscando elementos con `hidden` cuyo `display` calculado no sea `none`:
  antes del arreglo salían trece, después ninguno.

  El segundo venía de mucho antes. `.sel-master` es un `<label>`, y la regla global
  `label { display: flex; flex-direction: column }` —puesta para los campos del formulario,
  donde el rótulo va encima— le ponía la casilla de «Sincronizar todo» sobre su propio
  texto. En su banda antigua pasaba desapercibido; al meterla en la fila de herramientas
  quedó a la vista. El diseñador ya tenía un comentario avisando de esa trampa y aun así
  quedaba este sitio sin cubrir.

- **La pantalla de comparación, mirada con una comparación de verdad.** Con 593 objetos
  delante, de los 1031 píxeles de alto de la ventana **676 se gastaban antes de la primera
  línea de la lista**: el 66 % era cabecera y quedaban cinco filas a la vista. Cuatro
  recortes. El stepper «1 Conexión — 2 Comparación» se esconde una vez comparado, que ahí
  ya no dice nada y para volver está el botón. Las cuatro tarjetas grandes y los cuatro
  chips de filtro eran lo mismo dos veces —los mismos nombres y los mismos números, a
  ciento treinta píxeles uno de otro—, así que el número se metió dentro del chip, que
  además es lo que uno quiere hacer al leerlo: ves 142 diferentes y pulsas ahí. La cabecera
  de fase se fue a la fila de las pestañas y «Sincronizar todo» junto al buscador. Y esas
  dos barras se quedan pegadas al desplazar, con el `top` de la segunda **medido** y no
  escrito a mano: la cabecera cambia de alto con el idioma y con el ancho, y un número fijo
  dejaría una rendija por la que se ven pasar las filas. La primera línea de grupo sube de
  676 a 231 píxeles.

- **El botón de comparar dice que sigue vivo.** La comparación contra dos servidores en la
  nube tardó medio minuto y parecía colgada: el botón se deshabilitaba, cambiaba el texto a
  «Comparando…» y ahí se quedaba, gris y quieto. Ahora lleva los segundos subiendo. Lo que
  desmiente un cuelgue no es la ruedecilla girando —una animación CSS gira igual aunque el
  programa haya muerto— sino un número que avanza, porque para avanzar hace falta que el
  reloj siga atendiendo a la página. La barra de debajo es indeterminada a propósito: el
  backend hace la comparación de una tacada y no sabemos por dónde va, así que un porcentaje
  sería inventado.

- **El editor de tabla, por pestañas.** Columnas, índices y comprobaciones estaban
  apilados y se repartían el alto del diálogo, con un reparto al revés de lo que uno
  quiere: con quince columnas se veían **cinco** —240 píxeles de los 678 que ocupa la
  lista— mientras «Sin índices» y «Sin comprobaciones» se llevaban doscientos cincuenta
  para no decir nada. Con pestañas, la que miras se queda con todo el alto: once de
  quince. Lo que se pierde al esconder una sección detrás de una pestaña es saber si la
  tabla tiene índices sin ir a mirar, así que cada pestaña lleva su número, y el cero se
  dice apagado porque no pesa lo mismo que un tres. En lógico no sale la tira: ahí no hay
  nada que elegir. De paso, quién decide lo que se ve quedó en un solo sitio; antes
  `ixCaja.hidden` se escribía en tres.

- **Moverse por un modelo de ochenta y cuatro tablas.** Probando el importador con un
  esquema real salieron tres cosas que con cuatro tablas no se ven. La primera, que el
  lienzo mide 15124×5991 y la ventana enseña 1115×665: **se ve el 0,8 % del modelo**, y
  para recorrerlo solo estaban las barras y la rueda. Ahora el botón izquierdo arrastra el
  lienzo, con la mano en el cursor para que no haya que descubrirlo probando; el marco de
  selección pasó a Mayús, porque moverse es lo que se hace casi todo el rato y lo que se
  hace casi todo el rato no puede pedir una tecla. Las flechas mueven la vista, con Mayús
  a zancadas.

  Y un **mapa del modelo** en una esquina —el «overview» de ERwin—: el modelo entero
  encogido con el recuadro de lo que estás viendo, donde pulsas o arrastras y la vista va
  ahí. Sin texto, porque a 1:79 no se leería y lo único que se busca es la forma. Sale
  solo cuando el modelo pasa de vez y media la ventana, que es cuando ves menos de dos
  tercios y empiezas a no saber dónde estás; no se mide por `scrollWidth`, porque el
  lienzo lleva siempre margen de sobra para soltar una tabla más allá de la última y
  entonces no se escondería nunca. El recuadro se mueve desde el propio arrastre, en el
  mismo fotograma que la mano, no esperando al evento `scroll`.

- **«200 problemas» cuando no había ni un error.** La barra de estado contaba errores y
  avisos juntos, y en el esquema de prueba salía «200 problemas½ cuando los 197 eran el
  mismo aviso —foránea sin índice— y no había un solo error. Eso tiraba la regla del
  proyecto justo donde más importa: un **error** es lo que el motor va a rechazar, un
  **aviso** es un consejo de modelado. Ahora se cuentan por separado, y el árbol parte
  Problemas en Errores y Avisos cuando hay de los dos —con un solo nivel sigue plano, que
  envolverlo no separa nada—. Los 197 eran ciertos: PostgreSQL no crea índice para una
  foránea, y ese esquema no declara ni un `@@index`.

- **El resumen del importador, de cuarenta líneas a cuatro.** Veintitantas eran el mismo
  aviso cambiando el nombre de la columna, y una lista así no se lee: se cierra, y
  entonces tampoco se leen las dos que sí importaban. Los avisos pasan por `avisa(clave,
  donde, extra)` y se juntan por causa Y contenido —«solo dice Int» y «solo dice String»
  son cosas distintas—, se cuentan, se nombran los cuatro primeros y el resto va como «y
  N más». Y se dejó de avisar de lo que no se había inventado: `Int` → `integer` no
  pierde nada, así que solo se avisa cuando se inventó **un número**, como el 255 de
  `varchar(255)`. Eso solo quitó 130 columnas de ruido.

- **Traer un esquema de Prisma.** El diseñador ya exportaba a Prisma; ahora también lo lee.
  Lo difícil no era leer el archivo —la gramática de Prisma es pequeña y el modelo de
  destino ya estaba definido por `esquemaAModelo`— sino que **Prisma guarda menos que el
  modelo**: `prismaType` es de muchos a uno, así que un `Float` no dice si era un
  `decimal(18,2)` o un `double`, y un `String` no trae longitud. Eso no se arregla leyendo
  mejor, porque no está en el archivo. De ahí las dos reglas: lo que el archivo diga se
  respeta —los tipos nativos `@db.VarChar(200)` mandan sobre cualquier valor por omisión—,
  y lo que no diga se supone **y se dice**, en un resumen al terminar. Los avisos van
  agrupados por causa: en SQLite, donde Prisma no admite tipos nativos, uno por columna
  habría dado una lista que nadie lee.

  Para que la vuelta fuese de verdad, el exportador también cambió: escribe los tipos
  nativos, el `@@map` con el nombre real de la tabla —Prisma exige que el modelo empiece
  en mayúscula, así que `cliente` sale como `Cliente`—, el `onDelete`/`onUpdate` que Prisma
  sí tiene y no se estaba usando, el nombre de cada comprobación, y los verbos de la
  relación en un comentario, porque son la parte del modelo que se lee en voz alta y
  perderlos en silencio es justo lo que el proyecto no hace. Resultado: de los doce casos
  de prueba (tres ejemplos × cuatro motores), **nueve vuelven idénticos** hasta el nombre
  del índice. Los tres que no son los de SQLite, y solo en la longitud: el conector de
  SQLite de Prisma no admite tipos nativos, y SQLite no comprueba las longitudes de todos
  modos.

  De paso, `now_default` bajó al catálogo de Rust. Cómo escribe cada motor «ahora» es un
  hecho del motor, como el `uuid_default` que tiene al lado; sin eso, un `GETDATE()` volvía
  convertido en `CURRENT_TIMESTAMP`, que es lo mismo pero no es lo que había escrito.

- **Capturas del README, y cómo rehacerlas.** Las tres eran de cuando el proyecto se llamaba
  *DataDiff* — el README enseñaba el **nombre anterior** del programa y un diseñador que ya no
  existe, y nadie se dio cuenta porque rehacerlas era un trabajo manual que no estaba escrito
  en ninguna parte. Ahora lo está: `scripts/capturas.py` arma las dos bases SQLite de prueba y
  las páginas de captura, y `src-tauri/examples/captura_comparacion.rs` corre el comparador
  **de verdad** sobre esas dos bases y escupe el mismo JSON que recibiría la pantalla. Lo que
  se ve en las capturas es la aplicación: el mismo `index.html`, el mismo CSS y el mismo
  `main.js`; lo único que se sustituye es el puente a Rust, y no para inventarse las
  respuestas. La alternativa era dibujar las pantallas a mano, que es justo lo que una captura
  no debe ser. Se sacan con Chrome sin ventana a doble resolución; las páginas de captura
  apagan toda transición porque si no la foto sale a mitad de una animación y la pantalla
  aparece descolorida.
- **El README decía que faltaban cosas que ya están.** La versión en inglés ya existía —la
  entrada del roadmap estaba desactualizada—, pero su sección de limitaciones afirmaba que no
  se leían las columnas calculadas, que no se comparaban los tipos definidos por el usuario,
  que no había ordenación por dependencias ni traducción de tipos entre motores, que los datos
  solo se comparían en SQLite y que PostgreSQL confiaba en el certificado del servidor. Las
  seis cosas estaban hechas. Un README que niega una funcionalidad que existe es tan malo como
  uno que anuncia una que no: en los dos casos, quien lo lee decide con datos falsos. Ahora
  dice lo que hay, y dice también lo que sigue sin verificarse contra un servidor de verdad,
  que es el único hueco que no se cierra sin los servidores.
- **CI en cada push, y en cualquier rama.** Las dos entradas que había aquí —«CI» e
  «instaladores para Windows y Linux»— estaban desactualizadas: los dos flujos ya existían y
  `release.yml` ya empaqueta el `.msi`, el `.AppImage`, el `.deb` y el `.dmg` en los tres
  sistemas al crear un tag. Lo que de verdad faltaba era que CI **corriera**: estaba atado a
  `main` y a los pull request, así que todo el trabajo de una rama larga se quedaba sin
  comprobar hasta el final, que es justo cuando ya cuesta arreglarlo. Ahora corre en toda rama
  y en ningún tag —un tag ya lanza el empaquetado, y compilar lo mismo dos veces no dice nada
  nuevo—, con el grupo de concurrencia atado a la **rama** y no a la referencia para que una
  rama con pull request abierto no compile dos veces lo mismo en paralelo. Y se añadió un
  tercer trabajo: la **comprobación de traducciones** que se venía haciendo a mano en cada
  commit (`scripts/comprobar-i18n.py`). Es la que más falta hacía en una máquina, porque una
  clave que falta no rompe nada que el compilador o los tests noten —la interfaz enseña el
  identificador crudo, `field.trustCert` en vez de un texto— y solo se descubre mirando la
  pantalla en el idioma que nadie mira. No se añadió `cargo fmt --check` ni `clippy`: no se
  pueden comprobar desde la máquina de desarrollo de ahora mismo, y un CI que falla el primer
  día por cosas de formato no lo mira nadie, que es peor que no tenerlo. *(Los dos entraron
  después; está contado arriba, en «Lo último».)*
- **Validación del certificado del servidor.** Hasta ahora se confiaba en cualquiera que
  presentara el servidor, en los tres motores. El cifrado protege de quien **escucha**, pero no
  de quien **contesta** en lugar del servidor, y validar es lo único que distingue las dos
  cosas. Ahora se valida **de serie**, también en una conexión guardada de antes, y confiar en
  cualquiera es una casilla que hay que tildar a propósito. Eso hace fallar la conexión a un
  servidor con certificado autofirmado —lo normal en un SQL Server recién instalado—, y es
  molesto y es correcto: una conexión que falla y **dice por qué** se arregla tildando una
  casilla; una que confía en cualquiera no se nota nunca. Por eso el mensaje de error dice qué
  tildar, que es la otra mitad del cambio y no un adorno. Para una CA propia de la empresa hay
  un campo de **certificado PEM**: sin él, la única salida sería confiar a ciegas, porque una
  base detrás de una CA interna no la valida el almacén del sistema. En MySQL, además, se
  quitó el reintento en claro cuando se valida: estaba puesto para un MySQL local sin
  certificados, pero habría anulado la validación entera —un servidor que no convence habría
  caído a texto plano, que es **peor** que lo que había antes, porque antes al menos cifraba—.
- **Comparar datos entre motores DISTINTOS.** Antes se exigía el mismo motor a los dos lados:
  las filas se comparan como texto y cada motor escribe el mismo valor a su manera —un
  booleano es `t` en PostgreSQL y `1` en los otros tres, un `decimal(18,2)` sale `1.50` en
  unos y `1.5` en otros—, así que entre dos motores distintos salía que **todas** las filas
  eran diferentes, que es peor que no comparar: parece una respuesta. Ahora los valores se
  normalizan por su clase antes de compararlos, y también la **clave**, porque una fila cuya
  clave estuviera escrita distinto no se emparejaría y el script la insertaría otra vez. El
  **texto no se toca**: un espacio al final de un `varchar` es un dato, no un adorno, y
  recortarlo diría que dos filas distintas son iguales —el error grave aquí; el otro solo
  molesta con un `UPDATE` de más—. Un número se limpia como **texto** y no pasando por coma
  flotante: un `decimal(38,10)` no cabe exacto en un `double`, y dos valores que el motor
  distingue acabarían siendo el mismo. Lo que no tenga forma de número —un `1e3`, un `NaN`,
  una fecha mal clasificada— se deja tal cual.
- **Permisos.** Se leen en los tres motores que tienen usuarios y se comparan, pero la opción
  nace **apagada**: quien compara dos bases para igualarlas casi nunca quiere igualar también
  quién puede entrar en ellas, y los usuarios de desarrollo y los de producción no son los
  mismos ni deben serlo. Los `GRANT` que falten se escriben; los `REVOKE` salen **comentados**,
  y no por falta de ganas: quitarle a alguien un permiso es la única operación de todo el
  script cuyo error deja a una **persona** fuera de la base, y un permiso de más en el destino
  puede estar ahí porque alguien lo puso a mano por un motivo que el origen no sabe. Se
  escribe para que se vea, y se deja comentado para que lo descomente quien sí lo sabe.
- **Secuencias y tipos definidos por el usuario.** Leer los tipos no servía de nada hasta que
  el generador supo ordenar por dependencias: una columna de un tipo que todavía no existe no
  se puede crear. Ahora salen los primeros del script, y los sobrantes se sueltan los últimos,
  al revés y por el mismo motivo. Una secuencia tiene **estado**, así que cambiarla es un
  `ALTER` y no un `DROP` + `CREATE`: recrearla la devolvería a su arranque y cualquier tabla
  que tire de ella empezaría a repetir números. Reiniciarla se deja **comentado**. No se lee
  por dónde va —es su estado, no lo que la secuencia es— ni cuenta el `cache`, que es una
  decisión de rendimiento del servidor. MySQL y SQLite no los tienen y ahí la lista queda
  vacía: fingir una secuencia con una tabla de un contador daría algo que se parece y no se
  comporta igual bajo concurrencia, que es justo para lo que sirve.
- **El guardia distingue ensanchar de estrechar.** Pasar de `varchar(400)` a `varchar(800)`
  no puede truncar nada —lo que cabía en 400 cabe en 800— y antes detenía el script igual
  que un estrechamiento. Lo malo no era el aviso de más: era que para seguir había que apagar
  el guardia **entero**, y quedaba apagado para el cambio peligroso que viniera detrás. Solo
  dice que ensancha donde es seguro, y ante la duda dice que no: un falso *ensancha* deja
  pasar un truncamiento en silencio, que es el peor resultado posible; un falso *no ensancha*
  solo molesta con un aviso de más. De ahí que `varchar(10)` → `char(10)` cuente como
  estrechar aunque el ancho sea el mismo —el `char` rellena con espacios y el valor cambia de
  forma— y que subir la escala de un decimal sin subir la precisión tampoco cuente: quita
  dígitos por la izquierda, que es donde están los que importan.
- **Las restricciones `UNIQUE` se leen y se escriben como restricciones**, no como índices
  únicos. El estado final de la base era el mismo por los dos caminos, pero no se manejan
  igual: pedirle a SQL Server que suelte con `DROP INDEX` el nombre de una restricción da un
  error, porque ese nombre no es un índice. Y la que bautizó el motor se declara **sin
  nombre**, que es lo que hace SSDT: copiar el `UQ__pedido__3213E83F…` del origen le mete al
  destino un nombre que no significa nada y que esa base no habría puesto. MySQL es la
  excepción, y no por descuido: allí la restricción **es** el índice y se suelta con `DROP
  INDEX`. Lo que trae `INCLUDE` o `WHERE` vuelve al camino del índice aunque venga marcado
  como restricción: ninguna restricción los admite, y más vale un índice único de más que un
  script que no corre.
- **Columnas calculadas**, que son otra cosa distinta de las que se autogeneran: una de
  identidad recibe un valor **una** vez, al insertar, y ahí se queda; una calculada no tiene
  valor propio nunca. Se leen en los cuatro motores y se escriben como cada uno las quiere
  —SQL Server no admite el tipo delante, PostgreSQL exige el `STORED`—. En el diseñador
  entran por el desplegable que ya responde *quién pone el valor*, con dos opciones según se
  guarde el resultado o se recalcule, y la casilla del valor por defecto pasa a ser la de la
  expresión: son la respuesta a la misma pregunta y nunca se usan a la vez. Cambiar la
  expresión **quita la columna y la vuelve a poner**, porque ningún motor tiene un `ALTER`
  que la cambie, y eso es seguro justamente porque la columna no guarda nada propio.
- **Mapeo de tipos entre motores.** El tipo se traduce al del destino cuando los dos motores
  son distintos: `nvarchar(50)` sale como `varchar(50)` en PostgreSQL y `uniqueidentifier`
  como `uuid`. Se traduce por **concepto** y no motor a motor — cuatro motores dan doce
  direcciones y doce tablas que mantener; reduciendo cada tipo a lo que *es* hacen falta dos
  tablas por motor, y añadir un quinto no toca las de los otros cuatro —. Lo que se pierde
  **se dice**: un `datetimeoffset` en MySQL pierde el huso, un UUID se vuelve `char(36)`, y
  eso sale como comentario delante del `CREATE TABLE`. Un tipo que no se reconoce va tal
  cual y lo avisa, porque inventarse una traducción sería peor que dejarlo. Comparando dos
  bases del **mismo** motor no se toca nada: el tipo sale letra por letra como siempre.
- **Ordenación por dependencias.** Las vistas, los procedimientos y las funciones salen
  ordenados por quién necesita a quién, y las tres categorías **juntas**, porque las
  dependencias cruzan: una vista puede llamar a una función. Antes salían en el orden del
  catálogo, que es alfabético, y una vista montada sobre otra fallaba **al ejecutar** el
  script. Al borrar, al revés: primero el de arriba. Un ciclo —dos procedimientos que se
  llaman entre sí, que es legal— no se deshace, se deja pasar.
- **Informe del modelo (HTML)**, que es documentar el modelo para quien no va a abrir el
  programa. Un solo archivo: el diagrama va **dentro**, como SVG, no como un enlace a una
  imagen al lado — un informe que depende de un segundo archivo llega sin el diagrama en
  cuanto alguien lo reenvía, y llega **roto**, que es peor que llegar sin diagrama. Al ser
  HTML se abre en cualquier parte y se imprime a PDF sin que el diagrama se pixele.
  - Trae lo que SE VE: el área que estés mirando y la vista (lógica o física) que tengas
    puesta. Esto es **lo contrario de lo que hace el script, y a propósito**. El SQL se
    genera siempre del modelo entero porque uno recortado falla al ejecutarlo —la foránea a
    una tabla que quedó fuera no encuentra a dónde apuntar—; un informe recortado no falla,
    es justo lo que hace falta para documentar un subsistema. Lo que no puede pasar es que
    se confunda con el modelo completo: cuando hay área, lo dice la cabecera con las cifras
    y se listan aparte las relaciones que se van fuera.
  - En vista lógica el título de cada tabla **no lleva esquema**, que es la regla que ya
    seguía la pantalla: un esquema es una carpeta de la base de datos y no significa nada en
    un modelo de negocio. La primera versión sí lo ponía.
  - El documento se traduce entero, no solo la interfaz. Es lo que más sale del programa —se
    manda, se imprime, se archiva—, y uno en castellano salido de un programa en inglés no lo
    lee aquel a quien se le manda.
  - La tabla de columnas lleva anchos **fijos**. Con el ancho automático el navegador reparte
    según lo que mide cada celda, y a la definición le quedaban cien píxeles: una nota de dos
    frases caía a **una palabra por línea** y la tabla se iba doscientas líneas hacia abajo.
    La definición es la columna que de verdad se lee en un informe, así que se lleva el
    tercio.

- **Leer filas en PostgreSQL y MySQL / MariaDB**, que cierra el comparador de datos en los
  cuatro motores. Los cuatro siguen la misma idea, que es la que hace esto manejable: **la
  conversión a texto la hace el servidor**, no el lector. Cada driver decodifica un juego de
  tipos distinto y ninguno los cubre todos —en PostgreSQL son decenas, uno por `Type`, más los
  array y los definidos por el usuario—, así que pedir el valor ya en texto evita tener que
  conocer ninguno, y dos lectores distintos devuelven lo mismo para la misma fila.
  - En PostgreSQL se fija además `datestyle = 'ISO, YMD'` y `extra_float_digits = 3` en la
    sesión. Sin eso, un servidor configurado con `datestyle = 'SQL, DMY'` daría `15/01/2024`
    donde otro da `2024-01-15`, y comparar dos bases diría que **todas** las fechas son
    distintas.
  - El binario va en hexadecimal **pelado** en los cuatro, porque el prefijo lo pone después el
    generador según el motor (`0x…` en SQL Server, `X'…'` en los otros). Al escribir esto se
    descubrió que el lector de SQL Server usaba el estilo `1` de `CONVERT`, que ya trae el `0x`
    pegado: habría escrito `0x0x4142`. Arreglado al estilo `2`.
  - Y se descubrió algo peor: el comando `compare_data` tenía **su propia** puerta que seguía
    exigiendo SQLite en los dos lados, así que **el lector de filas de SQL Server no se
    alcanzaba nunca** desde la interfaz. Dos puertas para lo mismo, y solo se había movido una.

## ⚠️ Pendiente de verificar

- **Sincronizar un `datetimeoffset` de SQL Server le cambia el desfase guardado.** No es un
  fallo, es un precio, y hasta ahora no estaba escrito en ninguna parte. El lector pide esas
  columnas con `CONVERT(…, 127)`, que da el instante en UTC: `1999-12-31T23:59:59.9999999-08:00`
  se lee como `2000-01-01T07:59:59.9999999Z`. Aplicar el guion escribe ESE texto, así que la
  fila queda con el mismo instante y el desfase en `+00:00`. Medido: en la tabla de pruebas, la
  fila que copió la semilla conserva su `+05:30` y la que escribió Schemir pasó de `-08:00` a
  `+00:00`, y las dos siguen siendo el mismo instante para el motor.

  La alternativa es el estilo 126, que conserva el desfase, y su precio es peor para un
  comparador: dos valores que **son** el mismo instante tendrían texto distinto y saldrían como
  diferencias falsas. Está comprobado contra el servidor: con el 126 sus textos no coinciden y
  con el 127 sí. Entre cantar diferencias que no existen y normalizar a UTC, hoy se elige lo
  segundo. Si algún día se quiere lo primero, el sitio es `data_cast`, y habrá que decidir qué
  hacer con las diferencias falsas antes de tocarlo.
- **Una clave primaria con NULL en SQLite.** Los otros tres motores no lo permiten —una
  columna de la clave es `NOT NULL` por definición—, pero SQLite sí deja un NULL en una
  columna de clave si la tabla no es `WITHOUT ROWID` ni la columna `INTEGER PRIMARY KEY`. A la
  comparación por pasadas eso no le afecta, porque SQLite no pagina; queda apuntado porque si
  algún día paginara, la cadena de `OR` sobre la clave no sabría qué hacer con ese NULL.


- **SQL Server ya está verificado de punta a punta contra una base real**, además de SQLite.
  Se leyó un esquema de 151 objetos en uso (25 tablas, 21 vistas, 22 procedimientos, 23
  funciones, 31 foráneas, 30 índices) con autenticación de Windows, en ~1,1 s por los dos
  lados, y el comparador reportó los 17 cambios que se le habían metido a propósito a una
  copia, con el detalle columna por columna.

  **PostgreSQL ya tiene la LECTURA DEL ESQUEMA verificada contra servidores reales**, y
  contra dos proveedores distintos a la vez: un Azure Database for PostgreSQL comparado
  con un Amazon RDS, por TLS en los dos lados. Salieron 593 objetos —94 solo en el origen,
  251 solo en el destino, 142 diferentes y 106 iguales— y el comparador los repartió en sus
  trece tipos sin romperse. Que fueran dos nubes distintas no es un detalle: son dos
  certificados y dos redes, así que el TLS quedó probado contra algo que no es localhost.
  Lo que sigue SIN ver en PostgreSQL es la comparación con un servidor anterior a la versión
  10. Leer filas, el guardia de pérdida de datos y el DDL de identidad ya están comprobados
  contra un servidor de verdad.

  **MySQL y MariaDB ya tienen la LECTURA DEL ESQUEMA verificada**, y contra los dos
  motores a la vez, que es la primera comprobación de que un solo lector cubre ambos:
  MySQL 8.4 y MariaDB 11.8 en contenedores, con tablas, claves primarias compuestas,
  foráneas de una y de varias columnas, índices por prefijo y descendentes, columnas
  generadas, CHECK, vistas, procedimiento, función y disparador. La prueba que lo fija va
  marcada `#[ignore]` y se pide con `cargo test -- --ignored`, con el servidor en
  variables de entorno para que no haya contraseñas en el repositorio.

  Leer filas, el guardia de pérdida de datos y el `ALTER … MODIFY COLUMN … AUTO_INCREMENT`
  ya están comprobados contra los dos motores, y entre las tres comprobaciones salieron el
  fallo del `BIT` y la promesa de más del guardia. De la lista de arriba queda sin ver el
  `CREATE` de rutinas y los índices por expresión. Y una diferencia conocida entre los dos motores: MySQL dice `int`
  donde MariaDB dice `int(11)`, así que comparar uno contra otro marca como distinta cada
  columna entera.
- **El `INCLUDE`, los índices filtrados y el sentido `DESC` tampoco se han probado contra
  SQL Server, PostgreSQL ni MySQL reales.** El reparto entre clave e incluidas está cubierto por pruebas a
  partir de filas armadas a mano, y el orden de la consulta también; lo que falta por ver
  es que el servidor devuelva esas columnas como se espera. El índice parcial de SQLite sí
  está comprobado contra una base de verdad.
- **El lector de FILAS ya está verificado en los cuatro motores**, contra servidores de verdad
  y con una tabla de los tipos que peor pasan a texto duplicada en dos copias idénticas, de
  forma que cualquier diferencia delata la lectura. Encontró **tres** fallos reales, los tres
  arreglados: el `BIT` de MySQL volvía como bytes crudos —NULL en MySQL, `"?"` en MariaDB—,
  `money` y los arrays de PostgreSQL se escribían sin comillas en el INSERT, y el hexadecimal
  de un binario en SQL Server salía con el `0x` por duplicado (contado entero más arriba). Las
  semillas están en `scripts/semillas/`.

  **El de SQL Server sigue sin ejecutarse nunca contra un servidor real.** Lo que sí está
  cubierto por tests es dónde está la decisión: el SELECT que arma —que pide cada valor ya
  convertido a texto—, el tipo con que se entrecomilla cada valor y el escapado de los
  nombres. Lo que falta por ver es que el servidor devuelva lo que se espera para cada
  tipo, y que las filas lleguen enteras por los dos transportes, TCP y ODBC.
- **El guardia de pérdida de datos** ya se comprobó contra una base real en los cuatro
  motores: el script aborta y la columna con datos sobrevive. Lo que NO es igual en los
  cuatro es qué pasa con lo aplicado antes del guardia: SQLite, SQL Server y PostgreSQL lo
  deshacen; MySQL y MariaDB no pueden, y por eso el guardia lo avisa por escrito.
- **Las columnas que se autogeneran** están comprobadas contra una base real en los cuatro
  motores: SQL Server (una columna `IDENTITY(100,5)` reporta inicio 100 e incremento 5, y
  agregarla a una tabla con filas funciona), SQLite (el `AUTOINCREMENT` numera de verdad y
  el lector lo detecta en el DDL de `sqlite_master` sin falsos positivos), y ahora
  PostgreSQL, MySQL y MariaDB: se aplica el DDL, el catálogo lo ve, y al insertar sin dar
  el `id` el motor numera solo.
- **Una comparación mantiene DOS conexiones abiertas a la vez**, una por lado, y no hay
  reintento si alguna se corta a medio leer: se pierde todo el esquema ya leído. Con ODBC el
  caso que lo destapó ya no se da (iba por el DAC, que admite una sola conexión), pero el
  comportamiento sigue ahí para cualquier otro corte.
- **Si el camino ODBC sigue siendo más lento que el de TCP, hoy no se sabe.** Esta entrada
  decía que sí, con 3,1 s contra 1,1 s sobre un esquema de 151 objetos, y que la cura era
  traer las filas por lotes con los buffers columnares de `odbc-api`. **Ese diagnóstico ya
  no vale, y conviene decir por qué en vez de borrarlo**: los dos motivos que daba eran
  justamente el fallo que se arregló después.

  Decía que ODBC «pide cada valor como texto». Lo pedía, y ahí estaba el fallo de los
  acentos: ahora lo pide en UTF-16, que es lo que un `nvarchar` es por dentro. Y daba por
  bueno que «reservar el buffer de una vez» había bajado el tiempo de 12,8 s a 3,1 s,
  cuando ese buffer grande era **la causa** de la lentitud: `get_text` pone a cero toda la
  capacidad reservada en cada celda, así que 64 KiB por celda eran gigabytes de ceros por
  lectura. Con un buffer de 256 el mismo esquema se lee en una fracción.

  Lo que no se ha vuelto a medir es la comparación en sí, ODBC contra TCP, después del
  arreglo; los números de arriba son de antes y no sirven para decidir nada. Y en la
  máquina de desarrollo no se puede medir: la instancia tiene TCP/IP deshabilitado y
  rechaza el 1433. Hace falta un servidor que admita los dos caminos.

  De la idea original sobrevive una parte: las filas se siguen trayendo **una a una**
  (`next_row`), así que traerlas por lotes podría ayudar igualmente. Pero ya no es «la»
  cura de un problema medido, es una hipótesis sin medir, y los buffers columnares siguen
  teniendo el mismo pero de antes: exigen un tamaño máximo por columna, y un
  `nvarchar(max)` con el cuerpo de un procedimiento se truncaría.
- **Leer el esquema de una base VIVA puede fallar si alguien la cambia a la vez.** Apareció
  al forzar pasadas en paralelo: si un objeto desaparece entre que la consulta lo lista y
  `pg_get_functiondef` o `pg_get_viewdef` lo abre, PostgreSQL responde `could not open
  relation with OID 20544` y la lectura entera se cae, con un mensaje que no le dice nada a
  quien lo lee. En las pruebas se arregló aislando cada una en su base, que es lo que
  correspondía allí; en el programa sigue tal cual. El comparador además lee en VARIAS
  consultas, así que las tablas pueden venir de un instante y los índices de otro: hoy nadie
  garantiza que lo leído sea una foto de un solo momento. Lo que hay que mirar es si leerlo
  todo dentro de una transacción `REPEATABLE READ` lo arregla de verdad —en PostgreSQL el
  catálogo tiene sus propias reglas de visibilidad, así que **no está dicho que baste**— y
  qué pasa con los otros tres motores.

- El script de datos **ya se aplica** contra PostgreSQL y MySQL, y en SQL Server y SQLite
  sigue sin verse. Son los dos motores donde no hay contenedor a mano: el de SQL Server pide
  el servidor local del usuario, y SQLite ni siquiera tiene servidor —su escenario sería un
  archivo—. Los dos fallos que salieron al aplicarlo en los otros dos están arreglados y
  fijados con pruebas de mesa, así que lo que falta aquí es cobertura, no una sospecha.

- Los dos puntos que quedaban en MySQL —el `CREATE` de rutinas rearmado y los índices por
  expresión— **ya están vistos con un servidor delante**, y los dos traían fallo: está en la
  entrada de arriba del todo.

  Eran tres. El que sobraba decía que el `ALTER … MODIFY COLUMN … AUTO_INCREMENT` no se
  había visto correr, y contradecía a la entrada de seis líneas más arriba, que dice que sí
  y nombra las dos comprobaciones. Queda apuntado el desliz y no solo corregido: un
  documento que se contradice consigo mismo a seis líneas de distancia deja de leerse, y
  entonces da igual lo bien escrito que esté el resto.

## 🔜 Próximo

- **Volver a medir ODBC contra TCP.** Ver arriba: los números que había son de antes de
  arreglar el buffer y nadie los ha rehecho. Lo que ya no es un impedimento es el servidor: el
  SQL Server 2022 en Docker admite los dos transportes, y contra él `los_dos_transportes_leen_lo_mismo`
  ha corrido por primera vez y pasa, así que la mitad de *corrección* está verificada. Falta la
  de *velocidad*, que es medir cada camino y comparar; ahora solo hace falta sentarse a hacerlo.

## 🚀 Funcionalidad grande

- **Autenticación de Microsoft Entra para SQL Server.** Hoy Schemir admite dos de las ocho
  formas que ofrece SSMS: autenticación de Windows (`AuthMethod::Integrated`, por SSPI y sin
  contraseña de por medio) y la de SQL Server (usuario y contraseña). Las seis de Entra
  —MFA, Password, Integrated, Service Principal, Managed Identity y Default— no están, y son
  justo las que hacen falta para un Azure SQL de empresa, donde el usuario y la contraseña
  locales muchas veces ni existen. No es un campo más en el formulario: hay que pedir un
  token a Azure AD y pasárselo al driver, con su caché y su renovación, y cada una de las
  seis lo consigue de una manera distinta. Empezar por Service Principal y Managed Identity,
  que son las que no abren ninguna ventana y sirven para automatizar.

- **Comparar tablas que se llaman distinto en cada lado.** Hoy se compara una tabla contra la
  del mismo nombre. Emparejar `dbo.pedido` con `ventas.orders` es otra cosa: el usuario
  tendría que decirlo tabla por tabla, y hace falta dónde decirlo.
- **El `DENY` de SQL Server.** Se deja fuera a propósito porque allí un `DENY` gana a
  cualquier `GRANT`, y traducirlo a la falta de un permiso diría algo distinto de lo que es.
  Hace falta poder expresarlo tal cual.

## 📦 Pulido y distribución

- **Firmar la compilación de macOS.** Hoy sale sin firmar y hay que abrirla con botón derecho
  → Abrir la primera vez.

---

¿Ideas o prioridades distintas? Las sugerencias y contribuciones son bienvenidas. 🙌
