# Semillas para probar contra servidores de verdad

Las pruebas de mesa parten siempre de valores escritos a mano, así que no ven
lo que un motor devuelve de verdad al pedirle una fila. Estas semillas sí: cada
una crea dos copias idénticas de una tabla con los tipos que más cuesta pasar a
texto, y las pruebas comparan una copia con la otra. **Si sale una sola
diferencia, es un fallo de lectura**, porque los datos son los mismos.

Así salió lo del `BIT` de MySQL, que ninguna otra prueba veía.

`mysql-tienda.sql` es de otra clase: no compara filas, arma el escenario de
ESQUEMA que la lectura del catálogo tiene que traer entera —dos bases, columna
generada y persistida, foráneas compuestas, índice por prefijo, índice
descendente, disparador, función y procedimiento con `IN`/`OUT`—. Cada pieza
está porque una prueba la exige, y está dicho en el propio archivo cuál y por
qué: lo que no se explica acaba borrado por quien no sabe para qué era.

Que las dos bases traigan las mismas foráneas no es relleno: ahí apareció que el
comparador las emparejaba solo por el nombre de la restricción, así que comparar
un esquema **consigo mismo** devolvía un `ADD` y un `DROP` de la misma foránea.

`mysql-rutinas.sql` y `mysql-indices-expresion.sql` son los dos puntos de MySQL
que nunca se habían visto correr. Las rutinas no se leen con
`SHOW CREATE PROCEDURE` sino rearmando el encabezado desde `ROUTINES` y
`PARAMETERS`, así que el `CREATE` que sale **no es el que dio el motor**: es uno
que Schemir compone. Al aplicarlo por primera vez, `ERROR 1064` — los parámetros
de las funciones salían con `IN`, porque el catálogo lo publica también para
ellas. Por eso cada rutina de la semilla lleva algo que el encabezado tiene que
acertar: modos `IN`/`OUT`/`INOUT`, un tipo de retorno concreto, el carácter
determinista, el acceso a datos, y una sin parámetros.

Y la prueba no se conforma con que el motor acepte el texto: **las llama**. Un
encabezado que pierda el `OUT` de un parámetro se aplica igual de bien y deja
otra rutina.

`postgres-expresion.sql` es lo mismo en PostgreSQL, y allí el fallo era peor:
no faltaba soporte del motor —PostgreSQL los tiene desde siempre— sino que la
consulta los filtraba por `attnum > 0`, y una pieza por expresión lleva
`attnum = 0`. La pieza desaparecía sin decir nada, así que
`(precio, lower(nombre))` se leía como `(precio)` a secas: otro índice, no uno
incompleto. Corre igual en un 9.6 y en un 17.

Esa semilla se aplica sobre una base **propia** que crea la prueba, no sobre la
compartida: en PostgreSQL `read_schema` lee todos los esquemas de la base, así
que hacer y deshacer índices mientras otra prueba lee el catálogo de la misma
base da «could not open relation with OID …». Ver «La base, no el esquema».

Los índices por expresión de MySQL van en su propia semilla y **solo corren allí**.
En MariaDB no existen —allí se hace una columna virtual y se indexa esa—, así que
`information_schema.STATISTICS` ni siquiera tiene la columna `EXPRESSION`. La
prueba se lo pregunta al catálogo y, si no está, **se salta diciéndolo**, que no
es lo mismo que pasar sin mirar.

`postgres-sincro.sql`, `mysql-sincro.sql`, `sqlserver-sincro.sql` y
`sqlite-sincro.sql` son la otra mitad de las de filas. En
vez de dos copias idénticas montan dos que se diferencian **a propósito**, con
una fila de cada clase: igual, distinta, solo en A y solo en B. La prueba le pide
a Schemir el script que las iguala, lo **aplica**, y vuelve a leer: si después no
salen idénticas, el script miente. Mirar solo el SQL generado es comprobar que el
freno está puesto sin pisarlo, y aquí también aparecieron dos fallos al pisarlo
—uno escribía en la tabla de origen, y el otro guardaba un tabulador donde había
una contrabarra sin dar ningún error—.

