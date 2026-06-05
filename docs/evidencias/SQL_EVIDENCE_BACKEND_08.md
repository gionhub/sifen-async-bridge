# Evidencia SQL Backend-08 — sifen-async-bridge

## 1. Base de datos

Base usada para QA:

```text
sifen-async-bridge-test
```

Todas las consultas de evidencia fueron de lectura.

## 2. Flujo feliz — factura 27

Resultado de `sifen.facturas`:

```text
id_factura = 27
numero_factura = B08-OK-133612507
estado = Aprobada
intentos_envio = 0
tiene_xml_generado = true
tiene_xml_firmado = true
```

Eventos:

```text
92 | Recibida       | api_recepcion
93 | EnProcesoFirma | worker_pgmq
94 | Firmada        | firma_digital_simulada
95 | EnviadaSET     | envio_simulador_set
96 | Aprobada       | simulador_set_respuesta_200
```

Colas:

```text
sifen_jobs = 0 filas para factura 27
sifen_dlq  = 0 filas para factura 27
```

## 3. Rechazo funcional — factura 28

Resultado de `sifen.facturas`:

```text
id_factura = 28
numero_factura = B08-RJ-134210458
estado = Rechazada
intentos_envio = 0
tiene_xml_generado = true
tiene_xml_firmado = true
```

Eventos:

```text
97  | Recibida       | api_recepcion
98  | EnProcesoFirma | worker_pgmq
99  | Firmada        | firma_digital_simulada
100 | EnviadaSET     | envio_simulador_set
101 | Rechazada      | simulador_set_rechazo_funcional | HTTP_422 | simulator_functional_rejection
```

Colas:

```text
sifen_jobs = 0 filas para factura 28
sifen_dlq  = 0 filas para factura 28
```

## 4. Fallo técnico definitivo — factura 29

Resultado de `sifen.facturas`:

```text
id_factura = 29
numero_factura = B08-ER-135012548
estado = Error
intentos_envio = 1
tiene_xml_generado = true
tiene_xml_firmado = true
ultimo_error = simulator_server_error
```

Eventos:

```text
102 | Recibida       | api_recepcion
103 | EnProcesoFirma | worker_pgmq
104 | Firmada        | firma_digital_simulada
105 | EnviadaSET     | envio_simulador_set
106 | Error          | dlq_handler | SIMULATOR_TECHNICAL_FAILURE_MAX_RETRIES | simulator_server_error
```

Cola principal:

```text
sifen_jobs = 0 filas para factura 29
```

DLQ:

```text
msg_id = 2
read_ct = 0
message.facturaId = 29
message.attempt = 1
message.reason = simulator_server_error
message.traceId = eedb65e4-346a-4cd4-8ff8-2d5e0c154100
```

## 5. Dictamen SQL

```text
APROBADO
```
