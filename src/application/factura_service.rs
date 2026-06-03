use sqlx::PgPool;
use validator::Validate;

use crate::api::dto::factura_dto::{
    CreateFacturaRequest, CreateFacturaResponse, FacturaEventoResponse, FacturaEventosListResponse,
    FacturaStatusResponse,
};
use crate::error::AppError;
use crate::infrastructure::db::factura_evento_repository::{
    FacturaEventoRepository, FacturaEventoRow,
};
use crate::infrastructure::db::factura_repository::{FacturaRepository, FacturaRow};

pub struct FacturaService;

impl FacturaService {
    pub async fn preparar_recepcion_factura(
        request: CreateFacturaRequest,
    ) -> Result<CreateFacturaResponse, AppError> {
        request
            .validate()
            .map_err(|err| AppError::Validation(err.to_string()))?;

        Err(AppError::service_not_ready_with_message(
            "Backend-03 deja POST /facturas preparado, pero la recepcion funcional queda bloqueada hasta Backend-04 para garantizar insert + evento inicial + enqueue transaccional en pgmq.",
        ))
    }

    pub async fn obtener_factura(
        pool: &PgPool,
        id_factura: i64,
    ) -> Result<FacturaStatusResponse, AppError> {
        let factura = FacturaRepository::find_by_id(pool, id_factura)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Factura {} no encontrada.", id_factura)))?;

        Ok(Self::map_factura_status(factura))
    }

    pub async fn obtener_eventos(
        pool: &PgPool,
        id_factura: i64,
    ) -> Result<FacturaEventosListResponse, AppError> {
        let factura_exists = FacturaRepository::find_by_id(pool, id_factura).await?;

        if factura_exists.is_none() {
            return Err(AppError::NotFound(format!(
                "Factura {} no encontrada.",
                id_factura
            )));
        }

        let eventos = FacturaEventoRepository::find_by_factura_id(pool, id_factura).await?;

        Ok(FacturaEventosListResponse {
            factura_id: id_factura,
            eventos: eventos.into_iter().map(Self::map_evento).collect(),
        })
    }

    fn map_factura_status(row: FacturaRow) -> FacturaStatusResponse {
        FacturaStatusResponse {
            factura_id: row.id_factura,
            numero_factura: row.numero_factura,
            ruc_emisor: row.ruc_emisor,
            ruc_receptor: row.ruc_receptor,
            fecha_emision: row.fecha_emision,
            monto_total: row.monto_total,
            estado: row.estado,
            intentos_envio: row.intentos_envio,
            trace_id: row.trace_id,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }

    fn map_evento(row: FacturaEventoRow) -> FacturaEventoResponse {
        FacturaEventoResponse {
            factura_evento_id: row.id_factura_evento,
            factura_id: row.id_factura,
            estado_anterior: row.estado_anterior,
            estado_nuevo: row.estado_nuevo,
            proceso_origen: row.proceso_origen,
            descripcion: row.descripcion,
            intento: row.intento,
            error_codigo: row.error_codigo,
            error_detalle: row.error_detalle,
            trace_id: row.trace_id,
            created_at: row.created_at,
        }
    }
}
