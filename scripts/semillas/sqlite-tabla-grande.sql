-- Una tabla que NO CABE en memoria, para SQLite.
--
-- La prueba siembra los DOS lados con este mismo fichero: en el lado A corta
-- donde dice «SOLO EN B», y en el del lado B entera. Las diferencias de abajo
-- estan contadas a mano para poder EXIGIRLAS: si el recorrido se saltara o
-- repitiera una sola fila, las cuentas no cuadrarian.
--
-- SQLite es el unico de los cuatro que NO pagina: su lector ya devuelve las
-- filas de una en una y lo que las juntaba todas era el `collect()` del final.
-- Asi que lo que esta semilla pone a prueba no es el corte entre paginas —no hay
-- cortes— sino que el recorrido entero aguante el volumen sin traerselo todo a
-- memoria.
--
-- Las filas se arman con una CTE recursiva, que es lo que hay aqui: no existe
-- `generate_series` ni una tabla de sistema con filas que cruzar.

CREATE TABLE movimiento (
  id    INTEGER PRIMARY KEY,
  monto NUMERIC NOT NULL,
  nota  TEXT
);
INSERT INTO movimiento (id, monto, nota)
  WITH RECURSIVE n(x) AS (
    SELECT 1 UNION ALL SELECT x + 1 FROM n WHERE x < 1000000
  )
  SELECT x, (x % 100000) / 100.0, 'nota numero ' || x FROM n;

-- Claves que solo se diferencian en MAYUSCULAS: 'COD1' y 'cod1', 75 000
-- parejas. En SQLite esto sale gratis y conviene decir por que: su intercalacion
-- por defecto para TEXT es BINARY, o sea que distingue mayusculas de serie. Es
-- el unico de los cuatro donde la columna NO necesita que se le pida nada —en
-- MySQL hace falta `COLLATE utf8mb4_bin` y en SQL Server `Latin1_General_BIN2`,
-- y sin eso la propia clave primaria rechaza la pareja—. Se deja igual de
-- explicito aqui para que la tabla sea la MISMA prueba en los cuatro.
CREATE TABLE etiqueta (
  codigo TEXT COLLATE BINARY PRIMARY KEY,
  valor  INTEGER NOT NULL
);
INSERT INTO etiqueta (codigo, valor)
  WITH RECURSIVE n(x) AS (
    SELECT 1 UNION ALL SELECT x + 1 FROM n WHERE x < 150000
  )
  SELECT (CASE WHEN x % 2 = 0 THEN 'cod' ELSE 'COD' END) || ((x + 1) / 2), x FROM n;
-- ===== SOLO EN B =====
-- Las diferencias, SOLO en B, y contadas a mano para poder exigirlas:
--   7 filas con otro valor      -> different     = 7
--   5 filas que no estan en B   -> only_in_left  = 5
--   3 filas de mas en B         -> only_in_right = 3
UPDATE movimiento SET monto = monto + 1
 WHERE id IN (1, 2, 20000, 20001, 500000, 999999, 1000000);
DELETE FROM movimiento
 WHERE id IN (3, 19999, 40000, 700000, 999998);
INSERT INTO movimiento (id, monto, nota) VALUES
  (2000001, 1.0, 'sobra en B'), (2000002, 2.0, 'sobra en B'), (2000003, 3.0, 'sobra en B');

-- Y una de cada pareja de mayusculas, para que un fallo de intercalacion —si lo
-- hubiera— se vea como una diferencia que no cuadra.
UPDATE etiqueta SET valor = valor + 1 WHERE codigo IN ('COD1', 'cod1', 'COD75000');
