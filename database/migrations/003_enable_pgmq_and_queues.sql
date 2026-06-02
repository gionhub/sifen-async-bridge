-- database/migrations/003_enable_pgmq_and_queues.sql
-- Fase DB-03: Habilitacion de colas oficiales PGMQ.
-- Proyecto: sifen-async-bridge
-- Motor objetivo: PostgreSQL 18
--
-- Nota tecnica:
-- En el entorno local DEV/TEST, PGMQ fue instalado en modo SQL-only
-- ejecutando el script externo:
--
-- C:\Proyectos\externos\pgmq\pgmq-extension\sql\pgmq.sql
--
-- Por esta razon, esta migracion no ejecuta CREATE EXTENSION pgmq.
-- La migracion valida que el schema pgmq y la funcion pgmq.create(text)
-- existan antes de crear las colas oficiales del contrato.
--
-- Colas oficiales:
-- - sifen_jobs
-- - sifen_dlq

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_namespace
        WHERE nspname = 'pgmq'
    ) THEN
        RAISE EXCEPTION
            'El schema pgmq no existe. Instale PGMQ en modo SQL-only antes de ejecutar DB-03.';
    END IF;

    IF NOT EXISTS (
        SELECT 1
        FROM pg_proc p
        JOIN pg_namespace n ON n.oid = p.pronamespace
        WHERE n.nspname = 'pgmq'
          AND p.proname = 'create'
          AND pg_get_function_arguments(p.oid) = 'queue_name text'
    ) THEN
        RAISE EXCEPTION
            'La funcion pgmq.create(queue_name text) no existe. Verifique la instalacion SQL-only de PGMQ.';
    END IF;

    IF to_regclass('pgmq.q_sifen_jobs') IS NULL THEN
        PERFORM pgmq.create('sifen_jobs');
    END IF;

    IF to_regclass('pgmq.q_sifen_dlq') IS NULL THEN
        PERFORM pgmq.create('sifen_dlq');
    END IF;
END
$$;