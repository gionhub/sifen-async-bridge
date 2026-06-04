use std::env;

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
        reason: "Factura en estado EnProcesoFirma; se esperaba Recibida.".to_string(),
    };

    assert_eq!(
        result,
        ProcessOnceResult::Skipped {
            factura_id: Some(1001),
            msg_id: 55,
            reason: "Factura en estado EnProcesoFirma; se esperaba Recibida.".to_string(),
        }
    );
}

#[tokio::test]
async fn process_once_mensaje_valido_transiciona_a_en_proceso_firma() {
    if env::var("RUN_DB_TESTS").ok().as_deref() != Some("1") {
        eprintln!(
            "Test omitido: configure RUN_DB_TESTS=1 y TEST_DATABASE_URL para ejecutar contra PostgreSQL TEST."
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
    let numero_factura = format!("B05-W-{}", &Uuid::new_v4().simple().to_string()[..12]);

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
            'Factura de prueba recibida para validacion automatizada del worker.',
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

    let estado_final: String = sqlx::query_scalar(
        r#"
        SELECT estado
        FROM sifen.facturas
        WHERE id_factura = $1
        "#,
    )
    .bind(id_factura)
    .fetch_one(&pool)
    .await
    .expect("estado final debe consultarse");

    assert_eq!(estado_final, "EnProcesoFirma");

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
