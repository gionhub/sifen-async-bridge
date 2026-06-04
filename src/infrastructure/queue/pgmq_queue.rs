use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct PgmqQueue {
    queue_name: String,
}

impl PgmqQueue {
    pub fn new(queue_name: impl Into<String>) -> Self {
        Self {
            queue_name: queue_name.into(),
        }
    }

    pub fn queue_name(&self) -> &str {
        &self.queue_name
    }

    pub async fn send_in_tx(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        payload: &FacturaJobPayload,
    ) -> Result<i64, AppError> {
        if self.queue_name.trim().is_empty() {
            return Err(AppError::queue_unavailable());
        }

        if self.queue_name != "sifen_jobs" {
            return Err(AppError::queue_unavailable());
        }

        let payload_json = payload.to_json_string()?;

        let msg_id = sqlx::query_scalar::<_, i64>(
            r#"
            SELECT pgmq.send($1, $2::jsonb)
            "#,
        )
        .bind(&self.queue_name)
        .bind(payload_json)
        .fetch_one(&mut **tx)
        .await
        .map_err(|_| AppError::queue_unavailable())?;

        Ok(msg_id)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FacturaJobPayload {
    pub factura_id: i64,
    pub trace_id: Uuid,
    pub attempt: i32,
    pub created_at: DateTime<Utc>,
}

impl FacturaJobPayload {
    pub fn new(factura_id: i64, trace_id: Uuid) -> Self {
        Self {
            factura_id,
            trace_id,
            attempt: 0,
            created_at: Utc::now(),
        }
    }

    pub fn to_json_string(&self) -> Result<String, AppError> {
        serde_json::to_string(self).map_err(|_| {
            AppError::internal_with_message("No fue posible serializar el payload interno de cola.")
        })
    }

    pub fn contains_forbidden_secret_markers(&self) -> bool {
        let json = self.to_json_string().unwrap_or_default().to_lowercase();

        [
            "database_url",
            "sifen_cert_password",
            "password",
            "cert",
            "xml_firmado",
            "xmlfirmado",
            "stack trace",
        ]
        .iter()
        .any(|marker| json.contains(marker))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factura_job_payload_debe_iniciar_en_attempt_cero() {
        let trace_id =
            Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").expect("trace_id valido");

        let payload = FacturaJobPayload::new(1001, trace_id);

        assert_eq!(payload.factura_id, 1001);
        assert_eq!(payload.trace_id, trace_id);
        assert_eq!(payload.attempt, 0);
    }

    #[test]
    fn factura_job_payload_debe_serializarse_en_camel_case() {
        let trace_id =
            Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").expect("trace_id valido");

        let payload = FacturaJobPayload::new(1001, trace_id);
        let json = payload.to_json_string().expect("payload serializable");

        assert!(json.contains("\"facturaId\":1001"));
        assert!(json.contains("\"traceId\":\"550e8400-e29b-41d4-a716-446655440000\""));
        assert!(json.contains("\"attempt\":0"));
        assert!(json.contains("\"createdAt\""));
    }

    #[test]
    fn factura_job_payload_no_debe_contener_secretos() {
        let trace_id =
            Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").expect("trace_id valido");

        let payload = FacturaJobPayload::new(1001, trace_id);

        assert!(!payload.contains_forbidden_secret_markers());
    }

    #[test]
    fn pgmq_queue_debe_exponer_nombre_de_cola() {
        let queue = PgmqQueue::new("sifen_jobs");

        assert_eq!(queue.queue_name(), "sifen_jobs");
    }
}
