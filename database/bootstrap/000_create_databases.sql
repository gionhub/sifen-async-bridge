-- database/bootstrap/000_create_databases.sql
-- Proyecto: sifen-async-bridge
-- Fase: DB-00 - Preparación documental y estructura database/
-- Objetivo: crear las bases locales principal y de pruebas.
-- Ejecutar conectado a la base administrativa postgres.
-- No incluir contraseñas ni datos sensibles.

SELECT 'CREATE DATABASE "sifen-async-bridge"'
WHERE NOT EXISTS (
    SELECT FROM pg_database WHERE datname = 'sifen-async-bridge'
)\gexec

SELECT 'CREATE DATABASE "sifen-async-bridge-test"'
WHERE NOT EXISTS (
    SELECT FROM pg_database WHERE datname = 'sifen-async-bridge-test'
)\gexec

-- Verificación sugerida posterior:
-- SELECT datname
-- FROM pg_database
-- WHERE datname IN ('sifen-async-bridge', 'sifen-async-bridge-test')
-- ORDER BY datname;
