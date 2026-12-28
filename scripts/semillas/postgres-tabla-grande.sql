-- Tablas GRANDES para probar la comparacion por pasadas.
--
-- Se siembra DOS veces: en la base del lado A entera hasta la linea que
-- dice «SOLO EN B», y en la del lado B entera. Asi los dos lados salen
-- iguales salvo las diferencias de abajo, que estan contadas a mano para
-- poder EXIGIRLAS en la prueba: si el corte entre dos paginas se saltara o
-- repitiera una sola fila, las cuentas no cuadrarian.
--
-- Como se usa esta en scripts/semillas/LEEME.md.

-- Tres millones de filas con clave ENTERA. El orden de esa clave como texto
-- (1, 10, 100, 1000, 1000000, 1000001...) no es su orden natural, que es
-- exactamente lo que se quiere probar: para paginar basta con que el orden sea
-- total y el mismo todo el rato.
CREATE TABLE public.movimiento (
  id    int PRIMARY KEY,
  monto numeric(12,2) NOT NULL,
  nota  text
);
INSERT INTO public.movimiento
SELECT g, ((g % 100000))::numeric / 100, 'nota numero ' || g
FROM generate_series(1, 3000000) g;

-- Claves que solo se diferencian en MAYUSCULAS: 'COD1' y 'cod1', 'COD2' y
-- 'cod2'... Con una intercalacion que las ignore, esas dos EMPATAN, el orden
-- deja de ser total y en el corte entre dos paginas una fila puede repetirse o
-- perderse. Son 75 000 parejas, repartidas por todas las paginas.
CREATE TABLE public.etiqueta (
  codigo varchar(40) PRIMARY KEY,
  valor  int NOT NULL
);
INSERT INTO public.etiqueta
SELECT (CASE WHEN g % 2 = 0 THEN 'cod' ELSE 'COD' END) || ((g + 1) / 2)::text, g
FROM generate_series(1, 150000) g;
-- ===== SOLO EN B =====
-- Las diferencias, SOLO en B, y contadas a mano para poder exigirlas:
--   7 filas con otro valor      -> different     = 7
--   5 filas que no estan en B   -> only_in_left  = 5
--   3 filas de mas en B         -> only_in_right = 3
UPDATE public.movimiento SET monto = monto + 1
 WHERE id IN (1, 2, 20000, 20001, 1500000, 2999999, 3000000);
DELETE FROM public.movimiento
 WHERE id IN (3, 19999, 40000, 2000000, 2999998);
INSERT INTO public.movimiento VALUES
  (4000001, 1.00, 'sobra en B'), (4000002, 2.00, 'sobra en B'), (4000003, 3.00, 'sobra en B');

-- Y en la de mayusculas, una de cada pareja, para que el fallo de intercalacion
-- —si lo hubiera— se vea como una diferencia que no cuadra.
UPDATE public.etiqueta SET valor = valor + 1 WHERE codigo IN ('COD1', 'cod1', 'COD75000');
