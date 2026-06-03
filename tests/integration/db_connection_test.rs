use std::env;

use sifen_async_bridge::{
    config::AppConfig,
    infrastructure::db::pool::{create_pg_pool, verify_contract_readiness},
};

#[tokio::test]
async fn db06_contract_is_ready_when_db_tests_are_enabled() -> anyhow::Result<()> {
    if env::var("RUN_DB_TESTS").ok().as_deref() != Some("1") {
        eprintln!(
            "Prueba DB omitida. Para ejecutarla: RUN_DB_TESTS=1 y TEST_DATABASE_URL configurado."
        );
        return Ok(());
    }

    let database_url = env::var("TEST_DATABASE_URL").or_else(|_| env::var("DATABASE_URL"))?;
    let mut config = AppConfig::for_tests(database_url);
    config.sifen_queue_name =
        env::var("SIFEN_QUEUE_NAME").unwrap_or_else(|_| "sifen_jobs".to_string());
    config.sifen_dlq_name = env::var("SIFEN_DLQ_NAME").unwrap_or_else(|_| "sifen_dlq".to_string());

    let pool = create_pg_pool(&config).await?;
    let readiness = verify_contract_readiness(&pool, &config).await?;

    assert!(readiness.database_ping_ok);
    assert!(readiness.facturas_table_exists);
    assert!(readiness.factura_eventos_table_exists);
    assert!(readiness.jobs_queue_table_exists);
    assert!(readiness.dlq_queue_table_exists);
    assert!(readiness.official_queues_registered);
    assert!(readiness.is_ready());

    Ok(())
}
