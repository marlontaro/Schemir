-- Escenario «sincro» para MySQL / MariaDB: probar que el script de DATOS,
-- APLICADO, deja B igual que A.
--
-- Es la otra mitad de `mysql.sql`. Aquel tiene dos copias IDÉNTICAS para
-- comprobar que leer filas no las cambia; este tiene dos que se diferencian a
-- propósito, para comprobar que los `INSERT`, `UPDATE` y `DELETE` que Schemir
-- genera para igualarlas hacen de verdad lo que dicen.
--
-- Bases PROPIAS (`sincro_a` y `sincro_b`), no `prueba_a` y `prueba_b`: las
-- pruebas corren a la vez y las dos semillas empiezan por `DROP DATABASE`, así
-- que compartirlas sería una prueba tirando el escenario de la otra a media
-- carrera. Ya pasó con las dos del guardia, y se veía como un rojo que cambiaba
-- de prueba en cada pasada: parece cosa del motor y es cosa de las pruebas.

DROP DATABASE IF EXISTS sincro_a;
DROP DATABASE IF EXISTS sincro_b;
CREATE DATABASE sincro_a CHARACTER SET utf8mb4;
CREATE DATABASE sincro_b CHARACTER SET utf8mb4;

-- Los tipos que peor pasan a texto, porque el script tiene que volver a
-- ESCRIBIRLOS: aquí se vería un `BIT` escrito como texto, un binario sin su
-- `0x`, o el `SET` con las comillas mal puestas.
CREATE TABLE sincro_a.sincro (
  id      INT NOT NULL PRIMARY KEY,
  flag    TINYINT(1),
  bits    BIT(8),
  dato    BLOB,
  num     DECIMAL(10,4),
  d       DOUBLE,
  t       TEXT,
  j       JSON,
  e       ENUM('a','b'),
  s       SET('x','y'),
  fecha   DATE,
  momento DATETIME,
  hora    TIME
) CHARACTER SET utf8mb4;

CREATE TABLE sincro_b.sincro LIKE sincro_a.sincro;

-- ─── A: cuatro filas ───
INSERT INTO sincro_a.sincro VALUES
 (1, 1, b'10101010', 0xDEADBEEF, 123.4500, 1.25,
  'dos líneas\nla segunda, con "comillas" y emoji 😀', '{"b": 2, "a": 1}',
  'a', 'x,y', '2024-01-15', '2024-01-15 10:30:00', '10:30:00'),
 (2, 0, b'00000001', NULL, -0.0001, 0.1,
  'el valor BUENO: ruta C:\\tmp\\ñ y una comilla O''Brien', '[]',
  'b', '', '1999-12-31', '1999-12-31 23:59:59', '-01:30:00'),
 (3, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
 (4, 1, b'11110000', 0x00FF, 0.0001, 2.5,
  'solo en A: hay que INSERTARla en B — ñ 😀', '{"solo": "a"}',
  'a', 'y', '2030-06-01', '2030-06-01 00:00:00', '23:59:59');

-- ─── B: la 1 y la 3 iguales, la 2 cambiada, la 4 ausente, y una 5 que sobra ───
INSERT INTO sincro_b.sincro
  SELECT * FROM sincro_a.sincro WHERE id IN (1, 3);
INSERT INTO sincro_b.sincro VALUES
 (2, 1, b'11111111', 0xCAFE, 777.7777, 7.25,
  'el valor MALO, que hay que ACTUALIZAR', '{"b": "otro"}',
  'a', 'x', '2000-01-01', '2000-01-01 01:01:01', '01:01:01'),
 (5, 0, b'00000101', NULL, 5.0000, 5.0,
  'sobra en B: hay que BORRARla', '{}',
  'b', '', '2001-02-03', '2001-02-03 04:05:06', '04:05:06');

-- Lo que la prueba espera ANTES de aplicar nada: 2 iguales (1 y 3), 1 distinta
-- (2), 1 solo en A (4) y 1 solo en B (5). Una de cada, que es el objetivo.
SELECT 'sembrado' AS estado,
       (SELECT COUNT(*) FROM sincro_a.sincro) AS en_a,
       (SELECT COUNT(*) FROM sincro_b.sincro) AS en_b;
