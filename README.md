# sifen-async-bridge

Proyecto `sifen-async-bridge` para construir un puente asíncrono de integración orientado a facturación electrónica simulada tipo SIFEN, con contrato PostgreSQL cerrado y backend Rust en implementación progresiva.

El proyecto se desarrolla por fases controladas. La base de datos ya fue cerrada documental y técnicamente hasta DB-06, y el backend Rust avanza consumiendo ese contrato existente sin modificarlo.

---

## 1. Propósito general

El propósito del proyecto es implementar una solución backend en Rust que consuma un contrato PostgreSQL previamente definido para gestionar el flujo asíncrono de facturas, eventos, colas técnicas y procesos asociados al simulador SIFEN.

La base de datos funciona como contrato físico y fuente de verdad para el backend. El backend Rust debe respetar ese contrato mediante SQLx, sin reconstruir, corregir ni reemplazar la estructura ya aprobada.

---

## 2. Estado general del proyecto

| Componente               | Estado                            | Observación                                                                 |
| ------------------------ | --------------------------------- | --------------------------------------------------------------------------- |
| Base de datos PostgreSQL | Cerrada hasta DB-06               | Contrato aprobado para consumo desde backend Rust.                          |
| Backend Rust             | Implementado hasta Backend-03     | Configuración, `PgPool`, `/health`, `/ready`, dominio, máquina de estados, API base de facturas e historial incorporados progresivamente. |
| Migraciones SQL          | Cerradas para el contrato inicial | No deben modificarse durante Backend-03.                                    |
| Validaciones backend     | Disponibles para ejecución local  | Deben ejecutarse con `cargo check`, `fmt`, `clippy` y `test`.               |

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

| Carpeta         | Responsabilidad                                                                                   |
| --------------- | ------------------------------------------------------------------------------------------------- |
| `bootstrap/`    | Crear las bases locales desde una conexión administrativa, normalmente contra la base `postgres`. |
| `migrations/`   | Contener scripts de creación del contrato PostgreSQL aprobado.                                    |
| `verification/` | Guardar scripts de validación SQL por fase.                                                       |
| `seeds/`        | Guardar datos simulados opcionales, nunca necesarios para crear la estructura base.               |
| `status/`       | Registrar estado de ejecución por ambiente y evidencia de cierre.                                 |
| `backups/`      | Documentar reglas de respaldo local sin incluir dumps ni datos sensibles por defecto.             |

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

El backend Rust representa la capa de aplicación que consumirá el contrato PostgreSQL existente.

Hasta Backend-03, el backend incorpora la estructura base del proyecto, la carga segura de configuración, el estado compartido de aplicación, la creación del `PgPool`, el endpoint `GET /health`, el endpoint `GET /ready` con validación read-only del contrato DB-06, la capa inicial de dominio con su máquina de estados, la API base de consulta de facturas y la consulta de historial de eventos.

Durante Backend-00, Backend-01, Backend-02 y Backend-03 no se modifica la carpeta `database/`, no se ejecutan migraciones y no se agregan objetos propios en `public`.

En Backend-03, el endpoint `POST /facturas` queda preparado a nivel de DTO, handler y service, pero permanece bloqueado funcionalmente hasta Backend-04 para evitar facturas persistidas sin enqueue transaccional en `pgmq`.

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
│   ├── app.rs
│   ├── config.rs
│   ├── error.rs
│   ├── response.rs
│   ├── api/
│   ├── domain/
│   ├── infrastructure/
│   ├── services/
│   ├── queue/
│   ├── worker/
│   └── simulator/
└── tests/
    ├── README.md
    ├── common/
    ├── api/
    ├── integration/
    ├── queue/
    ├── worker/
    ├── simulator/
    └── e2e/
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


## 10. Reglas de integración entre BD y Backend

- El backend consume el contrato PostgreSQL aprobado; no lo redefine.
- La carpeta `database/` se preserva durante Backend-00, Backend-01, Backend-02 y Backend-03.
- No se deben modificar migraciones, scripts de verificación, evidencias de cierre, `VERSION.md` ni `MIGRATION_RULES.md` como parte de Backend-03.
- El backend debe usar nombres calificados por schema en consultas consumibles por SQLx, por ejemplo `sifen.facturas`.
- El endpoint `GET /health` no debe consultar PostgreSQL ni PGMQ.
- El endpoint `GET /ready` debe limitarse a validar de forma read-only el contrato mínimo aprobado en DB-06.
- Backend-01, Backend-02 y Backend-03 no deben consumir, borrar, archivar, crear ni enviar mensajes en PGMQ.
- Las futuras integraciones con colas deberán respetar las colas oficiales `sifen_jobs` y `sifen_dlq`.
- La capa `src/domain/` debe mantener reglas de negocio internas sin reescribir el contrato físico de PostgreSQL.
- Backend-03 debe mantener `POST /facturas` bloqueado hasta Backend-04, cuando se implemente el enqueue transaccional.
- Los secretos reales no deben versionarse en `.env`, `.env.example`, documentación ni commits.

---

## 11. Configuración de entorno

El archivo `.env.example` debe servir como plantilla segura para configuración local, sin incluir credenciales reales.

Ejemplo de variables esperadas desde Backend-01:

