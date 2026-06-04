# sifen-async-bridge

Proyecto `sifen-async-bridge` para construir un puente asíncrono de integración orientado a facturación electrónica simulada tipo SIFEN, con contrato PostgreSQL cerrado y backend Rust en implementación progresiva.

El proyecto se desarrolla por fases controladas. La base de datos ya fue cerrada documental y técnicamente hasta DB-06, y el backend Rust avanza consumiendo ese contrato existente sin modificarlo.

---

## 1. Propósito general

El propósito del proyecto es implementar una solución backend en Rust que consuma un contrato PostgreSQL previamente definido para gestionar el flujo asíncrono de facturas, eventos, colas técnicas y procesos asociados al simulador SIFEN.

La base de datos funciona como contrato físico y fuente de verdad para el backend. El backend Rust debe respetar ese contrato mediante SQLx, sin reconstruir, corregir ni reemplazar la estructura ya aprobada.

---

## 2. Estado general del proyecto

| Componente               | Estado                            | Observación |
| ------------------------ | --------------------------------- | ----------- |
| Base de datos PostgreSQL | Cerrada hasta DB-06               | Contrato aprobado para consumo desde backend Rust. |
| Backend Rust             | Implementado hasta Backend-04     | Configuración, `PgPool`, `/health`, `/ready`, dominio, máquina de estados, API base de facturas, historial y encolado transaccional real de `POST /facturas`. |
| Migraciones SQL          | Cerradas para el contrato inicial | No deben modificarse durante Backend-04. |
| Validaciones backend     | Disponibles para ejecución local  | Deben ejecutarse con `cargo check`, `cargo fmt --check`, `cargo clippy -- -D warnings` y `cargo test --all-targets`. |

---

## 3. Stack técnico previsto

| Capa                       | Tecnología   |
| -------------------------- | ------------ |
| Lenguaje backend           | Rust         |
| Framework HTTP             | Axum         |
| Runtime asíncrono          | Tokio        |
| Acceso a datos             | SQLx         |
| Base de datos              | PostgreSQL   |
| Extensión de colas         | PGMQ         |
| Schema oficial del dominio | `sifen`      |
| Cola principal             | `sifen_jobs` |
| Cola de errores            | `sifen_dlq`  |

---

## 4. Contrato PostgreSQL

La base de datos del proyecto se encuentra documentada y aprobada hasta la Fase DB-06.

### 4.1. Propósito de la base de datos

La carpeta `database/` contiene los archivos operativos mínimos para implementar, versionar, ejecutar y verificar la base de datos PostgreSQL del proyecto `sifen-async-bridge`.

La base de datos es el contrato físico que será consumido por el backend Rust usando SQLx.

### 4.2. Bases locales

| Ambiente | Base de datos             | Estado   |
| -------- | ------------------------- | -------- |
| DEV      | `sifen-async-bridge`      | Aprobado |
| TEST     | `sifen-async-bridge-test` | Aprobado |

### 4.3. Estructura documental de base de datos

```text
database/
├── README.md
├── VERSION.md
├── MIGRATION_RULES.md
├── bootstrap/
│   └── 000_create_databases.sql
├── migrations/
├── seeds/
│   └── README.md
├── verification/
├── status/
│   ├── DEV.md
│   ├── TEST.md
│   └── DB_CONTRACT_CLOSURE.md
└── backups/
    └── README.md
```

### 4.4. Responsabilidad por carpeta

| Carpeta         | Responsabilidad |
| --------------- | --------------- |
| `bootstrap/`    | Crear las bases locales desde una conexión administrativa, normalmente contra la base `postgres`. |
| `migrations/`   | Contener scripts de creación del contrato PostgreSQL aprobado. |
| `verification/` | Guardar scripts de validación SQL por fase. |
| `seeds/`        | Guardar datos simulados opcionales, nunca necesarios para crear la estructura base. |
| `status/`       | Registrar estado de ejecución por ambiente y evidencia de cierre. |
| `backups/`      | Documentar reglas de respaldo local sin incluir dumps ni datos sensibles por defecto. |

### 4.5. Reglas obligatorias de base de datos

- No crear tablas propias del dominio en `public`.
- No mezclar `CREATE DATABASE` dentro de `database/migrations/`.
- No versionar credenciales, certificados, `DATABASE_URL` reales, tokens ni secretos.
- No usar Docker como requisito obligatorio.
- Usar nombres calificados por schema en consultas consumibles por SQLx, por ejemplo `sifen.facturas`.
- Mantener el schema oficial `sifen` para tablas propias del dominio.
- Mantener las colas oficiales `sifen_jobs` y `sifen_dlq`.
- Mantener evidencia SQL antes de cerrar cada fase.

### 4.6. Bootstrap inicial de base de datos

Ejecutar desde la raíz del repositorio, conectado a una base administrativa como `postgres`:

```powershell
psql -d postgres -f database/bootstrap/000_create_databases.sql
```

Luego verificar:

```sql
SELECT datname
FROM pg_database
WHERE datname IN ('sifen-async-bridge', 'sifen-async-bridge-test')
ORDER BY datname;
```

### 4.7. DB-06 — Evidencia final y cierre del contrato PostgreSQL

