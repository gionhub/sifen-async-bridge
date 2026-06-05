use std::time::Duration;

use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct SifenSimulatorClient {
    client: Client,
    simulator_url: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SimulatorRequest {
    pub factura_id: i64,
    pub trace_id: Uuid,
    pub xml_firmado: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SimulatorResponse {
    pub status: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SimulatorOutcome {
    Accepted,
    Rejected { status: u16, reason: String },
    TechnicalFailure { reason: String },
}

impl SifenSimulatorClient {
    pub fn new(simulator_url: impl Into<String>, timeout_seconds: u64) -> Result<Self, AppError> {
        let simulator_url = simulator_url.into();

        if simulator_url.trim().is_empty() {
            return Err(AppError::config_error(
                "SIFEN_SIMULATOR_URL no puede estar vacia.",
            ));
        }

        if timeout_seconds == 0 {
            return Err(AppError::config_error(
                "SIFEN_SIMULATOR_TIMEOUT_SECONDS debe ser mayor que cero.",
            ));
        }

        let client = Client::builder()
            .timeout(Duration::from_secs(timeout_seconds))
            .build()
            .map_err(|_| {
                AppError::external_service_error(
                    "No fue posible construir el cliente HTTP del simulador SET/SIFEN.",
                )
            })?;

        Ok(Self {
            client,
            simulator_url,
        })
    }

    pub async fn enviar_xml_firmado(
        &self,
        request: SimulatorRequest,
        trace_id: Uuid,
    ) -> Result<SimulatorOutcome, AppError> {
        let response = self
            .client
            .post(&self.simulator_url)
            .header("x-trace-id", trace_id.to_string())
            .json(&request)
            .send()
            .await;

        let response = match response {
            Ok(response) => response,
            Err(error) if error.is_timeout() => {
                return Ok(SimulatorOutcome::TechnicalFailure {
                    reason: "simulator_timeout".to_string(),
                });
            }
            Err(error) if error.is_connect() => {
                return Ok(SimulatorOutcome::TechnicalFailure {
                    reason: "simulator_connection_error".to_string(),
                });
            }
            Err(_) => {
                return Ok(SimulatorOutcome::TechnicalFailure {
                    reason: "simulator_http_error".to_string(),
                });
            }
        };

        Ok(map_status_to_outcome(response.status()))
    }
}

pub fn calcular_backoff_seconds(attempt: u32) -> u64 {
    if attempt == 0 {
        return 0;
    }

    2_u64.pow(attempt.min(5))
}

fn map_status_to_outcome(status: StatusCode) -> SimulatorOutcome {
    match status {
        StatusCode::OK => SimulatorOutcome::Accepted,
        StatusCode::BAD_REQUEST | StatusCode::UNPROCESSABLE_ENTITY => SimulatorOutcome::Rejected {
            status: status.as_u16(),
            reason: "simulator_functional_rejection".to_string(),
        },
        status if status.is_server_error() => SimulatorOutcome::TechnicalFailure {
            reason: "simulator_server_error".to_string(),
        },
        _ => SimulatorOutcome::TechnicalFailure {
            reason: format!("simulator_unexpected_status_{}", status.as_u16()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backoff_oficial_devuelve_2_4_8_16_32() {
        assert_eq!(calcular_backoff_seconds(1), 2);
        assert_eq!(calcular_backoff_seconds(2), 4);
        assert_eq!(calcular_backoff_seconds(3), 8);
        assert_eq!(calcular_backoff_seconds(4), 16);
        assert_eq!(calcular_backoff_seconds(5), 32);
    }

    #[test]
    fn backoff_intento_cero_no_duerme() {
        assert_eq!(calcular_backoff_seconds(0), 0);
    }

    #[test]
    fn backoff_superior_a_cinco_se_limita_a_32() {
        assert_eq!(calcular_backoff_seconds(6), 32);
        assert_eq!(calcular_backoff_seconds(10), 32);
    }

    #[test]
    fn status_200_mapea_a_accepted() {
        assert_eq!(
            map_status_to_outcome(StatusCode::OK),
            SimulatorOutcome::Accepted
        );
    }

    #[test]
    fn status_400_y_422_mapean_a_rejected() {
        assert_eq!(
            map_status_to_outcome(StatusCode::BAD_REQUEST),
            SimulatorOutcome::Rejected {
                status: 400,
                reason: "simulator_functional_rejection".to_string()
            }
        );

        assert_eq!(
            map_status_to_outcome(StatusCode::UNPROCESSABLE_ENTITY),
            SimulatorOutcome::Rejected {
                status: 422,
                reason: "simulator_functional_rejection".to_string()
            }
        );
    }

    #[test]
    fn status_500_mapea_a_technical_failure() {
        assert_eq!(
            map_status_to_outcome(StatusCode::INTERNAL_SERVER_ERROR),
            SimulatorOutcome::TechnicalFailure {
                reason: "simulator_server_error".to_string()
            }
        );
    }

    #[test]
    fn cliente_rechaza_timeout_cero() {
        let error = SifenSimulatorClient::new("http://127.0.0.1:9090/recepcion", 0)
            .expect_err("timeout cero debe fallar");

        assert_eq!(error.code(), "CONFIG_ERROR");
        assert!(!error.public_message().contains("http://127.0.0.1"));
    }
}
