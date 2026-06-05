use std::{env, fs};

use chrono::Utc;
use rust_decimal::Decimal;
use sifen_async_bridge::{
    app::AppState,
    config::AppConfig,
    infrastructure::{db::pool::create_pg_pool, queue::pgmq_queue::FacturaJobPayload},
    worker::sifen_worker::{ProcessOnceResult, SifenWorker},
};
use uuid::Uuid;

#[test]
fn process_once_result_processed_conserva_factura_y_mensaje() {
    let result = ProcessOnceResult::Processed {
        factura_id: 1001,
        msg_id: 55,
    };

    assert_eq!(
        result,
        ProcessOnceResult::Processed {
            factura_id: 1001,
            msg_id: 55
        }
    );
}

#[test]
fn process_once_result_no_message_es_comparable() {
    let result = ProcessOnceResult::NoMessage;

    assert_eq!(result, ProcessOnceResult::NoMessage);
}

#[test]
fn process_once_result_skipped_permite_factura_opcional() {
    let result = ProcessOnceResult::Skipped {
        factura_id: Some(1001),
        msg_id: 55,
        reason: "Factura ya firmada; mensaje descartado de forma controlada.".to_string(),
    };

    assert_eq!(
        result,
        ProcessOnceResult::Skipped {
            factura_id: Some(1001),
            msg_id: 55,
            reason: "Factura ya firmada; mensaje descartado de forma controlada.".to_string(),
        }
    );
}

