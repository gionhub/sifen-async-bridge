use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ReadinessResponse {
    pub status: &'static str,
    pub database: &'static str,
    pub queue: &'static str,
    pub service: String,
    pub version: &'static str,
}

impl ReadinessResponse {
    pub fn ready(service: impl Into<String>) -> Self {
        Self {
            status: "READY",
            database: "UP",
            queue: "UP",
            service: service.into(),
            version: env!("CARGO_PKG_VERSION"),
        }
    }
}
