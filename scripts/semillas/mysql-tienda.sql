-- Escenario «tienda»: lo que la lectura de ESQUEMA de MySQL tiene que traer.
--
-- Va aparte de `mysql.sql` a propósito. Ese siembra `prueba_a` y `prueba_b`,
-- dos copias idénticas para comparar FILAS; aquí no se comparan filas, se mira
-- si el catálogo llega entero. Meterlo todo en un archivo obligaría a la prueba
-- de filas a crear estas siete tablas para no usarlas, y a esta a sembrar los
-- tipos raros para lo mismo.
--
-- Cada pieza de aquí está porque una prueba la exige, y casi todas porque
-- taparon un fallo de verdad. Están dichas una por una donde aparecen: lo que
-- no se explica acaba borrado por quien no sabe para qué era.

DROP DATABASE IF EXISTS tienda;
CREATE DATABASE tienda CHARACTER SET utf8mb4;
USE tienda;

CREATE TABLE cliente (
  id      INT NOT NULL AUTO_INCREMENT,
  nombre  VARCHAR(80) NOT NULL,
  saldo   DECIMAL(12,2) NOT NULL DEFAULT 0,
  PRIMARY KEY (id),
  -- Un CHECK con nombre propio, para que la lectura lo traiga por su nombre y
  -- no por uno inventado.
  CONSTRAINT ck_cliente_saldo CHECK (saldo >= 0),
  -- Índice POR PREFIJO: indexa veinte caracteres, no la columna. Se perdía al
  -- leer, así que el script recreaba el índice entero —otro índice— y dos
  -- esquemas que solo se diferenciaban en el prefijo salían iguales.
  INDEX ix_cliente_nombre (nombre(20))
) CHARACTER SET utf8mb4;

CREATE TABLE pedido (
  id             INT NOT NULL AUTO_INCREMENT,
  cliente_id     INT NOT NULL,
  fecha          DATE NOT NULL,
  total          DECIMAL(12,2) NOT NULL DEFAULT 0,
  -- Columna generada y PERSISTIDA. El 1.21 está en la expresión a propósito:
  -- la prueba lo busca ahí, que es la forma de ver que llega la expresión y no
  -- solo la marca de «es generada».
  total_con_iva  DECIMAL(14,2) AS (total * 1.21) STORED,
  PRIMARY KEY (id),
  -- Índice DESCENDENTE. El ROADMAP lo daba por no visto fuera de SQLite.
  --
  -- Y hace un segundo trabajo: su columna de más a la izquierda es
  -- `cliente_id`, así que a MySQL le sirve para la foránea de abajo y NO crea
  -- el índice implícito. En `tienda_dst` no está, justamente para que allí sí
  -- lo cree y la prueba pueda exigir que ese no salga como índice del usuario.
  INDEX ix_pedido_cliente_fecha (cliente_id, fecha DESC),
  CONSTRAINT fk_pedido_cliente FOREIGN KEY (cliente_id) REFERENCES cliente (id)
) CHARACTER SET utf8mb4;

CREATE TABLE linea (
  pedido_id  INT NOT NULL,
  linea_no   INT NOT NULL,
  cantidad   INT NOT NULL,
  -- Clave primaria COMPUESTA, y el orden importa: la prueba exige
  -- (pedido_id, linea_no) en ese orden, no el conjunto.
  PRIMARY KEY (pedido_id, linea_no),
  CONSTRAINT fk_linea_pedido FOREIGN KEY (pedido_id) REFERENCES pedido (id)
) CHARACTER SET utf8mb4;

CREATE TABLE envio (
  id         INT NOT NULL AUTO_INCREMENT,
  pedido_id  INT NOT NULL,
  linea_no   INT NOT NULL,
  PRIMARY KEY (id),
  INDEX ix_envio_linea (pedido_id, linea_no),
  -- Foránea COMPUESTA, para ver que las dos columnas llegan y en orden. Con
  -- una sola columna no se distingue una foránea bien leída de una a la que se
  -- le apilaron columnas de otra.
  CONSTRAINT fk_envio_linea FOREIGN KEY (pedido_id, linea_no)
    REFERENCES linea (pedido_id, linea_no)
) CHARACTER SET utf8mb4;

