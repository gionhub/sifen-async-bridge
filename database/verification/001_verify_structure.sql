-- database/verification/001_verify_structure.sql
-- Verificacion de estructura general del schema sifen.
-- Proyecto: sifen-async-bridge

SELECT
    schema_name
FROM information_schema.schemata
WHERE schema_name = 'sifen';

SELECT
    table_schema,
    table_name
FROM information_schema.tables
WHERE table_schema = 'sifen'
  AND table_name IN ('facturas', 'factura_eventos')
ORDER BY table_schema, table_name;

SELECT
    table_schema,
    table_name,
    column_name,
    data_type,
    is_nullable,
    column_default,
    is_identity,
    identity_generation
FROM information_schema.columns
WHERE table_schema = 'sifen'
  AND table_name IN ('facturas', 'factura_eventos')
ORDER BY table_name, ordinal_position;