La Fase DB-06 cierra el contrato PostgreSQL inicial del proyecto `sifen-async-bridge`.

Esta fase no introduce cambios estructurales permanentes. No crea tablas, columnas, constraints, índices, funciones, triggers, schemas ni colas nuevas.

El script de verificación final es:

```text
database/verification/006_verify_final_contract.sql
```

Este script valida de forma read-only:

- existencia del schema `sifen`;
- existencia de las tablas `sifen.facturas` y `sifen.factura_eventos`;
- constraints principales del contrato;
- índices técnicos y de consulta definidos en DB-04;
- instalación operativa de PGMQ SQL-only;
- existencia de las colas oficiales `sifen_jobs` y `sifen_dlq`;
- listado de colas mediante `pgmq.list_queues()`;
- ausencia de objetos propios del contrato en el schema `public`.

La evidencia consolidada del cierre se registra en:

```text
database/status/DB_CONTRACT_CLOSURE.md
```

El contrato PostgreSQL DB-00 a DB-06 queda aprobado para consumo posterior desde el backend Rust con SQLx.

---

## 5. Backend Rust

El backend Rust representa la capa de aplicación que consume el contrato PostgreSQL existente.

Hasta Backend-04, el backend incorpora:

- estructura base del proyecto Rust;
- carga segura de configuración mediante `AppConfig`;
- estado compartido de aplicación mediante `AppState`;
- creación del `PgPool`;
- endpoint `GET /health`;
- endpoint `GET /ready` con validación read-only del contrato DB-06;
- capa inicial de dominio con máquina de estados;
- API base de consulta de facturas;
- consulta de historial de eventos;
- adapter `PgmqQueue`;
- flujo funcional real de `POST /facturas` con insert de factura, evento inicial y enqueue transaccional en `sifen_jobs`.

Durante Backend-00, Backend-01, Backend-02, Backend-03 y Backend-04 no se modifica la carpeta `database/`, no se ejecutan migraciones, no se crean colas desde backend y no se agregan objetos propios en `public`.

En Backend-04, el endpoint `POST /facturas` queda habilitado funcionalmente y ejecuta insert de factura, registro de evento inicial y enqueue en `sifen_jobs` dentro de una misma transacción SQL, sin consumir mensajes como worker.

---

## 6. Backend Fase 00 — Git y estructura base Rust

### 6.1. Alcance implementado

- Estructura Rust base con `Cargo.toml`.
- Estructura inicial de `src/` por capas.
- Estructura inicial de `tests/` con prueba smoke real.
- Archivo `.env.example` sin secretos reales.
- Archivo `.gitignore` seguro para Rust, entorno local y certificados.
- Carpetas auxiliares `assets/` y `certs/` con `.gitkeep`.

### 6.2. Fuera de alcance en Backend-00

- Endpoints `/health` y `/ready`.
- Conexión PostgreSQL o `PgPool`.
- Repositories SQLx.
- Integración PGMQ.
- Worker asíncrono.
- XML, firma digital o simulador SIFEN.
- Migraciones o scripts SQL.

### 6.3. Estructura base esperada del repositorio

```text
sifen-async-bridge/
├── Cargo.toml
├── Cargo.lock
├── .env.example
├── .gitignore
├── README.md
├── assets/
│   └── rust_repo.png
├── certs/
│   └── .gitkeep
├── database/
│   ├── README.md
│   ├── VERSION.md
│   ├── MIGRATION_RULES.md
│   ├── bootstrap/
│   ├── migrations/
│   ├── seeds/
│   ├── verification/
│   ├── status/
│   └── backups/
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── app.rs
│   ├── config.rs
│   ├── error.rs
│   ├── response.rs
│   ├── api/
│   ├── application/
│   ├── domain/
│   └── infrastructure/
└── tests/
    ├── api.rs
    └── integration.rs
```

> Nota: la estructura puede crecer en fases posteriores, pero Backend-00 solo debe dejar la base mínima segura y verificable.

---

## 7. Backend Fase 01 — Configuración, PostgreSQL, `/health` y `/ready`

### 7.1. Alcance implementado

La Fase Backend-01 incorpora la primera capa ejecutable del backend Rust:

- carga y validación de variables de entorno mediante `AppConfig`;
- estado compartido `AppState` con `PgPool` y configuración;
- creación de pool PostgreSQL con SQLx;
- endpoint `GET /health` sin consulta a PostgreSQL ni PGMQ;
- endpoint `GET /ready` con validación read-only del contrato DB-06;
- pruebas de configuración, health, readiness y contrato PostgreSQL activable.

### 7.2. Reglas preservadas

Durante esta fase no se modifican archivos de:

- `database/migrations/`;
- `database/status/`;
- `database/verification/`;
- `database/VERSION.md`;
- `database/MIGRATION_RULES.md`.

El endpoint `GET /ready` valida únicamente la disponibilidad mínima del contrato aprobado:

- `sifen.facturas`;
- `sifen.factura_eventos`;
- `pgmq.q_sifen_jobs`;
- `pgmq.q_sifen_dlq`;
- colas oficiales `sifen_jobs` y `sifen_dlq` mediante `pgmq.list_queues()`.

