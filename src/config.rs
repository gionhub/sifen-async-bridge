use std::env;

use crate::error::AppError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub app_name: String,
    pub app_env: String,
    pub app_host: String,
    pub app_port: u16,
    pub rust_log: String,
    pub database_url: String,
    pub sifen_queue_name: String,
    pub sifen_dlq_name: String,

    // Variables reservadas para fases posteriores. Se cargan para mantener
    // consistencia documental, pero Backend-01 no las usa funcionalmente.
    pub sifen_worker_enabled: bool,
    pub sifen_worker_poll_interval_seconds: u64,
    pub sifen_worker_visibility_timeout_seconds: u64,
    pub sifen_max_retries: u32,
    pub sifen_simulator_url: String,
    pub sifen_simulator_timeout_seconds: u64,
    pub sifen_simulator_host: String,
    pub sifen_simulator_port: u16,
    pub sifen_simulator_mode: String,
    pub sifen_cert_path: String,
    pub sifen_cert_password: String,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, AppError> {
        dotenvy::dotenv().ok();
        Self::from_getter(|key| env::var(key).ok())
    }

    pub fn from_getter<F>(getter: F) -> Result<Self, AppError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let app_name = required(&getter, "APP_NAME")?;
        let app_env = required(&getter, "APP_ENV")?;
        let app_host = required(&getter, "APP_HOST")?;
        let app_port = parse_required_u16(&getter, "APP_PORT")?;
        let rust_log = optional(&getter, "RUST_LOG", "info");
        let database_url = required(&getter, "DATABASE_URL")?;
        let sifen_queue_name = required(&getter, "SIFEN_QUEUE_NAME")?;
        let sifen_dlq_name = required(&getter, "SIFEN_DLQ_NAME")?;

        Ok(Self {
            app_name,
            app_env,
            app_host,
            app_port,
            rust_log,
            database_url,
            sifen_queue_name,
            sifen_dlq_name,
            sifen_worker_enabled: parse_optional_bool(&getter, "SIFEN_WORKER_ENABLED", false)?,
            sifen_worker_poll_interval_seconds: parse_optional_u64(
                &getter,
                "SIFEN_WORKER_POLL_INTERVAL_SECONDS",
                5,
            )?,
            sifen_worker_visibility_timeout_seconds: parse_optional_u64(
                &getter,
                "SIFEN_WORKER_VISIBILITY_TIMEOUT_SECONDS",
                30,
            )?,
            sifen_max_retries: parse_optional_u32(&getter, "SIFEN_MAX_RETRIES", 5)?,
            sifen_simulator_url: optional(
                &getter,
                "SIFEN_SIMULATOR_URL",
                "http://127.0.0.1:9090/recepcion",
            ),
            sifen_simulator_timeout_seconds: parse_optional_u64(
                &getter,
                "SIFEN_SIMULATOR_TIMEOUT_SECONDS",
                10,
            )?,
            sifen_simulator_host: optional(&getter, "SIFEN_SIMULATOR_HOST", "127.0.0.1"),
            sifen_simulator_port: parse_optional_u16(&getter, "SIFEN_SIMULATOR_PORT", 9090)?,
            sifen_simulator_mode: optional(&getter, "SIFEN_SIMULATOR_MODE", "success"),
            sifen_cert_path: optional(&getter, "SIFEN_CERT_PATH", "./certs/certificado_prueba.p12"),
            sifen_cert_password: optional(&getter, "SIFEN_CERT_PASSWORD", "changeit"),
        })
    }

    pub fn for_tests(database_url: impl Into<String>) -> Self {
        Self {
            app_name: "sifen-async-bridge".to_string(),
            app_env: "test".to_string(),
            app_host: "127.0.0.1".to_string(),
            app_port: 8080,
            rust_log: "debug".to_string(),
            database_url: database_url.into(),
            sifen_queue_name: "sifen_jobs".to_string(),
            sifen_dlq_name: "sifen_dlq".to_string(),
            sifen_worker_enabled: false,
            sifen_worker_poll_interval_seconds: 5,
            sifen_worker_visibility_timeout_seconds: 30,
            sifen_max_retries: 5,
            sifen_simulator_url: "http://127.0.0.1:9090/recepcion".to_string(),
            sifen_simulator_timeout_seconds: 10,
            sifen_simulator_host: "127.0.0.1".to_string(),
            sifen_simulator_port: 9090,
            sifen_simulator_mode: "success".to_string(),
            sifen_cert_path: "./certs/certificado_prueba.p12".to_string(),
            sifen_cert_password: "changeit".to_string(),
        }
    }
}

