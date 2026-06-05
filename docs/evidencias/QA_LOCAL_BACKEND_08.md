# QA local Backend-08 — sifen-async-bridge

## 1. Identificación

Proyecto: `sifen-async-bridge`  
Fase: Backend-08 — QA local y evidencias técnicas  
Fecha de evidencia: 05/06/2026  
Ambiente usado: TEST  
Base de datos: `sifen-async-bridge-test`  
Backend evaluado hasta: Backend-07  
Commit base de entrada: `f99188f feat(backend-fase-07): implementar simulador SET/SIFEN y resiliencia completa`

## 2. Propósito

Consolidar la evidencia técnica local del backend Rust después de Backend-07, validando:

- compilación;
- formato;
- análisis estático;
- suite automatizada;
- seguridad básica de repositorio;
- flujo feliz hasta `Aprobada`;
- rechazo funcional hasta `Rechazada`;
- fallo técnico definitivo hasta `Error` y `sifen_dlq`.

Backend-08 no introduce funcionalidad nueva y no modifica el contrato PostgreSQL.

## 3. Validaciones cargo ejecutadas

Comandos ejecutados:

```powershell
cargo fmt
cargo fmt --check
cargo check
cargo clippy -- -D warnings
cargo test --all-targets
```

Resultado:

```text
cargo fmt                 OK
cargo fmt --check         OK
cargo check               OK
cargo clippy -D warnings  OK
cargo test --all-targets  OK
```

Suite visible ejecutada:

```text
src/lib.rs                         39 tests OK
src/main.rs                         0 tests OK
src/bin/sifen_simulator.rs          3 tests OK
tests/api.rs                        3 tests OK
tests/integration.rs                1 test OK
tests/queue.rs                      3 tests OK
tests/simulator.rs                  5 tests OK
tests/worker.rs                     6 tests OK
Total visible                      60 tests OK
```

## 4. Seguridad QA

Resultado de inspección:

```text
certs/certificado_prueba.p12 ignorado por Git
certs/.gitkeep versionado
sin dumps/backups detectados
sin claves privadas versionadas detectadas
```

Confirmación:

```text
!! certs/certificado_prueba.p12
certs/.gitkeep
.gitignore:28:*.p12     certs/certificado_prueba.p12
```

Dictamen:

```text
APROBADO
```

## 5. Flujo feliz — Aprobada

Factura validada:

```text
id_factura     = 27
numero_factura = B08-OK-133612507
trace_id       = 7d6368d4-f9ff-4323-a7bd-fb7cd2b08af9
estado final   = Aprobada
```

Resultado:

```text
estado                = Aprobada
intentos_envio         = 0
tiene_xml_generado     = true
tiene_xml_firmado      = true
sifen_jobs             = sin residuos para factura 27
sifen_dlq              = sin registros para factura 27
```

Eventos:

```text
Recibida        -> api_recepcion
EnProcesoFirma  -> worker_pgmq
Firmada         -> firma_digital_simulada
EnviadaSET      -> envio_simulador_set
Aprobada        -> simulador_set_respuesta_200
```

Dictamen:

```text
APROBADO
```

## 6. Rechazo funcional — Rechazada

Factura validada:

```text
id_factura     = 28
numero_factura = B08-RJ-134210458
trace_id       = 4c7f2d1c-a4a2-41d9-b55b-ee653003cf89
estado final   = Rechazada
```

Resultado:

```text
estado                = Rechazada
intentos_envio         = 0
tiene_xml_generado     = true
tiene_xml_firmado      = true
sifen_jobs             = sin residuos para factura 28
sifen_dlq              = sin registros para factura 28
```

Evento final:

```text
proceso_origen = simulador_set_rechazo_funcional
error_codigo   = HTTP_422
error_detalle  = simulator_functional_rejection
```

Dictamen:

```text
APROBADO
```

## 7. Fallo técnico definitivo — Error + sifen_dlq

Factura validada:

```text
id_factura     = 29
numero_factura = B08-ER-135012548
trace_id       = eedb65e4-346a-4cd4-8ff8-2d5e0c154100
estado final   = Error
```

Configuración QA usada:

```text
SIFEN_MAX_RETRIES=1
SIFEN_SIMULATOR_MODE=error
```

Resultado:

```text
estado                = Error
intentos_envio         = 1
tiene_xml_generado     = true
tiene_xml_firmado      = true
ultimo_error           = simulator_server_error
sifen_jobs             = sin residuos para factura 29
sifen_dlq              = contiene mensaje para factura 29
```

Evento final:

```text
proceso_origen = dlq_handler
intento        = 1
error_codigo   = SIMULATOR_TECHNICAL_FAILURE_MAX_RETRIES
error_detalle  = simulator_server_error
```

Payload DLQ observado:

```json
{
  "reason": "simulator_server_error",
  "attempt": 1,
  "traceId": "eedb65e4-346a-4cd4-8ff8-2d5e0c154100",
  "failedAt": "2026-06-05T19:50:12.809895700Z",
  "facturaId": 29
}
```

## 8. Logs técnicos relevantes

Simulador en modo `error`:

```text
Simulador local SET/SIFEN iniciado address=127.0.0.1:9090 simulator_mode="error"
Solicitud recibida por simulador local SET/SIFEN factura_id=29 trace_id=eedb65e4-346a-4cd4-8ff8-2d5e0c154100 xml_len=464 simulator_mode="error"
```

Backend con worker y DLQ:

```text
Factura recibida y encolada transaccionalmente
Mensaje leido desde sifen_jobs
Factura transicionada a EnProcesoFirma
Factura firmada correctamente
Fallo tecnico supero el maximo de intentos; factura enviada a DLQ
Mensaje procesado correctamente por worker SIFEN
```

## 9. Dictamen general Backend-08

La fase Backend-08 queda funcionalmente validada en QA local.

Resultado general:

```text
cargo fmt/check/clippy/test    APROBADO
seguridad de repositorio       APROBADO
flujo feliz Aprobada           APROBADO
rechazo funcional Rechazada    APROBADO
fallo técnico Error + DLQ      APROBADO
```

Estado recomendado:

```text
Backend-08 APROBADO funcionalmente.
Pendiente únicamente de cierre documental final y actualización README si corresponde.
```
