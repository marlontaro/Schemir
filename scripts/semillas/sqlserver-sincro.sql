-- Escenario «sincro» de SQL Server: probar que el script de DATOS, APLICADO,
-- deja B igual que A.
--
-- Es el hermano de `postgres-sincro.sql` y `mysql-sincro.sql`, y el ultimo en
-- llegar: hasta ahora de SQL Server solo se comprobaba el SQL que SALE, nunca el
-- que ENTRA. Justo ahi aparecio el fallo del `0x` duplicado en las claves
-- binarias, que pasaba todas las comprobaciones de cuentas porque ninguna
-- llegaba a aplicar nada.
--
-- Va en esquemas PROPIOS (`sincro_a` y `sincro_b`) dentro de su propia base.
-- Las columnas se escriben dos veces, enteras, en vez de copiar la tabla de al
-- lado: esa dependencia ataria este escenario al otro, y el dia que alguien
-- cambie uno romperia el otro sin tocarlo.

CREATE SCHEMA sincro_a;
GO
CREATE SCHEMA sincro_b;
GO

-- Los tipos que peor pasan a texto EN ESTE MOTOR, porque el script tiene que
-- volver a escribirlos. Aqui es donde se veria un `money` sin comillas, un
-- `datetimeoffset` en el formato del idioma del servidor, un `float` que pierde
-- digitos o un `varbinary` con el `0x` por duplicado.
--
-- `rowversion` se queda fuera a proposito: no se puede escribir, lo pone el
-- motor, asi que un INSERT que lo incluyera fallaria por motivos que no son los
-- que esta prueba busca.
CREATE TABLE sincro_a.sincro (
  id      int NOT NULL PRIMARY KEY,
  flag    bit              NULL,
  dato    varbinary(max)   NULL,
  num     decimal(12, 4)   NULL,
  d       float            NULL,
  t       nvarchar(max)    NULL,
  u       uniqueidentifier NULL,
  fecha   date             NULL,
  momento datetime2(7)     NULL,
  hora    time(7)          NULL,
  dto     datetimeoffset(7) NULL,
  m       money            NULL,
  sm      smalldatetime    NULL
);
GO
CREATE TABLE sincro_b.sincro (
  id      int NOT NULL PRIMARY KEY,
  flag    bit              NULL,
  dato    varbinary(max)   NULL,
  num     decimal(12, 4)   NULL,
  d       float            NULL,
  t       nvarchar(max)    NULL,
  u       uniqueidentifier NULL,
  fecha   date             NULL,
  momento datetime2(7)     NULL,
  hora    time(7)          NULL,
  dto     datetimeoffset(7) NULL,
  m       money            NULL,
  sm      smalldatetime    NULL
);
GO

-- ─── A: cuatro filas ───
INSERT INTO sincro_a.sincro (id, flag, dato, num, d, t, u, fecha, momento, hora, dto, m, sm) VALUES
 (1, 1, 0xDEADBEEF, 123.4500, 1.25,
  N'dos líneas' + CHAR(13) + CHAR(10) + N'la segunda, con "comillas" y emoji 😀',
  '11111111-2222-3333-4444-555555555555',
  '2024-01-15', '2024-01-15T10:30:00.1234567', '10:30:00.1234567',
  '2024-01-15T10:30:00.1234567+05:30', 12.34, '2024-01-15T10:30:00'),
 (2, 0, NULL, -0.0001, 0.1, N'el valor BUENO: ruta C:\tmp\ñ y una comilla O''Brien',
  NULL, '1999-12-31', '1999-12-31T23:59:59.9999999', '00:00:00',
  '1999-12-31T23:59:59.9999999-08:00', -5.00, '1999-12-31T23:59:00'),
 (3, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
 (4, 1, 0x00FF, 0.0001, 2.5, N'solo en A: hay que INSERTARla en B — ñ 😀',
  '99999999-8888-7777-6666-555555555555',
  '2030-06-01', '2030-06-01T00:00:00', '23:59:59.9999999',
  '2030-06-01T00:00:00+00:00', 99.99, '2030-06-01T00:00:00');
GO

-- ─── B: la 1 y la 3 iguales, la 2 cambiada, la 4 ausente, y una 5 que sobra ───
INSERT INTO sincro_b.sincro (id, flag, dato, num, d, t, u, fecha, momento, hora, dto, m, sm)
  SELECT id, flag, dato, num, d, t, u, fecha, momento, hora, dto, m, sm
  FROM sincro_a.sincro WHERE id IN (1, 3);
GO
INSERT INTO sincro_b.sincro (id, flag, dato, num, d, t, u, fecha, momento, hora, dto, m, sm) VALUES
 (2, 1, 0xCAFE, 777.7777, 7.25, N'el valor MALO, que hay que ACTUALIZAR',
  '22222222-3333-4444-5555-666666666666',
  '2000-01-01', '2000-01-01T01:01:01', '01:01:01',
  '2000-01-01T01:01:01+02:00', 7.00, '2000-01-01T01:01:00'),
 (5, 0, NULL, 5.0000, 5.0, N'sobra en B: hay que BORRARla',
  NULL, '2001-02-03', '2001-02-03T04:05:06', '04:05:06',
  '2001-02-03T04:05:06-03:00', 5.00, '2001-02-03T04:05:00');
GO
