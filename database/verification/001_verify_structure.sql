-- Fase DB-01: Verificacion de estructura basica.
-- Proyecto: sifen-async-bridge
-- Motor objetivo: PostgreSQL
--
-- Objetivo:
-- Verificar que existe el schema oficial sifen
-- y que existe la tabla principal sifen.facturas.

SELECT
    schema_name
FROM information_schema.schemata
WHERE schema_name = 'sifen';

SELECT
    table_schema,
    table_name
FROM information_schema.tables
WHERE table_schema = 'sifen'
  AND table_name = 'facturas'
ORDER BY table_schema, table_name;

SELECT
    column_name,
    data_type,
    is_nullable,
    column_default
FROM information_schema.columns
WHERE table_schema = 'sifen'
  AND table_name = 'facturas'
ORDER BY ordinal_position;