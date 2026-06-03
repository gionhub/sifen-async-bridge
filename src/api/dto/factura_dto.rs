use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CreateFacturaRequest {
    #[validate(length(min = 1, message = "numeroFactura no puede estar vacío"))]
    pub numero_factura: String,

    #[validate(length(min = 1, message = "rucEmisor no puede estar vacío"))]
    pub ruc_emisor: String,

    #[validate(length(min = 1, message = "rucReceptor no puede estar vacío"))]
    pub ruc_receptor: String,

    pub fecha_emision: DateTime<Utc>,

    pub monto_total: Decimal,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateFacturaResponse {
    pub factura_id: Option<i64>,
    pub estado: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FacturaStatusResponse {
    pub factura_id: i64,
    pub numero_factura: String,
    pub ruc_emisor: String,
    pub ruc_receptor: String,
    pub fecha_emision: DateTime<Utc>,
    pub monto_total: Decimal,
    pub estado: String,
    pub intentos_envio: i32,
    pub trace_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FacturaEventoResponse {
    pub factura_evento_id: i64,
    pub factura_id: i64,
    pub estado_anterior: Option<String>,
    pub estado_nuevo: String,
    pub proceso_origen: String,
    pub descripcion: String,
    pub intento: i32,
    pub error_codigo: Option<String>,
    pub error_detalle: Option<String>,
    pub trace_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FacturaEventosListResponse {
    pub factura_id: i64,
    pub eventos: Vec<FacturaEventoResponse>,
}