fn required<F>(getter: &F, key: &str) -> Result<String, AppError>
where
    F: Fn(&str) -> Option<String>,
{
    let value = getter(key)
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            AppError::config_error(format!("Variable obligatoria no configurada: {key}"))
        })?;

    Ok(value)
}

fn optional<F>(getter: &F, key: &str, default: &str) -> String
where
    F: Fn(&str) -> Option<String>,
{
    getter(key)
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default.to_string())
}

fn parse_required_u16<F>(getter: &F, key: &str) -> Result<u16, AppError>
where
    F: Fn(&str) -> Option<String>,
{
    required(getter, key)?.parse::<u16>().map_err(|_| {
        AppError::config_error(format!(
            "Variable {key} debe ser un numero valido de puerto."
        ))
    })
}

fn parse_optional_u16<F>(getter: &F, key: &str, default: u16) -> Result<u16, AppError>
where
    F: Fn(&str) -> Option<String>,
{
    match getter(key).filter(|value| !value.trim().is_empty()) {
        Some(value) => value.parse::<u16>().map_err(|_| {
            AppError::config_error(format!(
                "Variable {key} debe ser un numero valido de puerto."
            ))
        }),
        None => Ok(default),
    }
}

fn parse_optional_u64<F>(getter: &F, key: &str, default: u64) -> Result<u64, AppError>
where
    F: Fn(&str) -> Option<String>,
{
    match getter(key).filter(|value| !value.trim().is_empty()) {
        Some(value) => value.parse::<u64>().map_err(|_| {
            AppError::config_error(format!(
                "Variable {key} debe ser un numero entero positivo."
            ))
        }),
        None => Ok(default),
    }
}

fn parse_optional_u32<F>(getter: &F, key: &str, default: u32) -> Result<u32, AppError>
where
    F: Fn(&str) -> Option<String>,
{
    match getter(key).filter(|value| !value.trim().is_empty()) {
        Some(value) => value.parse::<u32>().map_err(|_| {
            AppError::config_error(format!(
                "Variable {key} debe ser un numero entero positivo."
            ))
        }),
        None => Ok(default),
    }
}

fn parse_optional_bool<F>(getter: &F, key: &str, default: bool) -> Result<bool, AppError>
where
    F: Fn(&str) -> Option<String>,
{
    match getter(key).filter(|value| !value.trim().is_empty()) {
        Some(value) => value
            .parse::<bool>()
            .map_err(|_| AppError::config_error(format!("Variable {key} debe ser true o false."))),
        None => Ok(default),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn minimum_vars() -> HashMap<&'static str, &'static str> {
        HashMap::from([
            ("APP_NAME", "sifen-async-bridge"),
            ("APP_ENV", "test"),
            ("APP_HOST", "127.0.0.1"),
            ("APP_PORT", "8080"),
            (
                "DATABASE_URL",
                "postgres://postgres:postgres@localhost:5432/sifen-async-bridge-test",
            ),
            ("SIFEN_QUEUE_NAME", "sifen_jobs"),
            ("SIFEN_DLQ_NAME", "sifen_dlq"),
        ])
    }

    #[test]
    fn loads_minimum_required_config() {
        let vars = minimum_vars();
        let config = AppConfig::from_getter(|key| vars.get(key).map(|value| value.to_string()))
            .expect("configuracion minima valida");

        assert_eq!(config.app_name, "sifen-async-bridge");
        assert_eq!(config.app_port, 8080);
        assert_eq!(config.sifen_queue_name, "sifen_jobs");
        assert_eq!(config.sifen_dlq_name, "sifen_dlq");
        assert!(!config.sifen_worker_enabled);
    }

    #[test]
    fn rejects_missing_required_config() {
        let mut vars = minimum_vars();
        vars.remove("DATABASE_URL");

        let error = AppConfig::from_getter(|key| vars.get(key).map(|value| value.to_string()))
            .expect_err("DATABASE_URL debe ser obligatorio");

        assert!(error.public_message().contains("configuracion"));
        assert!(!error.public_message().contains("postgres://"));
    }

    #[test]
    fn rejects_invalid_port_without_leaking_database_url() {
        let mut vars = minimum_vars();
        vars.insert("APP_PORT", "no-es-puerto");

        let error = AppConfig::from_getter(|key| vars.get(key).map(|value| value.to_string()))
            .expect_err("APP_PORT invalido debe fallar");

        assert_eq!(error.code(), "CONFIG_ERROR");
        assert!(!error.public_message().contains("postgres://"));
    }
}
