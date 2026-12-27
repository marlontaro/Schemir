-- Índices por EXPRESIÓN en PostgreSQL.
--
-- Aquí no se descartaban por falta de soporte del motor —PostgreSQL los tiene
-- desde siempre— sino porque la consulta los filtraba: una pieza por expresión
-- lleva `attnum = 0` en `indkey`, y el `WHERE` pedía `attnum > 0`. Eso no dejaba
-- el índice incompleto, dejaba **otro** índice: `(precio, lower(nombre))` se leía
-- como `(precio)` a secas, y uno solo por expresión se leía SIN columnas. Para
-- un comparador es peor que no leerlo, porque parece una respuesta.
--
-- Corre igual en un 9.6 y en un 17: `pg_get_indexdef` con el número de pieza
-- existe desde la 7.4, así que aquí no hay versión que mirar. Y conviene que
-- corra en los dos, porque la prueba compara lo leído de cada uno.
--
-- Esto se aplica sobre una base PROPIA que crea la prueba, no sobre la
-- compartida. En PostgreSQL `read_schema` lee TODOS los esquemas de la base, así
-- que hacer y deshacer índices aquí mientras otra prueba lee el catálogo de la
-- misma base da «could not open relation with OID …» y el rojo cae en la otra.
-- Ya pasó, y está medido en el ROADMAP.

DROP SCHEMA IF EXISTS expr CASCADE;
CREATE SCHEMA expr;

CREATE TABLE expr.cliente (
  id     integer PRIMARY KEY,
  nombre text,
  correo text,
  precio numeric(10,2)
);

-- Uno normal, para que la prueba distinga «no lee ninguno» de «no lee los de
-- expresión».
CREATE INDEX ix_precio ON expr.cliente (precio);

-- Solo expresión: antes se leía sin NINGUNA columna.
CREATE INDEX ix_minus ON expr.cliente (lower(nombre));

-- El mixto es el importante: una columna de verdad y una expresión en el mismo
-- índice. Antes se leía como si fuera un índice solo sobre `precio`, que es un
-- índice que existe y sirve para otra cosa.
CREATE INDEX ix_mixto ON expr.cliente (precio, lower(nombre));

-- Y uno con una expresión de varias columnas, que no se puede confundir con
-- ninguna columna suelta.
CREATE INDEX ix_junto ON expr.cliente ((lower(nombre) || '/' || lower(correo)));

-- Único y por expresión a la vez: lo único que lo delata como UNIQUE es
-- `indisunique`, y se lee por otro camino que la clave.
CREATE UNIQUE INDEX ix_correo_unico ON expr.cliente (lower(correo));

INSERT INTO expr.cliente VALUES (1, 'Ana', 'ana@ejemplo.pe', 100.00);

SELECT 'sembrado' AS estado, count(DISTINCT indexname) AS indices
FROM pg_indexes WHERE schemaname = 'expr';
