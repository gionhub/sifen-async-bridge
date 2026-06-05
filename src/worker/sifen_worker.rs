use std::{path::PathBuf, time::Duration};

use tokio::time::sleep;
use tracing::{error, info, warn};

use crate::{
    app::AppState,
    application::factura_state_service::FacturaStateService,
    domain::{estado_factura::EstadoFactura, proceso_origen::ProcesoOrigen},
    error::AppError,
    infrastructure::{
        db::{
            factura_evento_repository::FacturaEventoRepository,
            factura_repository::FacturaRepository,
        },
        http::sifen_simulator_client::{
            calcular_backoff_seconds, SifenSimulatorClient, SimulatorOutcome, SimulatorRequest,
        },
        queue::pgmq_queue::{DlqPayload, FacturaJobPayload},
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
                info!(
                    trace_id = %trace_id,
                    factura_id,
                    msg_id,
                    attempt,
                    estado_actual = %EstadoFactura::Firmada,
                    operation = "worker_process_once",
                    "Factura ya esta Firmada; se continua con envio al simulador SET/SIFEN"
                );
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

        self.enviar_factura_firmada_al_simulador(factura_id, msg_id, attempt, trace_id, xml_firmado)
            .await
    }

    async fn enviar_factura_firmada_al_simulador(
        &self,
        factura_id: i64,
        msg_id: i64,
        attempt: i32,
        trace_id: uuid::Uuid,
        xml_firmado: String,
    ) -> Result<ProcessOnceResult, AppError> {
        let mut tx = self.state.pool.begin().await.map_err(AppError::from)?;

        FacturaStateService::transicionar_estado_factura(
            &mut tx,
            factura_id,
            EstadoFactura::Firmada,
            EstadoFactura::EnviadaSET,
            ProcesoOrigen::EnvioSimuladorSet,
            "Factura firmada enviada al simulador local SET/SIFEN.",
            Some(attempt),
            None,
            None,
            trace_id,
        )
        .await?;

        tx.commit().await.map_err(AppError::from)?;

        let client = SifenSimulatorClient::new(
            self.state.config.sifen_simulator_url.clone(),
            self.state.config.sifen_simulator_timeout_seconds,
        )?;

        let outcome = client
            .enviar_xml_firmado(
                SimulatorRequest {
                    factura_id,
                    trace_id,
                    xml_firmado,
                },
                trace_id,
            )
            .await?;

        match outcome {
            SimulatorOutcome::Accepted => {
                let mut tx = self.state.pool.begin().await.map_err(AppError::from)?;

                FacturaRepository::limpiar_error_envio(&mut tx, factura_id).await?;

                FacturaStateService::transicionar_estado_factura(
                    &mut tx,
                    factura_id,
                    EstadoFactura::EnviadaSET,
                    EstadoFactura::Aprobada,
                    ProcesoOrigen::SimuladorSetRespuesta200,
                    "Factura aprobada por simulador local SET/SIFEN con respuesta 200 OK.",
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
                    estado_anterior = %EstadoFactura::EnviadaSET,
                    estado_nuevo = %EstadoFactura::Aprobada,
                    proceso_origen = %ProcesoOrigen::SimuladorSetRespuesta200,
                    operation = "send_to_sifen_simulator",
                    "Factura aprobada por simulador local SET/SIFEN"
                );

                Ok(ProcessOnceResult::Processed { factura_id, msg_id })
            }
            SimulatorOutcome::Rejected { status, reason } => {
                let mut tx = self.state.pool.begin().await.map_err(AppError::from)?;

                FacturaRepository::registrar_intento_envio(&mut tx, factura_id, attempt, &reason)
                    .await?;

                FacturaStateService::transicionar_estado_factura(
                    &mut tx,
                    factura_id,
                    EstadoFactura::EnviadaSET,
                    EstadoFactura::Rechazada,
                    ProcesoOrigen::SimuladorSetRechazoFuncional,
                    "Factura rechazada funcionalmente por simulador local SET/SIFEN.",
                    Some(attempt),
                    Some(&format!("HTTP_{status}")),
                    Some(&reason),
                    trace_id,
                )
                .await?;

                tx.commit().await.map_err(AppError::from)?;

                self.state.queue.delete(&self.state.pool, msg_id).await?;

                warn!(
                    trace_id = %trace_id,
                    factura_id,
                    msg_id,
                    attempt,
                    simulator_status = status,
                    reason = %reason,
                    estado_anterior = %EstadoFactura::EnviadaSET,
                    estado_nuevo = %EstadoFactura::Rechazada,
                    proceso_origen = %ProcesoOrigen::SimuladorSetRechazoFuncional,
                    operation = "send_to_sifen_simulator",
                    "Factura rechazada funcionalmente por simulador local SET/SIFEN; no se reintentara ni se enviara a DLQ"
                );

                Ok(ProcessOnceResult::Processed { factura_id, msg_id })
            }
            SimulatorOutcome::TechnicalFailure { reason } => {
                let next_attempt = attempt + 1;
                let max_retries =
                    i32::try_from(self.state.config.sifen_max_retries).map_err(|_| {
                        AppError::internal_with_message(
                            "No fue posible convertir SIFEN_MAX_RETRIES a entero valido.",
                        )
                    })?;

                let mut tx = self.state.pool.begin().await.map_err(AppError::from)?;

                FacturaRepository::registrar_intento_envio(
                    &mut tx,
                    factura_id,
                    next_attempt,
                    &reason,
                )
                .await?;

                if next_attempt >= max_retries {
                    let dlq_payload = DlqPayload {
                        factura_id,
                        trace_id,
                        attempt: next_attempt,
                        failed_at: chrono::Utc::now(),
                        reason: reason.clone(),
                    };

                    FacturaStateService::transicionar_estado_factura(
                        &mut tx,
                        factura_id,
                        EstadoFactura::EnviadaSET,
                        EstadoFactura::Error,
                        ProcesoOrigen::DlqHandler,
                        "Factura enviada a DLQ tras superar los intentos maximos por fallo tecnico del simulador local SET/SIFEN.",
                        Some(next_attempt),
                        Some("SIMULATOR_TECHNICAL_FAILURE_MAX_RETRIES"),
                        Some(&reason),
                        trace_id,
                    )
                    .await?;

                    let dlq_msg_id = self
                        .state
                        .queue
                        .send_to_dlq_in_tx(&mut tx, &self.state.config.sifen_dlq_name, &dlq_payload)
                        .await?;

                    tx.commit().await.map_err(AppError::from)?;

                    self.state.queue.delete(&self.state.pool, msg_id).await?;

                    error!(
                        trace_id = %trace_id,
                        factura_id,
                        msg_id,
                        dlq_msg_id,
                        attempt,
                        next_attempt,
                        max_retries,
                        reason = %reason,
                        estado_anterior = %EstadoFactura::EnviadaSET,
                        estado_nuevo = %EstadoFactura::Error,
                        proceso_origen = %ProcesoOrigen::DlqHandler,
                        operation = "send_to_sifen_simulator",
                        "Fallo tecnico supero el maximo de intentos; factura enviada a DLQ"
                    );

                    return Ok(ProcessOnceResult::Processed { factura_id, msg_id });
                }

                let backoff_seconds = calcular_backoff_seconds(next_attempt as u32);

                let delay_seconds = i32::try_from(backoff_seconds).map_err(|_| {
                    AppError::internal_with_message(
                        "No fue posible convertir el backoff tecnico a segundos.",
                    )
                })?;

                let current_payload = FacturaJobPayload {
                    factura_id,
                    trace_id,
                    attempt,
                    created_at: chrono::Utc::now(),
                };

                let retry_payload = FacturaJobPayload::retry_from(&current_payload, next_attempt)?;

                FacturaEventoRepository::insert_evento_informativo(
                    &mut tx,
                    factura_id,
                    EstadoFactura::EnviadaSET,
                    ProcesoOrigen::RetryHandler,
                    "Fallo tecnico del simulador local SET/SIFEN; se reencola factura para reintento con backoff.",
                    Some(next_attempt),
                    Some("SIMULATOR_TECHNICAL_FAILURE"),
                    Some(&reason),
                    trace_id,
                )
                .await?;

                let retry_msg_id = self
                    .state
                    .queue
                    .send_retry_in_tx(&mut tx, &retry_payload, delay_seconds)
                    .await?;

                tx.commit().await.map_err(AppError::from)?;

                self.state.queue.delete(&self.state.pool, msg_id).await?;

                warn!(
                    trace_id = %trace_id,
                    factura_id,
                    msg_id,
                    retry_msg_id,
                    attempt,
                    next_attempt,
                    max_retries,
                    backoff_seconds,
                    reason = %reason,
                    estado_actual = %EstadoFactura::EnviadaSET,
                    proceso_origen = %ProcesoOrigen::RetryHandler,
                    operation = "send_to_sifen_simulator",
                    "Fallo tecnico recibido; factura reencolada para reintento con backoff"
                );

                Ok(ProcessOnceResult::Processed { factura_id, msg_id })
            }
        }
    }
}
