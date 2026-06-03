use axum::{http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;
use thiserror::Error;

use crate::response::new_trace_id;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("configuracion invalida")]
    ConfigError(String),
    #[error("base de datos no disponible")]
    DatabaseUnavailable,
    #[error("cola no disponible")]
    QueueUnavailable,
    #[error("servicio no listo")]
    ServiceNotReady,
    #[error("error interno")]
    Internal,
}

impl AppError {
    pub fn config_error(message: impl Into<String>) -> Self {
        Self::ConfigError(message.into())
    }

    pub fn database_unavailable() -> Self {
        Self::DatabaseUnavailable
    }

    pub fn queue_unavailable() -> Self {
        Self::QueueUnavailable
    }

    pub fn service_not_ready() -> Self {
        Self::ServiceNotReady
    }

    pub fn internal() -> Self {
        Self::Internal
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::ConfigError(_) => "CONFIG_ERROR",
            Self::DatabaseUnavailable => "DATABASE_UNAVAILABLE",
            Self::QueueUnavailable => "QUEUE_UNAVAILABLE",
            Self::ServiceNotReady => "SERVICE_NOT_READY",
            Self::Internal => "INTERNAL_ERROR",
        }
    }

    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::ConfigError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::DatabaseUnavailable | Self::QueueUnavailable | Self::ServiceNotReady => {
                StatusCode::SERVICE_UNAVAILABLE
            }
            Self::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn public_message(&self) -> &'static str {
        match self {
            Self::ConfigError(_) => "La configuracion del servicio no es valida.",
            Self::DatabaseUnavailable => "PostgreSQL no se encuentra disponible.",
            Self::QueueUnavailable => "Las colas oficiales no se encuentran disponibles.",
            Self::ServiceNotReady => "El servicio aun no esta listo para recibir trafico.",
            Self::Internal => "Ocurrio un error interno controlado.",
        }
    }
}

#[derive(Debug, Serialize)]
struct ErrorEnvelope {
    error: ErrorBody,
}

#[derive(Debug, Serialize)]
struct ErrorBody {
    code: &'static str,
    message: &'static str,
    #[serde(rename = "traceId")]
    trace_id: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let status = self.status_code();
        let body = ErrorEnvelope {
            error: ErrorBody {
                code: self.code(),
                message: self.public_message(),
                trace_id: new_trace_id(),
            },
        };

        (status, Json(body)).into_response()
    }
}
