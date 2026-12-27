-- Escenario para un PostgreSQL ANTERIOR a la 10.
--
-- No usa nada posterior a la 9.x a propósito: ni columnas de identidad (10), ni
-- generadas (12), ni procedimientos (11). Esas cosas allí no existen, y el
-- objetivo de esta semilla no es echarlas de menos, es comprobar que lo que SÍ
-- existe se lee entero. Hasta ahora no se leía nada: tres consultas del lector
-- pedían columnas del catálogo (`attidentity`, `attgenerated`, `prokind`) que en
-- un 9.6 no están, y una columna que no existe no devuelve vacío, es un error de
-- sintaxis que tumba la consulta entera. Contra un 9.6 no se quedaba sin
-- identidades: se quedaba sin TABLAS.
--
-- Corre igual en un 17, y conviene que así sea: la misma semilla sirve para
-- comprobar que adaptar el lector a lo viejo no le cambió nada a lo nuevo.

DROP SCHEMA IF EXISTS viejo CASCADE;
CREATE SCHEMA viejo;

-- `serial`, que es como se hacía el autoincremento antes de la identidad: un
-- `DEFAULT nextval(...)` y una secuencia aparte. Se lee por el camino normal, así
-- que no hay nada que perder por no tener `attidentity`.
CREATE TABLE viejo.cliente (
  id     serial PRIMARY KEY,
  nombre text NOT NULL,
  saldo  numeric(12,2) DEFAULT 0,
  CONSTRAINT ck_cliente_saldo CHECK (saldo >= 0)
);

CREATE TABLE viejo.pedido (
  id         serial PRIMARY KEY,
  cliente_id integer,
  fecha      date,
  CONSTRAINT fk_pedido_cliente FOREIGN KEY (cliente_id) REFERENCES viejo.cliente (id)
);

CREATE INDEX ix_pedido_fecha ON viejo.pedido (fecha);

-- Una secuencia suelta, y con TODO cambiado respecto a lo de serie. Es la pieza
-- principal: antes de la 10 no existe la vista `pg_sequences`, así que estos
-- valores hay que sacarlos consultando la secuencia como si fuera una tabla, y
-- una secuencia con los valores por defecto no distinguiría un lector que los
-- trae de uno que los inventa.
CREATE SEQUENCE viejo.folio
  START WITH 100
  INCREMENT BY 5
  MINVALUE 10
  MAXVALUE 9999
  CACHE 3
  CYCLE;

CREATE VIEW viejo.v_cliente AS
  SELECT id, nombre FROM viejo.cliente WHERE saldo > 0;

-- Función, no procedimiento: los procedimientos llegan en la 11. Antes de esa
-- versión `pg_proc` no tiene `prokind` y había dos banderas en su lugar,
-- `proisagg` y `proiswindow`, para apartar agregados y funciones de ventana.
CREATE FUNCTION viejo.fn_saldo(p_id integer) RETURNS numeric AS $$
  SELECT saldo FROM viejo.cliente WHERE id = p_id;
$$ LANGUAGE sql;

CREATE FUNCTION viejo.tg_pedido() RETURNS trigger AS $$
BEGIN
  IF NEW.fecha IS NULL THEN
    NEW.fecha := CURRENT_DATE;
  END IF;
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER tr_pedido_fecha
  BEFORE INSERT ON viejo.pedido
  FOR EACH ROW EXECUTE PROCEDURE viejo.tg_pedido();

SELECT 'sembrado' AS estado, current_setting('server_version_num') AS version;