#[tokio::test]
async fn process_once_mensaje_valido_genera_xml_firma_envia_y_aprueba() {
    if env::var("RUN_DB_TESTS").ok().as_deref() != Some("1") {
        eprintln!(
            "Test omitido: configure RUN_DB_TESTS=1 y TEST_DATABASE_URL para ejecutar contra PostgreSQL TEST."
        );
        return;
    }

    if env::var("SIFEN_SIMULATOR_TEST_MODE").ok().as_deref() != Some("success") {
        eprintln!(
            "Test omitido: configure SIFEN_SIMULATOR_TEST_MODE=success para validar aprobacion."
        );
        return;
    }

    let database_url = env::var("TEST_DATABASE_URL")
        .or_else(|_| env::var("DATABASE_URL"))
        .expect("TEST_DATABASE_URL o DATABASE_URL debe estar configurada para pruebas DB.");

    assert!(
        database_url.contains("sifen-async-bridge-test"),
        "Este test debe ejecutarse unicamente contra la base TEST."
    );

    fs::create_dir_all("certs").expect("directorio certs debe poder crearse");
    fs::write(
        "certs/certificado_prueba.p12",
        "certificado local simulado no productivo para test Backend-07",
    )
    .expect("certificado simulado local debe poder crearse");

    let config = AppConfig::for_tests(database_url);
    let pool = create_pg_pool(&config)
        .await
        .expect("pool PostgreSQL TEST debe crearse");

    let pending_jobs: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM pgmq.q_sifen_jobs
        "#,
    )
    .fetch_one(&pool)
    .await
    .expect("conteo de cola debe ejecutarse");

    assert_eq!(
        pending_jobs, 0,
        "La cola sifen_jobs debe estar vacia antes de esta prueba para evitar consumir mensajes ajenos."
    );

    let state = AppState::new(pool.clone(), config);
    let trace_id = Uuid::new_v4();
    let numero_factura = format!("B06-W-{}", &Uuid::new_v4().simple().to_string()[..12]);

    let mut tx = pool.begin().await.expect("transaccion TEST debe iniciar");

    let id_factura: i64 = sqlx::query_scalar(
        r#"
        INSERT INTO sifen.facturas (
            numero_factura,
            ruc_emisor,
            ruc_receptor,
            fecha_emision,
            monto_total,
            estado,
            intentos_envio
        )
        VALUES ($1, $2, $3, $4, $5, 'Recibida', 0)
        RETURNING id_factura
        "#,
    )
    .bind(&numero_factura)
    .bind("80000000-1")
    .bind("90000000-2")
    .bind(Utc::now())
    .bind(Decimal::new(150075, 2))
    .fetch_one(&mut *tx)
    .await
    .expect("factura de prueba debe insertarse");

    sqlx::query(
        r#"
        INSERT INTO sifen.factura_eventos (
            id_factura,
            estado_anterior,
            estado_nuevo,
            proceso_origen,
            descripcion,
            intento,
            trace_id
        )
        VALUES (
            $1,
            NULL,
            'Recibida',
            'api_recepcion',
            'Factura de prueba recibida para validacion automatizada del worker Backend-07.',
            0,
            $2
        )
        "#,
    )
    .bind(id_factura)
    .bind(trace_id)
    .execute(&mut *tx)
    .await
    .expect("evento inicial de prueba debe insertarse");

    let payload = FacturaJobPayload::new(id_factura, trace_id);
    let msg_id = state
        .queue
        .send_in_tx(&mut tx, &payload)
        .await
        .expect("job de prueba debe encolarse");

    tx.commit()
        .await
        .expect("transaccion de preparacion debe confirmar");

    let worker = SifenWorker::new(state.clone());

    let result = worker
        .process_once()
        .await
        .expect("process_once debe procesar mensaje valido");

    assert_eq!(
        result,
        ProcessOnceResult::Processed {
            factura_id: id_factura,
            msg_id,
        }
    );

    let factura_final = sqlx::query_as::<_, (String, Option<String>, Option<String>)>(
        r#"
        SELECT
            estado,
            xml_generado,
            xml_firmado
        FROM sifen.facturas
        WHERE id_factura = $1
        "#,
    )
    .bind(id_factura)
    .fetch_one(&pool)
    .await
    .expect("factura final debe consultarse");

    assert_eq!(factura_final.0, "Aprobada");

    let xml_generado = factura_final
        .1
        .expect("xml_generado debe quedar persistido");
    let xml_firmado = factura_final.2.expect("xml_firmado debe quedar persistido");

    assert!(xml_generado.contains("<FacturaElectronicaSimulada>"));
    assert!(xml_generado.contains(&numero_factura));
    assert!(xml_generado.contains("<RucEmisor>80000000-1</RucEmisor>"));
    assert!(xml_generado.contains("<RucReceptor>90000000-2</RucReceptor>"));

    assert!(xml_firmado.contains("<FacturaElectronicaSimulada>"));
    assert!(xml_firmado.contains("FirmaDigitalSimulada"));
    assert!(xml_firmado.contains("XAdES-BES-SIMULADA"));
    assert!(xml_firmado.contains("DigestValue"));

    let worker_event = sqlx::query_as::<_, (String, String, String, Option<i32>, Option<Uuid>)>(
        r#"
        SELECT
            estado_anterior,
            estado_nuevo,
            proceso_origen,
            intento,
            trace_id
        FROM sifen.factura_eventos
        WHERE id_factura = $1
          AND proceso_origen = 'worker_pgmq'
        ORDER BY created_at DESC
        LIMIT 1
        "#,
    )
    .bind(id_factura)
    .fetch_one(&pool)
    .await
    .expect("evento worker_pgmq debe existir");

    assert_eq!(worker_event.0, "Recibida");
    assert_eq!(worker_event.1, "EnProcesoFirma");
    assert_eq!(worker_event.2, "worker_pgmq");
    assert_eq!(worker_event.3, Some(0));
    assert_eq!(worker_event.4, Some(trace_id));

    let firma_event = sqlx::query_as::<_, (String, String, String, Option<i32>, Option<Uuid>)>(
        r#"
        SELECT
            estado_anterior,
            estado_nuevo,
            proceso_origen,
            intento,
            trace_id
        FROM sifen.factura_eventos
        WHERE id_factura = $1
          AND proceso_origen = 'firma_digital_simulada'
        ORDER BY created_at DESC
        LIMIT 1
        "#,
    )
    .bind(id_factura)
    .fetch_one(&pool)
    .await
    .expect("evento firma_digital_simulada debe existir");

    assert_eq!(firma_event.0, "EnProcesoFirma");
    assert_eq!(firma_event.1, "Firmada");
    assert_eq!(firma_event.2, "firma_digital_simulada");
    assert_eq!(firma_event.3, Some(0));
    assert_eq!(firma_event.4, Some(trace_id));

    let envio_event = sqlx::query_as::<_, (String, String, String, Option<i32>, Option<Uuid>)>(
        r#"
        SELECT
            estado_anterior,
            estado_nuevo,
            proceso_origen,
            intento,
            trace_id
        FROM sifen.factura_eventos
        WHERE id_factura = $1
          AND proceso_origen = 'envio_simulador_set'
        ORDER BY created_at DESC
        LIMIT 1
        "#,
    )
    .bind(id_factura)
    .fetch_one(&pool)
    .await
    .expect("evento envio_simulador_set debe existir");

    assert_eq!(envio_event.0, "Firmada");
    assert_eq!(envio_event.1, "EnviadaSET");
    assert_eq!(envio_event.2, "envio_simulador_set");
    assert_eq!(envio_event.3, Some(0));
    assert_eq!(envio_event.4, Some(trace_id));

    let aprobacion_event =
        sqlx::query_as::<_, (String, String, String, Option<i32>, Option<Uuid>)>(
            r#"
            SELECT
                estado_anterior,
                estado_nuevo,
                proceso_origen,
                intento,
                trace_id
            FROM sifen.factura_eventos
            WHERE id_factura = $1
              AND proceso_origen = 'simulador_set_respuesta_200'
            ORDER BY created_at DESC
            LIMIT 1
            "#,
        )
        .bind(id_factura)
        .fetch_one(&pool)
        .await
        .expect("evento simulador_set_respuesta_200 debe existir");

    assert_eq!(aprobacion_event.0, "EnviadaSET");
    assert_eq!(aprobacion_event.1, "Aprobada");
    assert_eq!(aprobacion_event.2, "simulador_set_respuesta_200");
    assert_eq!(aprobacion_event.3, Some(0));
    assert_eq!(aprobacion_event.4, Some(trace_id));

    let remaining_job_count: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM pgmq.q_sifen_jobs
        WHERE message->>'facturaId' = $1
        "#,
    )
    .bind(id_factura.to_string())
    .fetch_one(&pool)
    .await
    .expect("conteo de mensaje procesado debe ejecutarse");

    assert_eq!(
        remaining_job_count, 0,
        "El mensaje procesado debe borrarse de sifen_jobs."
    );
}