El texto de esos escenarios lleva una contrabarra, una comilla simple **y un
emoji** a propósito. No es un adorno: son los caracteres que un generador de
literales puede escribir mal, y ninguno de los tres fallos que han aparecido aquí
daba error, solo dejaba otro dato encima del bueno.

El emoji es el último en llegar y el que más tardó en delatarse. En SQL Server un
literal sin el prefijo `N` es `varchar`, o sea la página de códigos de la base:
con la de fábrica, la `ñ` pasa y el emoji se queda en `??`. La prueba de SQL
Server no existía hasta ahora —PostgreSQL y MySQL la tenían desde hace tiempo— y
en cuanto se escribió, falló a la primera:

```
en A                 ... — ñ 😀
en B, tras aplicar   ... — ñ ??
```

Por eso `sqlserver-sincro.sql` trae los tipos que peor pasan a texto **en ese
motor**: `money`, `datetimeoffset`, `float`, `uniqueidentifier`, `varbinary`,
`bit` y un `nvarchar(max)` con comillas, saltos de línea y el emoji. El
`rowversion` se queda fuera a propósito: no se puede escribir, lo pone el motor, y
un INSERT que lo incluyera fallaría por un motivo que no es el que se busca.

Una cosa que esa prueba enseña y conviene saber: al pasar un `datetimeoffset` por
el guion, el desfase guardado se normaliza a **UTC**. La fila que copia la semilla
conserva su `+05:30`; la que escribe Schemir pasa de `-08:00` a `+00:00`. Es el
mismo instante y el motor las considera iguales, pero el desfase cambia. Está
contado entero, con su compromiso, en el ROADMAP.

`sqlite-sincro.sql` llegó el último y es el único que **no** hizo falta para
arreglar nada: pasó a la primera. Sus tipos son los de SQLite —`BLOB`, `REAL`,
`NUMERIC`, `BOOLEAN` y `TEXT`— y lo que importa de ellos no es lo que SQLite
guarde sino el tipo DECLARADO, porque de ahí sale la clase con la que el
generador decide si pone comillas, `X'…'` o nada. Por eso la columna booleana se
declara `BOOLEAN` y no `TINYINT`: `sqlite_kind` mira si el nombre contiene
«bool», y «tinyint» contiene «int», que es otro camino.

Dos cosas que conviene saber de esta en concreto. Una: **no lleva `#[ignore]`**,
porque SQLite no necesita servidor, así que es la única de las cuatro que corre
en cada `cargo test` y en CI. Y dos: el fichero de la base se crea a mano antes
de sembrar, porque `apply_script` se niega a aplicar sobre una base que no
existe —una guardia a propósito, para que una ruta mal escrita no acabe creando
una base nueva en silencio—.

`postgres-viejo.sql` va a los **dos** PostgreSQL, y esa es toda la gracia. No usa
nada posterior a la 9.x —ni identidad (10), ni columnas generadas (12), ni
procedimientos (11)—, así que corre igual en un 9.6 y en un 17, y la prueba exige
que los dos den **columna por columna lo mismo**. Sin eso, comparar una base
vieja con una nueva diría que son distintas por la versión del servidor y no por
el esquema, que es la peor respuesta posible porque parece una respuesta.

Ahí apareció que no era una consulta la que moría en un 9.6, sino tres:
`attidentity`, `attgenerated` y `prokind` son columnas del catálogo que llegan en
la 10, la 12 y la 11. Una columna que no existe no devuelve vacío, tumba la
consulta entera: contra un 9.6 no faltaban las identidades, faltaban las tablas.

La secuencia `folio` de esa semilla tiene **todos** los valores cambiados —inicio,
salto, mínimo, máximo, caché y ciclo—. Antes de la 10 no existe la vista
`pg_sequences` y hay que consultar la secuencia como si fuera una tabla; una
secuencia con los valores de serie no distinguiría un lector que los trae de uno
que los inventa.

## Levantar los motores

