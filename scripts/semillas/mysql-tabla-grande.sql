-- Tablas GRANDES para probar la comparacion por pasadas.
--
-- Se siembra DOS veces: en la base del lado A entera hasta la linea que
-- dice «SOLO EN B», y en la del lado B entera. Asi los dos lados salen
-- iguales salvo las diferencias de abajo, que estan contadas a mano para
-- poder EXIGIRLAS en la prueba: si el corte entre dos paginas se saltara o
-- repitiera una sola fila, las cuentas no cuadrarian.
--
-- Como se usa esta en scripts/semillas/LEEME.md.

SET SESSION cte_max_recursion_depth = 2000;

CREATE TABLE movimiento (
  id    int PRIMARY KEY,
  monto decimal(12,2) NOT NULL,
  nota  text
);
-- Un millon de filas sin un generate_series, que MySQL no tiene: mil por mil.
INSERT INTO movimiento (id, monto, nota)
WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM n WHERE x < 1000)
SELECT (a.x - 1) * 1000 + b.x,
       (((a.x - 1) * 1000 + b.x) % 100000) / 100,
       CONCAT('nota numero ', (a.x - 1) * 1000 + b.x)
FROM n a CROSS JOIN n b;

-- La de las mayusculas, y aqui hay que hilar fino. Con la intercalacion POR
-- DEFECTO de MySQL, 'COD1' y 'cod1' son la MISMA clave y la propia PRIMARY KEY
-- rechaza la pareja: ese empate no puede existir. Donde SI puede es cuando la
-- columna se declara con una intercalacion binaria o sensible a mayusculas:
-- entonces las dos filas conviven, y si el ORDER BY de la paginacion usara la
-- intercalacion por defecto de la conexion, EMPATARIAN y el corte entre dos
-- paginas podria saltarse o repetir una fila. Eso es exactamente lo que previene
-- el CAST(... AS BINARY), y esta tabla es su prueba.
CREATE TABLE etiqueta (
  codigo varchar(40) COLLATE utf8mb4_bin PRIMARY KEY,
  valor  int NOT NULL
);
INSERT INTO etiqueta (codigo, valor)
WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM n WHERE x < 1000),
               m(y) AS (SELECT 1 UNION ALL SELECT y + 1 FROM m WHERE y < 150)
SELECT CONCAT(IF(((y - 1) * 1000 + x) % 2 = 0, 'cod', 'COD'),
              (((y - 1) * 1000 + x) + 1) DIV 2),
       (y - 1) * 1000 + x
FROM m CROSS JOIN n;
-- ===== SOLO EN B =====
UPDATE movimiento SET monto = monto + 1
 WHERE id IN (1, 2, 20000, 20001, 500000, 999999, 1000000);
DELETE FROM movimiento WHERE id IN (3, 19999, 40000, 700000, 999998);
INSERT INTO movimiento VALUES
  (2000001, 1.00, 'sobra en B'), (2000002, 2.00, 'sobra en B'), (2000003, 3.00, 'sobra en B');
UPDATE etiqueta SET valor = valor + 1 WHERE codigo IN ('COD1', 'cod1', 'COD75000');