#[tokio::test]
async fn process_once_mensaje_valido_genera_xml_firma_envia_y_rechaza_sin_dlq() {
    if env::var("RUN_DB_TESTS").ok().as_deref() != Some("1") {
        eprintln!(
            "Test omitido: configure RUN_DB_TESTS=1 y TEST_DATABASE_URL para ejecutar contra PostgreSQL TEST."
        );
        return;
    }

    if env::var("SIFEN_SIMULATOR_TEST_MODE").ok().as_deref() != Some("reject") {
        eprintln!(
            "Test omitido: configure SIFEN_SIMULATOR_TEST_MODE=reject para validar rechazo funcional."
        );
        return;
    }

    let database_url = env::var("TEST_DATABASE_URL")
        .or_else(|_| env::var("DATABASE_URL"))
        .expect("TEST_DATABASE_URL o DATABASE_URL debe estar configurada para pruebas DB.");

    assert!(
        database_url.contains("sifen-async-bridge-test"),
        "Este test debe ejecutarse unicamente contra la base TEST."
    );

    fs::create_dir_all("certs").expect("directorio certs debe poder crearse");
    fs::write(
        "certs/certificado_prueba.p12",
        "certificado local simulado no productivo para test Backend-07",
    )
    .expect("certificado simulado local debe poder crearse");

    let config = AppConfig::for_tests(database_url);
    let pool = create_pg_pool(&config)
        .await
        .expect("pool PostgreSQL TEST debe crearse");

    let pending_jobs: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM pgmq.q_sifen_jobs
        "#,
    )
    .fetch_one(&pool)
    .await
    .expect("conteo de cola principal debe ejecutarse");

    assert_eq!(
        pending_jobs, 0,
        "La cola sifen_jobs debe estar vacia antes de esta prueba para evitar consumir mensajes ajenos."
    );

    let pending_dlq: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM pgmq.q_sifen_dlq
        "#,
    )
    .fetch_one(&pool)
    .await
    .expect("conteo de DLQ debe ejecutarse");

    assert_eq!(
        pending_dlq, 0,
        "La cola sifen_dlq debe estar vacia antes de esta prueba para comprobar que reject no envia a DLQ."
    );

    let state = AppState::new(pool.clone(), config);
    let trace_id = Uuid::new_v4();
    let numero_factura = format!("B07-R-{}", &Uuid::new_v4().simple().to_string()[..12]);

    let mut tx = pool.begin().await.expect("transaccion TEST debe iniciar");

    let id_factura: i64 = sqlx::query_scalar(
        r#"
        INSERT INTO sifen.facturas (
            numero_factura,
            ruc_emisor,
            ruc_receptor,
            fecha_emision,
            monto_total,
            estado,
            intentos_envio
        )
        VALUES ($1, $2, $3, $4, $5, 'Recibida', 0)
        RETURNING id_factura
        "#,
    )
    .bind(&numero_factura)
    .bind("80000000-1")
    .bind("90000000-2")
    .bind(Utc::now())
    .bind(Decimal::new(150075, 2))
    .fetch_one(&mut *tx)
    .await
    .expect("factura de prueba debe insertarse");

    sqlx::query(
        r#"
        INSERT INTO sifen.factura_eventos (
            id_factura,
            estado_anterior,
            estado_nuevo,
            proceso_origen,
            descripcion,
            intento,
            trace_id
        )
        VALUES (
            $1,
            NULL,
            'Recibida',
            'api_recepcion',
            'Factura de prueba recibida para validacion automatizada del rechazo funcional Backend-07.',
            0,
            $2
        )
        "#,
    )
    .bind(id_factura)
    .bind(trace_id)
    .execute(&mut *tx)
    .await
    .expect("evento inicial de prueba debe insertarse");

    let payload = FacturaJobPayload::new(id_factura, trace_id);
    let msg_id = state
        .queue
        .send_in_tx(&mut tx, &payload)
        .await
        .expect("job de prueba debe encolarse");

    tx.commit()
        .await
        .expect("transaccion de preparacion debe confirmar");

    let worker = SifenWorker::new(state.clone());

    let result = worker
        .process_once()
        .await
        .expect("process_once debe procesar mensaje valido y rechazar funcionalmente");

    assert_eq!(
        result,
        ProcessOnceResult::Processed {
            factura_id: id_factura,
            msg_id,
        }
    );

    let factura_final =
        sqlx::query_as::<_, (String, Option<String>, Option<String>, i32, Option<String>)>(
            r#"
            SELECT
                estado,
                xml_generado,
                xml_firmado,
                intentos_envio,
                ultimo_error
            FROM sifen.facturas
            WHERE id_factura = $1
            "#,
        )
        .bind(id_factura)
        .fetch_one(&pool)
        .await
        .expect("factura final debe consultarse");

    assert_eq!(factura_final.0, "Rechazada");
    assert_eq!(factura_final.3, 0);
    assert_eq!(
        factura_final.4.as_deref(),
        Some("simulator_functional_rejection")
    );

    let xml_generado = factura_final
        .1
        .expect("xml_generado debe quedar persistido");
    let xml_firmado = factura_final.2.expect("xml_firmado debe quedar persistido");

    assert!(xml_generado.contains("<FacturaElectronicaSimulada>"));
    assert!(xml_generado.contains(&numero_factura));
    assert!(xml_firmado.contains("FirmaDigitalSimulada"));
    assert!(xml_firmado.contains("XAdES-BES-SIMULADA"));

    let envio_event = sqlx::query_as::<_, (String, String, String, Option<i32>, Option<Uuid>)>(
        r#"
        SELECT
            estado_anterior,
            estado_nuevo,
            proceso_origen,
            intento,
            trace_id
        FROM sifen.factura_eventos
        WHERE id_factura = $1
          AND proceso_origen = 'envio_simulador_set'
        ORDER BY created_at DESC
        LIMIT 1
        "#,
    )
    .bind(id_factura)
    .fetch_one(&pool)
    .await
    .expect("evento envio_simulador_set debe existir");

    assert_eq!(envio_event.0, "Firmada");
    assert_eq!(envio_event.1, "EnviadaSET");
    assert_eq!(envio_event.2, "envio_simulador_set");
    assert_eq!(envio_event.3, Some(0));
    assert_eq!(envio_event.4, Some(trace_id));

    let rechazo_event = sqlx::query_as::<
        _,
        (
            String,
            String,
            String,
            Option<i32>,
            Option<String>,
            Option<String>,
            Option<Uuid>,
        ),
    >(
        r#"
            SELECT
                estado_anterior,
                estado_nuevo,
                proceso_origen,
                intento,
                error_codigo,
                error_detalle,
                trace_id
            FROM sifen.factura_eventos
            WHERE id_factura = $1
              AND proceso_origen = 'simulador_set_rechazo_funcional'
            ORDER BY created_at DESC
            LIMIT 1
            "#,
    )
    .bind(id_factura)
    .fetch_one(&pool)
    .await
    .expect("evento simulador_set_rechazo_funcional debe existir");

    assert_eq!(rechazo_event.0, "EnviadaSET");
    assert_eq!(rechazo_event.1, "Rechazada");
    assert_eq!(rechazo_event.2, "simulador_set_rechazo_funcional");
    assert_eq!(rechazo_event.3, Some(0));
    assert_eq!(rechazo_event.4.as_deref(), Some("HTTP_422"));
    assert_eq!(
        rechazo_event.5.as_deref(),
        Some("simulator_functional_rejection")
    );
    assert_eq!(rechazo_event.6, Some(trace_id));

    let remaining_job_count: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM pgmq.q_sifen_jobs
        WHERE message->>'facturaId' = $1
        "#,
    )
    .bind(id_factura.to_string())
    .fetch_one(&pool)
    .await
    .expect("conteo de mensaje procesado debe ejecutarse");

    assert_eq!(
        remaining_job_count, 0,
        "El mensaje original debe eliminarse de sifen_jobs tras rechazo funcional."
    );

    let dlq_count_for_factura: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM pgmq.q_sifen_dlq
        WHERE message->>'facturaId' = $1
        "#,
    )
    .bind(id_factura.to_string())
    .fetch_one(&pool)
    .await
    .expect("conteo de DLQ debe ejecutarse");

    assert_eq!(
        dlq_count_for_factura, 0,
        "El rechazo funcional 400/422 no debe enviarse a DLQ."
    );
}

