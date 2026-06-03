use axum::{http::StatusCode, response::IntoResponse, routing::get, Json, Router};
use serde::Serialize;

use crate::{
    api::handlers::{health_handler::health_handler, readiness_handler::readiness_handler},
    app::AppState,
    response::new_trace_id,
};

pub fn api_routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health_handler))
        .route("/ready", get(readiness_handler))
        .fallback(not_found_handler)
}

async fn not_found_handler() -> impl IntoResponse {
    #[derive(Serialize)]
    struct ErrorEnvelope {
        error: ErrorBody,
    }

    #[derive(Serialize)]
    struct ErrorBody {
        code: &'static str,
        message: &'static str,
        #[serde(rename = "traceId")]
        trace_id: String,
    }

    let body = ErrorEnvelope {
        error: ErrorBody {
            code: "NOT_FOUND",
            message: "Ruta no encontrada.",
            trace_id: new_trace_id(),
        },
    };

    (StatusCode::NOT_FOUND, Json(body))
}
