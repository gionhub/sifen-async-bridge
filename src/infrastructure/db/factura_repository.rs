use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::api::dto::factura_dto::CreateFacturaRequest;
use crate::domain::estado_factura::EstadoFactura;
use crate::error::AppError;

#[derive(Debug, Clone, FromRow)]
pub struct FacturaRow {
    pub id_factura: i64,
    pub numero_factura: String,
    pub ruc_emisor: String,
    pub ruc_receptor: String,
    pub fecha_emision: DateTime<Utc>,
    pub monto_total: Decimal,
    pub estado: String,
    pub intentos_envio: i32,
    pub trace_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct FacturaRepository;

impl FacturaRepository {
    pub async fn find_by_id(
        pool: &PgPool,
        id_factura: i64,
    ) -> Result<Option<FacturaRow>, AppError> {
        let factura = sqlx::query_as::<_, FacturaRow>(
            r#"
            SELECT
                id_factura,
                numero_factura,
                ruc_emisor,
                ruc_receptor,
                fecha_emision,
                monto_total,
                estado,
                intentos_envio,
                trace_id,
                created_at,
                updated_at
            FROM sifen.facturas
            WHERE id_factura = $1
            "#,
        )
        .bind(id_factura)
        .fetch_optional(pool)
        .await
        .map_err(AppError::from)?;

        Ok(factura)
    }

    pub async fn insert_recibida(
        tx: &mut Transaction<'_, Postgres>,
        request: &CreateFacturaRequest,
        trace_id: Uuid,
    ) -> Result<FacturaRow, AppError> {
        let factura = sqlx::query_as::<_, FacturaRow>(
            r#"
            INSERT INTO sifen.facturas (
                numero_factura,
                ruc_emisor,
                ruc_receptor,
                fecha_emision,
                monto_total,
                estado,
                intentos_envio,
                trace_id
            )
            VALUES ($1, $2, $3, $4, $5, 'Recibida', 0, $6)
            RETURNING
                id_factura,
                numero_factura,
                ruc_emisor,
                ruc_receptor,
                fecha_emision,
                monto_total,
                estado,
                intentos_envio,
                trace_id,
                created_at,
                updated_at
            "#,
        )
        .bind(&request.numero_factura)
        .bind(&request.ruc_emisor)
        .bind(&request.ruc_receptor)
        .bind(request.fecha_emision)
        .bind(request.monto_total)
        .bind(trace_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(AppError::from)?;

        Ok(factura)
    }

    pub async fn update_estado_condicional(
        tx: &mut Transaction<'_, Postgres>,
        id_factura: i64,
        estado_esperado: EstadoFactura,
        nuevo_estado: EstadoFactura,
    ) -> Result<u64, AppError> {
        let result = sqlx::query(
            r#"
            UPDATE sifen.facturas
            SET
                estado = $3,
                updated_at = now()
            WHERE id_factura = $1
              AND estado = $2
            "#,
        )
        .bind(id_factura)
        .bind(estado_esperado.to_string())
        .bind(nuevo_estado.to_string())
        .execute(&mut **tx)
        .await
        .map_err(AppError::from)?;

        Ok(result.rows_affected())
    }
}
