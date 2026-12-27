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

`postgres-sincro.sql` y `mysql-sincro.sql` son la otra mitad de las de filas. En
vez de dos copias idénticas montan dos que se diferencian **a propósito**, con
una fila de cada clase: igual, distinta, solo en A y solo en B. La prueba le pide
a Schemir el script que las iguala, lo **aplica**, y vuelve a leer: si después no
salen idénticas, el script miente. Mirar solo el SQL generado es comprobar que el
freno está puesto sin pisarlo, y aquí también aparecieron dos fallos al pisarlo
—uno escribía en la tabla de origen, y el otro guardaba un tabulador donde había
una contrabarra sin dar ningún error—.

El texto de esos escenarios lleva una contrabarra y una comilla simple a
propósito. No es un adorno: son los dos caracteres que un generador de literales
puede escribir mal, y el de la contrabarra en MySQL **no da error**, solo deja
otro dato encima del bueno.

## Levantar los tres motores

```
docker run -d --name schemir-pg    -p 5433:5432 -e POSTGRES_PASSWORD=<clave> postgres:17
docker run -d --name schemir-mysql -p 3307:3306 -e MYSQL_ROOT_PASSWORD=<clave> mysql:8.4
docker run -d --name schemir-maria -p 3308:3306 -e MARIADB_ROOT_PASSWORD=<clave> mariadb:11.8
```

## Sembrar

`--default-character-set=utf8mb4` no es opcional: el cliente `mysql` de la
imagen usa latin1 por defecto y guardaría el texto con acentos ya corrompido,
y entonces la prueba culparía a Schemir de algo que pasó al sembrar.

```
docker exec -i schemir-mysql mysql  --default-character-set=utf8mb4 -uroot -p<clave> < mysql.sql
docker exec -i schemir-maria mariadb --default-character-set=utf8mb4 -uroot -p<clave> < mysql.sql
docker exec -i schemir-pg    psql -U postgres -v ON_ERROR_STOP=1 < postgres.sql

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

Los comandos de arriba siguen sirviendo para mirar los datos a mano.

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

En MySQL `prueba_a` y `prueba_b` son dos bases; en PostgreSQL son dos esquemas
de la misma base, que es como cada motor entiende «esquema».
