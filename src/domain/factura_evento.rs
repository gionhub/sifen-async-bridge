use super::{EstadoFactura, ProcesoOrigen};
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct FacturaEvento {
    pub id_factura_evento: i64,
    pub id_factura: i64,
    pub estado_anterior: Option<EstadoFactura>,
    pub estado_nuevo: EstadoFactura,
    pub proceso_origen: ProcesoOrigen,
    pub descripcion: String,
    pub intento: Option<i32>,
    pub error_codigo: Option<String>,
    pub error_detalle: Option<String>,
    pub trace_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

impl FacturaEvento {
    pub fn es_evento_inicial(&self) -> bool {
        self.estado_anterior.is_none() && self.estado_nuevo == EstadoFactura::Recibida
    }
}
