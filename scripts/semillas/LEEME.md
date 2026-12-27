# Semillas para probar la lectura de FILAS contra servidores de verdad

Las pruebas de mesa parten siempre de valores escritos a mano, así que no ven
lo que un motor devuelve de verdad al pedirle una fila. Estas semillas sí: cada
una crea dos copias idénticas de una tabla con los tipos que más cuesta pasar a
texto, y las pruebas comparan una copia con la otra. **Si sale una sola
diferencia, es un fallo de lectura**, porque los datos son los mismos.

Así salió lo del `BIT` de MySQL, que ninguna otra prueba veía.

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
```

## Las pruebas se siembran solas

No hace falta sembrar a mano para correrlas: las pruebas de filas **leen estos
mismos archivos** y los aplican, y las del guardia y la identidad se preparan su
escenario en cada pasada. Eso último hace falta justamente por lo que
descubrieron: en MySQL no hay vuelta atrás, así que una prueba que dependiera de
una siembra hecha fuera solo valdría la primera vez.

Los comandos de arriba siguen sirviendo para mirar los datos a mano.

## Correr las pruebas

Van marcadas `#[ignore]`, así que `cargo test` normal no las toca. El servidor
se dice por variables de entorno y aquí no hay ninguna contraseña escrita.

```
SCHEMIR_MYSQL_HOST=127.0.0.1 SCHEMIR_MYSQL_PORT=3307 SCHEMIR_MYSQL_USER=root \
SCHEMIR_MYSQL_PASS=<clave> SCHEMIR_MYSQL_DB=prueba_a \
  cargo test lee_las_filas -- --ignored

SCHEMIR_PG_HOST=127.0.0.1 SCHEMIR_PG_PORT=5433 SCHEMIR_PG_USER=postgres \
SCHEMIR_PG_PASS=<clave> SCHEMIR_PG_DB=postgres \
  cargo test lee_las_filas -- --ignored
```

En MySQL `prueba_a` y `prueba_b` son dos bases; en PostgreSQL son dos esquemas
de la misma base, que es como cada motor entiende «esquema».
