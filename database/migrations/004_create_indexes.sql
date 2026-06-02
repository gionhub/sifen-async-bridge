-- database/migrations/004_create_indexes.sql
-- Fase DB-04: Creacion de indices tecnicos y de consulta.
-- Proyecto: sifen-async-bridge
-- Motor objetivo: PostgreSQL 18
--
-- Reglas:
-- - Crear indices solo sobre tablas propias del schema sifen.
-- - No crear indices sobre objetos internos de pgmq.
-- - No crear objetos en public.
-- - No modificar tablas, columnas, constraints ni datos.
-- - No crear indices unicos salvo aprobacion explicita.
--
-- Nota:
-- No se define search_path porque todos los objetos se referencian
-- con nombre calificado por schema.

CREATE INDEX IF NOT EXISTS idx_facturas_estado_created_at
ON sifen.facturas (estado, created_at);

CREATE INDEX IF NOT EXISTS idx_facturas_fecha_emision
ON sifen.facturas (fecha_emision);

CREATE INDEX IF NOT EXISTS idx_facturas_numero_factura
ON sifen.facturas (numero_factura);

CREATE INDEX IF NOT EXISTS idx_factura_eventos_id_factura_created_at
ON sifen.factura_eventos (id_factura, created_at);

CREATE INDEX IF NOT EXISTS idx_factura_eventos_trace_id_not_null
ON sifen.factura_eventos (trace_id)
WHERE trace_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_factura_eventos_proceso_origen_created_at
ON sifen.factura_eventos (proceso_origen, created_at);

CREATE INDEX IF NOT EXISTS idx_factura_eventos_estado_nuevo_created_at
ON sifen.factura_eventos (estado_nuevo, created_at);