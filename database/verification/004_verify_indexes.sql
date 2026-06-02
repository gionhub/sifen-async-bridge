-- database/verification/004_verify_indexes.sql
-- Fase DB-04: Verificacion de indices tecnicos y de consulta.
-- Proyecto: sifen-async-bridge
--
-- Nota:
-- No se define search_path porque todos los objetos se referencian
-- con nombre calificado por schema o se consultan desde catalogos.

\echo '=== DB-04: Verificacion de indices esperados ==='

WITH expected_indexes(index_name) AS (
    VALUES
        ('idx_facturas_estado_created_at'),
        ('idx_facturas_fecha_emision'),
        ('idx_facturas_numero_factura'),
        ('idx_factura_eventos_id_factura_created_at'),
        ('idx_factura_eventos_trace_id_not_null'),
        ('idx_factura_eventos_proceso_origen_created_at'),
        ('idx_factura_eventos_estado_nuevo_created_at')
)
SELECT
    e.index_name,
    CASE
        WHEN i.indexname IS NOT NULL THEN 'OK'
        ELSE 'FALTA'
    END AS estado,
    i.schemaname,
    i.tablename,
    i.indexdef
FROM expected_indexes e
LEFT JOIN pg_indexes i
       ON i.indexname = e.index_name
      AND i.schemaname = 'sifen'
ORDER BY e.index_name;

\echo '=== DB-04: Conteo de indices esperados encontrados ==='

WITH expected_indexes(index_name) AS (
    VALUES
        ('idx_facturas_estado_created_at'),
        ('idx_facturas_fecha_emision'),
        ('idx_facturas_numero_factura'),
        ('idx_factura_eventos_id_factura_created_at'),
        ('idx_factura_eventos_trace_id_not_null'),
        ('idx_factura_eventos_proceso_origen_created_at'),
        ('idx_factura_eventos_estado_nuevo_created_at')
)
SELECT
    COUNT(i.indexname) AS indices_encontrados,
    7 AS indices_esperados
FROM expected_indexes e
LEFT JOIN pg_indexes i
       ON i.indexname = e.index_name
      AND i.schemaname = 'sifen';

\echo '=== DB-04: Puerta de validacion - falla si falta algun indice esperado ==='

DO $$
BEGIN
    IF EXISTS (
        WITH expected_indexes(index_name) AS (
            VALUES
                ('idx_facturas_estado_created_at'),
                ('idx_facturas_fecha_emision'),
                ('idx_facturas_numero_factura'),
                ('idx_factura_eventos_id_factura_created_at'),
                ('idx_factura_eventos_trace_id_not_null'),
                ('idx_factura_eventos_proceso_origen_created_at'),
                ('idx_factura_eventos_estado_nuevo_created_at')
        )
        SELECT 1
        FROM expected_indexes e
        LEFT JOIN pg_indexes i
               ON i.indexname = e.index_name
              AND i.schemaname = 'sifen'
        WHERE i.indexname IS NULL
    ) THEN
        RAISE EXCEPTION 'DB-04 incompleta: faltan indices esperados.';
    END IF;
END
$$;

\echo '=== DB-04: Verificacion de indices DB-04 fuera de sifen ==='

SELECT
    schemaname,
    tablename,
    indexname
FROM pg_indexes
WHERE indexname IN (
    'idx_facturas_estado_created_at',
    'idx_facturas_fecha_emision',
    'idx_facturas_numero_factura',
    'idx_factura_eventos_id_factura_created_at',
    'idx_factura_eventos_trace_id_not_null',
    'idx_factura_eventos_proceso_origen_created_at',
    'idx_factura_eventos_estado_nuevo_created_at'
)
AND schemaname <> 'sifen'
ORDER BY schemaname, tablename, indexname;

\echo '=== DB-04: Puerta de validacion - falla si hay indices DB-04 fuera de sifen ==='

DO $$
BEGIN
    IF EXISTS (
        SELECT 1
        FROM pg_indexes
        WHERE indexname IN (
            'idx_facturas_estado_created_at',
            'idx_facturas_fecha_emision',
            'idx_facturas_numero_factura',
            'idx_factura_eventos_id_factura_created_at',
            'idx_factura_eventos_trace_id_not_null',
            'idx_factura_eventos_proceso_origen_created_at',
            'idx_factura_eventos_estado_nuevo_created_at'
        )
        AND schemaname <> 'sifen'
    ) THEN
        RAISE EXCEPTION 'DB-04 invalida: existen indices esperados fuera del schema sifen.';
    END IF;
END
$$;