No se ejecutan operaciones de consumo o modificación de mensajes PGMQ como:

- `pgmq.read`;
- `pgmq.pop`;
- `pgmq.delete`;
- `pgmq.archive`;
- `pgmq.send`;
- `pgmq.create`.

### 7.3. Variables principales

El archivo `.env.example` debe mantenerse como plantilla segura, sin credenciales reales.

Ejemplo de configuración local:

```env
APP_NAME=sifen-async-bridge
APP_ENV=local
APP_HOST=127.0.0.1
APP_PORT=8080
RUST_LOG=info
DATABASE_URL=postgres://usuario:password@localhost:5432/sifen-async-bridge
TEST_DATABASE_URL=postgres://usuario:password@localhost:5432/sifen-async-bridge-test
SIFEN_QUEUE_NAME=sifen_jobs
SIFEN_DLQ_NAME=sifen_dlq
```

> Los valores de usuario y contraseña son referencias de estructura. Cada ambiente debe definir sus credenciales reales únicamente en archivos locales no versionados.

### 7.4. Ejecutar servidor

```powershell
copy .env.example .env
cargo run
```

### 7.5. Probar endpoints

```powershell
curl.exe -i http://127.0.0.1:8080/health
curl.exe -i http://127.0.0.1:8080/ready
```

### 7.6. Validaciones de cierre

```powershell
cargo check
cargo fmt --check
cargo clippy -- -D warnings
cargo test --all-targets
```

### 7.7. Validación real contra DB-06 en TEST

```powershell
$env:RUN_DB_TESTS="1"
$env:TEST_DATABASE_URL="postgres://usuario:password@localhost:5432/sifen-async-bridge-test"
$env:SIFEN_QUEUE_NAME="sifen_jobs"
$env:SIFEN_DLQ_NAME="sifen_dlq"
cargo test --all-targets
```

### 7.8. Estado esperado

```text
Backend-01:
- configuración de entorno implementada;
- AppConfig valida variables mínimas;
- AppState comparte configuración y PgPool;
- /health responde sin consultar PostgreSQL;
- /ready valida read-only el contrato DB-06;
- contrato PostgreSQL preservado sin modificaciones;
- listo para validación local.
```

---

## 8. Backend Fase 02 — Dominio y máquina de estados

### 8.1. Alcance implementado

La Fase Backend-02 incorpora la capa inicial de dominio del backend Rust, enfocada en representar reglas internas del flujo de facturación simulada tipo SIFEN sin modificar el contrato PostgreSQL ya aprobado.

El alcance de esta fase incluye:

- incorporación de archivos de dominio dentro de `src/domain/`;
- definición de estructuras, tipos y reglas internas del dominio;
- incorporación de una máquina de estados para controlar transiciones válidas;
- conexión del módulo `domain` dentro de la estructura Rust del proyecto;
- ajuste de dependencias necesarias para serialización, fechas, UUID, decimales y compatibilidad SQLx;
- pruebas unitarias o de dominio ejecutables mediante `cargo test --all-targets`.

### 8.2. Ajuste de dependencias en `Cargo.toml`

Verificar que existan estas dependencias o equivalentes compatibles:

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
chrono = { version = "0.4", features = ["serde"] }
uuid = { version = "1", features = ["serde", "v4"] }
rust_decimal = { version = "1", features = ["serde"] }
sqlx = { version = "0.8", features = ["runtime-tokio-rustls", "postgres", "chrono", "uuid", "rust_decimal", "macros"] }

