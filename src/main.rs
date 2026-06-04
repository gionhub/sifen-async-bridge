use std::net::SocketAddr;

use sifen_async_bridge::{
    app::{build_router, AppState},
    config::AppConfig,
    infrastructure::db::pool::create_pg_pool,
    worker::sifen_worker::SifenWorker,
};
use tracing::info;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = AppConfig::from_env()?;

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new(config.rust_log.clone()))
        .init();

    let bind_address: SocketAddr = format!("{}:{}", config.app_host, config.app_port).parse()?;
    let pool = create_pg_pool(&config).await?;
    let state = AppState::new(pool, config);

    if state.config.sifen_worker_enabled {
        let worker = SifenWorker::new(state.clone());

        tokio::spawn(async move {
            worker.run_forever().await;
        });

        info!(
            queue_name = %state.queue.queue_name(),
            poll_interval_seconds = state.config.sifen_worker_poll_interval_seconds,
            visibility_timeout_seconds = state.config.sifen_worker_visibility_timeout_seconds,
            "Worker SIFEN habilitado"
        );
    } else {
        info!("Worker SIFEN deshabilitado por configuracion");
    }

    let app = build_router(state);
    let listener = tokio::net::TcpListener::bind(bind_address).await?;

    info!(%bind_address, "Servidor HTTP iniciado");
    axum::serve(listener, app).await?;

    Ok(())
}
