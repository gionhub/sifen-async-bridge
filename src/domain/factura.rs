use super::EstadoFactura;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct Factura {
    pub id_factura: i64,
    pub numero_factura: String,
    pub ruc_emisor: String,
    pub ruc_receptor: String,
    pub fecha_emision: DateTime<Utc>,
    pub monto_total: Decimal,
    pub estado: EstadoFactura,
    pub xml_generado: Option<String>,
    pub xml_firmado: Option<String>,
    pub intentos_envio: i32,
    pub ultimo_error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Factura {
    pub fn esta_en_estado_final(&self) -> bool {
        self.estado.is_terminal()
    }
}
