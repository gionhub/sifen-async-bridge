use axum::{http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;
use thiserror::Error;

use crate::response::new_trace_id;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("configuracion invalida: {0}")]
    ConfigError(String),

    #[error("base de datos no disponible")]
    DatabaseUnavailable,

    #[error("cola no disponible")]
    QueueUnavailable,

    #[error("validacion fallida: {0}")]
    Validation(String),

    #[error("recurso no encontrado: {0}")]
    NotFound(String),

    #[error("conflicto de estado: {0}")]
    Conflict(String),

    #[error("servicio no listo: {0}")]
    ServiceNotReady(String),

    #[error("servicio externo no disponible: {0}")]
    ExternalServiceError(String),

    #[error("error controlado generando XML simulado")]
    XmlGenerationError,

    #[error("error controlado de firma digital simulada")]
    SigningError,

    #[error("error de base de datos")]
    Database(#[from] sqlx::Error),

    #[error("error interno: {0}")]
    Internal(String),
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
        Self::ServiceNotReady("El servicio aun no esta listo para recibir trafico.".to_string())
    }

    pub fn service_not_ready_with_message(message: impl Into<String>) -> Self {
        Self::ServiceNotReady(message.into())
    }

    pub fn external_service_error(message: impl Into<String>) -> Self {
        Self::ExternalServiceError(message.into())
    }

    pub fn xml_generation_error() -> Self {
        Self::XmlGenerationError
    }

    pub fn signing_error() -> Self {
        Self::SigningError
    }

    pub fn internal() -> Self {
        Self::Internal("Error interno controlado.".to_string())
    }

    pub fn internal_with_message(message: impl Into<String>) -> Self {
        Self::Internal(message.into())
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::ConfigError(_) => "CONFIG_ERROR",
            Self::DatabaseUnavailable => "DATABASE_UNAVAILABLE",
            Self::QueueUnavailable => "QUEUE_UNAVAILABLE",
            Self::Validation(_) => "VALIDATION_ERROR",
            Self::NotFound(_) => "NOT_FOUND",
            Self::Conflict(_) => "CONFLICT",
            Self::ServiceNotReady(_) => "SERVICE_NOT_READY",
            Self::ExternalServiceError(_) => "EXTERNAL_SERVICE_ERROR",
            Self::XmlGenerationError => "XML_GENERATION_ERROR",
            Self::SigningError => "SIGNING_ERROR",
            Self::Database(_) => "DATABASE_ERROR",
            Self::Internal(_) => "INTERNAL_ERROR",
        }
    }

    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::ConfigError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::DatabaseUnavailable => StatusCode::SERVICE_UNAVAILABLE,
            Self::QueueUnavailable => StatusCode::SERVICE_UNAVAILABLE,
            Self::Validation(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::ServiceNotReady(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::ExternalServiceError(_) => StatusCode::BAD_GATEWAY,
            Self::XmlGenerationError => StatusCode::INTERNAL_SERVER_ERROR,
            Self::SigningError => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn public_message(&self) -> String {
        match self {
            Self::ConfigError(_) => "La configuracion del servicio no es valida.".to_string(),
            Self::DatabaseUnavailable => "PostgreSQL no se encuentra disponible.".to_string(),
            Self::QueueUnavailable => {
                "Las colas oficiales no se encuentran disponibles.".to_string()
            }
            Self::Validation(message) => message.clone(),
            Self::NotFound(message) => message.clone(),
            Self::Conflict(message) => message.clone(),
            Self::ServiceNotReady(message) => message.clone(),
            Self::ExternalServiceError(_) => {
                "El simulador SET/SIFEN no se encuentra disponible o respondio con un error tecnico.".to_string()
            }
            Self::XmlGenerationError => {
                "Ocurrio un error controlado al generar el XML simulado.".to_string()
            }
            Self::SigningError => {
                "Ocurrio un error controlado durante la firma digital simulada.".to_string()
            }
            Self::Database(_) => {
                "Ocurrio un error controlado al consultar la base de datos.".to_string()
            }
            Self::Internal(_) => "Ocurrio un error interno controlado.".to_string(),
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
    message: String,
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
