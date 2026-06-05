use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Postgres, Row, Transaction};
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
        self.ensure_official_queue()?;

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

    pub async fn send_retry_in_tx(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        payload: &FacturaJobPayload,
        delay_seconds: i32,
    ) -> Result<i64, AppError> {
        self.ensure_official_queue()?;

        if delay_seconds <= 0 {
            return Err(AppError::queue_unavailable());
        }

        let payload_json = payload.to_json_string()?;

        let msg_id = sqlx::query_scalar::<_, i64>(
            r#"
            SELECT pgmq.send($1, $2::jsonb, $3)
            "#,
        )
        .bind(&self.queue_name)
        .bind(payload_json)
        .bind(delay_seconds)
        .fetch_one(&mut **tx)
        .await
        .map_err(|_| AppError::queue_unavailable())?;

        Ok(msg_id)
    }
    pub async fn send_to_dlq_in_tx(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        dlq_name: &str,
        payload: &DlqPayload,
    ) -> Result<i64, AppError> {
        ensure_official_dlq(dlq_name)?;

        let payload_json =
            serde_json::to_string(payload).map_err(|_| AppError::queue_unavailable())?;

        let msg_id = sqlx::query_scalar::<_, i64>(
            r#"
            SELECT pgmq.send($1, $2::jsonb)
            "#,
        )
        .bind(dlq_name)
        .bind(payload_json)
        .fetch_one(&mut **tx)
        .await
        .map_err(|_| AppError::queue_unavailable())?;

        Ok(msg_id)
    }
    pub async fn read_one(
        &self,
        pool: &PgPool,
        visibility_timeout_seconds: i32,
    ) -> Result<Option<PgmqMessage<FacturaJobPayload>>, AppError> {
        self.ensure_official_queue()?;

        if visibility_timeout_seconds <= 0 {
            return Err(AppError::queue_unavailable());
        }

        let row = sqlx::query(
            r#"
            SELECT
                msg_id,
                read_ct,
                enqueued_at,
                vt,
                message::text AS message_json
            FROM pgmq.read($1, $2, 1)
            "#,
        )
        .bind(&self.queue_name)
        .bind(visibility_timeout_seconds)
        .fetch_optional(pool)
        .await
        .map_err(|_| AppError::queue_unavailable())?;

        let Some(row) = row else {
            return Ok(None);
        };

        let msg_id = row
            .try_get::<i64, _>("msg_id")
            .map_err(|_| AppError::queue_unavailable())?;

        let read_ct = row
            .try_get::<i32, _>("read_ct")
            .map_err(|_| AppError::queue_unavailable())?;

        let enqueued_at = row
            .try_get::<DateTime<Utc>, _>("enqueued_at")
            .map_err(|_| AppError::queue_unavailable())?;

        let vt = row
            .try_get::<DateTime<Utc>, _>("vt")
            .map_err(|_| AppError::queue_unavailable())?;

        let message_json = row
            .try_get::<String, _>("message_json")
            .map_err(|_| AppError::queue_unavailable())?;

        let message = FacturaJobPayload::from_json_str(&message_json)?;

        Ok(Some(PgmqMessage {
            msg_id,
            read_ct,
            enqueued_at,
            vt,
            message,
        }))
    }

    pub async fn delete(&self, pool: &PgPool, msg_id: i64) -> Result<(), AppError> {
        self.ensure_official_queue()?;

        if msg_id <= 0 {
            return Err(AppError::queue_unavailable());
        }

        let deleted = sqlx::query_scalar::<_, bool>(
            r#"
            SELECT pgmq.delete($1, $2)
            "#,
        )
        .bind(&self.queue_name)
        .bind(msg_id)
        .fetch_one(pool)
        .await
        .map_err(|_| AppError::queue_unavailable())?;

        if !deleted {
            return Err(AppError::queue_unavailable());
        }

        Ok(())
    }

    fn ensure_official_queue(&self) -> Result<(), AppError> {
        if self.queue_name.trim().is_empty() {
            return Err(AppError::queue_unavailable());
        }

        if self.queue_name != "sifen_jobs" {
            return Err(AppError::queue_unavailable());
        }

        Ok(())
    }
}