[dev-dependencies]
serde_json = "1"
```

Si `sqlx` ya existe en el proyecto, no se debe duplicar la dependencia. Solo se deben agregar las features faltantes:

```text
chrono
uuid
rust_decimal
macros
```

### 8.3. Conexión del módulo de dominio

Si `src/main.rs` todavía no declara el módulo de dominio, agregar:

```rust
mod domain;
```

Si el proyecto ya utiliza `src/lib.rs`, declarar allí:

```rust
pub mod domain;
```

No se deben agregar ambas declaraciones si la estructura actual del proyecto no lo requiere.

### 8.4. Reglas preservadas durante Backend-02

Durante esta fase se mantienen las siguientes reglas:

- no modificar `database/migrations/`;
- no modificar `database/status/`;
- no modificar `database/verification/`;
- no modificar `database/VERSION.md`;
- no modificar `database/MIGRATION_RULES.md`;
- no crear objetos nuevos en PostgreSQL;
- no alterar el contrato DB-06;
- no consumir, borrar, archivar, crear ni enviar mensajes PGMQ;
- no implementar todavía worker asíncrono;
- no incorporar firma digital real ni integración externa SIFEN real.

### 8.5. Validaciones de cierre

Ejecutar desde la raíz del repositorio:

```powershell
cargo check
cargo fmt --check
cargo clippy -- -D warnings
cargo test --all-targets
```

### 8.6. Estado esperado

```text
Backend-02:
- src/domain/ incorporado al backend Rust;
- máquina de estados de dominio implementada;
- dependencias de dominio verificadas en Cargo.toml;
- módulo domain conectado de acuerdo con la estructura real del proyecto;
- contrato PostgreSQL DB-06 preservado sin modificaciones;
- cargo check OK;
- cargo fmt --check OK;
- cargo clippy -- -D warnings OK;
- cargo test --all-targets OK.
```

---

## 9. Backend Fase 03 — API base de facturas e historial

### 9.1. Alcance implementado

La Fase Backend-03 incorpora la API base de facturas e historial, consumiendo el contrato PostgreSQL aprobado sin modificarlo.

El alcance de esta fase incluye:

- DTOs de facturas en `src/api/dto/factura_dto.rs`;
- handlers HTTP para facturas en `src/api/handlers/factura_handler.rs`;
- rutas oficiales:
  - `POST /facturas`;
  - `GET /facturas/{id_factura}`;
  - `GET /facturas/{id_factura}/eventos`;
- servicio de aplicación `FacturaService`;
- servicio de transición `FacturaStateService`;
- repositories SQLx para:
  - `sifen.facturas`;
  - `sifen.factura_eventos`;
- ampliación controlada de `AppError` para validación, conflictos, no encontrados, errores de base de datos y servicio no listo;
- uso de `validator` para validaciones estructurales del payload;
- validación manual real de endpoints contra el contrato DB-06.

### 9.2. Reglas críticas preservadas

Durante Backend-03 se preservan las siguientes reglas:

- no modificar `database/migrations/`;
- no modificar `database/status/`;
- no modificar `database/verification/`;
- no modificar `database/VERSION.md`;
- no modificar `database/MIGRATION_RULES.md`;
- no crear objetos nuevos en PostgreSQL;
- no alterar el contrato DB-06;
- no ejecutar DDL desde Rust;
- no consumir, borrar, archivar, crear ni enviar mensajes PGMQ;
- no implementar todavía worker asíncrono;
- no dejar un flujo asíncrono final sin enqueue;
- no actualizar estados de factura únicamente por `id_factura`.

### 9.3. Endpoints incorporados

| Endpoint | Estado Backend-03 | Observación |
| -------- | ----------------- | ----------- |
| `GET /facturas/{id_factura}` | Implementado | Consulta `sifen.facturas` por identificador. |
| `GET /facturas/{id_factura}/eventos` | Implementado | Consulta `sifen.factura_eventos` asociado a la factura. |
| `POST /facturas` | Preparado y bloqueado | Devuelve servicio no listo hasta Backend-04 para evitar persistencia sin enqueue transaccional. |

### 9.4. Alineación con el contrato PostgreSQL

Backend-03 consume las columnas reales del contrato aprobado.

Para `sifen.facturas`, la respuesta de consulta incluye:

- `id_factura`;
- `numero_factura`;
- `ruc_emisor`;
- `ruc_receptor`;
- `fecha_emision`;
- `monto_total`;
- `estado`;
- `intentos_envio`;
- `created_at`;
- `updated_at`.

La tabla `sifen.facturas` no contiene columna `trace_id`.  
El `trace_id` histórico se conserva únicamente en `sifen.factura_eventos`, conforme al contrato físico aprobado.

### 9.5. Protección de transiciones de estado

`FacturaStateService` incorpora la regla de transición protegida:

```text
id_factura + estado_esperado -> nuevo_estado
```

Toda actualización condicional de estado debe validar `rows_affected`.

Si `rows_affected == 0`, el backend debe tratar la operación como conflicto lógico y responder mediante `AppError::Conflict`.

Esta regla evita actualizaciones inseguras basadas únicamente en `id_factura`.

### 9.6. Dependencia agregada

Backend-03 incorpora `validator` para validación estructural de DTOs:

```toml
validator = { version = "0.18", features = ["derive"] }
```

Además, se conserva la configuración de `sqlx` con soporte para PostgreSQL, UUID, fechas y decimales:

```toml
sqlx = { version = "0.8.6", features = [
    "runtime-tokio-rustls",
    "postgres",
    "uuid",
    "chrono",
    "rust_decimal",
] }
```

### 9.7. Validaciones de cierre

Ejecutar desde la raíz del repositorio:

```powershell
cargo fmt
cargo check
cargo fmt --check
cargo clippy -- -D warnings
cargo test --all-targets
```

Resultado esperado:

```text
cargo check OK
cargo fmt --check OK
cargo clippy -- -D warnings OK
cargo test --all-targets OK
```

### 9.8. Validación manual de endpoints

Con el servidor iniciado:

```powershell
cargo run
```

Probar en otra consola:

```powershell
curl.exe -i http://127.0.0.1:8080/health
curl.exe -i http://127.0.0.1:8080/ready
curl.exe -i http://127.0.0.1:8080/facturas/1
curl.exe -i http://127.0.0.1:8080/facturas/1/eventos
```

Evidencia validada en DEV:

```text
GET /health                    200 OK
GET /ready                     200 OK
GET /facturas/1                200 OK
GET /facturas/1/eventos        200 OK
```

### 9.9. Commits de cierre Backend-03

```text
95b4f04 feat(backend-fase-03): implementar api base de facturas
a67d029 fix(backend-fase-03): alinear facturas con contrato db
```

### 9.10. Estado esperado

```text
Backend-03:
- DTOs de facturas incorporados;
- handlers y rutas /facturas incorporados;
- FacturaService implementado;
- FacturaStateService implementado con estado_esperado y rows_affected;
- repositories SQLx consumen sifen.facturas y sifen.factura_eventos;
- GET /facturas/{id_factura} validado;
- GET /facturas/{id_factura}/eventos validado;
- POST /facturas preparado pero bloqueado hasta Backend-04;
- contrato PostgreSQL DB-06 preservado sin modificaciones;
- cargo check OK;
- cargo fmt --check OK;
- cargo clippy -- -D warnings OK;
- cargo test --all-targets OK.
```

---

## 10. Backend Fase 04 — PGMQ y encolado transaccional

### 10.1. Alcance implementado

La Fase Backend-04 habilita el flujo funcional real de recepción asíncrona mediante `POST /facturas`.

El alcance implementado incluye:

- incorporación del módulo `src/infrastructure/queue/`;
- creación de `src/infrastructure/queue/pgmq_queue.rs`;
- implementación del adapter `PgmqQueue`;
- implementación del payload `FacturaJobPayload`;
- integración de `PgmqQueue` en `AppState`;
- generación de un `traceId` único por operación HTTP;
- respuesta HTTP con el mismo `traceId` usado en evento y job;
- reemplazo del bloqueo funcional de `POST /facturas` por el flujo real;
- ejecución de `pgmq.send('sifen_jobs', payload)` dentro de la misma transacción SQLx;
- validación funcional real contra TEST;
- validación de rollback ante fallo de enqueue.

### 10.2. Flujo transaccional implementado

El flujo funcional de `POST /facturas` queda definido así:

```text
BEGIN
  INSERT INTO sifen.facturas (...)
  INSERT INTO sifen.factura_eventos (...)
  SELECT pgmq.send('sifen_jobs', payload::jsonb)
