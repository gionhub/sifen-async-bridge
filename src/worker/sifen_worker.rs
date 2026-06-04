use std::time::Duration;

use tokio::time::sleep;
use tracing::{error, info, warn};

use crate::{
    app::AppState,
    application::factura_state_service::FacturaStateService,
    domain::{estado_factura::EstadoFactura, proceso_origen::ProcesoOrigen},
    error::AppError,
    infrastructure::db::factura_repository::FacturaRepository,
};

#[derive(Clone)]
pub struct SifenWorker {
    state: AppState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessOnceResult {
    NoMessage,
    Processed {
        factura_id: i64,
        msg_id: i64,
    },
    Skipped {
        factura_id: Option<i64>,
        msg_id: i64,
        reason: String,
    },
}

impl SifenWorker {
    pub fn new(state: AppState) -> Self {
        Self { state }
    }

    pub async fn run_forever(self) {
        let poll_interval =
            Duration::from_secs(self.state.config.sifen_worker_poll_interval_seconds);

        info!(
            queue_name = %self.state.queue.queue_name(),
            poll_interval_seconds = self.state.config.sifen_worker_poll_interval_seconds,
            visibility_timeout_seconds = self.state.config.sifen_worker_visibility_timeout_seconds,
            "Worker SIFEN iniciado"
        );

        loop {
            match self.process_once().await {
                Ok(ProcessOnceResult::NoMessage) => {
                    sleep(poll_interval).await;
                }
                Ok(ProcessOnceResult::Processed { factura_id, msg_id }) => {
                    info!(
                        factura_id,
                        msg_id,
                        operation = "worker_process_once",
                        "Mensaje procesado correctamente por worker SIFEN"
                    );
                }
                Ok(ProcessOnceResult::Skipped {
                    factura_id,
                    msg_id,
                    reason,
                }) => {
                    warn!(
                        factura_id,
                        msg_id,
                        reason = %reason,
                        operation = "worker_process_once",
                        "Mensaje omitido por worker SIFEN"
                    );
                }
                Err(err) => {
                    error!(
                        error = ?err,
                        operation = "worker_process_once",
                        "Error controlado procesando mensaje del worker SIFEN"
                    );

                    sleep(poll_interval).await;
                }
            }
        }
    }

    pub async fn process_once(&self) -> Result<ProcessOnceResult, AppError> {
        let visibility_timeout_seconds = i32::try_from(
            self.state.config.sifen_worker_visibility_timeout_seconds,
        )
        .map_err(|_| {
            AppError::config_error(
                "SIFEN_WORKER_VISIBILITY_TIMEOUT_SECONDS excede el valor permitido.",
            )
        })?;

        let Some(message) = self
            .state
            .queue
            .read_one(&self.state.pool, visibility_timeout_seconds)
            .await?
        else {
            return Ok(ProcessOnceResult::NoMessage);
        };

        let msg_id = message.msg_id;
        let payload = message.message;
        let factura_id = payload.factura_id;
        let trace_id = payload.trace_id;
        let attempt = payload.attempt;

        info!(
            trace_id = %trace_id,
            factura_id,
            msg_id,
            attempt,
            queue_name = %self.state.queue.queue_name(),
            operation = "worker_process_once",
            "Mensaje leido desde sifen_jobs"
        );

        let Some(factura) = FacturaRepository::find_by_id(&self.state.pool, factura_id).await?
        else {
            warn!(
                trace_id = %trace_id,
                factura_id,
                msg_id,
                attempt,
                operation = "worker_process_once",
                "Factura referenciada por mensaje no existe"
            );

            return Ok(ProcessOnceResult::Skipped {
                factura_id: Some(factura_id),
                msg_id,
                reason: "Factura inexistente para el mensaje recibido.".to_string(),
            });
        };

        let estado_actual = factura.estado.parse::<EstadoFactura>().map_err(|_| {
            AppError::internal_with_message("Estado de factura persistido no reconocido.")
        })?;

        if estado_actual != EstadoFactura::Recibida {
            warn!(
                trace_id = %trace_id,
                factura_id,
                msg_id,
                attempt,
                estado_actual = %estado_actual,
                operation = "worker_process_once",
                "Factura no esta en estado Recibida; no se ejecuta transicion del worker"
            );

            return Ok(ProcessOnceResult::Skipped {
                factura_id: Some(factura_id),
                msg_id,
                reason: format!("Factura en estado {estado_actual}; se esperaba Recibida."),
            });
        }

        let mut tx = self.state.pool.begin().await.map_err(AppError::from)?;

        FacturaStateService::transicionar_estado_factura(
            &mut tx,
            factura_id,
            EstadoFactura::Recibida,
            EstadoFactura::EnProcesoFirma,
            ProcesoOrigen::WorkerPgmq,
            "El worker tomo la factura desde la cola sifen_jobs.",
            Some(attempt),
            None,
            None,
            trace_id,
        )
        .await?;

        tx.commit().await.map_err(AppError::from)?;

        self.state.queue.delete(&self.state.pool, msg_id).await?;

        info!(
            trace_id = %trace_id,
            factura_id,
            msg_id,
            attempt,
            estado_anterior = %EstadoFactura::Recibida,
            estado_nuevo = %EstadoFactura::EnProcesoFirma,
            proceso_origen = %ProcesoOrigen::WorkerPgmq,
            operation = "worker_process_once",
            "Factura transicionada correctamente por worker SIFEN"
        );

        Ok(ProcessOnceResult::Processed { factura_id, msg_id })
    }
}
