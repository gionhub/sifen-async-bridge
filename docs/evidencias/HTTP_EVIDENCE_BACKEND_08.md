# Evidencia HTTP Backend-08 — sifen-async-bridge

## 1. Ambiente

Fecha: 05/06/2026  
Backend: `http://127.0.0.1:8080`  
Simulador: `http://127.0.0.1:9090/recepcion`  
Base de datos: `sifen-async-bridge-test`

## 2. Health y readiness

### GET /health

Resultado:

```http
HTTP/1.1 200 OK
```

Respuesta:

```json
{
  "data": {
    "status": "UP",
    "service": "sifen-async-bridge",
    "version": "0.1.0"
  },
  "traceId": "bb8554e3-0b9c-4e55-94c0-d0516ae90885"
}
```

### GET /ready

Resultado:

```http
HTTP/1.1 200 OK
```

Respuesta:

```json
{
  "data": {
    "status": "READY",
    "database": "UP",
    "queue": "UP",
    "service": "sifen-async-bridge",
    "version": "0.1.0"
  },
  "traceId": "c2f03ba4-6136-4645-a241-97d036ee7f43"
}
```

## 3. Flujo feliz — Aprobada

Factura:

```text
numeroFactura = B08-OK-133612507
facturaId     = 27
traceId       = 7d6368d4-f9ff-4323-a7bd-fb7cd2b08af9
```

Respuesta inicial:

```json
{
  "data": {
    "facturaId": 27,
    "estado": "Recibida",
    "message": "Factura recibida para procesamiento asincrono."
  },
  "traceId": "7d6368d4-f9ff-4323-a7bd-fb7cd2b08af9"
}
```

Resultado final:

```text
estado = Aprobada
intentosEnvio = 0
```

Eventos:

```text
api_recepcion
worker_pgmq
firma_digital_simulada
envio_simulador_set
simulador_set_respuesta_200
```

## 4. Rechazo funcional — Rechazada

Factura:

```text
numeroFactura = B08-RJ-134210458
facturaId     = 28
traceId       = 4c7f2d1c-a4a2-41d9-b55b-ee653003cf89
```

Resultado final:

```text
estado = Rechazada
intentosEnvio = 0
error_codigo = HTTP_422
error_detalle = simulator_functional_rejection
```

Eventos:

```text
api_recepcion
worker_pgmq
firma_digital_simulada
envio_simulador_set
simulador_set_rechazo_funcional
```

## 5. Fallo técnico definitivo — Error + sifen_dlq

Factura:

```text
numeroFactura = B08-ER-135012548
facturaId     = 29
traceId       = eedb65e4-346a-4cd4-8ff8-2d5e0c154100
```

Resultado final:

```text
estado = Error
intentosEnvio = 1
ultimo_error = simulator_server_error
```

Evento final:

```text
proceso_origen = dlq_handler
error_codigo = SIMULATOR_TECHNICAL_FAILURE_MAX_RETRIES
error_detalle = simulator_server_error
```
