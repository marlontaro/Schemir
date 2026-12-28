-- Una tabla que NO CABE en memoria, para SQL Server.
--
-- La prueba siembra los DOS lados con este mismo fichero: en el lado A corta
-- donde dice «SOLO EN B», y en el del lado B entera. Asi los dos lados salen
-- iguales salvo las diferencias de abajo, que estan contadas a mano para poder
-- EXIGIRLAS en la prueba: si el corte entre dos paginas se saltara o repitiera
-- una sola fila, las cuentas no cuadrarian.
--
-- Como se usa esta en scripts/semillas/LEEME.md.

-- Un millon de filas con clave ENTERA. El orden de esa clave como texto
-- (1, 10, 100, 1000, 1000000...) no es su orden natural, que es exactamente lo
-- que se quiere probar: para paginar basta con que el orden sea total y el
-- mismo todo el rato.
--
-- Las filas se arman cruzando `sys.all_objects` consigo mismo: mil por mil. No
-- hay `generate_series` en SQL Server, y una CTE recursiva de un millon de
-- vueltas se come el `MAXRECURSION`.
CREATE TABLE dbo.movimiento (
  id    int            NOT NULL PRIMARY KEY,
  monto decimal(12, 2) NOT NULL,
  nota  nvarchar(200)  NULL
);
GO
WITH mil AS (
  SELECT TOP (1000) ROW_NUMBER() OVER (ORDER BY (SELECT NULL)) AS n FROM sys.all_objects
)
INSERT INTO dbo.movimiento (id, monto, nota)
SELECT (a.n - 1) * 1000 + b.n,
       CAST((((a.n - 1) * 1000 + b.n) % 100000) AS decimal(12, 2)) / 100,
       CONCAT(N'nota numero ', (a.n - 1) * 1000 + b.n)
FROM mil a CROSS JOIN mil b;
GO

-- Claves que solo se diferencian en MAYUSCULAS: 'COD1' y 'cod1', 'COD2' y
-- 'cod2'... La intercalacion que SQL Server trae de fabrica
-- (SQL_Latin1_General_CP1_CI_AS) las considera IGUALES, asi que la propia clave
-- primaria rechazaria la pareja: es el mismo caso que MySQL, y la cura tambien
-- es la misma, pedir la intercalacion binaria en la columna. Con una que las
-- ignorase el orden dejaria de ser total y en el corte entre dos paginas una
-- fila podria repetirse o perderse. Son 75 000 parejas, por todas las paginas.
CREATE TABLE dbo.etiqueta (
  codigo varchar(40) COLLATE Latin1_General_BIN2 NOT NULL PRIMARY KEY,
  valor  int NOT NULL
);
GO
WITH mil AS (
  SELECT TOP (1000) ROW_NUMBER() OVER (ORDER BY (SELECT NULL)) AS n FROM sys.all_objects
),
ciento_cincuenta_mil AS (
  SELECT TOP (150000) (a.n - 1) * 1000 + b.n AS g FROM mil a CROSS JOIN mil b ORDER BY 1
)
INSERT INTO dbo.etiqueta (codigo, valor)
SELECT CONCAT(CASE WHEN g % 2 = 0 THEN 'cod' ELSE 'COD' END, (g + 1) / 2), g
FROM ciento_cincuenta_mil;
GO

-- Y una con clave BINARIA, que es el caso que mas se habia torcido: el texto de
-- un binario es su hexadecimal, y el literal que se vuelve a escribir lleva
-- `0x` delante. Si el lector devuelve el hexadecimal CON `0x`, el literal sale
-- con el prefijo dos veces y el guion se cae al aplicarlo:
--   Msg 102: Incorrect syntax near 'xECCBC87E4B5CE2FE28308FD9F2A7BAF3'
-- Que esta tabla tenga filas cambiadas, que faltan y que sobran obliga al guion
-- a escribir las tres clases de sentencia contra una clave binaria, que es
-- donde aquello se veia.
CREATE TABLE dbo.huella (
  clave varbinary(16) NOT NULL PRIMARY KEY,
  valor int NOT NULL
);
GO
WITH mil AS (
  SELECT TOP (1000) ROW_NUMBER() OVER (ORDER BY (SELECT NULL)) AS n FROM sys.all_objects
),
ciento_cincuenta_mil AS (
  SELECT TOP (150000) (a.n - 1) * 1000 + b.n AS g FROM mil a CROSS JOIN mil b ORDER BY 1
)
INSERT INTO dbo.huella (clave, valor)
SELECT HASHBYTES('MD5', CAST(g AS varchar(20))), g
FROM ciento_cincuenta_mil;
GO

