-- Escenario «sincro»: probar que el script de DATOS, APLICADO, deja B igual que A.
--
-- Esto es la otra mitad de `postgres.sql`. Aquel tiene dos copias IDÉNTICAS para
-- comprobar que leer filas no las cambia; este tiene dos copias que se
-- diferencian a propósito, para comprobar que los `INSERT`, `UPDATE` y `DELETE`
-- que Schemir genera para igualarlas hacen de verdad lo que dicen.
--
-- Va en esquemas PROPIOS (`sincro_a` y `sincro_b`) y no en `prueba_a` y
-- `prueba_b`. No es manía: las pruebas corren a la vez y las dos semillas
-- empiezan por `DROP SCHEMA … CASCADE`, así que compartir esquema sería una
-- prueba tirando el escenario de la otra a mitad de carrera. Ya pasó con las dos
-- del guardia en MySQL, y se veía como un rojo que cambiaba de prueba en cada
-- pasada: parece cosa del motor y es cosa de las pruebas.
--
-- Las columnas se repiten aquí en vez de usar `LIKE prueba_a.tipos` por lo
-- mismo: esa dependencia ataría este escenario al otro, y el día que alguien
-- cambie `tipos` para la prueba de lectura rompería esta sin tocarla.

DROP SCHEMA IF EXISTS sincro_a CASCADE;
DROP SCHEMA IF EXISTS sincro_b CASCADE;
CREATE SCHEMA sincro_a;
CREATE SCHEMA sincro_b;

-- Los mismos tipos que peor pasan a texto, porque el script de datos tiene que
-- volver a ESCRIBIRLOS: aquí es donde se vería un `money` sin comillas, un
-- array pelado o una fecha en el formato del idioma del servidor.
CREATE TABLE sincro_a.sincro (
  id      integer PRIMARY KEY,
  flag    boolean,
  dato    bytea,
  num     numeric(12,4),
  d       double precision,
  t       text,
  jb      jsonb,
  u       uuid,
  fecha   date,
  momento timestamp,
  hora    time,
  arr     integer[],
  m       money,
  iv      interval
);
CREATE TABLE sincro_b.sincro (LIKE sincro_a.sincro INCLUDING ALL);

-- ─── A: cuatro filas ───
INSERT INTO sincro_a.sincro VALUES
 (1, true,  '\xDEADBEEF'::bytea, 123.4500, 1.25,
  E'dos líneas\nla segunda, con "comillas" y emoji 😀',
  '{"b": 2, "a": 1}', '11111111-2222-3333-4444-555555555555',
  '2024-01-15', '2024-01-15 10:30:00', '10:30:00', '{1,2,3}', 12.34, '1 day 02:30:00'),
 (2, false, NULL, -0.0001, 0.1, 'el valor BUENO: ruta C:\tmp\ñ y una comilla O''Brien',
  '[]', NULL, '1999-12-31', '1999-12-31 23:59:59', '00:00:00', '{}', -5.00, '-00:30:00'),
 (3, NULL,  NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
 (4, true,  '\x00FF'::bytea, 0.0001, 2.5, 'solo en A: hay que INSERTARla en B — ñ 😀',
  '{"solo": "a"}', '99999999-8888-7777-6666-555555555555',
  '2030-06-01', '2030-06-01 00:00:00', '23:59:59', '{9}', 99.99, '3 days');

-- ─── B: la 1 y la 3 iguales, la 2 cambiada, la 4 ausente, y una 5 que sobra ───
INSERT INTO sincro_b.sincro
  SELECT * FROM sincro_a.sincro WHERE id IN (1, 3);
INSERT INTO sincro_b.sincro VALUES
 (2, true,  '\xCAFE'::bytea, 777.7777, 7.25, 'el valor MALO, que hay que ACTUALIZAR',
  '{"b": "otro"}', '22222222-3333-4444-5555-666666666666',
  '2000-01-01', '2000-01-01 01:01:01', '01:01:01', '{7}', 7.00, '7 days'),
 (5, false, NULL, 5.0000, 5.0, 'sobra en B: hay que BORRARla',
  '{}', NULL, '2001-02-03', '2001-02-03 04:05:06', '04:05:06', '{5}', 5.00, '5 days');

-- Lo que la prueba espera ANTES de aplicar nada: 2 iguales (1 y 3), 1 distinta
-- (2), 1 solo en A (4) y 1 solo en B (5). Una de cada, que es el objetivo.
SELECT 'sembrado' AS estado,
       (SELECT count(*) FROM sincro_a.sincro) AS en_a,
       (SELECT count(*) FROM sincro_b.sincro) AS en_b;