COMMIT
```

Si falla cualquiera de los tres pasos:

```text
ROLLBACK
```

No debe quedar:

- factura sin evento inicial;
- factura sin job;
- evento sin factura;
- job sin factura válida.

### 10.3. Adapter PGMQ

El adapter `PgmqQueue` se encarga exclusivamente de encolar mensajes en la cola oficial `sifen_jobs`.

Reglas implementadas:

- `send_in_tx` recibe una transacción activa `&mut Transaction<'_, Postgres>`;
- no abre conexiones separadas;
- no crea colas;
- no consume mensajes;
- no ejecuta `pgmq.read`;
- no ejecuta `pgmq.pop`;
- no ejecuta `pgmq.archive`;
- no ejecuta `pgmq.delete`;
- rechaza colas distintas de `sifen_jobs`;
- retorna `QUEUE_UNAVAILABLE` si la cola no está disponible o no es permitida.

SQL permitido:

```sql
SELECT pgmq.send($1, $2::jsonb)
```

### 10.4. Payload oficial del job

El payload mínimo encolado en `sifen_jobs` es:

```json
{
  "facturaId": 3,
  "traceId": "43494b49-cbaa-408a-a7b3-801da7eaab87",
  "attempt": 0,
  "createdAt": "2026-06-04T14:47:13.501756400Z"
}
```

Reglas del payload:

- `facturaId` corresponde al ID real generado por PostgreSQL;
- `traceId` coincide con la respuesta HTTP y con `sifen.factura_eventos.trace_id`;
- `attempt` inicia en `0`;
- `createdAt` se genera desde backend;
- no incluye XML;
- no incluye certificados;
- no incluye contraseñas;
- no incluye `DATABASE_URL`;
- no incluye stack traces.

### 10.5. Respuesta HTTP esperada

`POST /facturas` responde `202 Accepted` únicamente si el commit transaccional fue exitoso.

Ejemplo validado:

```json
{
  "data": {
    "facturaId": 3,
    "estado": "Recibida",
    "message": "Factura recibida para procesamiento asincrono."
  },
  "traceId": "43494b49-cbaa-408a-a7b3-801da7eaab87"
}
```

### 10.6. Evidencia funcional validada en TEST

Evidencia de prueba exitosa:

| Elemento | Valor |
| -------- | ----- |
| Base de datos | `sifen-async-bridge-test` |
| Endpoint | `POST /facturas` |
| HTTP | `202 Accepted` |
| `numero_factura` | `B04-084713399` |
| `id_factura` | `3` |
| Estado | `Recibida` |
| `traceId` | `43494b49-cbaa-408a-a7b3-801da7eaab87` |
| Cola | `sifen_jobs` |
| `msg_id` | `3` |
| `attempt` | `0` |

Validaciones SQL realizadas:

```text
sifen.facturas:
- id_factura = 3
- numero_factura = B04-084713399
- estado = Recibida
- intentos_envio = 0

sifen.factura_eventos:
- id_factura = 3
- estado_anterior = NULL
- estado_nuevo = Recibida
- proceso_origen = api_recepcion
- intento = 0
- trace_id = 43494b49-cbaa-408a-a7b3-801da7eaab87

pgmq.q_sifen_jobs:
- message.facturaId = 3
- message.traceId = 43494b49-cbaa-408a-a7b3-801da7eaab87
- message.attempt = 0
```