-- Y una con clave de TEXTO UNICODE, que es el otro caso que se torcio y el unico
-- que faltaba por ver de punta a punta.
--
-- El corte entre dos paginas se escribe como `WHERE clave > <literal>`. En SQL
-- Server un literal sin el prefijo `N` es `varchar`, o sea la pagina de codigos
-- de la base: lo que no quepa ahi se convierte en `?`. Asi que una clave con un
-- emoji viajaba como `clave-??-…` y el corte caia donde no era. Medido con tres
-- filas antes de arreglarlo:
--   WHERE codigo >  'emoji-(emoji)'   ->  2 filas
--   WHERE codigo > N'emoji-(emoji)'   ->  1 fila
--   WHERE codigo =  'emoji-(emoji)'   ->  0 filas
-- Es decir: paginar esta tabla se saltaba o repetia filas, SIN dar ningun error.
--
-- TODAS las claves llevan el emoji a proposito. Las paginas son de 20 000 filas
-- (`DATA_PAGE_ROWS`), asi que con 150 000 hay siete cortes, y si cualquiera de
-- ellos escribiera el literal sin `N` las cuentas de abajo no cuadrarian. Con
-- una sola clave rara habria que acertar a ponerla justo en un corte; asi no
-- hace falta acertar.
--
-- La `ñ` esta ahi por contraste: SI cabe en la pagina de codigos de fabrica, asi
-- que sobrevive aunque el literal salga mal. Es lo que hacia el fallo tan dificil
-- de ver: el texto parecia casi bien.
CREATE TABLE dbo.clave_unicode (
  codigo nvarchar(60) NOT NULL PRIMARY KEY,
  valor  int NOT NULL
);
GO
WITH mil AS (
  SELECT TOP (1000) ROW_NUMBER() OVER (ORDER BY (SELECT NULL)) AS n FROM sys.all_objects
),
ciento_cincuenta_mil AS (
  SELECT TOP (150000) (a.n - 1) * 1000 + b.n AS g FROM mil a CROSS JOIN mil b ORDER BY 1
)
-- Seis digitos con ceros delante para que el orden como TEXTO sea el mismo que
-- el numerico. No es por comodidad: asi se puede decir que la fila numero 20 000
-- es la del corte, y colocar las diferencias justo ahi.
INSERT INTO dbo.clave_unicode (codigo, valor)
SELECT N'clave-😀-ñ-' + RIGHT(N'000000' + CAST(g AS nvarchar(10)), 6), g
FROM ciento_cincuenta_mil;
GO
-- ===== SOLO EN B =====
-- Las diferencias, SOLO en B, y contadas a mano para poder exigirlas:
--   movimiento: 7 con otro valor, 5 que no estan en B, 3 de mas en B
--   etiqueta:   3 con otro valor
--   huella:     4 con otro valor, 2 que no estan en B, 1 de mas en B
UPDATE dbo.movimiento SET monto = monto + 1
 WHERE id IN (1, 2, 20000, 20001, 500000, 999999, 1000000);
DELETE FROM dbo.movimiento
 WHERE id IN (3, 19999, 40000, 700000, 999998);
INSERT INTO dbo.movimiento (id, monto, nota) VALUES
  (2000001, 1.00, N'sobra en B'), (2000002, 2.00, N'sobra en B'), (2000003, 3.00, N'sobra en B');
GO

-- Una de cada pareja de mayusculas, para que el fallo de intercalacion —si lo
-- hubiera— se vea como una diferencia que no cuadra.
UPDATE dbo.etiqueta SET valor = valor + 1 WHERE codigo IN ('COD1', 'cod1', 'COD75000');
GO

-- Las de la clave Unicode van PEGADAS a los cortes de pagina —20 000, 40 000,
-- 60 000, 100 000, 120 000, 140 000— y no repartidas al azar. Si un corte se
-- escribiera mal, es justo ahi donde una fila se perderia o se contaria dos
-- veces, asi que es donde mas duele tener diferencias que contar:
--   5 cambiadas -> different     = 5
--   3 que faltan -> only_in_left  = 3
--   2 de mas     -> only_in_right = 2
UPDATE dbo.clave_unicode SET valor = valor + 1
 WHERE valor IN (20000, 20001, 40000, 100000, 140000);
DELETE FROM dbo.clave_unicode
 WHERE valor IN (60000, 60001, 120000);
INSERT INTO dbo.clave_unicode (codigo, valor) VALUES
  (N'clave-😀-ñ-150001', 150001),
  (N'clave-😀-ñ-150002', 150002);
GO

-- Y en la de clave binaria, las tres cosas: cambiadas, que faltan y de mas. Las
-- filas se eligen por `valor`, que es el numero de fila, porque la clave es un
-- hash y escribirla a mano aqui no se entenderia.
UPDATE dbo.huella SET valor = valor + 1000000 WHERE valor IN (1, 2, 75000, 150000);
DELETE FROM dbo.huella WHERE valor IN (3, 149999);
INSERT INTO dbo.huella (clave, valor) VALUES (HASHBYTES('MD5', 'sobra-en-B'), 1);
GO