```env
APP_NAME=sifen-async-bridge
APP_ENV=local
APP_HOST=127.0.0.1
APP_PORT=8080
DATABASE_URL=postgres://usuario:password@localhost:5432/sifen-async-bridge
TEST_DATABASE_URL=postgres://usuario:password@localhost:5432/sifen-async-bridge-test
SIFEN_QUEUE_NAME=sifen_jobs
SIFEN_DLQ_NAME=sifen_dlq
RUST_LOG=info
```

> Los valores anteriores son referencias de estructura. No deben usarse contraseñas reales dentro del repositorio.

---

## 12. Validaciones de cierre del backend

Ejecutar en PowerShell desde la raíz del repositorio.

### 12.1. Validaciones generales

```powershell
cargo check
cargo fmt --check
cargo clippy -- -D warnings
cargo test --all-targets
```

### 12.2. Evidencia esperada de Backend-00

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

### 12.3. Evidencia esperada de Backend-01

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

### 12.4. Evidencia esperada de Backend-02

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

### 12.5. Evidencia esperada de Backend-03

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

### 12.6. Validación real contra DB-06 en TEST

Para activar las pruebas reales contra la base TEST aprobada:

```powershell
$env:RUN_DB_TESTS="1"
$env:TEST_DATABASE_URL="postgres://usuario:password@localhost:5432/sifen-async-bridge-test"
$env:SIFEN_QUEUE_NAME="sifen_jobs"
$env:SIFEN_DLQ_NAME="sifen_dlq"
cargo test --all-targets
```

> Esta validación debe ejecutarse únicamente en un ambiente local o de prueba preparado para verificar el contrato DB-06.

---

## 13. Estado por fases

| Fase       | Componente    | Estado                      | Descripción                                              |
| ---------- | ------------- | --------------------------- | -------------------------------------------------------- |
| DB-00      | Base de datos | Cerrada                     | Bootstrap y estructura documental inicial.               |
| DB-01      | Base de datos | Cerrada                     | Contrato inicial del schema y objetos base.              |
| DB-02      | Base de datos | Cerrada                     | Historial de eventos de factura.                         |
| DB-03      | Base de datos | Cerrada                     | PGMQ SQL-only y colas oficiales.                         |
| DB-04      | Base de datos | Cerrada                     | Índices técnicos y de consulta.                          |
| DB-05      | Base de datos | Cerrada                     | Validación de encolado transaccional.                    |
| DB-06      | Base de datos | Cerrada y aprobada          | Evidencia final y cierre del contrato PostgreSQL.        |
| Backend-00 | Backend Rust  | Implementada                | Git y estructura base Rust.                              |
| Backend-01 | Backend Rust  | Implementada                | Configuración, PostgreSQL, `GET /health` y `GET /ready`. |
| Backend-02 | Backend Rust  | Implementada                | Dominio y máquina de estados inicial.                    |
| Backend-03 | Backend Rust  | Implementada                | API base de facturas e historial contra contrato DB-06.  |

---

## 14. Próxima fase prevista del backend

Las siguientes fases del backend deberán continuar sin afectar el contrato PostgreSQL ya aprobado.

Después de Backend-03, la próxima fase prevista es Backend-04, orientada al cierre funcional de `POST /facturas` con inserción, evento inicial y enqueue transaccional en `pgmq`, siempre mediante su Mini-SKILL correspondiente y manteniendo las reglas de aislamiento documental y técnico ya aplicadas:

- no modificar `database/migrations/` sin aprobación explícita;
- no alterar el contrato DB-06 desde el backend;
- no consumir mensajes PGMQ hasta que la fase correspondiente lo indique;
- no cerrar `POST /facturas` como flujo funcional completo sin garantizar enqueue transaccional;
- cerrar cada fase con validaciones, evidencia y commit independiente.

---

## 15. Criterios de seguridad del repositorio

- No versionar archivos `.env` reales.
- No versionar certificados reales dentro de `certs/`.
- No incluir dumps, backups, tokens, llaves privadas ni credenciales.
- No modificar el contrato DB-00 a DB-06 durante fases iniciales del backend.
- Mantener commits pequeños, explicativos y vinculados a la fase correspondiente.

---

## 16. Estado actual resumido

El proyecto `sifen-async-bridge` cuenta con un contrato PostgreSQL cerrado y aprobado hasta DB-06, listo para ser consumido por el backend Rust.

La Fase Backend-00 estableció la estructura base del backend sin tocar la base de datos.

La Fase Backend-01 incorpora la configuración de entorno, el `PgPool`, el endpoint `GET /health` sin dependencia de PostgreSQL y el endpoint `GET /ready` con validación read-only del contrato DB-06.

La Fase Backend-02 incorpora la capa inicial de dominio y la máquina de estados, manteniendo intacto el contrato PostgreSQL aprobado.

La Fase Backend-03 incorpora la API base de facturas e historial, consumiendo `sifen.facturas` y `sifen.factura_eventos` mediante SQLx, validando manualmente `GET /facturas/1` y `GET /facturas/1/eventos`, y dejando `POST /facturas` preparado pero bloqueado hasta Backend-04 para evitar un flujo asíncrono final sin enqueue transaccional.

El proyecto queda preparado para continuar con Backend-04 mediante un Mini-SKILL independiente, manteniendo la regla de no afectar el contrato PostgreSQL aprobado.