### 10.7. Evidencia de rollback ante fallo de enqueue

Se ejecutó una prueba controlada usando una cola inválida para forzar fallo de enqueue:

```text
SIFEN_QUEUE_NAME=sifen_jobs_backend04_rollback_forzado
```

Resultado HTTP observado:

```text
HTTP/1.1 503 Service Unavailable
```

Error controlado:

```json
{
  "error": {
    "code": "QUEUE_UNAVAILABLE",
    "message": "Las colas oficiales no se encuentran disponibles.",
    "traceId": "3792fd68-4ad6-4269-90a5-0b9c139a3a4a"
  }
}
```

Número de factura usado para rollback:

```text
B04-RB-090617267
```

Verificación SQL de residuos:

| Verificación | Resultado |
| ------------ | --------: |
| `facturas_rollback_residuales` | `0` |
| `eventos_rollback_residuales` | `0` |
| `jobs_rollback_residuales` | `0` |

Resultado:

```text
Rollback transaccional validado correctamente.
```

### 10.8. Fuera de alcance preservado

Backend-04 no implementa:

- worker Tokio;
- consumo continuo de `sifen_jobs`;
- `process_once`;
- XML;
- firma digital;
- envío a simulador SIFEN;
- reintentos;
- DLQ funcional;
- `pgmq.archive`;
- `pgmq.delete`;
- `pgmq.pop`;
- limpieza destructiva de datos.

### 10.9. Validaciones de cierre Backend-04

Validaciones ejecutadas:

```powershell
cargo fmt
cargo fmt --check
cargo check
cargo clippy -- -D warnings
cargo test --all-targets
```

Resultado:

```text
cargo fmt OK
cargo fmt --check OK
cargo check OK
cargo clippy -- -D warnings OK
cargo test --all-targets OK
```

Pruebas visibles:

```text
src/lib.rs              21 tests OK
src/main.rs              0 tests OK
tests/api.rs             3 tests OK
tests/integration.rs     1 test OK
Total visible           25 tests OK
```

### 10.10. Archivos incorporados o modificados en Backend-04

| Archivo | Cambio |
| ------- | ------ |
| `src/infrastructure/mod.rs` | Expone el módulo `queue`. |
| `src/infrastructure/queue/mod.rs` | Declara `pgmq_queue`. |
| `src/infrastructure/queue/pgmq_queue.rs` | Implementa `PgmqQueue` y `FacturaJobPayload`. |
| `src/app.rs` | Integra `PgmqQueue` dentro de `AppState`. |
| `src/response.rs` | Agrega generación de `Uuid` y respuesta con `traceId` externo. |
| `src/api/handlers/factura_handler.rs` | Conecta `POST /facturas` con el servicio real de creación. |
| `src/application/factura_service.rs` | Implementa `crear_factura` con transacción, evento y enqueue. |
| `README.md` | Documenta el cierre funcional de Backend-04. |

---

## 11. Reglas de integración entre BD y Backend

- El backend consume el contrato PostgreSQL aprobado; no lo redefine.
- La carpeta `database/` se preserva durante Backend-00, Backend-01, Backend-02, Backend-03 y Backend-04.
- No se deben modificar migraciones, scripts de verificación, evidencias de cierre, `VERSION.md` ni `MIGRATION_RULES.md` como parte de Backend-04.
- El backend debe usar nombres calificados por schema en consultas consumibles por SQLx, por ejemplo `sifen.facturas`.
- El endpoint `GET /health` no debe consultar PostgreSQL ni PGMQ.
- El endpoint `GET /ready` debe limitarse a validar de forma read-only el contrato mínimo aprobado en DB-06.
- Backend-01, Backend-02 y Backend-03 no deben consumir, borrar, archivar, crear ni enviar mensajes en PGMQ.
- Backend-04 solo puede enviar mensajes mediante `pgmq.send` hacia `sifen_jobs` dentro de la transacción de recepción.
- Backend-04 no debe consumir mensajes como worker.
- Backend-04 no debe crear colas físicas PGMQ.
- Las futuras integraciones con colas deberán respetar las colas oficiales `sifen_jobs` y `sifen_dlq`.
- La capa `src/domain/` debe mantener reglas de negocio internas sin reescribir el contrato físico de PostgreSQL.
- Los secretos reales no deben versionarse en `.env`, `.env.example`, documentación ni commits.

---

## 12. Configuración de entorno

El archivo `.env.example` debe servir como plantilla segura para configuración local, sin incluir credenciales reales.

Ejemplo de variables esperadas:

```env
APP_NAME=sifen-async-bridge
APP_ENV=local
APP_HOST=127.0.0.1
APP_PORT=8080
DATABASE_URL=postgres://usuario:password@localhost:5432/sifen-async-bridge
TEST_DATABASE_URL=postgres://usuario:password@localhost:5432/sifen-async-bridge-test
SIFEN_QUEUE_NAME=sifen_jobs
SIFEN_DLQ_NAME=sifen_dlq
SIFEN_WORKER_ENABLED=false
RUST_LOG=info
```

> Los valores anteriores son referencias de estructura. No deben usarse contraseñas reales dentro del repositorio.

Para ejecutar Backend-04 contra TEST:

