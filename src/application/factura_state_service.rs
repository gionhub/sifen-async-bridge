use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::domain::estado_factura::EstadoFactura;
use crate::domain::proceso_origen::ProcesoOrigen;
use crate::domain::transitions::is_valid_transition;
use crate::error::AppError;
use crate::infrastructure::db::factura_evento_repository::FacturaEventoRepository;
use crate::infrastructure::db::factura_repository::FacturaRepository;

pub struct FacturaStateService;

impl FacturaStateService {
    #[allow(clippy::too_many_arguments)]
    pub async fn transicionar_estado_factura(
        tx: &mut Transaction<'_, Postgres>,
        id_factura: i64,
        estado_esperado: EstadoFactura,
        nuevo_estado: EstadoFactura,
        proceso_origen: ProcesoOrigen,
        descripcion: &str,
        intento: Option<i32>,
        error_codigo: Option<&str>,
        error_detalle: Option<&str>,
        trace_id: Uuid,
    ) -> Result<(), AppError> {
        if !is_valid_transition(estado_esperado, nuevo_estado) {
            return Err(AppError::Conflict(format!(
                "Transicion de estado no permitida: {} -> {}",
                estado_esperado, nuevo_estado
            )));
        }

        let rows_affected = FacturaRepository::update_estado_condicional(
            tx,
            id_factura,
            estado_esperado,
            nuevo_estado,
        )
        .await?;

        if rows_affected == 0 {
            return Err(AppError::Conflict(
                "No se pudo transicionar la factura porque el estado actual no coincide con estado_esperado.".to_string(),
            ));
        }

        FacturaEventoRepository::insert_transicion(
            tx,
            id_factura,
            estado_esperado,
            nuevo_estado,
            proceso_origen,
            descripcion,
            intento,
            error_codigo,
            error_detalle,
            trace_id,
        )
        .await?;

        Ok(())
    }
}
