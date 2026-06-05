use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::domain::estado_factura::EstadoFactura;
use crate::domain::proceso_origen::ProcesoOrigen;
use crate::error::AppError;

#[derive(Debug, Clone, FromRow)]
pub struct FacturaEventoRow {
    pub id_factura_evento: i64,
    pub id_factura: i64,
    pub estado_anterior: Option<String>,
    pub estado_nuevo: String,
    pub proceso_origen: String,
    pub descripcion: String,
    pub intento: i32,
    pub error_codigo: Option<String>,
    pub error_detalle: Option<String>,
    pub trace_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

pub struct FacturaEventoRepository;

impl FacturaEventoRepository {
    pub async fn insert_evento_inicial_recibida(
        tx: &mut Transaction<'_, Postgres>,
        id_factura: i64,
        descripcion: &str,
        trace_id: Uuid,
    ) -> Result<FacturaEventoRow, AppError> {
        let evento = sqlx::query_as::<_, FacturaEventoRow>(
            r#"
            INSERT INTO sifen.factura_eventos (
                id_factura,
                estado_anterior,
                estado_nuevo,
                proceso_origen,
                descripcion,
                intento,
                trace_id
            )
            VALUES (
                $1,
                NULL,
                'Recibida',
                'api_recepcion',
                $2,
                0,
                $3
            )
            RETURNING
                id_factura_evento,
                id_factura,
                estado_anterior,
                estado_nuevo,
                proceso_origen,
                descripcion,
                intento,
                error_codigo,
                error_detalle,
                trace_id,
                created_at
            "#,
        )
        .bind(id_factura)
        .bind(descripcion)
        .bind(trace_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(AppError::from)?;

        Ok(evento)
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn insert_transicion(
        tx: &mut Transaction<'_, Postgres>,
        id_factura: i64,
        estado_anterior: EstadoFactura,
        estado_nuevo: EstadoFactura,
        proceso_origen: ProcesoOrigen,
        descripcion: &str,
        intento: Option<i32>,
        error_codigo: Option<&str>,
        error_detalle: Option<&str>,
        trace_id: Uuid,
    ) -> Result<FacturaEventoRow, AppError> {
        let evento = sqlx::query_as::<_, FacturaEventoRow>(
            r#"
            INSERT INTO sifen.factura_eventos (
                id_factura,
                estado_anterior,
                estado_nuevo,
                proceso_origen,
                descripcion,
                intento,
                error_codigo,
                error_detalle,
                trace_id
            )
            VALUES ($1, $2, $3, $4, $5, COALESCE($6, 0), $7, $8, $9)
            RETURNING
                id_factura_evento,
                id_factura,
                estado_anterior,
                estado_nuevo,
                proceso_origen,
                descripcion,
                intento,
                error_codigo,
                error_detalle,
                trace_id,
                created_at
            "#,
        )
        .bind(id_factura)
        .bind(estado_anterior.to_string())
        .bind(estado_nuevo.to_string())
        .bind(proceso_origen.to_string())
        .bind(descripcion)
        .bind(intento)
        .bind(error_codigo)
        .bind(error_detalle)
        .bind(trace_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(AppError::from)?;

        Ok(evento)
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn insert_evento_informativo(
        tx: &mut Transaction<'_, Postgres>,
        id_factura: i64,
        estado_actual: EstadoFactura,
        proceso_origen: ProcesoOrigen,
        descripcion: &str,
        intento: Option<i32>,
        error_codigo: Option<&str>,
        error_detalle: Option<&str>,
        trace_id: Uuid,
    ) -> Result<FacturaEventoRow, AppError> {
        Self::insert_transicion(
            tx,
            id_factura,
            estado_actual,
            estado_actual,
            proceso_origen,
            descripcion,
            intento,
            error_codigo,
            error_detalle,
            trace_id,
        )
        .await
    }
    pub async fn find_by_factura_id(
        pool: &PgPool,
        id_factura: i64,
    ) -> Result<Vec<FacturaEventoRow>, AppError> {
        let eventos = sqlx::query_as::<_, FacturaEventoRow>(
            r#"
            SELECT
                id_factura_evento,
                id_factura,
                estado_anterior,
                estado_nuevo,
                proceso_origen,
                descripcion,
                intento,
                error_codigo,
                error_detalle,
                trace_id,
                created_at
            FROM sifen.factura_eventos
            WHERE id_factura = $1
            ORDER BY created_at ASC, id_factura_evento ASC
            "#,
        )
        .bind(id_factura)
        .fetch_all(pool)
        .await
        .map_err(|err| {
            tracing::error!(
                error = ?err,
                "Error consultando sifen.factura_eventos por id_factura"
            );
            AppError::from(err)
        })?;

        Ok(eventos)
    }
}
