-- database/verification/005_verify_transactional_enqueue.sql
-- Fase DB-05: Verificacion transaccional insert + evento + enqueue.
-- Proyecto: sifen-async-bridge
-- Motor objetivo: PostgreSQL 18
--
-- Reglas:
-- - Ejecutar solo en DEV o TEST.
-- - No ejecutar sobre datos productivos.
-- - No crear objetos permanentes.
-- - No crear migraciones estructurales.
-- - No modificar tablas, columnas, constraints, indices ni funciones.
-- - No usar search_path; todos los objetos se referencian con schema calificado.
-- - No archivar, borrar ni consumir definitivamente mensajes de PGMQ.
--
-- Objetivo:
-- Validar que la recepcion inicial de factura puede ejecutarse como una
-- operacion atomica: insert factura + evento inicial + enqueue en sifen_jobs.

\echo '=== DB-05: Verificacion transaccional exitosa insert + evento + enqueue ==='

BEGIN;

DO $$
DECLARE
    v_id_factura BIGINT;
    v_id_evento BIGINT;
    v_msg_id BIGINT;
    v_trace_id UUID := '00000000-0000-5000-8000-000000000005'::uuid;
    v_numero_factura VARCHAR := 'DB05-' || to_char(clock_timestamp(), 'HH24MISSMS');
    v_payload JSONB;
BEGIN
    INSERT INTO sifen.facturas (
        numero_factura,
        ruc_emisor,
        ruc_receptor,
        fecha_emision,
        monto_total,
        estado
    )
    VALUES (
        v_numero_factura,
        '80000000-1',
        '90000000-2',
        now(),
        1500.75,
        'Recibida'
    )
    RETURNING id_factura INTO v_id_factura;

    INSERT INTO sifen.factura_eventos (
        id_factura,
        estado_anterior,
        estado_nuevo,
        proceso_origen,
        descripcion,
        intento,
        error_codigo,
        error_detalle,
        trace_id
    )
    VALUES (
        v_id_factura,
        NULL,
        'Recibida',
        'api_recepcion',
        'Factura recibida y encolada en validacion transaccional DB-05.',
        0,
        NULL,
        NULL,
        v_trace_id
    )
    RETURNING id_factura_evento INTO v_id_evento;

    v_payload := jsonb_build_object(
        'facturaId', v_id_factura,
        'traceId', v_trace_id::TEXT,
        'attempt', 0,
        'createdAt', to_char((now() AT TIME ZONE 'UTC'), 'YYYY-MM-DD"T"HH24:MI:SS"Z"')
    );

    SELECT pgmq.send('sifen_jobs', v_payload)
      INTO v_msg_id;

    IF NOT EXISTS (
        SELECT 1
        FROM sifen.facturas f
        WHERE f.id_factura = v_id_factura
          AND f.estado = 'Recibida'
    ) THEN
        RAISE EXCEPTION 'DB-05 invalida: no se encontro la factura insertada.';
    END IF;

    IF NOT EXISTS (
        SELECT 1
        FROM sifen.factura_eventos fe
        WHERE fe.id_factura_evento = v_id_evento
          AND fe.id_factura = v_id_factura
          AND fe.estado_nuevo = 'Recibida'
          AND fe.proceso_origen = 'api_recepcion'
          AND fe.trace_id = v_trace_id
    ) THEN
        RAISE EXCEPTION 'DB-05 invalida: no se encontro el evento inicial asociado.';
    END IF;

    IF NOT EXISTS (
        SELECT 1
        FROM pgmq.q_sifen_jobs q
        WHERE q.msg_id = v_msg_id
          AND q.message ->> 'facturaId' = v_id_factura::TEXT
          AND q.message ->> 'traceId' = v_trace_id::TEXT
          AND q.message ->> 'attempt' = '0'
    ) THEN
        RAISE EXCEPTION 'DB-05 invalida: no se encontro el job encolado en sifen_jobs.';
    END IF;

    RAISE NOTICE 'DB-05 OK: factura=%, evento=%, msg_id=%, trace_id=%, numero_factura=%',
        v_id_factura,
        v_id_evento,
        v_msg_id,
        v_trace_id,
        v_numero_factura;
END
$$;

COMMIT;

\echo '=== DB-05: Evidencia de factura, evento y job encolado ==='

WITH latest_db05 AS (
    SELECT
        f.id_factura,
        f.numero_factura,
        f.estado,
        fe.id_factura_evento,
        fe.estado_nuevo,
        fe.proceso_origen,
        fe.trace_id
    FROM sifen.facturas f
    INNER JOIN sifen.factura_eventos fe
            ON fe.id_factura = f.id_factura
    WHERE fe.trace_id = '00000000-0000-5000-8000-000000000005'::uuid
    ORDER BY f.id_factura DESC
    LIMIT 1
)
SELECT
    l.id_factura,
    l.numero_factura,
    l.estado,
    l.id_factura_evento,
    l.estado_nuevo,
    l.proceso_origen,
    l.trace_id,
    q.msg_id,
    q.message AS payload_encolado
FROM latest_db05 l
LEFT JOIN pgmq.q_sifen_jobs q
       ON q.message ->> 'facturaId' = l.id_factura::TEXT
      AND q.message ->> 'traceId' = l.trace_id::TEXT
