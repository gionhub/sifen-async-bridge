use axum::{
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::Serialize;

use crate::{
    api::handlers::{
        factura_handler::{get_factura, get_factura_eventos, post_factura},
        health_handler::health_handler,
        readiness_handler::readiness_handler,
    },
    app::AppState,
    response::new_trace_id,
};

pub fn api_routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health_handler))
        .route("/ready", get(readiness_handler))
        .route("/facturas", post(post_factura))
        .route("/facturas/:id_factura", get(get_factura))
        .route("/facturas/:id_factura/eventos", get(get_factura_eventos))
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
