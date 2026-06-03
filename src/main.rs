use std::net::SocketAddr;

use sifen_async_bridge::{
    app::{build_router, AppState},
    config::AppConfig,
    infrastructure::db::pool::create_pg_pool,
};
use tracing::info;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = AppConfig::from_env()?;

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new(config.rust_log.clone()))
        .init();

    let pool = create_pg_pool(&config).await?;
    let bind_address: SocketAddr = format!("{}:{}", config.app_host, config.app_port).parse()?;

    let app = build_router(AppState::new(pool, config));
    let listener = tokio::net::TcpListener::bind(bind_address).await?;

    info!(%bind_address, "Servidor HTTP iniciado");
    axum::serve(listener, app).await?;

    Ok(())
}
