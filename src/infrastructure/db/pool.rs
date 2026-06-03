use std::time::Duration;

use sqlx::{postgres::PgPoolOptions, PgPool};

use crate::{config::AppConfig, error::AppError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractReadiness {
    pub database_ping_ok: bool,
    pub facturas_table_exists: bool,
    pub factura_eventos_table_exists: bool,
    pub jobs_queue_table_exists: bool,
    pub dlq_queue_table_exists: bool,
    pub official_queues_registered: bool,
}

impl ContractReadiness {
    pub fn domain_contract_ready(&self) -> bool {
        self.database_ping_ok && self.facturas_table_exists && self.factura_eventos_table_exists
    }

    pub fn queue_contract_ready(&self) -> bool {
        self.jobs_queue_table_exists
            && self.dlq_queue_table_exists
            && self.official_queues_registered
    }

    pub fn is_ready(&self) -> bool {
        self.domain_contract_ready() && self.queue_contract_ready()
    }
}

pub async fn create_pg_pool(config: &AppConfig) -> Result<PgPool, AppError> {
    PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&config.database_url)
        .await
        .map_err(|_| AppError::database_unavailable())
}

pub fn create_lazy_pg_pool(database_url: &str) -> Result<PgPool, AppError> {
    PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(1))
        .connect_lazy(database_url)
        .map_err(|_| AppError::config_error("DATABASE_URL no tiene un formato valido."))
}

pub async fn verify_contract_readiness(
    pool: &PgPool,
    config: &AppConfig,
) -> Result<ContractReadiness, AppError> {
    let _: i32 = sqlx::query_scalar("SELECT 1")
        .fetch_one(pool)
        .await
        .map_err(|_| AppError::database_unavailable())?;

    let facturas_table_exists = regclass_exists(pool, "sifen.facturas").await?;
    let factura_eventos_table_exists = regclass_exists(pool, "sifen.factura_eventos").await?;
    let jobs_queue_table_exists = regclass_exists(pool, "pgmq.q_sifen_jobs").await?;
    let dlq_queue_table_exists = regclass_exists(pool, "pgmq.q_sifen_dlq").await?;
    let official_queues_registered = official_queues_registered(pool, config).await?;

    Ok(ContractReadiness {
        database_ping_ok: true,
        facturas_table_exists,
        factura_eventos_table_exists,
        jobs_queue_table_exists,
        dlq_queue_table_exists,
        official_queues_registered,
    })
}

async fn regclass_exists(pool: &PgPool, object_name: &str) -> Result<bool, AppError> {
    sqlx::query_scalar("SELECT to_regclass($1) IS NOT NULL")
        .bind(object_name)
        .fetch_one(pool)
        .await
        .map_err(|_| AppError::service_not_ready())
}

async fn official_queues_registered(pool: &PgPool, config: &AppConfig) -> Result<bool, AppError> {
    let official_queues_count: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)::BIGINT
        FROM pgmq.list_queues()
        WHERE queue_name IN ($1, $2)
        "#,
    )
    .bind(&config.sifen_queue_name)
    .bind(&config.sifen_dlq_name)
    .fetch_one(pool)
    .await
    .map_err(|_| AppError::queue_unavailable())?;

    Ok(official_queues_count == 2)
}
