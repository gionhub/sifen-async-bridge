# Guía de ejecución local — sifen-async-bridge

**Proyecto:** `sifen-async-bridge`  
**Fase documental:** Backend-09  
**Propósito:** Ejecutar localmente API, worker, simulador, pruebas y flujos principales.  

---

## 1. Requisitos previos

- Windows con PowerShell.
- Rust instalado.
- PostgreSQL 18.3 instalado.
- Bases locales creadas:
  - `sifen-async-bridge`
  - `sifen-async-bridge-test`
- Contrato DB-06 aplicado y aprobado.
- Git instalado.
- Repositorio local en:

```text
C:\Proyectos\sifen-async-bridge
```

---

## 2. Verificar Rust

```powershell
rustc --version
cargo --version
```

---

## 3. Verificar PostgreSQL

```powershell
& "C:\Program Files\PostgreSQL\18\bin\psql.exe" --version
```

Verificar conexión:

```powershell
& "C:\Program Files\PostgreSQL\18\bin\psql.exe" `
  -h localhost `
  -p 5432 `
  -U postgres `
  -d "sifen-async-bridge-test" `
  -c "SELECT current_database(), current_schema();"
```

---

## 4. Preparar `.env`

Desde la raíz:

```powershell
cd C:\Proyectos\sifen-async-bridge
copy .env.example .env
```

Editar `.env` con credenciales locales reales.

No subir `.env` a Git.

---

## 5. Ejecutar API sin worker

```powershell
cd C:\Proyectos\sifen-async-bridge

$env:SIFEN_WORKER_ENABLED="false"
cargo run --bin sifen-async-bridge
```

Probar:

```powershell
curl.exe -i http://127.0.0.1:8080/health
curl.exe -i http://127.0.0.1:8080/ready
```

---

## 6. Ejecutar simulador local

Abrir otra consola:

```powershell
cd C:\Proyectos\sifen-async-bridge

$env:SIFEN_SIMULATOR_MODE="success"
cargo run --bin sifen_simulator
```

Modos disponibles:

```text
success
reject
error
timeout
```

---

## 7. Ejecutar API con worker

En otra consola:

```powershell
cd C:\Proyectos\sifen-async-bridge

$env:SIFEN_WORKER_ENABLED="true"
$env:SIFEN_SIMULATOR_MODE="success"
cargo run --bin sifen-async-bridge
```

---

## 8. Preparar factura de prueba

```powershell
@'
{
  "numeroFactura": "B09-OK-000001",
  "rucEmisor": "80000000-1",
  "rucReceptor": "90000000-2",
  "fechaEmision": "2026-06-05T10:00:00-06:00",
  "montoTotal": 1500.75
}
'@ | Set-Content -Path "$env:TEMP\sifen_factura_backend09.json" -Encoding UTF8
```

Enviar:

```powershell
curl.exe -i -X POST http://127.0.0.1:8080/facturas `
  -H "Content-Type: application/json" `
  --data-binary "@$env:TEMP\sifen_factura_backend09.json"
```

---

## 9. Probar flujo feliz

Simulador:

```powershell
$env:SIFEN_SIMULATOR_MODE="success"
cargo run --bin sifen_simulator
```

Resultado esperado:

```text
Aprobada
```

Consultar:

```powershell
curl.exe -i http://127.0.0.1:8080/facturas/ID_FACTURA
curl.exe -i http://127.0.0.1:8080/facturas/ID_FACTURA/eventos
```

---

## 10. Probar rechazo funcional

Simulador:

```powershell
$env:SIFEN_SIMULATOR_MODE="reject"
cargo run --bin sifen_simulator
```

Resultado esperado:

```text
Rechazada
```

Reglas:

- no retry;
- no DLQ;
- evento `simulador_set_rechazo_funcional`.

---

## 11. Probar fallo técnico definitivo

Simulador:

```powershell
$env:SIFEN_SIMULATOR_MODE="error"
cargo run --bin sifen_simulator
```

Para QA rápida:

```powershell
$env:SIFEN_MAX_RETRIES="1"
```

Resultado esperado:

```text
Error + mensaje en sifen_dlq
```

---

## 12. Consultas SQL de verificación

Facturas recientes:

```sql
SELECT
    id_factura,
    numero_factura,
    estado,
    intentos_envio,
    xml_generado IS NOT NULL AS tiene_xml_generado,
    xml_firmado IS NOT NULL AS tiene_xml_firmado,
    ultimo_error,
    created_at,
    updated_at
FROM sifen.facturas
ORDER BY id_factura DESC
LIMIT 10;
```

Eventos recientes:

```sql
SELECT
    id_factura_evento,
    id_factura,
    estado_anterior,
    estado_nuevo,
    proceso_origen,
    intento,
    error_codigo,
    trace_id,
    created_at
FROM sifen.factura_eventos
ORDER BY id_factura_evento DESC
LIMIT 30;
```

DLQ:

```sql
SELECT *
FROM pgmq.q_sifen_dlq
ORDER BY msg_id DESC
LIMIT 10;
```

---

## 13. Ejecutar pruebas

```powershell
cargo fmt
cargo fmt --check
cargo check
cargo clippy -- -D warnings
cargo test --all-targets
```

Con DB TEST:

```powershell
$env:RUN_DB_TESTS="1"
$env:TEST_DATABASE_URL="postgres://usuario:password@localhost:5432/sifen-async-bridge-test"
cargo test --all-targets
```

---

## 14. Problemas comunes

### `/ready` devuelve 503

Revisar:

- `DATABASE_URL`;
- PostgreSQL levantado;
- contrato DB-06 aplicado;
- colas `sifen_jobs` y `sifen_dlq`.

### Worker no procesa

Revisar:

```env
SIFEN_WORKER_ENABLED=true
```

También verificar que existan mensajes en `sifen_jobs`.

### Simulador no responde

Revisar:

```env
SIFEN_SIMULATOR_URL=http://127.0.0.1:9090/recepcion
SIFEN_SIMULATOR_PORT=9090
```

### Certificado de prueba falla

Verificar:

```env
SIFEN_CERT_PATH
SIFEN_CERT_PASSWORD
```

No subir certificados reales a Git.

---

## 15. Cierre

Si todos los comandos pasan, el proyecto puede considerarse ejecutable localmente y listo para presentación técnica de portafolio.
