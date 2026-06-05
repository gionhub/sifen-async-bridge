# Guía de testing — sifen-async-bridge

**Proyecto:** `sifen-async-bridge`  
**Fase documental:** Backend-09  
**Propósito:** Documentar cómo ejecutar y comprender las pruebas del backend.  

---

## 1. Objetivo

Esta guía explica la estrategia de pruebas del backend Rust.

La suite valida:

- compilación;
- formato;
- análisis estático;
- lógica de dominio;
- API HTTP;
- contrato DB consumido desde TEST;
- PGMQ;
- worker;
- XML;
- firma simulada;
- simulador local;
- retry;
- DLQ;
- flujos E2E.

---

## 2. Comandos obligatorios

```powershell
cargo fmt
cargo fmt --check
cargo check
cargo clippy -- -D warnings
cargo test --all-targets
```

---

## 3. Variables para pruebas DB

```powershell
$env:RUN_DB_TESTS="1"
$env:TEST_DATABASE_URL="postgres://usuario:password@localhost:5432/sifen-async-bridge-test"
$env:SIFEN_QUEUE_NAME="sifen_jobs"
$env:SIFEN_DLQ_NAME="sifen_dlq"
```

---

## 4. Tipos de pruebas

| Tipo | Propósito |
|---|---|
| Unitarias | Reglas puras, estados, procesos, backoff. |
| API | Endpoints, status codes, `traceId`. |
| Integración | Repositories y PostgreSQL TEST. |
| Queue | PGMQ send/read/delete/DLQ. |
| Worker | `process_once` y procesamiento controlado. |
| Simulator | Modos del simulador y cliente HTTP. |
| E2E | Flujo feliz, rechazo funcional y error técnico. |

---

## 5. Flujo feliz esperado

```text
POST /facturas
-> 202 Accepted
-> sifen_jobs
-> worker
-> XML generado
-> firma simulada
-> simulador success
-> Aprobada
```

---

## 6. Rechazo funcional esperado

```text
POST /facturas
-> worker
-> simulador reject
-> Rechazada
-> sin DLQ
```

---

## 7. Fallo técnico esperado

```text
POST /facturas
-> worker
-> simulador error/timeout
-> retry
-> DLQ
-> Error
```

---

## 8. Evidencia Backend-08

Resultado consolidado:

```text
cargo fmt                 OK
cargo fmt --check         OK
cargo check               OK
cargo clippy -D warnings  OK
cargo test --all-targets  OK
```

Suite visible:

```text
Total visible 60 tests OK
```

---

## 9. Recomendaciones

Antes de cerrar una fase:

1. Ejecutar `cargo fmt`.
2. Ejecutar `cargo fmt --check`.
3. Ejecutar `cargo check`.
4. Ejecutar `cargo clippy -- -D warnings`.
5. Ejecutar `cargo test --all-targets`.
6. Revisar `git status --short`.
7. Confirmar que `database/` no fue modificado si la fase no lo permite.

---

## 10. Estado

```text
GUIA DE TESTING DOCUMENTADA PARA BACKEND-09
```