```
docker run -d --name schemir-pg    -p 5433:5432  -e POSTGRES_PASSWORD=<clave> postgres:17
docker run -d --name schemir-mysql -p 3307:3306  -e MYSQL_ROOT_PASSWORD=<clave> mysql:8.4
docker run -d --name schemir-maria -p 3308:3306  -e MARIADB_ROOT_PASSWORD=<clave> mariadb:11.8
docker run -d --name schemir-pg96  -p 54396:5432 -e POSTGRES_PASSWORD=<clave> \
  -e POSTGRES_HOST_AUTH_METHOD=md5 postgres:9.6
docker run -d --name schemir-mssql -p 14333:1433 -e ACCEPT_EULA=Y \
  -e MSSQL_SA_PASSWORD=<clave> -e MSSQL_PID=Developer \
  mcr.microsoft.com/mssql/server:2022-latest
```

El de SQL Server pide dos cosas que los demás no: aceptar la licencia con
`ACCEPT_EULA=Y`, y una contraseña que cumpla su política —ocho caracteres y
mezcla de mayúscula, minúscula, dígito y símbolo—, o el contenedor arranca y se
muere sin más. Tarda unos 15 segundos en responder; está listo cuando
`docker logs schemir-mssql` dice «SQL Server is now ready for client connections».

Y el **puerto 14333 en vez del 1433 no es un capricho**: con el 1433, que es el
suyo, el controlador recibe el nombre del servidor a secas y elige el transporte
como SSMS —memoria compartida si es local—, así que podría acabar hablando con una
instancia instalada en la máquina en vez de con el contenedor. Con un puerto que
no es el de fábrica, la cadena de conexión lo escribe y el camino queda forzado a
TCP contra el contenedor, sin ambigüedad.

El 9.6 va en un puerto raro **a propósito**. Los vecinos del 5432 son los primeros
que ocupa un PostgreSQL instalado en la máquina, y si uno de ellos responde no
hay nada que avise: las pruebas se conectan, fallan al autenticar, y parece cosa
de la contraseña. Peor aún, podrían conectarse **y funcionar**, sembrando el
escenario en un servidor de verdad. Antes de levantarlo conviene mirar quién
escucha ahí:

```powershell
Get-NetTCPConnection -State Listen -LocalPort 5432,5433,5434
```

`POSTGRES_HOST_AUTH_METHOD=md5` tampoco es adorno: la imagen del 9.6 deja `trust`
para las conexiones locales, así que una prueba hecha desde dentro del contenedor
pasa aunque la contraseña esté mal, y no comprueba lo que parece comprobar.

## Sembrar

`--default-character-set=utf8mb4` no es opcional: el cliente `mysql` de la
imagen usa latin1 por defecto y guardaría el texto con acentos ya corrompido,
y entonces la prueba culparía a Schemir de algo que pasó al sembrar.

```
docker exec -i schemir-mysql mysql  --default-character-set=utf8mb4 -uroot -p<clave> < mysql.sql
docker exec -i schemir-maria mariadb --default-character-set=utf8mb4 -uroot -p<clave> < mysql.sql
docker exec -i schemir-pg    psql -U postgres -v ON_ERROR_STOP=1 < postgres.sql

docker exec -i schemir-pg96  psql -U postgres -v ON_ERROR_STOP=1 < postgres-viejo.sql
docker exec -i schemir-pg    psql -U postgres -v ON_ERROR_STOP=1 < postgres-viejo.sql

docker exec -i schemir-mysql mysql  --default-character-set=utf8mb4 -uroot -p<clave> < mysql-tienda.sql
docker exec -i schemir-maria mariadb --default-character-set=utf8mb4 -uroot -p<clave> < mysql-tienda.sql

docker exec -i schemir-mysql mysql  --default-character-set=utf8mb4 -uroot -p<clave> < mysql-sincro.sql
docker exec -i schemir-maria mariadb --default-character-set=utf8mb4 -uroot -p<clave> < mysql-sincro.sql
docker exec -i schemir-pg    psql -U postgres -v ON_ERROR_STOP=1 < postgres-sincro.sql

docker exec -i schemir-mysql mysql  --default-character-set=utf8mb4 -uroot -p<clave> < mysql-rutinas.sql
docker exec -i schemir-maria mariadb --default-character-set=utf8mb4 -uroot -p<clave> < mysql-rutinas.sql
docker exec -i schemir-mysql mysql  --default-character-set=utf8mb4 -uroot -p<clave> < mysql-indices-expresion.sql
```

