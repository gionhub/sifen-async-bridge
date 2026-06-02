-- database/verification/003_verify_pgmq_queues.sql
-- Fase DB-03: Verificacion de PGMQ SQL-only y colas oficiales.
-- Proyecto: sifen-async-bridge
-- Motor objetivo: PostgreSQL 18
--
-- Objetivo:
-- Verificar que PGMQ se encuentra instalado en modo SQL-only dentro de la base,
-- que las funciones minimas necesarias existen y que las colas oficiales del
-- contrato fueron creadas correctamente.
--
-- Colas oficiales:
-- - sifen_jobs
-- - sifen_dlq

\echo '=== DB-03: Verificacion de schema PGMQ ==='

SELECT nspname AS schema_name
FROM pg_namespace
WHERE nspname = 'pgmq';

\echo '=== DB-03: Verificacion de funciones principales PGMQ ==='

SELECT p.proname,
       pg_get_function_arguments(p.oid) AS argumentos
FROM pg_proc p
JOIN pg_namespace n ON n.oid = p.pronamespace
WHERE n.nspname = 'pgmq'
  AND (
      (p.proname = 'create' AND pg_get_function_arguments(p.oid) = 'queue_name text')
      OR p.proname IN (
          'send',
          'read',
          'archive',
          'delete',
          'pop',
          'metrics',
          'list_queues'
      )
  )
ORDER BY p.proname, argumentos;

\echo '=== DB-03: Total de funciones PGMQ instaladas ==='

SELECT COUNT(*) AS total_funciones_pgmq
FROM pg_proc p
JOIN pg_namespace n ON n.oid = p.pronamespace
WHERE n.nspname = 'pgmq';

\echo '=== DB-03: Verificacion de tablas de colas oficiales ==='

SELECT schemaname,
       tablename
FROM pg_tables
WHERE schemaname = 'pgmq'
  AND tablename IN ('q_sifen_jobs', 'q_sifen_dlq')
ORDER BY tablename;

\echo '=== DB-03: Verificacion por to_regclass de colas oficiales ==='

SELECT 'pgmq.q_sifen_jobs' AS objeto,
       to_regclass('pgmq.q_sifen_jobs') IS NOT NULL AS existe
UNION ALL
SELECT 'pgmq.q_sifen_dlq' AS objeto,
       to_regclass('pgmq.q_sifen_dlq') IS NOT NULL AS existe
ORDER BY objeto;

\echo '=== DB-03: Verificacion con pgmq.list_queues() ==='

SELECT *
FROM pgmq.list_queues()
WHERE queue_name IN ('sifen_jobs', 'sifen_dlq')
ORDER BY queue_name;

\echo '=== DB-03: Verificacion de ausencia de colas oficiales en public ==='

SELECT schemaname,
       tablename
FROM pg_tables
WHERE schemaname = 'public'
  AND tablename IN ('q_sifen_jobs', 'q_sifen_dlq', 'sifen_jobs', 'sifen_dlq')
ORDER BY tablename;
