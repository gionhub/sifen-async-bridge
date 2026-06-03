use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: String,
    pub version: &'static str,
}

impl HealthResponse {
    pub fn up(service: impl Into<String>) -> Self {
        Self {
            status: "UP",
            service: service.into(),
            version: env!("CARGO_PKG_VERSION"),
        }
    }
}
