-- Índices por expresión. SOLO MySQL 8.0.13 o posterior.
--
-- MariaDB no los tiene, y no es que vaya con retraso: allí se hace una columna
-- virtual y se indexa esa, así que el objeto no existe. Por eso van aparte de
-- `mysql-rutinas.sql`, que sí corre en los dos motores.
--
-- Y esa diferencia es justo el problema que esta semilla sirve para probar:
-- MySQL deja `COLUMN_NAME` en NULL para estos índices y pone la expresión en
-- `EXPRESSION`, una columna de `information_schema.STATISTICS` que MariaDB NO
-- tiene. Pedirla a secas rompería la lectura entera contra MariaDB, igual que
-- `attidentity` contra un PostgreSQL 9.6.
--
-- Base PROPIA, y no un añadido a la de las rutinas: las dos pruebas corren a la
-- vez y las dos semillas empiezan por `DROP DATABASE`, así que compartir base
-- era una prueba tirándole el escenario a la otra. Pasó: 10 pasadas rojas de 10,
-- y el rojo caía aquí aunque la culpa fuera de la de al lado.

DROP DATABASE IF EXISTS expresiones;
CREATE DATABASE expresiones CHARACTER SET utf8mb4;
USE expresiones;

CREATE TABLE cliente (
  id     INT NOT NULL PRIMARY KEY,
  nombre VARCHAR(80),
  datos  JSON,
  precio DECIMAL(10,2)
) CHARACTER SET utf8mb4;

-- Un índice normal, para que la prueba distinga «no lee ninguno» de «no lee los
-- de expresión».
CREATE INDEX ix_precio ON cliente (precio);

CREATE INDEX ix_minus ON cliente ((LOWER(nombre)));

-- El mixto es el importante: una columna de verdad y una expresión en el MISMO
-- índice. Ahí es donde una marca de relleno dejaba un índice que PARECE otro, en
-- vez de uno que no se puede reproducir.
CREATE INDEX ix_mixto ON cliente (precio, (LOWER(nombre)));

INSERT INTO cliente VALUES (1, 'Ana', '{"ruc": "20100000001"}', 100.00);

SELECT 'sembrado' AS estado, COUNT(DISTINCT INDEX_NAME) AS indices
FROM information_schema.STATISTICS
WHERE TABLE_SCHEMA = 'expresiones' AND INDEX_NAME <> 'PRIMARY';