fn ensure_official_dlq(dlq_name: &str) -> Result<(), AppError> {
    if dlq_name != "sifen_dlq" {
        return Err(AppError::queue_unavailable());
    }

    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DlqPayload {
    pub factura_id: i64,
    pub trace_id: Uuid,
    pub attempt: i32,
    pub failed_at: DateTime<Utc>,
    pub reason: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PgmqMessage<T> {
    pub msg_id: i64,
    pub read_ct: i32,
    pub enqueued_at: DateTime<Utc>,
    pub vt: DateTime<Utc>,
    pub message: T,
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

    pub fn retry_from(original: &Self, next_attempt: i32) -> Result<Self, AppError> {
        if next_attempt <= original.attempt {
            return Err(AppError::queue_unavailable());
        }

        if next_attempt <= 0 {
            return Err(AppError::queue_unavailable());
        }

        Ok(Self {
            factura_id: original.factura_id,
            trace_id: original.trace_id,
            attempt: next_attempt,
            created_at: Utc::now(),
        })
    }
    pub fn to_json_string(&self) -> Result<String, AppError> {
        serde_json::to_string(self).map_err(|_| {
            AppError::internal_with_message("No fue posible serializar el payload interno de cola.")
        })
    }

    pub fn from_json_str(value: &str) -> Result<Self, AppError> {
        serde_json::from_str(value).map_err(|_| {
            AppError::internal_with_message(
                "No fue posible deserializar el payload interno de cola.",
            )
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
    fn factura_job_payload_debe_deserializarse_desde_json_camel_case() {
        let json = r#"{
            "facturaId": 1001,
            "traceId": "550e8400-e29b-41d4-a716-446655440000",
            "attempt": 0,
            "createdAt": "2026-06-04T14:47:13.501756400Z"
        }"#;

        let payload = FacturaJobPayload::from_json_str(json).expect("payload debe deserializarse");

        assert_eq!(payload.factura_id, 1001);
        assert_eq!(payload.attempt, 0);
        assert_eq!(
            payload.trace_id,
            Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").expect("trace_id valido")
        );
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

    #[test]
    fn pgmq_message_debe_conservar_metadata_y_payload() {
        let trace_id =
            Uuid::parse_str("550e8400-e29b-41d4-a716-446655440000").expect("trace_id valido");
        let payload = FacturaJobPayload::new(1001, trace_id);
        let now = Utc::now();

        let message = PgmqMessage {
            msg_id: 10,
            read_ct: 1,
            enqueued_at: now,
            vt: now,
            message: payload.clone(),
        };

        assert_eq!(message.msg_id, 10);
        assert_eq!(message.read_ct, 1);
        assert_eq!(message.message, payload);
    }

    #[test]
    fn factura_job_payload_retry_incrementa_attempt() {
        let original = FacturaJobPayload::new(
            1001,
            Uuid::parse_str("00000000-0000-4000-8000-000000000001").expect("uuid valido"),
        );

        let retry = FacturaJobPayload::retry_from(&original, 1).expect("payload retry valido");

        assert_eq!(retry.factura_id, original.factura_id);
        assert_eq!(retry.trace_id, original.trace_id);
        assert_eq!(retry.attempt, 1);
        assert!(retry.created_at >= original.created_at);
    }

    #[test]
    fn factura_job_payload_retry_rechaza_attempt_no_incremental() {
        let original = FacturaJobPayload::new(
            1001,
            Uuid::parse_str("00000000-0000-4000-8000-000000000001").expect("uuid valido"),
        );

        let same_attempt = FacturaJobPayload::retry_from(&original, 0);
        assert!(same_attempt.is_err());

        let negative_attempt = FacturaJobPayload::retry_from(&original, -1);
        assert!(negative_attempt.is_err());
    }

    #[test]
    fn factura_job_payload_retry_no_debe_contener_secretos() {
        let original = FacturaJobPayload::new(
            1001,
            Uuid::parse_str("00000000-0000-4000-8000-000000000001").expect("uuid valido"),
        );

        let retry = FacturaJobPayload::retry_from(&original, 1).expect("payload retry valido");

        let json = retry.to_json_string().expect("payload retry serializable");

        assert!(json.contains("\"attempt\":1"));
        assert!(!json.contains("DATABASE_URL"));
        assert!(!json.contains("SIFEN_CERT_PASSWORD"));
        assert!(!json.contains("xmlFirmado"));
        assert!(!json.contains("password"));
        assert!(!json.contains("postgres://"));
        assert!(!json.contains("BEGIN PRIVATE KEY"));
    }
}
