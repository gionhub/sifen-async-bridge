# sifen-async-bridge

Proyecto `sifen-async-bridge` para construir un puente asíncrono de integración orientado a facturación electrónica simulada tipo SIFEN, con contrato PostgreSQL cerrado y backend Rust en implementación progresiva.

El proyecto se desarrolla por fases controladas. La base de datos ya fue cerrada documental y técnicamente hasta DB-06, y el backend Rust inicia su construcción consumiendo ese contrato existente sin modificarlo.

---

## 1. Propósito general

El propósito del proyecto es implementar una solución backend en Rust que consuma un contrato PostgreSQL previamente definido para gestionar el flujo asíncrono de facturas, eventos, colas técnicas y procesos asociados al simulador SIFEN.

La base de datos funciona como contrato físico y fuente de verdad para el backend. El backend Rust debe respetar ese contrato mediante SQLx, sin reconstruir, corregir ni reemplazar la estructura ya aprobada.

---

## 2. Estado general del proyecto

| Componente               | Estado                            | Observación                                                   |
| ------------------------ | --------------------------------- | ------------------------------------------------------------- |
| Base de datos PostgreSQL | Cerrada hasta DB-06               | Contrato aprobado para consumo desde backend Rust.            |
| Backend Rust             | Iniciado en Backend-00            | Estructura base creada, sin conexión todavía a PostgreSQL.    |
| Migraciones SQL          | Cerradas para el contrato inicial | No deben modificarse durante Backend-00.                      |
| Validaciones backend     | Pendientes de ejecución local     | Deben ejecutarse con `cargo check`, `fmt`, `clippy` y `test`. |

---

## 3. Stack técnico previsto

| Capa                       | Tecnología   |
| -------------------------- | ------------ |
| Lenguaje backend           | Rust         |
| Framework HTTP previsto    | Axum         |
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

Durante Backend-00 no se modifica la carpeta `database/`, no se ejecutan migraciones y no se agregan objetos propios en `public`.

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
│   └── .gitkeep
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

## 7. Reglas de integración entre BD y Backend

- El backend consume el contrato PostgreSQL aprobado; no lo redefine.
- La carpeta `database/` se preserva durante Backend-00.
- No se deben modificar migraciones, scripts de verificación ni evidencias de cierre de DB-06 como parte de Backend-00.
- El backend debe preparar su estructura Rust sin introducir dependencias funcionales todavía contra PostgreSQL.
- Las futuras consultas SQLx deberán respetar nombres calificados por schema, por ejemplo `sifen.facturas`.
- Los secretos reales no deben versionarse en `.env`, `.env.example`, documentación ni commits.

---

## 8. Configuración de entorno

El archivo `.env.example` debe servir como plantilla segura para configuración local, sin incluir credenciales reales.

Ejemplo de variables esperadas para fases posteriores:

```env
APP_ENV=development
APP_HOST=127.0.0.1
APP_PORT=3000
DATABASE_URL=postgres://usuario:password@localhost:5432/sifen-async-bridge
TEST_DATABASE_URL=postgres://usuario:password@localhost:5432/sifen-async-bridge-test
RUST_LOG=info
```

> Los valores anteriores son referencias de estructura. No deben usarse contraseñas reales dentro del repositorio.

---

## 9. Validaciones de cierre de Backend-00

Ejecutar en PowerShell desde la raíz del repositorio:

```powershell
cargo check
cargo fmt --check
cargo clippy -- -D warnings
cargo test --all-targets
```

### Evidencia esperada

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

---

## 10. Estado por fases

| Fase       | Componente    | Estado              | Descripción                                       |
| ---------- | ------------- | ------------------- | ------------------------------------------------- |
| DB-00      | Base de datos | Cerrada             | Bootstrap y estructura documental inicial.        |
| DB-01      | Base de datos | Cerrada             | Contrato inicial del schema y objetos base.       |
| DB-02      | Base de datos | Cerrada             | Historial de eventos de factura.                  |
| DB-03      | Base de datos | Cerrada             | PGMQ SQL-only y colas oficiales.                  |
| DB-04      | Base de datos | Cerrada             | Índices técnicos y de consulta.                   |
| DB-05      | Base de datos | Cerrada             | Validación de encolado transaccional.             |
| DB-06      | Base de datos | Cerrada y aprobada  | Evidencia final y cierre del contrato PostgreSQL. |
| Backend-00 | Backend Rust  | En validación local | Git y estructura base Rust.                       |

---

## 11. Próxima fase prevista del backend

Las siguientes fases del backend deberán continuar sin afectar el contrato PostgreSQL ya aprobado:

- Backend-01: configuración de entorno y carga segura de variables.

Cada fase deberá cerrarse con validaciones, evidencia y commit independiente.

---

## 12. Criterios de seguridad del repositorio

- No versionar archivos `.env` reales.
- No versionar certificados reales dentro de `certs/`.
- No incluir dumps, backups, tokens, llaves privadas ni credenciales.
- No modificar el contrato DB-00 a DB-06 durante fases iniciales del backend.
- Mantener commits pequeños, explicativos y vinculados a la fase correspondiente.

---

## 13. Estado actual resumido

El proyecto `sifen-async-bridge` cuenta con un contrato PostgreSQL cerrado y aprobado hasta DB-06, listo para ser consumido por el backend Rust.

La Fase Backend-00 establece la estructura base del backend sin tocar la base de datos, dejando preparado el repositorio para continuar con las siguientes fases de implementación.
