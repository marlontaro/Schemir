-- Escenario «sincro» de SQLite: probar que el script de DATOS, APLICADO, deja B
-- igual que A.
--
-- El ultimo de la familia. Hasta ahora de SQLite solo se comprobaba el SQL que
-- SALE: `compara_datos_sqlite_end_to_end` miraba que el INSERT llevara 'Ana'
-- entrecomillado y 10.5 sin comillas, y ahi se quedaba. Eso es comprobar que el
-- freno esta puesto sin pisarlo, y en los otros tres motores pisarlo saco un
-- fallo cada vez.
--
-- SQLite no tiene esquemas dentro de un fichero, asi que las dos copias son dos
-- TABLAS de `main` en vez de dos esquemas. El resto es igual que en los otros:
-- una fila de cada clase —igual, distinta, solo en A, solo en B—.
--
-- Las columnas se escriben dos veces, enteras, a proposito: `CREATE TABLE … AS
-- SELECT` no copiaria ni la clave ni los tipos declarados, y de los tipos
-- declarados depende COMO se entrecomilla cada valor.

DROP TABLE IF EXISTS sincro_a;
DROP TABLE IF EXISTS sincro_b;

-- Los tipos declarados son lo que importa aqui, no lo que SQLite guarde: de
-- ellos sale la clase (numero, booleano, blob, texto) con la que el generador
-- decide si pone comillas, `X'…'` o nada. `BOOLEAN` se declara asi a proposito
-- porque `sqlite_kind` mira si el nombre contiene «bool»; un `TINYINT` contiene
-- «int» y caeria en numero, que es otro camino.
CREATE TABLE sincro_a (
  id   INTEGER PRIMARY KEY,
  flag BOOLEAN,
  dato BLOB,
  num  NUMERIC,
  d    REAL,
  t    TEXT
);
CREATE TABLE sincro_b (
  id   INTEGER PRIMARY KEY,
  flag BOOLEAN,
  dato BLOB,
  num  NUMERIC,
  d    REAL,
  t    TEXT
);

-- ─── A: cuatro filas ───
-- El texto lleva comilla simple, contrabarra, salto de linea y un emoji. Los
-- cuatro han hecho fallar a algun motor: la contrabarra guardaba un tabulador en
-- MySQL y el emoji se convertia en `??` en SQL Server, los dos SIN dar error.
INSERT INTO sincro_a (id, flag, dato, num, d, t) VALUES
 (1, 1, X'DEADBEEF', 123.45, 1.25,
  'dos líneas
la segunda, con "comillas", una O''Brien y emoji 😀'),
 (2, 0, NULL, -0.0001, 0.1, 'el valor BUENO: ruta C:\tmp\ñ'),
 (3, NULL, NULL, NULL, NULL, NULL),
 (4, 1, X'00FF', 0.0001, 2.5, 'solo en A: hay que INSERTARla en B — ñ 😀');

-- ─── B: la 1 y la 3 iguales, la 2 cambiada, la 4 ausente, y una 5 que sobra ───
INSERT INTO sincro_b (id, flag, dato, num, d, t)
  SELECT id, flag, dato, num, d, t FROM sincro_a WHERE id IN (1, 3);
INSERT INTO sincro_b (id, flag, dato, num, d, t) VALUES
 (2, 1, X'CAFE', 777.7777, 7.25, 'el valor MALO, que hay que ACTUALIZAR'),
 (5, 0, NULL, 5.0, 5.0, 'sobra en B: hay que BORRARla');
