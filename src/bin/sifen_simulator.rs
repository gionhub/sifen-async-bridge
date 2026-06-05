use std::{env, net::SocketAddr, time::Duration};

use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use tokio::net::TcpListener;
use tokio::time::sleep;
use tracing::{info, warn};

#[derive(Debug, Clone)]
struct SimulatorState {
    mode: SimulatorMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SimulatorMode {
    Success,
    Reject,
    Error,
    Timeout,
}

impl SimulatorMode {
    fn from_env_value(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "success" => Self::Success,
            "reject" => Self::Reject,
            "error" => Self::Error,
            "timeout" => Self::Timeout,
            other => {
                warn!(
                    simulator_mode = other,
                    "Modo de simulador no reconocido; se usara success"
                );
                Self::Success
            }
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Reject => "reject",
            Self::Error => "error",
            Self::Timeout => "timeout",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SimulatorRequest {
    factura_id: i64,
    trace_id: String,
    xml_firmado: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct SimulatorResponse {
    status: String,
    message: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_target(false)
        .compact()
        .init();

    let host = env::var("SIFEN_SIMULATOR_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("SIFEN_SIMULATOR_PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(9090);
    let mode = env::var("SIFEN_SIMULATOR_MODE").unwrap_or_else(|_| "success".to_string());
    let mode = SimulatorMode::from_env_value(&mode);

    let state = SimulatorState { mode };

    let app = Router::new()
        .route("/health", get(health))
        .route("/recepcion", post(receive_invoice))
        .with_state(state);

    let addr: SocketAddr = format!("{host}:{port}").parse()?;

    info!(
        address = %addr,
        simulator_mode = mode.as_str(),
        "Simulador local SET/SIFEN iniciado"
    );

    let listener = TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health(State(state): State<SimulatorState>) -> Json<SimulatorResponse> {
    Json(SimulatorResponse {
        status: "UP".to_string(),
        message: format!(
            "Simulador local SET/SIFEN activo en modo {}.",
            state.mode.as_str()
        ),
    })
}

async fn receive_invoice(
    State(state): State<SimulatorState>,
    Json(payload): Json<SimulatorRequest>,
) -> (StatusCode, Json<SimulatorResponse>) {
    let xml_len = payload.xml_firmado.len();

    info!(
        factura_id = payload.factura_id,
        trace_id = %payload.trace_id,
        xml_len,
        simulator_mode = state.mode.as_str(),
        "Solicitud recibida por simulador local SET/SIFEN"
    );

    match state.mode {
        SimulatorMode::Success => (
            StatusCode::OK,
            Json(SimulatorResponse {
                status: "accepted".to_string(),
                message: "Documento aceptado por simulador local SET/SIFEN.".to_string(),
            }),
        ),
        SimulatorMode::Reject => (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(SimulatorResponse {
                status: "rejected".to_string(),
                message: "Documento rechazado funcionalmente por simulador local SET/SIFEN."
                    .to_string(),
            }),
        ),
        SimulatorMode::Error => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(SimulatorResponse {
                status: "technical_error".to_string(),
                message: "Error tecnico simulado por SET/SIFEN local.".to_string(),
            }),
        ),
        SimulatorMode::Timeout => {
            sleep(Duration::from_secs(60)).await;

            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(SimulatorResponse {
                    status: "timeout_after_delay".to_string(),
                    message: "Respuesta tardia del simulador local SET/SIFEN.".to_string(),
                }),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulator_mode_parsea_valores_oficiales() {
        assert_eq!(
            SimulatorMode::from_env_value("success"),
            SimulatorMode::Success
        );
        assert_eq!(
            SimulatorMode::from_env_value("reject"),
            SimulatorMode::Reject
        );
        assert_eq!(SimulatorMode::from_env_value("error"), SimulatorMode::Error);
        assert_eq!(
            SimulatorMode::from_env_value("timeout"),
            SimulatorMode::Timeout
        );
    }

    #[test]
    fn simulator_mode_desconocido_usa_success_seguro() {
        assert_eq!(
            SimulatorMode::from_env_value("modo-invalido"),
            SimulatorMode::Success
        );
    }

    #[test]
    fn simulator_mode_as_str_retorna_valores_oficiales() {
        assert_eq!(SimulatorMode::Success.as_str(), "success");
        assert_eq!(SimulatorMode::Reject.as_str(), "reject");
        assert_eq!(SimulatorMode::Error.as_str(), "error");
        assert_eq!(SimulatorMode::Timeout.as_str(), "timeout");
    }
}