INSERT INTO cliente (nombre, saldo) VALUES
  ('Ana Ñandú', 120.50),
  ('Bruno Ágreda', 0.00);

INSERT INTO pedido (cliente_id, fecha, total) VALUES
  (1, '2024-03-01', 100.00),
  (1, '2024-03-15', 250.00),
  (2, '2024-04-02', 75.00);

INSERT INTO linea (pedido_id, linea_no, cantidad) VALUES
  (1, 1, 2), (1, 2, 1), (2, 1, 5);

INSERT INTO envio (pedido_id, linea_no) VALUES (1, 1), (2, 1);

DELIMITER $$

-- Disparador: existe para que la lectura lo encuentre por nombre y tabla.
CREATE TRIGGER tr_linea_antes_insertar BEFORE INSERT ON linea
FOR EACH ROW
BEGIN
  IF NEW.cantidad < 1 THEN
    SET NEW.cantidad = 1;
  END IF;
END$$

-- Función: lo que se comprueba es el TIPO DE VUELTA, que se rearma desde
-- ROUTINES y no desde SHOW CREATE.
CREATE FUNCTION fn_iva(p_base DECIMAL(12,2)) RETURNS DECIMAL(12,2)
DETERMINISTIC
BEGIN
  RETURN p_base * 1.21;
END$$

-- Procedimiento con IN y OUT. El modo de cada parámetro es lo que importa:
-- se rearma desde PARAMETERS, y un OUT leído como IN genera un CREATE que el
-- motor acepta y que hace otra cosa.
CREATE PROCEDURE sp_total_cliente(IN p_cliente INT, OUT p_total DECIMAL(14,2))
BEGIN
  SELECT COALESCE(SUM(total_con_iva), 0) INTO p_total
    FROM pedido WHERE cliente_id = p_cliente;
END$$

DELIMITER ;

-- ---------------------------------------------------------------------------
-- La segunda base. No es un duplicado por comodidad: hace falta que existan
-- DOS, porque el mapa de foráneas se indexaba solo por el nombre de la
-- restricción, y `tienda.fk_pedido_cliente` y `tienda_dst.fk_pedido_cliente`
-- caían en la misma entrada y apilaban sus columnas. Con una sola base eso no
-- se ve: salía `(cliente_id, cliente_id)` y una de las dos se perdía.
-- ---------------------------------------------------------------------------

DROP DATABASE IF EXISTS tienda_dst;
CREATE DATABASE tienda_dst CHARACTER SET utf8mb4;
USE tienda_dst;

CREATE TABLE cliente (
  id      INT NOT NULL AUTO_INCREMENT,
  nombre  VARCHAR(80) NOT NULL,
  saldo   DECIMAL(12,2) NOT NULL DEFAULT 0,
  PRIMARY KEY (id)
) CHARACTER SET utf8mb4;

-- Aquí NO hay índice sobre `cliente_id`, y es deliberado: sin uno que le sirva,
-- MySQL se crea el suyo y le pone el nombre de la restricción,
-- `fk_pedido_cliente`. Salía como índice del usuario, así que una base con la
-- foránea cubierta por un índice propio y otra sin cubrir daban diferencia, y
-- el script hacía CREATE INDEX de algo que pone el motor por su cuenta. Esta
-- base es la que hace que ese índice exista para poder exigir que no se informe.
CREATE TABLE pedido (
  id             INT NOT NULL AUTO_INCREMENT,
  cliente_id     INT NOT NULL,
  fecha          DATE NOT NULL,
  total          DECIMAL(12,2) NOT NULL DEFAULT 0,
  total_con_iva  DECIMAL(14,2) AS (total * 1.21) STORED,
  PRIMARY KEY (id),
  CONSTRAINT fk_pedido_cliente FOREIGN KEY (cliente_id) REFERENCES cliente (id)
) CHARACTER SET utf8mb4;