ORDER BY q.msg_id DESC
LIMIT 1;

\echo '=== DB-05: Puerta de validacion - falla si no existe factura + evento + job ==='

DO $$
BEGIN
    IF NOT EXISTS (
        WITH latest_db05 AS (
            SELECT
                f.id_factura,
                fe.trace_id
            FROM sifen.facturas f
            INNER JOIN sifen.factura_eventos fe
                    ON fe.id_factura = f.id_factura
            WHERE f.estado = 'Recibida'
              AND fe.estado_nuevo = 'Recibida'
              AND fe.proceso_origen = 'api_recepcion'
              AND fe.trace_id = '00000000-0000-5000-8000-000000000005'::uuid
            ORDER BY f.id_factura DESC
            LIMIT 1
        )
        SELECT 1
        FROM latest_db05 l
        INNER JOIN pgmq.q_sifen_jobs q
                ON q.message ->> 'facturaId' = l.id_factura::TEXT
               AND q.message ->> 'traceId' = l.trace_id::TEXT
               AND q.message ->> 'attempt' = '0'
    ) THEN
        RAISE EXCEPTION 'DB-05 incompleta: no se valido la relacion factura + evento + job.';
    END IF;
END
$$;

\echo '=== DB-05: Prueba controlada de rollback por fallo simulado ==='

DO $$
DECLARE
    v_fail_id_factura BIGINT;
    v_fail_id_evento BIGINT;
    v_fail_msg_id BIGINT;
    v_fail_trace_id UUID := '00000000-0000-5000-8000-000000000105'::uuid;
    v_fail_numero_factura VARCHAR := 'DB05F-' || to_char(clock_timestamp(), 'HH24MISSMS');
    v_fail_payload JSONB;
BEGIN
    BEGIN
        INSERT INTO sifen.facturas (
            numero_factura,
            ruc_emisor,
            ruc_receptor,
            fecha_emision,
            monto_total,
            estado
        )
        VALUES (
            v_fail_numero_factura,
            '80000000-1',
            '90000000-2',
            now(),
            99.99,
            'Recibida'
        )
        RETURNING id_factura INTO v_fail_id_factura;

        INSERT INTO sifen.factura_eventos (
            id_factura,
            estado_anterior,
            estado_nuevo,
            proceso_origen,
            descripcion,
            intento,
            error_codigo,
            error_detalle,
            trace_id
        )
        VALUES (
            v_fail_id_factura,
            NULL,
            'Recibida',
            'api_recepcion',
            'Factura de prueba para validar rollback transaccional DB-05.',
            0,
            NULL,
            NULL,
            v_fail_trace_id
        )
        RETURNING id_factura_evento INTO v_fail_id_evento;

        v_fail_payload := jsonb_build_object(
            'facturaId', v_fail_id_factura,
            'traceId', v_fail_trace_id::TEXT,
            'attempt', 0,
            'createdAt', to_char((now() AT TIME ZONE 'UTC'), 'YYYY-MM-DD"T"HH24:MI:SS"Z"'),
            'rollbackTest', true
        );

        SELECT pgmq.send('sifen_jobs', v_fail_payload)
          INTO v_fail_msg_id;

        RAISE EXCEPTION 'DB05_FALLO_SIMULADO_ROLLBACK'
            USING ERRCODE = 'P0001';

    EXCEPTION
        WHEN raise_exception THEN
            IF EXISTS (
                SELECT 1
                FROM sifen.facturas f
                WHERE f.numero_factura = v_fail_numero_factura
            ) THEN
                RAISE EXCEPTION 'DB-05 rollback invalido: la factura simulada con fallo quedo persistida.';
            END IF;

            IF EXISTS (
                SELECT 1
                FROM sifen.factura_eventos fe
                WHERE fe.trace_id = v_fail_trace_id
            ) THEN
                RAISE EXCEPTION 'DB-05 rollback invalido: el evento simulado con fallo quedo persistido.';
            END IF;

            IF EXISTS (
                SELECT 1
                FROM pgmq.q_sifen_jobs q
                WHERE q.message ->> 'traceId' = v_fail_trace_id::TEXT
            ) THEN
                RAISE EXCEPTION 'DB-05 rollback invalido: el job simulado con fallo quedo encolado.';
            END IF;

            RAISE NOTICE 'DB-05 OK: rollback controlado validado; no quedaron residuos para trace_id=%',
                v_fail_trace_id;
    END;
END
$$;

\echo '=== DB-05: Verificacion final de no residuos del rollback controlado ==='

SELECT
    'facturas_rollback_residuales' AS verificacion,
    COUNT(*) AS total
FROM sifen.facturas
WHERE numero_factura LIKE 'DB05F-%'
UNION ALL
SELECT
    'eventos_rollback_residuales' AS verificacion,
    COUNT(*) AS total
FROM sifen.factura_eventos
WHERE trace_id = '00000000-0000-5000-8000-000000000105'::uuid
UNION ALL
SELECT
    'jobs_rollback_residuales' AS verificacion,
    COUNT(*) AS total
FROM pgmq.q_sifen_jobs
WHERE message ->> 'traceId' = '00000000-0000-5000-8000-000000000105';