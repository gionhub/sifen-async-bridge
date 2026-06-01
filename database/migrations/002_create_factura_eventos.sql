-- Fase DB-02: Creacion de la tabla historica de eventos de factura.
-- Proyecto: sifen-async-bridge
-- Motor objetivo: PostgreSQL
--
-- Regla:
-- La tabla propia del dominio debe crearse en el schema sifen.
-- No crear tablas propias del proyecto en public.
-- No guardar secretos, certificados, contrasenas, stack traces ni SQL crudo.

CREATE TABLE IF NOT EXISTS sifen.factura_eventos (
    id_factura_evento BIGINT GENERATED ALWAYS AS IDENTITY,
    id_factura BIGINT NOT NULL,
    estado_anterior VARCHAR(30) NULL,
    estado_nuevo VARCHAR(30) NOT NULL,
    proceso_origen VARCHAR(50) NOT NULL,
    descripcion TEXT NOT NULL,
    intento INTEGER NULL,
    error_codigo VARCHAR(80) NULL,
    error_detalle TEXT NULL,
    trace_id UUID NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT pk_factura_eventos PRIMARY KEY (id_factura_evento),

    CONSTRAINT fk_factura_eventos_facturas
        FOREIGN KEY (id_factura)
        REFERENCES sifen.facturas (id_factura)
        ON UPDATE RESTRICT
        ON DELETE RESTRICT,

    CONSTRAINT ck_factura_eventos_estado_anterior_valido CHECK (
        estado_anterior IS NULL OR estado_anterior IN (
            'Recibida',
            'EnProcesoFirma',
            'Firmada',
            'EnviadaSET',
            'Aprobada',
            'Rechazada',
            'Error'
        )
    ),

    CONSTRAINT ck_factura_eventos_estado_nuevo_valido CHECK (
        estado_nuevo IN (
            'Recibida',
            'EnProcesoFirma',
            'Firmada',
            'EnviadaSET',
            'Aprobada',
            'Rechazada',
            'Error'
        )
    ),

    CONSTRAINT ck_factura_eventos_proceso_origen_valido CHECK (
        proceso_origen IN (
            'api_recepcion',
            'worker_pgmq',
            'generador_xml',
            'firma_digital_simulada',
            'envio_simulador_set',
            'simulador_set_respuesta_200',
            'simulador_set_rechazo_funcional',
            'retry_handler',
            'dlq_handler'
        )
    ),

    CONSTRAINT ck_factura_eventos_intento_no_negativo CHECK (
        intento IS NULL OR intento >= 0
    ),

    CONSTRAINT ck_factura_eventos_descripcion_no_vacia CHECK (
        btrim(descripcion) <> ''
    )
);

COMMENT ON TABLE sifen.factura_eventos IS
    'Tabla historica append-only de eventos y transiciones de facturas simuladas';

COMMENT ON COLUMN sifen.factura_eventos.id_factura_evento IS
    'Identificador interno del evento generado por PostgreSQL';

COMMENT ON COLUMN sifen.factura_eventos.id_factura IS
    'Factura asociada al evento historico';

COMMENT ON COLUMN sifen.factura_eventos.estado_anterior IS
    'Estado previo de la factura; puede ser NULL para evento inicial';

COMMENT ON COLUMN sifen.factura_eventos.estado_nuevo IS
    'Estado resultante o estado asociado al evento';

COMMENT ON COLUMN sifen.factura_eventos.proceso_origen IS
    'Proceso tecnico o funcional que registra el evento';

COMMENT ON COLUMN sifen.factura_eventos.descripcion IS
    'Descripcion funcional sanitizada del evento';

COMMENT ON COLUMN sifen.factura_eventos.error_detalle IS
    'Detalle de error sanitizado, sin secretos ni stack traces';

COMMENT ON COLUMN sifen.factura_eventos.trace_id IS
    'Identificador de correlacion de la operacion';