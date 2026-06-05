# Testing Guide — sifen-async-bridge

Este directorio contiene la suite de pruebas del backend Rust `sifen-async-bridge`.

La estructura de pruebas permite validar API, dominio, integración con PostgreSQL TEST, PGMQ, worker, simulador local, resiliencia y flujos E2E.

---

## 1. Estructura

```text
tests/
├── api/
├── common/
├── e2e/
├── integration/
├── queue/
├── simulator/
└── worker/
```

También pueden existir archivos agregadores como:

```text
tests/api.rs
tests/integration.rs
tests/queue.rs
tests/simulator.rs
tests/worker.rs
```

---

## 2. Comandos base

```powershell
cargo fmt
cargo fmt --check
cargo check
cargo clippy -- -D warnings
cargo test --all-targets
```

---

## 3. Pruebas que no requieren base de datos

Estas pruebas validan lógica pura o componentes aislados:

- máquina de estados;
- serialización de estados y procesos;
- cálculo de backoff;
- estructura de resultados del worker;
- comportamiento del cliente del simulador mediante mocks o validaciones controladas;
- generación XML determinística;
- firma simulada estructural.

Ejecutar:

```powershell
cargo test --all-targets
```

---

## 4. Pruebas con PostgreSQL TEST

Algunas pruebas de integración requieren la base:

```text
sifen-async-bridge-test
```

Variables:

```powershell
$env:RUN_DB_TESTS="1"
$env:TEST_DATABASE_URL="postgres://usuario:password@localhost:5432/sifen-async-bridge-test"
$env:SIFEN_QUEUE_NAME="sifen_jobs"
$env:SIFEN_DLQ_NAME="sifen_dlq"
```

Ejecución:

```powershell
cargo test --all-targets
```

---

## 5. Cobertura esperada por carpeta

| Carpeta | Cobertura |
|---|---|
| `tests/api/` | Endpoints HTTP, status codes, validaciones y `traceId`. |
| `tests/common/` | Helpers, fixtures y utilidades compartidas. |
| `tests/e2e/` | Flujo feliz, rechazo funcional y fallo técnico con DLQ. |
| `tests/integration/` | Repositories, SQLx, contrato PostgreSQL TEST. |
| `tests/queue/` | Enqueue, lectura, delete, requeue y DLQ. |
| `tests/simulator/` | Cliente HTTP y modos `success`, `reject`, `error`, `timeout`. |
| `tests/worker/` | `process_once`, transiciones, XML, firma, retry y DLQ. |

---

## 6. Suite visible validada en Backend-08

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

---

## 7. Reglas de seguridad en pruebas

Las pruebas no deben:

- imprimir `DATABASE_URL`;
- imprimir `SIFEN_CERT_PASSWORD`;
- versionar `.env`;
- versionar certificados reales;
- guardar XML sensible completo en logs innecesarios;
- ejecutar DDL correctivo;
- modificar `database/migrations/`;
- crear colas físicas desde backend;
- borrar datos reales de DEV.

---

## 8. Ejecución recomendada de cierre

```powershell
cargo fmt
cargo fmt --check
cargo check
cargo clippy -- -D warnings
cargo test --all-targets
```

Resultado esperado:

```text
fmt OK
fmt --check OK
check OK
clippy OK
test OK
```
