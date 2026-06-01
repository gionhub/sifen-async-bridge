-- Fase DB-01: Creacion de la tabla principal de facturas.
-- Proyecto: sifen-async-bridge
-- Motor objetivo: PostgreSQL
--
-- Regla:
-- La tabla propia del dominio debe crearse en el schema sifen.
-- No crear tablas propias del proyecto en public.

CREATE TABLE IF NOT EXISTS sifen.facturas (
    id_factura BIGINT GENERATED ALWAYS AS IDENTITY,
    numero_factura VARCHAR(30) NOT NULL,
    ruc_emisor VARCHAR(20) NOT NULL,
    ruc_receptor VARCHAR(20) NOT NULL,
    fecha_emision TIMESTAMPTZ NOT NULL,
    monto_total NUMERIC(18,2) NOT NULL,
    estado VARCHAR(30) NOT NULL DEFAULT 'Recibida',
    xml_generado TEXT NULL,
    xml_firmado TEXT NULL,
    intentos_envio INTEGER NOT NULL DEFAULT 0,
    ultimo_error TEXT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT pk_facturas PRIMARY KEY (id_factura),

    CONSTRAINT ck_facturas_estado_valido CHECK (
        estado IN (
            'Recibida',
            'EnProcesoFirma',
            'Firmada',
            'EnviadaSET',
            'Aprobada',
            'Rechazada',
            'Error'
        )
    ),

    CONSTRAINT ck_facturas_monto_total_no_negativo CHECK (monto_total >= 0),
    CONSTRAINT ck_facturas_intentos_envio_no_negativo CHECK (intentos_envio >= 0),
    CONSTRAINT ck_facturas_numero_factura_no_vacio CHECK (btrim(numero_factura) <> ''),
    CONSTRAINT ck_facturas_ruc_emisor_no_vacio CHECK (btrim(ruc_emisor) <> ''),
    CONSTRAINT ck_facturas_ruc_receptor_no_vacio CHECK (btrim(ruc_receptor) <> '')
);

COMMENT ON TABLE sifen.facturas IS
    'Tabla principal de facturas simuladas del proyecto sifen-async-bridge';

COMMENT ON COLUMN sifen.facturas.id_factura IS
    'Identificador interno generado por PostgreSQL';

COMMENT ON COLUMN sifen.facturas.estado IS
    'Estado actual de la factura controlado por constraint';

COMMENT ON COLUMN sifen.facturas.xml_generado IS
    'XML generado de forma simulada por el worker';

COMMENT ON COLUMN sifen.facturas.xml_firmado IS
    'XML firmado de forma simulada por el worker';

COMMENT ON COLUMN sifen.facturas.ultimo_error IS
    'Ultimo error sanitizado, sin secretos ni stack traces';