#[tokio::test]
async fn process_once_mensaje_en_ultimo_intento_envia_a_dlq() {
    if env::var("RUN_DB_TESTS").ok().as_deref() != Some("1") {
        eprintln!(
            "Test omitido: configure RUN_DB_TESTS=1 y TEST_DATABASE_URL para ejecutar contra PostgreSQL TEST."
        );
        return;
    }

    if env::var("SIFEN_SIMULATOR_TEST_MODE").ok().as_deref() != Some("error_dlq") {
        eprintln!("Test omitido: configure SIFEN_SIMULATOR_TEST_MODE=error_dlq para validar DLQ.");
        return;
    }

    let database_url = env::var("TEST_DATABASE_URL")
        .or_else(|_| env::var("DATABASE_URL"))
        .expect("TEST_DATABASE_URL o DATABASE_URL debe estar configurada para pruebas DB.");

    assert!(
        database_url.contains("sifen-async-bridge-test"),
        "Este test debe ejecutarse unicamente contra la base TEST."
    );

    fs::create_dir_all("certs").expect("directorio certs debe poder crearse");
    fs::write(
        "certs/certificado_prueba.p12",
        "certificado local simulado no productivo para test Backend-07 DLQ",
    )
    .expect("certificado simulado local debe poder crearse");

    let config = AppConfig::for_tests(database_url);
    let max_retries = i32::try_from(config.sifen_max_retries)
        .expect("SIFEN_MAX_RETRIES debe caber en i32 para test");
    let initial_attempt = max_retries - 1;

    assert!(
        initial_attempt > 0,
        "El test DLQ requiere SIFEN_MAX_RETRIES mayor que 1."
    );

    let pool = create_pg_pool(&config)
        .await
        .expect("pool PostgreSQL TEST debe crearse");

    let pending_jobs: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM pgmq.q_sifen_jobs
        "#,
    )
    .fetch_one(&pool)
    .await
    .expect("conteo de cola principal debe ejecutarse");

    assert_eq!(
        pending_jobs, 0,
        "La cola sifen_jobs debe estar vacia antes de esta prueba para evitar consumir mensajes ajenos."
    );

    let pending_dlq: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM pgmq.q_sifen_dlq
        "#,
    )
    .fetch_one(&pool)
    .await
    .expect("conteo de DLQ debe ejecutarse");

    assert_eq!(
        pending_dlq, 0,
        "La cola sifen_dlq debe estar vacia antes de esta prueba para comprobar envio definitivo a DLQ."
    );

    let state = AppState::new(pool.clone(), config);
    let trace_id = Uuid::new_v4();
    let numero_factura = format!("B07-DLQ-{}", &Uuid::new_v4().simple().to_string()[..12]);

    let mut tx = pool.begin().await.expect("transaccion TEST debe iniciar");

    let id_factura: i64 = sqlx::query_scalar(
        r#"
        INSERT INTO sifen.facturas (
            numero_factura,
            ruc_emisor,
            ruc_receptor,
            fecha_emision,
            monto_total,
            estado,
            intentos_envio
        )
        VALUES ($1, $2, $3, $4, $5, 'Recibida', $6)
        RETURNING id_factura
        "#,
    )
    .bind(&numero_factura)
    .bind("80000000-1")
    .bind("90000000-2")
    .bind(Utc::now())
    .bind(Decimal::new(150075, 2))
    .bind(initial_attempt)
    .fetch_one(&mut *tx)
    .await
    .expect("factura de prueba DLQ debe insertarse");

    sqlx::query(
        r#"
        INSERT INTO sifen.factura_eventos (
            id_factura,
            estado_anterior,
            estado_nuevo,
            proceso_origen,
            descripcion,
            intento,
            trace_id
        )
        VALUES (
            $1,
            NULL,
            'Recibida',
            'api_recepcion',
            'Factura de prueba recibida para validar DLQ Backend-07.',
            $2,
            $3
        )
        "#,
    )
    .bind(id_factura)
    .bind(initial_attempt)
    .bind(trace_id)
    .execute(&mut *tx)
    .await
    .expect("evento inicial de prueba DLQ debe insertarse");

    let payload = FacturaJobPayload {
        factura_id: id_factura,
        trace_id,
        attempt: initial_attempt,
        created_at: Utc::now(),
    };

    let msg_id = state
        .queue
        .send_in_tx(&mut tx, &payload)
        .await
        .expect("job DLQ de prueba debe encolarse");

    tx.commit()
        .await
        .expect("transaccion de preparacion DLQ debe confirmar");

    let worker = SifenWorker::new(state.clone());

    let result = worker
        .process_once()
        .await
        .expect("process_once debe procesar mensaje valido y enviar a DLQ");

    assert_eq!(
        result,
        ProcessOnceResult::Processed {
            factura_id: id_factura,
            msg_id,
        }
    );

    let factura_final =
        sqlx::query_as::<_, (String, Option<String>, Option<String>, i32, Option<String>)>(
            r#"
        SELECT
            estado,
            xml_generado,
            xml_firmado,
            intentos_envio,
            ultimo_error
        FROM sifen.facturas
        WHERE id_factura = $1
        "#,
        )
        .bind(id_factura)
        .fetch_one(&pool)
        .await
        .expect("factura final DLQ debe consultarse");

    assert_eq!(factura_final.0, "Error");
    assert_eq!(factura_final.3, max_retries);
    assert_eq!(factura_final.4.as_deref(), Some("simulator_server_error"));

    let xml_generado = factura_final
        .1
        .expect("xml_generado debe quedar persistido antes de DLQ");
    let xml_firmado = factura_final
        .2
        .expect("xml_firmado debe quedar persistido antes de DLQ");

    assert!(xml_generado.contains("<FacturaElectronicaSimulada>"));
    assert!(xml_generado.contains(&numero_factura));
    assert!(xml_firmado.contains("FirmaDigitalSimulada"));
    assert!(xml_firmado.contains("XAdES-BES-SIMULADA"));

    let envio_event = sqlx::query_as::<_, (String, String, String, Option<i32>, Option<Uuid>)>(
        r#"
        SELECT
            estado_anterior,
            estado_nuevo,
            proceso_origen,
            intento,
            trace_id
        FROM sifen.factura_eventos
        WHERE id_factura = $1
          AND proceso_origen = 'envio_simulador_set'
        ORDER BY created_at DESC
        LIMIT 1
        "#,
    )
    .bind(id_factura)
    .fetch_one(&pool)
    .await
    .expect("evento envio_simulador_set debe existir antes de DLQ");

    assert_eq!(envio_event.0, "Firmada");
    assert_eq!(envio_event.1, "EnviadaSET");
    assert_eq!(envio_event.2, "envio_simulador_set");
    assert_eq!(envio_event.3, Some(initial_attempt));
    assert_eq!(envio_event.4, Some(trace_id));

    let dlq_event = sqlx::query_as::<
        _,
        (
            String,
            String,
            String,
            Option<i32>,
            Option<String>,
            Option<String>,
            Option<Uuid>,
        ),
    >(
        r#"
        SELECT
            estado_anterior,
            estado_nuevo,
            proceso_origen,
            intento,
            error_codigo,
            error_detalle,
            trace_id
        FROM sifen.factura_eventos
        WHERE id_factura = $1
          AND proceso_origen = 'dlq_handler'
        ORDER BY created_at DESC
        LIMIT 1
        "#,
    )
    .bind(id_factura)
    .fetch_one(&pool)
    .await
    .expect("evento dlq_handler debe existir");

    assert_eq!(dlq_event.0, "EnviadaSET");
    assert_eq!(dlq_event.1, "Error");
    assert_eq!(dlq_event.2, "dlq_handler");
    assert_eq!(dlq_event.3, Some(max_retries));
    assert_eq!(
        dlq_event.4.as_deref(),
        Some("SIMULATOR_TECHNICAL_FAILURE_MAX_RETRIES")
    );
    assert_eq!(dlq_event.5.as_deref(), Some("simulator_server_error"));
    assert_eq!(dlq_event.6, Some(trace_id));

    let remaining_job_count: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM pgmq.q_sifen_jobs
        WHERE message->>'facturaId' = $1
        "#,
    )
    .bind(id_factura.to_string())
    .fetch_one(&pool)
    .await
    .expect("conteo de mensaje original debe ejecutarse");

    assert_eq!(
        remaining_job_count, 0,
        "El mensaje original debe eliminarse de sifen_jobs tras envio definitivo a DLQ."
    );

    let dlq_payload = sqlx::query_as::<_, (i64, String, String, i32, String)>(
        r#"
        SELECT
            msg_id,
            message->>'facturaId' AS factura_id,
            message->>'traceId' AS trace_id,
            (message->>'attempt')::int AS attempt,
            message->>'reason' AS reason
        FROM pgmq.q_sifen_dlq
        WHERE message->>'facturaId' = $1
        ORDER BY msg_id DESC
        LIMIT 1
        "#,
    )
    .bind(id_factura.to_string())
    .fetch_one(&pool)
    .await
    .expect("payload DLQ debe existir");

    assert!(dlq_payload.0 > 0);
    assert_eq!(dlq_payload.1, id_factura.to_string());
    assert_eq!(dlq_payload.2, trace_id.to_string());
    assert_eq!(dlq_payload.3, max_retries);
    assert_eq!(dlq_payload.4, "simulator_server_error");
}
