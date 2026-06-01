-- Fase DB-01: Verificacion de constraints de estados e integridad.
-- Proyecto: sifen-async-bridge
-- Motor objetivo: PostgreSQL
--
-- Objetivo:
-- Verificar que sifen.facturas tiene PK y constraints minimos:
-- estado valido, monto no negativo, intentos no negativos
-- y campos de texto obligatorios no vacios.

SELECT
    conname,
    pg_get_constraintdef(oid) AS definition
FROM pg_constraint
WHERE conrelid = 'sifen.facturas'::regclass
ORDER BY conname;