Ojo si se siembran a mano para mirarlos: las de `sincro` quedan **ya aplicadas**
en cuanto corre la prueba, porque la prueba escribe en ellas. Para volver a ver
las diferencias hay que sembrar otra vez.

## Las pruebas se siembran solas

No hace falta sembrar a mano para correrlas: **todas** se siembran solas. Las de
filas, la del esquema y las de sincronización leen estos mismos archivos y los
aplican; las del guardia
y la identidad se arman el suyo en cada pasada. Eso hace falta justamente por lo
que descubrieron: en MySQL no hay vuelta atrás, así que una prueba que dependiera
de una siembra hecha fuera solo valdría la primera vez.

Y cada prueba usa su PROPIA base. No es manía de limpieza: `cargo test` las corre
a la vez, y con una base compartida una tiraba el escenario mientras la otra lo
estaba usando. Se veía como un rojo que cambiaba de prueba en cada pasada, que es
la peor forma de verlo, porque parece cosa del motor y es cosa de las pruebas.

**La base, no el esquema**, y en PostgreSQL esto cuesta verlo: `read_schema` lee
TODOS los esquemas de la base, así que darle a cada prueba su esquema no la aísla
de nada. Sembrar en un esquema mientras otra prueba leía el catálogo de la misma
base daba `could not open relation with OID …` —un objeto que se desvanece entre
que la consulta lo lista y `pg_get_functiondef` lo abre—, y el rojo caía en **la
otra** prueba, que no había hecho nada. Medido: 18 pasadas rojas de 25 con la base
compartida, 0 de 25 con una base por prueba.

Los comandos de arriba siguen sirviendo para mirar los datos a mano.

### Las tablas grandes

`postgres-tabla-grande.sql`, `mysql-tabla-grande.sql`,
`sqlserver-tabla-grande.sql` y `sqlite-tabla-grande.sql` son para la comparación
por pasadas, y están hechas de otra manera: llevan una marca, `SOLO EN B`. El
lado A se siembra **hasta** la marca y el lado B **entero**, así que los dos
salen de un mismo archivo y es imposible que se desincronicen. Lo que va después
de la marca son las diferencias —cinco filas que faltan en B, tres de más y siete
cambiadas—, y esas son exactamente las cuentas que la prueba exige. Si el corte
entre dos páginas se saltara o repitiera **una sola fila**, no cuadrarían.

Dos cosas de esas semillas no son adorno:

- La clave de `movimiento` es un **entero**. Su orden como texto (1, 10, 100,
  1000, 1000000, 1000001…) no es su orden natural, y la paginación ordena por
  texto. Que funcione igual es parte de lo que se prueba: para paginar basta con
  que el orden sea TOTAL y el mismo todo el rato.
