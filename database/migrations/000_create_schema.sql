-- Fase DB-01: Creacion del schema oficial del dominio.
-- Proyecto: sifen-async-bridge
-- Motor objetivo: PostgreSQL
--
-- Regla:
-- Las tablas propias del dominio deben crearse dentro del schema sifen.
-- No crear tablas propias del proyecto en public.

CREATE SCHEMA IF NOT EXISTS sifen;

COMMENT ON SCHEMA sifen IS
    'Schema oficial del dominio del proyecto sifen-async-bridge';