-- database/verification/002_verify_state_constraints.sql
-- Verificacion de constraints de estados, procesos e integridad.
-- Proyecto: sifen-async-bridge

SELECT
    conrelid::regclass AS table_name,
    conname,
    pg_get_constraintdef(oid) AS definition
FROM pg_constraint
WHERE conrelid IN (
    'sifen.facturas'::regclass,
    'sifen.factura_eventos'::regclass
)
ORDER BY table_name, conname;