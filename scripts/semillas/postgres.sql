DROP SCHEMA IF EXISTS prueba_a CASCADE;
DROP SCHEMA IF EXISTS prueba_b CASCADE;
CREATE SCHEMA prueba_a;
CREATE SCHEMA prueba_b;

CREATE TABLE prueba_a.tipos (
  id      integer PRIMARY KEY,
  flag    boolean,
  dato    bytea,
  num     numeric(12,4),
  f       real,
  d       double precision,
  t       text,
  j       json,
  jb      jsonb,
  u       uuid,
  fecha   date,
  momento timestamp,
  sello   timestamptz,
  hora    time,
  arr     integer[],
  c       char(10),
  m       money,
  iv      interval
);

INSERT INTO prueba_a.tipos VALUES
 (1, true, '\xDEADBEEF'::bytea, 123.4500, 1.5, 1.25,
  E'dos líneas\nla segunda, con "comillas" y emoji 😀',
  '{"b": 2, "a": 1}', '{"b": 2, "a": 1}',
  '11111111-2222-3333-4444-555555555555',
  '2024-01-15', '2024-01-15 10:30:00', '2024-01-15 10:30:00+00', '10:30:00',
  '{1,2,3}', 'pad', 12.34, '1 day 02:30:00'),
 (2, false, NULL, -0.0001, -0.5, 0.1, '', '[]', '[]', NULL,
  '1999-12-31', '1999-12-31 23:59:59', '1999-12-31 23:59:59+00', '00:00:00',
  '{}', '', -5.00, '-00:30:00'),
 (3, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);

-- Identica, para que comparar A con B tenga que dar «todo igual».
CREATE TABLE prueba_b.tipos (LIKE prueba_a.tipos INCLUDING ALL);
INSERT INTO prueba_b.tipos SELECT * FROM prueba_a.tipos;

SELECT 'sembrado' AS estado, count(*) AS filas FROM prueba_a.tipos;
