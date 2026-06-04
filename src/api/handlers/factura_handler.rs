use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use crate::{
    api::dto::factura_dto::{
        CreateFacturaRequest, CreateFacturaResponse, FacturaEventosListResponse,
        FacturaStatusResponse,
    },
    app::AppState,
    application::factura_service::FacturaService,
    error::AppError,
    response::{new_trace_uuid, ApiResponse},
};

pub async fn post_factura(
    State(state): State<AppState>,
    Json(payload): Json<CreateFacturaRequest>,
) -> Result<(StatusCode, Json<ApiResponse<CreateFacturaResponse>>), AppError> {
    let trace_id = new_trace_uuid();

    let response =
        FacturaService::crear_factura(&state.pool, &state.queue, payload, trace_id).await?;

    Ok((
        StatusCode::ACCEPTED,
        Json(ApiResponse::new_with_trace_id(response, trace_id)),
    ))
}

pub async fn get_factura(
    State(state): State<AppState>,
    Path(id_factura): Path<i64>,
) -> Result<Json<ApiResponse<FacturaStatusResponse>>, AppError> {
    let response = FacturaService::obtener_factura(&state.pool, id_factura).await?;

    Ok(Json(ApiResponse::new(response)))
}

pub async fn get_factura_eventos(
    State(state): State<AppState>,
    Path(id_factura): Path<i64>,
) -> Result<Json<ApiResponse<FacturaEventosListResponse>>, AppError> {
    let response = FacturaService::obtener_eventos(&state.pool, id_factura).await?;

    Ok(Json(ApiResponse::new(response)))
}