```powershell
$env:APP_NAME="sifen-async-bridge"
$env:APP_ENV="test"
$env:APP_HOST="127.0.0.1"
$env:APP_PORT="8080"
$env:RUST_LOG="info"
$env:DATABASE_URL="postgres://postgres:postgres@localhost:5432/sifen-async-bridge-test"
$env:SIFEN_QUEUE_NAME="sifen_jobs"
$env:SIFEN_DLQ_NAME="sifen_dlq"
$env:SIFEN_WORKER_ENABLED="false"

cargo run
```

> No versionar credenciales reales. Ajustar usuario y contraseña localmente según el ambiente.

---

## 13. Validaciones de cierre del backend

Ejecutar en PowerShell desde la raíz del repositorio.

### 13.1. Validaciones generales

```powershell
cargo fmt
cargo fmt --check
cargo check
cargo clippy -- -D warnings
cargo test --all-targets
```

### 13.2. Evidencia esperada de Backend-00

```text
Backend-00:
- estructura Rust creada;
- carpeta database/ preservada sin cambios;
- .env.example creado sin secretos reales;
- tests/ contiene prueba real;
- cargo check OK;
- cargo fmt --check OK;
- cargo clippy -- -D warnings OK;
- cargo test --all-targets OK.
```

### 13.3. Evidencia esperada de Backend-01

```text
Backend-01:
- AppConfig carga y valida configuración mínima;
- AppState integra configuración y PgPool;
- /health responde sin consultar PostgreSQL;
- /ready valida read-only objetos mínimos del contrato DB-06;
- no se modifican migraciones, status, verification, VERSION.md ni MIGRATION_RULES.md;
- no se consumen ni modifican mensajes PGMQ;
- cargo check OK;
- cargo fmt --check OK;
- cargo clippy -- -D warnings OK;
- cargo test --all-targets OK.
```

### 13.4. Evidencia esperada de Backend-02

```text
Backend-02:
- src/domain/ incorporado;
- máquina de estados de dominio implementada;
- dependencias serde, chrono, uuid, rust_decimal y features SQLx verificadas;
- módulo domain conectado sin duplicar declaraciones innecesarias;
- carpeta database/ preservada sin modificaciones;
- contrato PostgreSQL DB-06 intacto;
- cargo check OK;
- cargo fmt --check OK;
- cargo clippy -- -D warnings OK;
- cargo test --all-targets OK.
```

### 13.5. Evidencia esperada de Backend-03

```text
Backend-03:
- API base de facturas incorporada;
- DTOs, handlers, routes, services y repositories SQLx implementados;
- GET /facturas/{id_factura} responde contra sifen.facturas;
- GET /facturas/{id_factura}/eventos responde contra sifen.factura_eventos;
- POST /facturas queda preparado pero bloqueado hasta Backend-04;
- sifen.facturas se consulta sin columna trace_id porque no pertenece a la tabla principal;
- sifen.factura_eventos conserva trace_id histórico;
- FacturaStateService usa estado_esperado y valida rows_affected;
- carpeta database/ preservada sin modificaciones;
- contrato PostgreSQL DB-06 intacto;
- cargo check OK;
- cargo fmt --check OK;
- cargo clippy -- -D warnings OK;
- cargo test --all-targets OK;
- validación manual GET /facturas/1 OK;
- validación manual GET /facturas/1/eventos OK.
```

### 13.6. Evidencia esperada de Backend-04

```text
Backend-04:
- PgmqQueue incorporado en src/infrastructure/queue/pgmq_queue.rs;
- AppState integra PgPool, AppConfig y PgmqQueue;
- POST /facturas deja de estar bloqueado y responde 202 Accepted;
- POST /facturas ejecuta insert de factura, evento inicial y pgmq.send('sifen_jobs', payload) dentro de una misma transacción SQL;
- payload de cola incluye facturaId, traceId, attempt = 0 y createdAt;
- traceId coincide entre respuesta HTTP, sifen.factura_eventos y pgmq.q_sifen_jobs;
- rollback probado ante fallo de enqueue con QUEUE_UNAVAILABLE;
- verificación de rollback sin residuos: facturas = 0, eventos = 0, jobs = 0;
- no se crean colas desde backend;
- no se consumen mensajes como worker;
- no se modifican database/migrations, database/verification, database/status, database/VERSION.md ni database/MIGRATION_RULES.md;
- cargo fmt OK;
- cargo fmt --check OK;
- cargo check OK;
- cargo clippy -- -D warnings OK;
- cargo test --all-targets OK.
```

### 13.7. Validación real contra DB-06 en TEST

Para activar las pruebas reales contra la base TEST aprobada:

```powershell
$env:RUN_DB_TESTS="1"
$env:TEST_DATABASE_URL="postgres://usuario:password@localhost:5432/sifen-async-bridge-test"
$env:SIFEN_QUEUE_NAME="sifen_jobs"
$env:SIFEN_DLQ_NAME="sifen_dlq"
cargo test --all-targets
```

> Esta validación debe ejecutarse únicamente en un ambiente local o de prueba preparado para verificar el contrato DB-06.

### 13.8. Prueba manual de `POST /facturas` contra TEST

