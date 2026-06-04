use std::{path::PathBuf, time::Duration};

use tokio::time::sleep;
use tracing::{error, info, warn};

use crate::{
    app::AppState,
    application::factura_state_service::FacturaStateService,
    domain::{estado_factura::EstadoFactura, proceso_origen::ProcesoOrigen},
    error::AppError,
    infrastructure::{
        db::factura_repository::FacturaRepository,
        signer::xades_simulated_signer::{XadesSimulatedSigner, XadesSimulatedSignerConfig},
        xml::factura_xml_builder::{FacturaXmlBuilder, FacturaXmlData},
    },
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

        match estado_actual {
            EstadoFactura::Recibida => {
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

                info!(
                    trace_id = %trace_id,
                    factura_id,
                    msg_id,
                    attempt,
                    estado_anterior = %EstadoFactura::Recibida,
                    estado_nuevo = %EstadoFactura::EnProcesoFirma,
                    proceso_origen = %ProcesoOrigen::WorkerPgmq,
                    operation = "worker_process_once",
                    "Factura transicionada a EnProcesoFirma por worker SIFEN"
                );
            }
            EstadoFactura::EnProcesoFirma => {
                info!(
                    trace_id = %trace_id,
                    factura_id,
                    msg_id,
                    attempt,
                    estado_actual = %EstadoFactura::EnProcesoFirma,
                    operation = "worker_process_once",
                    "Factura ya esta en EnProcesoFirma; se continua con XML y firma simulada"
                );
            }
            EstadoFactura::Firmada => {
                self.state.queue.delete(&self.state.pool, msg_id).await?;

                return Ok(ProcessOnceResult::Skipped {
                    factura_id: Some(factura_id),
                    msg_id,
                    reason: "Factura ya firmada; mensaje descartado de forma controlada."
                        .to_string(),
                });
            }
            _ => {
                warn!(
                    trace_id = %trace_id,
                    factura_id,
                    msg_id,
                    attempt,
                    estado_actual = %estado_actual,
                    operation = "worker_process_once",
                    "Factura no esta en un estado procesable por Backend-06"
                );

                return Ok(ProcessOnceResult::Skipped {
                    factura_id: Some(factura_id),
                    msg_id,
                    reason: format!(
                        "Factura en estado {estado_actual}; se esperaba Recibida o EnProcesoFirma."
                    ),
                });
            }
        }

        let xml_data = FacturaXmlData {
            id_factura: factura.id_factura,
            numero_factura: factura.numero_factura.clone(),
            ruc_emisor: factura.ruc_emisor.clone(),
            ruc_receptor: factura.ruc_receptor.clone(),
            fecha_emision: factura.fecha_emision,
            monto_total: factura.monto_total,
        };

        let xml_generado = FacturaXmlBuilder::build(&xml_data)?;

        let signer = XadesSimulatedSigner::new(XadesSimulatedSignerConfig {
            cert_path: PathBuf::from(&self.state.config.sifen_cert_path),
            cert_password: self.state.config.sifen_cert_password.clone(),
        });

        let xml_firmado = signer.sign(&xml_generado)?;

        let mut tx = self.state.pool.begin().await.map_err(AppError::from)?;

        FacturaRepository::guardar_xml_generado(&mut tx, factura_id, &xml_generado).await?;

        FacturaRepository::guardar_xml_firmado(&mut tx, factura_id, &xml_firmado).await?;

        FacturaStateService::transicionar_estado_factura(
            &mut tx,
            factura_id,
            EstadoFactura::EnProcesoFirma,
            EstadoFactura::Firmada,
            ProcesoOrigen::FirmaDigitalSimulada,
            "XML generado y firmado correctamente mediante firma digital simulada.",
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
            estado_anterior = %EstadoFactura::EnProcesoFirma,
            estado_nuevo = %EstadoFactura::Firmada,
            proceso_origen = %ProcesoOrigen::FirmaDigitalSimulada,
            operation = "xml_and_sign",
            "Factura firmada correctamente por worker SIFEN"
        );

        Ok(ProcessOnceResult::Processed { factura_id, msg_id })
    }
}