- `etiqueta` tiene claves que solo se diferencian en mayúsculas: `COD1` y `cod1`,
  75 000 parejas repartidas por todas las páginas. Si el orden de la paginación
  empatara esas dos, el corte entre páginas podría saltarse o repetir una fila.

  Hoy la paginación ordena por la columna con **su propia** intercalación, y eso
  basta: una clave única compara con esa misma intercalación, así que dos filas
  distintas se diferencian en alguna columna de la clave bajo ella. El orden es
  total por definición. Esta tabla está para comprobarlo, no para arreglarlo.

  En SQLite esto sale gratis, y conviene saber por qué: su intercalación por
  defecto para `TEXT` es `BINARY`, o sea que distingue mayúsculas de serie. Es el
  único de los cuatro donde la columna no necesita que se le pida nada. Aun así
  la semilla escribe `COLLATE BINARY` explícito, para que la tabla sea la MISMA
  prueba en los cuatro y no haya que acordarse de esta excepción.

  Y la clave de texto de SQLite es ASCII a propósito. En SQL Server una clave con
  un emoji destapó un fallo de verdad, pero ese fallo nace de elegir entre dos
  tipos de literal y en SQLite no hay dos, así que ahí no puede darse. Quien lo
  comprueba es `dbo.clave_unicode`, de la semilla de SQL Server, que es de lo que
  va el punto siguiente.

  Y en MySQL hay que hilar más fino, que costó un rojo averiguarlo: con la
  intercalación por defecto, `COD1` y `cod1` son la MISMA clave y la propia
  `PRIMARY KEY` **rechaza la pareja** —`Duplicate entry 'cod74501'`—, así que ahí
  el empate ni siquiera puede existir. Por eso en la semilla la columna va
  declarada `COLLATE utf8mb4_bin`: así las dos filas conviven y el orden tiene que
  separarlas de verdad, que es lo que se quiere poner a prueba.

  En SQL Server pasa lo mismo y la cura también: la intercalación de fábrica
  (`SQL_Latin1_General_CP1_CI_AS`) ignora las mayúsculas, así que la columna va
  declarada `COLLATE Latin1_General_BIN2`.

- La semilla de SQL Server trae además `dbo.clave_unicode`, con **todas** sus
  claves llevando un emoji. Es el único sitio donde se ve, por el camino de
  pasadas, que el literal del corte viaja igual que el dato.

  En SQL Server un literal sin el prefijo `N` es `varchar`, o sea la página de
  códigos de la base, y lo que no quepa ahí se convierte en `?`. Medido contra el
  servidor con esta misma tabla:

  ```
  WHERE codigo > N'clave-(emoji)-ñ-020000'  ->  130 000 filas, lo correcto
  WHERE codigo >  'clave-(emoji)-ñ-020000'  ->  150 000 filas, la tabla entera
  ```

  El literal llega como `clave-??-ñ-020000` y ordena por DEBAJO de todas las
  claves, así que cada página devuelve la tabla desde el principio y la
  comparación **no termina nunca**. No son cuentas mal: es un cuelgue.

  Por eso las claves son todas raras. Las páginas son de 20 000 filas, así que con
  150 000 hay siete cortes y los siete lo pisan; con una sola clave con emoji
  habría que acertar a ponerla justo en un corte. Y las diferencias van pegadas a
  los cortes —20 000, 40 000, 60 000, 100 000, 120 000, 140 000—, que es donde una
  fila se perdería o se contaría dos veces si uno se escribiera mal.

  La `ñ` está ahí por contraste: **sí** cabe en la página de códigos de fábrica,
  así que sobrevive aunque el literal salga mal. Es lo que hacía el fallo difícil
  de ver, porque el texto parecía casi bien.

La de SQL Server lleva además una **tercera** tabla, `dbo.huella`, con la clave
en `varbinary(16)`, y esa no está por completar la colección. El texto de un
binario es su hexadecimal y el literal que se vuelve a escribir lleva `0x`
delante; mientras el lector devolvió el hexadecimal **con** `0x`, el prefijo
salía duplicado y el guion se caía al aplicarlo (`Msg 102, Incorrect syntax near
'xECCBC87E…'`). Que esta tabla tenga filas cambiadas, que faltan y que sobran
obliga a escribir las tres clases de sentencia contra una clave binaria.

Y por eso la prueba de `dbo.huella` no se queda en contar: **aplica** el guion al
lado B y vuelve a comparar exigiendo 0/0/0. Hace falta porque las cuentas no
bastan —con el fallo puesto de vuelta a propósito, las tres comprobaciones de
cuentas pasaban y solo saltaba esta—. Leer bien y volver a escribir bien son dos
cosas distintas.

## Correr las pruebas

Van marcadas `#[ignore]`, así que `cargo test` normal no las toca. El servidor
se dice por variables de entorno y aquí no hay ninguna contraseña escrita.

