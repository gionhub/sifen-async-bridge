use axum::{extract::State, Json};

use crate::{api::dto::health_dto::HealthResponse, app::AppState, response::ApiResponse};

pub async fn health_handler(State(state): State<AppState>) -> Json<ApiResponse<HealthResponse>> {
    Json(ApiResponse::new(HealthResponse::up(
        state.config.app_name.clone(),
    )))
}
