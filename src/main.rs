mod api;
mod app;
mod application;
mod config;
mod domain;
mod error;
mod infrastructure;
mod response;
mod worker;

fn main() {
    dotenvy::dotenv().ok();

    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));

    tracing_subscriber::fmt().with_env_filter(env_filter).init();

    tracing::info!(
        app = env!("CARGO_PKG_NAME"),
        version = env!("CARGO_PKG_VERSION"),
        "Backend-00 base Rust inicializada"
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn package_name_is_sifen_async_bridge() {
        assert_eq!(env!("CARGO_PKG_NAME"), "sifen-async-bridge");
    }
}