```
SCHEMIR_MYSQL_HOST=127.0.0.1 SCHEMIR_MYSQL_PORT=3307 SCHEMIR_MYSQL_USER=root \
SCHEMIR_MYSQL_PASS=<clave> \
  cargo test -- --ignored

SCHEMIR_PG_HOST=127.0.0.1 SCHEMIR_PG_PORT=5433 SCHEMIR_PG_USER=postgres \
SCHEMIR_PG_PASS=<clave> SCHEMIR_PG_DB=postgres \
  cargo test lee_las_filas -- --ignored
```

El servidor viejo lleva sus propias variables, con `_VIEJO` en medio, porque son
**dos** PostgreSQL a la vez y la prueba que los compara necesita los dos puestos:

```
SCHEMIR_PG_VIEJO_HOST=127.0.0.1 SCHEMIR_PG_VIEJO_PORT=54396 \
SCHEMIR_PG_VIEJO_USER=postgres SCHEMIR_PG_VIEJO_PASS=<clave> \
SCHEMIR_PG_VIEJO_DB=postgres \
SCHEMIR_PG_HOST=127.0.0.1 SCHEMIR_PG_PORT=5433 SCHEMIR_PG_USER=postgres \
SCHEMIR_PG_PASS=<clave> SCHEMIR_PG_DB=postgres \
  cargo test anterior_a_la_10 -- --ignored
```

Si `SCHEMIR_PG_VIEJO_*` apunta por error a un servidor moderno, la prueba **se
para y lo dice** en vez de pasar sin probar nada de lo que dice probar.

En MySQL `prueba_a` y `prueba_b` son dos bases; en PostgreSQL son dos esquemas
de la misma base, que es como cada motor entiende «esquema».

La de los millones de filas lleva un tramo por motor y ninguno corta a los demás:
con solo uno puesto hace esa parte y dice de las otras que se saltan. El tramo de
**SQLite no se salta nunca**, porque no hay servidor que montar: son dos ficheros
en el directorio temporal, los siembra la prueba y los borra al acabar. Así que
`cargo test --release millones_de_filas -- --ignored` sin ninguna variable de
entorno sigue probando algo de verdad —un millón de filas— en unos 45 s.
Siembra ella sola, como todas, y tarda lo suyo: entre los cuatro tramos son unos
6,7 millones de filas **por lado** —PostgreSQL 3 150 000, SQL Server 1 300 000,
MySQL y SQLite 1 150 000 cada uno— y los dos lados se siembran, así que lo que se
inserta es el doble.

```
SCHEMIR_PG_HOST=127.0.0.1 SCHEMIR_PG_PORT=5433 SCHEMIR_PG_USER=postgres \
SCHEMIR_PG_PASS=<clave> \
SCHEMIR_MYSQL_HOST=127.0.0.1 SCHEMIR_MYSQL_PORT=3307 SCHEMIR_MYSQL_USER=root \
SCHEMIR_MYSQL_PASS=<clave> \
SCHEMIR_MSSQL_HOST=127.0.0.1 SCHEMIR_MSSQL_PORT=14333 SCHEMIR_MSSQL_USER=sa \
SCHEMIR_MSSQL_PASS=<clave> \
  cargo test --release millones_de_filas -- --ignored --nocapture
```

`--release` no es por gusto: en modo depuración el resumen de cada fila se
calcula a mano y sin optimizar, y lo que se quiere medir es lo que va a tardar la
app, que se compila en release. `--nocapture` es para ver los tiempos, que la
prueba imprime.

Las bases se llaman `schemir_grande_a` y `schemir_grande_b`, y se pueden cambiar
con `SCHEMIR_PG_GRANDE_A` y compañía.

**El prefijo `schemir_` es obligatorio y no es decoración.** La prueba echa a
todo el mundo de esas bases y las TIRA para rehacerlas desde cero, el servidor lo
dicen unas variables de entorno y los nombres otras dos, así que nada impide
apuntar esto a una máquina que tenga bases de verdad. Lo único que separaba una
siembra de un desastre era que el nombre estuviera bien escrito. Ahora un nombre
sin el prefijo hace fallar la prueba **antes** de mandar nada al servidor.

Los tres motores van en bloques independientes: el que no tenga servidor se salta
diciéndolo, y no se lleva por delante a los otros dos.
