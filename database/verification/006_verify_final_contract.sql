-- database/verification/006_verify_final_contract.sql
-- Fase DB-06: Verificacion final del contrato PostgreSQL.
-- Proyecto: sifen-async-bridge
-- Motor objetivo: PostgreSQL 18.3
--
-- Reglas:
-- - Ejecutar solo en DEV o TEST.
-- - No ejecutar sobre datos productivos.
-- - No crear objetos permanentes.
-- - No crear migraciones estructurales.
-- - No modificar tablas, columnas, constraints, indices, funciones ni colas.
-- - No usar search_path; todos los objetos se referencian con schema calificado.
-- - No archivar, borrar, leer funcionalmente ni consumir mensajes de PGMQ.
--
-- Objetivo:
-- Validar que el contrato PostgreSQL final DB-00 a DB-05 se encuentra
-- disponible para consumo posterior desde backend Rust/SQLx.

\echo '=== DB-06: Verificacion final de schemas ==='

SELECT nspname AS schema_name
FROM pg_namespace
WHERE nspname IN ('sifen', 'pgmq')
ORDER BY nspname;

\echo '=== DB-06: Verificacion final de tablas de dominio ==='

SELECT table_schema, table_name
FROM information_schema.tables
WHERE table_schema = 'sifen'
  AND table_name IN ('facturas', 'factura_eventos')
ORDER BY table_schema, table_name;

\echo '=== DB-06: Verificacion final de constraints ==='

SELECT
    c.conname AS constraint_name,
    n.nspname AS schema_name,
    t.relname AS table_name,
    pg_get_constraintdef(c.oid) AS definition
FROM pg_constraint c
JOIN pg_class t
  ON t.oid = c.conrelid
JOIN pg_namespace n
  ON n.oid = t.relnamespace
WHERE n.nspname = 'sifen'
  AND t.relname IN ('facturas', 'factura_eventos')
ORDER BY t.relname, c.conname;

\echo '=== DB-06: Verificacion final de indices DB-04 ==='

SELECT
    schemaname,
    tablename,
    indexname,
    indexdef
FROM pg_indexes
WHERE schemaname = 'sifen'
  AND tablename IN ('facturas', 'factura_eventos')
ORDER BY tablename, indexname;

\echo '=== DB-06: Verificacion final de PGMQ y colas oficiales ==='

SELECT
    'pgmq.q_sifen_jobs' AS objeto,
    to_regclass('pgmq.q_sifen_jobs') IS NOT NULL AS existe
UNION ALL
SELECT
    'pgmq.q_sifen_dlq' AS objeto,
    to_regclass('pgmq.q_sifen_dlq') IS NOT NULL AS existe
ORDER BY objeto;

SELECT *
FROM pgmq.list_queues()
WHERE queue_name IN ('sifen_jobs', 'sifen_dlq')
ORDER BY queue_name;

\echo '=== DB-06: Verificacion de ausencia de objetos propios en public ==='

SELECT schemaname, tablename
FROM pg_tables
WHERE schemaname = 'public'
  AND tablename IN (
      'facturas',
      'factura_eventos',
      'q_sifen_jobs',
      'q_sifen_dlq',
      'sifen_jobs',
      'sifen_dlq'
  )
ORDER BY tablename;

\echo '=== DB-06: Puertas de validacion final del contrato ==='

DO $$
DECLARE
    v_missing TEXT;
