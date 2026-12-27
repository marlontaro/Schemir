-- Escenario para los dos puntos de MySQL que nunca se habían visto correr:
-- el `CREATE` de rutinas, que Schemir REARMA, y los índices por expresión.
--
-- Las rutinas no se leen con `SHOW CREATE PROCEDURE` sino rearmando el
-- encabezado desde `information_schema.ROUTINES` y `PARAMETERS` —dos consultas
-- para todas en vez de una por rutina—. Eso significa que el `CREATE` que
-- Schemir escribe NO es el que dio el motor: es uno que Schemir compone. Hasta
-- ahora solo estaba comprobado que el texto se parecía al esperado; que el motor
-- lo ACEPTE no se había visto nunca, y es lo único que de verdad importa.
--
-- Por eso cada rutina de aquí lleva algo que el encabezado tiene que acertar:
-- parámetros con modo, un tipo de retorno concreto, el carácter determinista y
-- el acceso a datos. Si el rearmado se deja uno, el motor lo rechaza al
-- aplicarlo y la prueba se entera.
--
-- Los índices por expresión, que son el otro punto, van en su propio archivo
-- porque solo existen en MySQL: ver `mysql-indices-expresion.sql`.

DROP DATABASE IF EXISTS rutinas;
CREATE DATABASE rutinas CHARACTER SET utf8mb4;
USE rutinas;

CREATE TABLE cliente (
  id     INT NOT NULL PRIMARY KEY,
  nombre VARCHAR(80),
  datos  JSON,
  precio DECIMAL(10,2)
) CHARACTER SET utf8mb4;

-- Un índice normal, para que la prueba distinga «no lee ninguno» de «no lee los
-- de expresión».
CREATE INDEX ix_precio ON cliente (precio);

DELIMITER $$

-- Función: tipo de retorno concreto, dos parámetros y DETERMINISTIC. El
-- encabezado que Schemir rearma tiene que traer los tres aciertos.
CREATE FUNCTION fn_con_igv(p_base DECIMAL(10,2), p_tasa DECIMAL(5,4))
RETURNS DECIMAL(12,2)
DETERMINISTIC
NO SQL
BEGIN
  RETURN ROUND(p_base * (1 + p_tasa), 2);
END$$

-- Procedimiento con los tres modos: IN, OUT e INOUT. `PARAMETERS` los publica en
-- `PARAMETER_MODE`, y una función no lleva modo: es la diferencia que el
-- rearmado tiene que respetar.
CREATE PROCEDURE sp_ajusta(IN p_id INT, OUT p_nombre VARCHAR(80), INOUT p_veces INT)
READS SQL DATA
BEGIN
  SELECT nombre INTO p_nombre FROM cliente WHERE id = p_id;
  SET p_veces = p_veces + 1;
END$$

-- Y una sin parámetros, que es donde un rearmado descuidado deja `()` mal o se
-- inventa una coma.
CREATE FUNCTION fn_cuantos() RETURNS INT
READS SQL DATA
BEGIN
  DECLARE n INT;
  SELECT COUNT(*) INTO n FROM cliente;
  RETURN n;
END$$

DELIMITER ;

-- Los índices por expresión van APARTE, en `mysql-indices-expresion.sql`: este
-- archivo corre en los dos motores y aquellos solo existen en MySQL.

INSERT INTO cliente VALUES (1, 'Ana', '{"ruc": "20100000001"}', 100.00);

SELECT 'sembrado' AS estado, VERSION() AS version;
