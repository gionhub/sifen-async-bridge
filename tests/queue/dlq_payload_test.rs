use chrono::{DateTime, Utc};
use sifen_async_bridge::infrastructure::queue::pgmq_queue::DlqPayload;
use uuid::Uuid;

fn dlq_payload_fixture() -> DlqPayload {
    DlqPayload {
        factura_id: 1001,
        trace_id: Uuid::parse_str("00000000-0000-4000-8000-000000000001").expect("uuid valido"),
        attempt: 5,
        failed_at: DateTime::parse_from_rfc3339("2026-06-04T10:00:00Z")
            .expect("fecha valida")
            .with_timezone(&Utc),
        reason: "simulator_timeout".to_string(),
    }
}

#[test]
fn dlq_payload_debe_serializarse_en_camel_case() {
    let payload = dlq_payload_fixture();

    let json = serde_json::to_value(&payload).expect("payload dlq serializable");

    assert_eq!(json["facturaId"], 1001);
    assert_eq!(json["attempt"], 5);
    assert_eq!(json["reason"], "simulator_timeout");
    assert!(json.get("failedAt").is_some());
    assert!(json.get("traceId").is_some());
}

#[test]
fn dlq_payload_no_debe_contener_secretos() {
    let payload = dlq_payload_fixture();

    let json = serde_json::to_string(&payload).expect("payload dlq serializable");

    assert!(!json.contains("DATABASE_URL"));
    assert!(!json.contains("SIFEN_CERT_PASSWORD"));
    assert!(!json.contains("xmlFirmado"));
    assert!(!json.contains("password"));
    assert!(!json.contains("postgres://"));
    assert!(!json.contains("BEGIN PRIVATE KEY"));
}

#[test]
fn dlq_payload_debe_deserializarse_desde_json_camel_case() {
    let json = r#"{
        "facturaId": 1001,
        "traceId": "00000000-0000-4000-8000-000000000001",
        "attempt": 5,
        "failedAt": "2026-06-04T10:00:00Z",
        "reason": "simulator_timeout"
    }"#;

    let payload: DlqPayload = serde_json::from_str(json).expect("payload dlq valido");

    assert_eq!(payload.factura_id, 1001);
    assert_eq!(payload.attempt, 5);
    assert_eq!(payload.reason, "simulator_timeout");
}