BEGIN
    IF to_regnamespace('sifen') IS NULL THEN
        RAISE EXCEPTION 'DB-06 invalida: falta schema sifen.';
    END IF;

    IF to_regnamespace('pgmq') IS NULL THEN
        RAISE EXCEPTION 'DB-06 invalida: falta schema pgmq.';
    END IF;

    IF to_regclass('sifen.facturas') IS NULL THEN
        RAISE EXCEPTION 'DB-06 invalida: falta tabla sifen.facturas.';
    END IF;

    IF to_regclass('sifen.factura_eventos') IS NULL THEN
        RAISE EXCEPTION 'DB-06 invalida: falta tabla sifen.factura_eventos.';
    END IF;

    IF to_regclass('pgmq.q_sifen_jobs') IS NULL THEN
        RAISE EXCEPTION 'DB-06 invalida: falta cola pgmq.q_sifen_jobs.';
    END IF;

    IF to_regclass('pgmq.q_sifen_dlq') IS NULL THEN
        RAISE EXCEPTION 'DB-06 invalida: falta cola pgmq.q_sifen_dlq.';
    END IF;

    IF NOT EXISTS (
        SELECT 1
        FROM pg_proc p
        JOIN pg_namespace n
          ON n.oid = p.pronamespace
        WHERE n.nspname = 'pgmq'
          AND p.proname = 'list_queues'
    ) THEN
        RAISE EXCEPTION 'DB-06 invalida: falta funcion pgmq.list_queues.';
    END IF;

    IF NOT EXISTS (
        SELECT 1
        FROM pgmq.list_queues()
        WHERE queue_name = 'sifen_jobs'
    ) THEN
        RAISE EXCEPTION 'DB-06 invalida: pgmq.list_queues() no lista la cola sifen_jobs.';
    END IF;

    IF NOT EXISTS (
        SELECT 1
        FROM pgmq.list_queues()
        WHERE queue_name = 'sifen_dlq'
    ) THEN
        RAISE EXCEPTION 'DB-06 invalida: pgmq.list_queues() no lista la cola sifen_dlq.';
    END IF;

    IF EXISTS (
        SELECT 1
        FROM pg_tables
        WHERE schemaname = 'public'
          AND tablename IN (
              'facturas',
              'factura_eventos',
              'q_sifen_jobs',
              'q_sifen_dlq',
              'sifen_jobs',
              'sifen_dlq'
          )
    ) THEN
        RAISE EXCEPTION 'DB-06 invalida: existen objetos propios del contrato en public.';
    END IF;

    WITH expected_indexes(indexname) AS (
        VALUES
            ('idx_facturas_estado_created_at'),
            ('idx_facturas_fecha_emision'),
            ('idx_facturas_numero_factura'),
            ('idx_factura_eventos_id_factura_created_at'),
            ('idx_factura_eventos_trace_id_not_null'),
            ('idx_factura_eventos_proceso_origen_created_at'),
            ('idx_factura_eventos_estado_nuevo_created_at')
    )
    SELECT e.indexname
      INTO v_missing
    FROM expected_indexes e
    WHERE NOT EXISTS (
        SELECT 1
        FROM pg_indexes i
        WHERE i.schemaname = 'sifen'
          AND i.indexname = e.indexname
    )
    LIMIT 1;

    IF v_missing IS NOT NULL THEN
        RAISE EXCEPTION 'DB-06 invalida: falta indice esperado %.', v_missing;
    END IF;

    WITH expected_constraints(conname) AS (
        VALUES
            ('pk_facturas'),
            ('pk_factura_eventos'),
            ('fk_factura_eventos_facturas'),
            ('ck_facturas_estado_valido'),
            ('ck_facturas_monto_total_no_negativo'),
            ('ck_facturas_intentos_envio_no_negativo'),
            ('ck_factura_eventos_estado_anterior_valido'),
            ('ck_factura_eventos_estado_nuevo_valido'),
            ('ck_factura_eventos_proceso_origen_valido'),
            ('ck_factura_eventos_intento_no_negativo'),
            ('ck_factura_eventos_descripcion_no_vacia')
    )
    SELECT e.conname
      INTO v_missing
    FROM expected_constraints e
    WHERE NOT EXISTS (
        SELECT 1
        FROM pg_constraint c
        JOIN pg_class t
          ON t.oid = c.conrelid
        JOIN pg_namespace n
          ON n.oid = t.relnamespace
        WHERE n.nspname = 'sifen'
          AND c.conname = e.conname
    )
    LIMIT 1;

    IF v_missing IS NOT NULL THEN
        RAISE EXCEPTION 'DB-06 invalida: falta constraint esperada %.', v_missing;
    END IF;

    RAISE NOTICE 'DB-06 OK: contrato PostgreSQL final validado correctamente.';
END
$$;