use axum::{extract::State, Json};

use crate::{
    api::dto::readiness_dto::ReadinessResponse, app::AppState, error::AppError,
    infrastructure::db::pool::verify_contract_readiness, response::ApiResponse,
};

pub async fn readiness_handler(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<ReadinessResponse>>, AppError> {
    let readiness = verify_contract_readiness(&state.pool, &state.config).await?;

    if !readiness.domain_contract_ready() {
        return Err(AppError::service_not_ready());
    }

    if !readiness.queue_contract_ready() {
        return Err(AppError::queue_unavailable());
    }

    Ok(Json(ApiResponse::new(ReadinessResponse::ready(
        state.config.app_name,
    ))))
}