Con el servidor iniciado contra TEST:

```powershell
$numero = "B04-" + (Get-Date -Format "HHmmssfff")

$body = @{
    numeroFactura = $numero
    rucEmisor     = "80000000-1"
    rucReceptor   = "90000000-2"
    fechaEmision  = "2026-06-04T10:00:00Z"
    montoTotal    = 1500.75
} | ConvertTo-Json -Compress

$bodyPath = "$env:TEMP\sifen_factura_backend04.json"

$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText($bodyPath, $body, $utf8NoBom)

curl.exe -i -X POST "http://127.0.0.1:8080/facturas" `
  -H "Content-Type: application/json" `
  --data-binary "@$bodyPath"

"NUMERO_FACTURA_USADO=$numero"
"BODY_PATH=$bodyPath"
```

Resultado esperado:

```text
HTTP/1.1 202 Accepted
```

---

## 14. Estado por fases

| Fase       | Componente    | Estado                      | Descripción |
| ---------- | ------------- | --------------------------- | ----------- |
| DB-00      | Base de datos | Cerrada                     | Bootstrap y estructura documental inicial. |
| DB-01      | Base de datos | Cerrada                     | Contrato inicial del schema y objetos base. |
| DB-02      | Base de datos | Cerrada                     | Historial de eventos de factura. |
| DB-03      | Base de datos | Cerrada                     | PGMQ SQL-only y colas oficiales. |
| DB-04      | Base de datos | Cerrada                     | Índices técnicos y de consulta. |
| DB-05      | Base de datos | Cerrada                     | Validación de encolado transaccional. |
| DB-06      | Base de datos | Cerrada y aprobada          | Evidencia final y cierre del contrato PostgreSQL. |
| Backend-00 | Backend Rust  | Implementada                | Git y estructura base Rust. |
| Backend-01 | Backend Rust  | Implementada                | Configuración, PostgreSQL, `GET /health` y `GET /ready`. |
| Backend-02 | Backend Rust  | Implementada                | Dominio y máquina de estados inicial. |
| Backend-03 | Backend Rust  | Implementada                | API base de facturas e historial contra contrato DB-06. |
| Backend-04 | Backend Rust  | Implementada                | PGMQ y encolado transaccional real de `POST /facturas`. |

---

## 15. Próxima fase prevista del backend

Las siguientes fases del backend deberán continuar sin afectar el contrato PostgreSQL ya aprobado.

Después de Backend-04, la próxima fase prevista es Backend-05, orientada al worker asíncrono con Tokio para consumir mensajes desde `sifen_jobs`.

Backend-05 deberá ejecutarse mediante su Mini-SKILL correspondiente y sin adelantar XML, firma, simulador, reintentos ni DLQ fuera del alcance autorizado.

Reglas vigentes para la siguiente fase:

- no modificar `database/migrations/` sin aprobación explícita;
- no alterar el contrato DB-06 desde el backend;
- no consumir mensajes PGMQ fuera del worker autorizado de Backend-05;
- no adelantar XML, firma, simulador, reintentos ni DLQ sin fase aprobada;
- cerrar cada fase con validaciones, evidencia y commit independiente.

---

## 16. Criterios de seguridad del repositorio

- No versionar archivos `.env` reales.
- No versionar certificados reales dentro de `certs/`.
- No incluir dumps, backups, tokens, llaves privadas ni credenciales.
- No modificar el contrato DB-00 a DB-06 durante fases backend salvo fase DB explícitamente aprobada.
- Mantener commits pequeños, explicativos y vinculados a la fase correspondiente.

---

## 17. Estado actual resumido

El proyecto `sifen-async-bridge` cuenta con un contrato PostgreSQL cerrado y aprobado hasta DB-06, listo para ser consumido por el backend Rust.

La Fase Backend-00 estableció la estructura base del backend sin tocar la base de datos.

La Fase Backend-01 incorpora la configuración de entorno, el `PgPool`, el endpoint `GET /health` sin dependencia de PostgreSQL y el endpoint `GET /ready` con validación read-only del contrato DB-06.

La Fase Backend-02 incorpora la capa inicial de dominio y la máquina de estados, manteniendo intacto el contrato PostgreSQL aprobado.

La Fase Backend-03 incorpora la API base de facturas e historial, consumiendo `sifen.facturas` y `sifen.factura_eventos` mediante SQLx, validando manualmente `GET /facturas/1` y `GET /facturas/1/eventos`, y dejando `POST /facturas` preparado pero bloqueado hasta Backend-04 para evitar un flujo asíncrono final sin enqueue transaccional.

La Fase Backend-04 habilita `POST /facturas` como flujo funcional real, ejecutando insert de factura, registro de evento inicial y enqueue en `sifen_jobs` dentro de una misma transacción SQL. La fase valida HTTP 202 Accepted, existencia de factura, evento inicial, job PGMQ, coincidencia de traceId y rollback completo ante fallo de enqueue, sin modificar el contrato PostgreSQL ni consumir mensajes como worker.

El proyecto queda preparado para continuar con Backend-05 mediante un Mini-SKILL independiente, manteniendo la regla de no afectar el contrato PostgreSQL aprobado y sin adelantar fases posteriores.
