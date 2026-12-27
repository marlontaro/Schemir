DROP DATABASE IF EXISTS prueba_a;
CREATE DATABASE prueba_a CHARACTER SET utf8mb4;
USE prueba_a;

CREATE TABLE tipos (
  id        INT NOT NULL PRIMARY KEY,
  flag      TINYINT(1),
  bits      BIT(8),
  dato      BLOB,
  bin       BINARY(4),
  num       DECIMAL(10,4),
  f         FLOAT,
  d         DOUBLE,
  t         TEXT,
  j         JSON,
  e         ENUM('a','b'),
  s         SET('x','y'),
  fecha     DATE,
  momento   DATETIME,
  hora      TIME,
  anio      YEAR,
  c         CHAR(10)
) CHARACTER SET utf8mb4;

INSERT INTO tipos VALUES
 (1, 1, b'10101010', 0xDEADBEEF, 0x01020304, 123.4500, 1.5, 1.25,
  'dos líneas\nla segunda, con "comillas" y emoji 😀', '{"b": 2, "a": 1}',
  'a', 'x,y', '2024-01-15', '2024-01-15 10:30:00', '10:30:00', 2024, 'pad'),
 (2, 0, b'00000001', NULL, NULL, -0.0001, -0.5, 0.1,
  '', '[]', 'b', '', '1999-12-31', '1999-12-31 23:59:59', '-01:30:00', 1999, ''),
 (3, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);

DROP DATABASE IF EXISTS prueba_b;
CREATE DATABASE prueba_b CHARACTER SET utf8mb4;
USE prueba_b;

CREATE TABLE tipos (
  id        INT NOT NULL PRIMARY KEY,
  flag      TINYINT(1),
  bits      BIT(8),
  dato      BLOB,
  bin       BINARY(4),
  num       DECIMAL(10,4),
  f         FLOAT,
  d         DOUBLE,
  t         TEXT,
  j         JSON,
  e         ENUM('a','b'),
  s         SET('x','y'),
  fecha     DATE,
  momento   DATETIME,
  hora      TIME,
  anio      YEAR,
  c         CHAR(10)
) CHARACTER SET utf8mb4;

-- Identica a prueba_a, fila por fila. Comparar A con B tiene que dar
-- «todo igual»: cualquier diferencia que salga aqui es un fallo de lectura,
-- no un cambio de datos.
INSERT INTO tipos VALUES
 (1, 1, b'10101010', 0xDEADBEEF, 0x01020304, 123.4500, 1.5, 1.25,
  'dos líneas\nla segunda, con "comillas" y emoji 😀', '{"b": 2, "a": 1}',
  'a', 'x,y', '2024-01-15', '2024-01-15 10:30:00', '10:30:00', 2024, 'pad'),
 (2, 0, b'00000001', NULL, NULL, -0.0001, -0.5, 0.1,
  '', '[]', 'b', '', '1999-12-31', '1999-12-31 23:59:59', '-01:30:00', 1999, ''),
 (3, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);

SELECT 'sembrado' AS estado, COUNT(*) AS filas FROM prueba_a.tipos;
