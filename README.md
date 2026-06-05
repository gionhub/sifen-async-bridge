<a id="readme-top"></a>

<div align="center">

[![Rust](https://img.shields.io/badge/Rust-2024-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Axum](https://img.shields.io/badge/Axum-HTTP-854a9c?style=for-the-badge)](https://github.com/tokio-rs/axum)
[![Tokio](https://img.shields.io/badge/Tokio-Async-5f4b8b?style=for-the-badge)](https://tokio.rs/)
[![SQLx](https://img.shields.io/badge/SQLx-PostgreSQL-336791?style=for-the-badge)](https://github.com/launchbadge/sqlx)
[![PostgreSQL](https://img.shields.io/badge/PostgreSQL-18.x-316192?style=for-the-badge&logo=postgresql&logoColor=white)](https://www.postgresql.org/)
[![PGMQ](https://img.shields.io/badge/PGMQ-Queues-0b7285?style=for-the-badge)](https://github.com/tembo-io/pgmq)
[![License](https://img.shields.io/badge/license-pending-lightgrey?style=for-the-badge)](#license)

<p align="center">
  <img
    src="assets/rust_repo.png"
    alt="Rust backend visual banner"
    width="720"
  />
</p>

<h1 align="center">sifen-async-bridge</h1>

<p align="center">
  Backend profesional en Rust para integración asíncrona de facturación electrónica simulada tipo SIFEN, con contrato PostgreSQL cerrado, colas PGMQ, worker Tokio, simulador local SET/SIFEN, trazabilidad con <code>traceId</code>, retry técnico y DLQ funcional.
  <br />
  <a href="#usage"><strong>Explorar endpoints »</strong></a>
  ·
  <a href="#getting-started"><strong>Ejecutar localmente »</strong></a>
  ·
  <a href="#validation"><strong>Ver pruebas »</strong></a>
  ·
  <a href="#roadmap"><strong>Ver roadmap »</strong></a>
</p>

</div>

---

<details>
<summary><strong>Tabla de contenidos</strong></summary>

- [About The Project](#about-the-project)
- [Built With](#built-with)
  - [Dependencias principales](#dependencias-principales)
- [Estado actual](#estado-actual)
- [Arquitectura del repositorio](#arquitectura-del-repositorio)
  - [Responsabilidades principales](#responsabilidades-principales)
- [Getting Started](#getting-started)
  - [Prerequisites](#prerequisites)
  - [Installation](#installation)
  - [Environment Variables](#environment-variables)
  - [Database Setup](#database-setup)
  - [Run Locally](#run-locally)
- [Usage](#usage)
  - [Endpoints de la API](#endpoints-de-la-api)
  - [Probar `/health`](#probar-health)
  - [Probar `/ready`](#probar-ready)
  - [Probar `POST /facturas`](#probar-post-facturas)
  - [Probar `GET /facturas/{id_factura}`](#probar-get-facturasid_factura)
  - [Probar historial de eventos](#probar-historial-de-eventos)
  - [Ejecutar simulador local SET/SIFEN](#ejecutar-simulador-local-setsifen)
  - [Formato estándar de respuesta exitosa](#formato-estándar-de-respuesta-exitosa)
  - [Formato estándar de respuesta de error](#formato-estándar-de-respuesta-de-error)
- [Security Factors](#security-factors)
  - [Reglas vigentes](#reglas-vigentes)
  - [Contrato PostgreSQL como fuente de verdad](#contrato-postgresql-como-fuente-de-verdad)
- [Validation](#validation)
  - [Validaciones Rust](#validaciones-rust)
  - [Suite visible de pruebas](#suite-visible-de-pruebas)
  - [Validaciones HTTP y SQL](#validaciones-http-y-sql)
  - [Flujos funcionales validados](#flujos-funcionales-validados)
- [Alcance no implementado](#alcance-no-implementado)
- [Roadmap](#roadmap)
  - [Estado por fases](#estado-por-fases)
  - [Fase de Cierre Completada](#fase-de-cierre-completada)
- [Documentación técnica detallada por fases](#documentación-técnica-detallada-por-fases)
- [4. Contrato PostgreSQL](#4-contrato-postgresql)
  - [4.1. Propósito de la base de datos](#41-propósito-de-la-base-de-datos)
  - [4.2. Bases locales](#42-bases-locales)
  - [4.3. Estructura documental de base de datos](#43-estructura-documental-de-base-de-datos)
  - [4.4. Responsabilidad por carpeta](#44-responsabilidad-por-carpeta)
  - [4.5. Reglas obligatorias de base de datos](#45-reglas-obligatorias-de-base-de-datos)
  - [4.6. Bootstrap inicial de base de datos](#46-bootstrap-inicial-de-base-de-datos)
  - [4.7. DB-06 — Evidencia final y cierre del contrato PostgreSQL](#47-db-06--evidencia-final-y-cierre-del-contrato-postgresql)
- [5. Backend Rust](#5-backend-rust)
- [6. Backend Fase 00 — Git y estructura base Rust](#6-backend-fase-00--git-y-estructura-base-rust)
  - [6.1. Alcance implementado](#61-alcance-implementado)
  - [6.2. Fuera de alcance en Backend-00](#62-fuera-de-alcance-en-backend-00)
  - [6.3. Estructura base esperada del repositorio](#63-estructura-base-esperada-del-repositorio)
- [7. Backend Fase 01 — Configuración, PostgreSQL, `/health` y `/ready`](#7-backend-fase-01--configuración-postgresql-health-y-ready)
  - [7.1. Alcance implementado](#71-alcance-implementado)
  - [7.2. Reglas preservadas](#72-reglas-preservadas)
  - [7.3. Variables principales](#73-variables-principales)
  - [7.4. Ejecutar servidor](#74-ejecutar-servidor)
  - [7.5. Probar endpoints](#75-probar-endpoints)
  - [7.6. Validaciones de cierre](#76-validaciones-de-cierre)
  - [7.7. Validación real contra DB-06 en TEST](#77-validación-real-contra-db-06-en-test)
  - [7.8. Estado esperado](#78-estado-esperado)
- [8. Backend Fase 02 — Dominio y máquina de estados](#8-backend-fase-02--dominio-y-máquina-de-estados)
  - [8.1. Alcance implementado](#81-alcance-implementado)
  - [8.2. Ajuste de dependencias en `Cargo.toml`](#82-ajuste-de-dependencias-en-cargotoml)
  - [8.3. Conexión del módulo de dominio](#83-conexión-del-módulo-de-dominio)
  - [8.4. Reglas preservadas durante Backend-02](#84-reglas-preservadas-durante-backend-02)
  - [8.5. Validaciones de cierre](#85-validaciones-de-cierre)
  - [8.6. Estado esperado](#86-estado-esperado)
- [9. Backend Fase 03 — API base de facturas e historial](#9-backend-fase-03--api-base-de-facturas-e-historial)
  - [9.1. Alcance implementado](#91-alcance-implementado)
  - [9.2. Reglas críticas preservadas](#92-reglas-críticas-preservadas)
  - [9.3. Endpoints incorporados](#93-endpoints-incorporados)
  - [9.4. Alineación con el contrato PostgreSQL](#94-alineación-con-el-contrato-postgresql)
  - [9.5. Protección de transiciones de estado](#95-protección-de-transiciones-de-estado)
  - [9.6. Dependencia agregada](#96-dependencia-agregada)
  - [9.7. Validaciones de cierre](#97-validaciones-de-cierre)
  - [9.8. Validación manual de endpoints](#98-validación-manual-de-endpoints)
  - [9.9. Commits de cierre Backend-03](#99-commits-de-cierre-backend-03)
  - [9.10. Estado esperado](#910-estado-esperado)
- [10. Backend Fase 04 — PGMQ y encolado transaccional](#10-backend-fase-04--pgmq-y-encolado-transaccional)
  - [10.1. Alcance implementado](#101-alcance-implementado)
  - [10.2. Flujo transaccional implementado](#102-flujo-transaccional-implementado)
  - [10.3. Adapter PGMQ](#103-adapter-pgmq)
  - [10.4. Payload oficial del job](#104-payload-oficial-del-job)
  - [10.5. Respuesta HTTP esperada](#105-respuesta-http-esperada)
  - [10.6. Evidencia funcional validada en TEST](#106-evidencia-funcional-validada-en-test)
  - [10.7. Evidencia de rollback ante fallo de enqueue](#107-evidencia-de-rollback-ante-fallo-de-enqueue)
  - [10.8. Fuera de alcance preservado](#108-fuera-de-alcance-preservado)
  - [10.9. Validaciones de cierre Backend-04](#109-validaciones-de-cierre-backend-04)
  - [10.10. Archivos incorporados o modificados en Backend-04](#1010-archivos-incorporados-o-modificados-en-backend-04)
- [11. Backend Fase 05 — Worker asíncrono con Tokio](#11-backend-fase-05--worker-asíncrono-con-tokio)
  - [11.1. Alcance implementado](#111-alcance-implementado)
  - [11.2. Flujo funcional implementado](#112-flujo-funcional-implementado)
  - [11.3. Adapter PGMQ ampliado](#113-adapter-pgmq-ampliado)
  - [11.4. Worker Tokio](#114-worker-tokio)
  - [11.5. Integración en `main.rs`](#115-integración-en-mainrs)
  - [11.6. Variables de entorno de Backend-05](#116-variables-de-entorno-de-backend-05)
  - [11.7. Evidencia manual validada en TEST](#117-evidencia-manual-validada-en-test)
  - [11.8. Pruebas automatizadas de Backend-05](#118-pruebas-automatizadas-de-backend-05)
  - [11.9. Validaciones de cierre Backend-05](#119-validaciones-de-cierre-backend-05)
  - [11.10. Archivos incorporados o modificados en Backend-05](#1110-archivos-incorporados-o-modificados-en-backend-05)
  - [11.11. Fuera de alcance preservado](#1111-fuera-de-alcance-preservado)
- [12. Backend Fase 06 — XML y firma digital simulada](#12-backend-fase-06--xml-y-firma-digital-simulada)
  - [12.1. Alcance implementado](#121-alcance-implementado)
  - [12.2. Flujo funcional implementado](#122-flujo-funcional-implementado)
  - [12.3. XML simulado](#123-xml-simulado)
  - [12.4. Firma digital simulada](#124-firma-digital-simulada)
  - [12.5. Variables de entorno de Backend-06](#125-variables-de-entorno-de-backend-06)
  - [12.6. Protección de certificados y secretos](#126-protección-de-certificados-y-secretos)
  - [12.7. Repositories ampliados](#127-repositories-ampliados)
  - [12.8. Pruebas automatizadas de Backend-06](#128-pruebas-automatizadas-de-backend-06)
  - [12.9. Validación real contra TEST](#129-validación-real-contra-test)
  - [12.10. Evidencia manual validada en TEST](#1210-evidencia-manual-validada-en-test)
  - [12.11. Validaciones de cierre Backend-06](#1211-validaciones-de-cierre-backend-06)
  - [12.12. Archivos incorporados o modificados en Backend-06](#1212-archivos-incorporados-o-modificados-en-backend-06)
  - [12.13. Fuera de alcance preservado](#1213-fuera-de-alcance-preservado)
- [13. Backend Fase 07 — Simulador SET/SIFEN, cliente HTTP, resiliencia y DLQ](#13-backend-fase-07--simulador-setsifen-cliente-http-resiliencia-y-dlq)
  - [13.1. Alcance implementado](#131-alcance-implementado)
  - [13.2. Flujo funcional implementado](#132-flujo-funcional-implementado)
  - [13.3. Simulador local SET/SIFEN](#133-simulador-local-setsifen)
  - [13.4. Cliente HTTP del simulador](#134-cliente-http-del-simulador)
  - [13.5. Variables de entorno de Backend-07](#135-variables-de-entorno-de-backend-07)
  - [13.6. Mapeo de respuestas del simulador](#136-mapeo-de-respuestas-del-simulador)
  - [13.7. Retry técnico y backoff](#137-retry-técnico-y-backoff)
  - [13.8. DLQ funcional](#138-dlq-funcional)
  - [13.9. Evidencia funcional validada en TEST](#139-evidencia-funcional-validada-en-test)
    - [Caso `200 -> Aprobada`](#caso-200---aprobada)
    - [Caso `400/422 -> Rechazada sin DLQ`](#caso-400422---rechazada-sin-dlq)
    - [Caso `500 -> retry_handler + reencolado`](#caso-500---retry_handler--reencolado)
    - [Caso `500 -> Error + DLQ al superar intentos`](#caso-500---error--dlq-al-superar-intentos)
  - [13.10. Pruebas automatizadas de Backend-07](#1310-pruebas-automatizadas-de-backend-07)
  - [13.11. Archivos incorporados o modificados en Backend-07](#1311-archivos-incorporados-o-modificados-en-backend-07)
  - [13.12. Fuera de alcance preservado](#1312-fuera-de-alcance-preservado)
  - [13.13. Validaciones de cierre Backend-07](#1313-validaciones-de-cierre-backend-07)
- [14. Backend Fase 08 — QA local y evidencias técnicas](#14-backend-fase-08--qa-local-y-evidencias-técnicas)
  - [14.1. Alcance implementado](#141-alcance-implementado)
  - [14.2. Documentos de evidencia generados](#142-documentos-de-evidencia-generados)
  - [14.3. Validaciones cargo ejecutadas](#143-validaciones-cargo-ejecutadas)
  - [14.4. Revisión de seguridad](#144-revisión-de-seguridad)
  - [14.5. Flujo feliz validado — `Aprobada`](#145-flujo-feliz-validado--aprobada)
  - [14.6. Rechazo funcional validado — `Rechazada`](#146-rechazo-funcional-validado--rechazada)
  - [14.7. Fallo técnico definitivo validado — `Error + sifen_dlq`](#147-fallo-técnico-definitivo-validado--error--sifen_dlq)
  - [14.8. Logs técnicos relevantes](#148-logs-técnicos-relevantes)
  - [14.9. Fuera de alcance preservado](#149-fuera-de-alcance-preservado)
  - [14.10. Validaciones de cierre Backend-08](#1410-validaciones-de-cierre-backend-08)
- [15. Reglas de integración entre BD y Backend](#15-reglas-de-integración-entre-bd-y-backend)
- [16. Configuración de entorno](#16-configuración-de-entorno)
- [17. Validaciones de cierre del backend](#17-validaciones-de-cierre-del-backend)
  - [17.1. Validaciones generales](#171-validaciones-generales)
  - [17.2. Evidencia esperada de Backend-00](#172-evidencia-esperada-de-backend-00)
  - [17.3. Evidencia esperada de Backend-01](#173-evidencia-esperada-de-backend-01)
  - [17.4. Evidencia esperada de Backend-02](#174-evidencia-esperada-de-backend-02)
  - [17.5. Evidencia esperada de Backend-03](#175-evidencia-esperada-de-backend-03)
  - [17.6. Evidencia esperada de Backend-04](#176-evidencia-esperada-de-backend-04)
  - [17.7. Evidencia esperada de Backend-05](#177-evidencia-esperada-de-backend-05)
  - [17.8. Evidencia esperada de Backend-06](#178-evidencia-esperada-de-backend-06)
  - [17.9. Evidencia esperada de Backend-07](#179-evidencia-esperada-de-backend-07)
  - [17.10. Validación real contra DB-06 en TEST](#1710-validación-real-contra-db-06-en-test)
  - [17.11. Prueba manual de `POST /facturas` contra TEST](#1711-prueba-manual-de-post-facturas-contra-test)
- [18. Estado por fases](#18-estado-por-fases)
- [19. Cierre documental y estado final del backend](#19-cierre-documental-y-estado-final-del-backend)
- [20. Criterios de seguridad del repositorio](#20-criterios-de-seguridad-del-repositorio)
- [21. Estado actual resumido](#21-estado-actual-resumido)
- [License](#license)
- [Contact](#contact)
- [Conclusión técnica](#conclusión-técnica)

</details>

---

## About The Project

**sifen-async-bridge** es un backend incremental diseñado como entregable técnico profesional para demostrar integración asíncrona, resiliencia operativa y control de estados en un flujo de facturación electrónica simulada tipo SIFEN.

El proyecto parte de una regla central: la base de datos PostgreSQL ya cerrada hasta **DB-06** es el contrato físico y la fuente de verdad. El backend Rust consume ese contrato mediante SQLx, sin reconstruirlo, corregirlo ni reemplazarlo desde código.

La solución implementa una API y un worker asíncrono orientados a estas necesidades principales:

- Recibir facturas mediante `POST /facturas` y responder `202 Accepted` cuando la recepción, el evento inicial y el encolado transaccional son exitosos.
- Consultar facturas e historial de eventos mediante endpoints HTTP controlados.
- Procesar mensajes desde `sifen_jobs` con un worker Tokio.
- Generar XML simulado y firma digital simulada tipo `XAdES-BES-SIMULADA`.
- Enviar XML firmado a un simulador local SET/SIFEN.
- Manejar respuestas `200`, `400/422`, `500` y timeout con reglas diferenciadas.
- Reintentar fallos técnicos con backoff y enviar a `sifen_dlq` al superar el máximo permitido.
- Preservar trazabilidad con `traceId` desde la recepción HTTP hasta eventos, cola principal y DLQ.
- Mantener evidencia técnica, validaciones `cargo`, pruebas automatizadas y pruebas manuales HTTP/SQL.

A diferencia de un ejemplo básico de API, este proyecto fue construido por fases estrictas de ingeniería:

- **Contrato de base de datos cerrado:** el backend no modifica migraciones ni crea objetos propios en `public`.
- **Transacciones seguras:** `POST /facturas` realiza insert de factura, evento inicial y `pgmq.send` dentro de una misma transacción.
- **Máquina de estados:** los cambios de estado pasan por `FacturaStateService`, usando estado esperado y validación de `rows_affected`.
- **Worker testeable:** `SifenWorker::process_once` permite probar el procesamiento sin depender de un loop infinito.
- **Resiliencia controlada:** los rechazos funcionales no se reintentan; los fallos técnicos sí usan retry, backoff y DLQ.
- **QA documentado:** Backend-08 consolida pruebas automatizadas, evidencias HTTP, evidencias SQL y dictamen de cierre.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

## Built With

| Tecnología             | Uso en el proyecto                                               |
| ---------------------- | ---------------------------------------------------------------- |
| **Rust 2024**          | Lenguaje principal del backend.                                  |
| **Axum**               | Framework HTTP para rutas, handlers y respuestas JSON.           |
| **Tokio**              | Runtime asíncrono para servidor HTTP y worker.                   |
| **SQLx**               | Acceso a PostgreSQL mediante consultas parametrizadas.           |
| **PostgreSQL 18.x**    | Base de datos relacional y contrato físico del proyecto.         |
| **PGMQ**               | Cola principal `sifen_jobs` y cola de errores `sifen_dlq`.       |
| **Reqwest**            | Cliente HTTP para comunicación con el simulador local SET/SIFEN. |
| **Serde / serde_json** | Serialización y deserialización de DTOs y payloads de cola.      |
| **UUID**               | Generación y correlación de `traceId`.                           |
| **chrono**             | Manejo de fechas y timestamps.                                   |
| **rust_decimal**       | Manejo de montos monetarios.                                     |
| **quick-xml**          | Generación determinística de XML simulado.                       |
| **sha2 / hex**         | Marca técnica verificable para firma digital simulada.           |
| **validator**          | Validación estructural de DTOs de entrada.                       |
| **thiserror / anyhow** | Modelo controlado de errores.                                    |
| **tracing**            | Logging técnico y trazabilidad interna.                          |
| **dotenvy**            | Carga local de variables de entorno.                             |

### Dependencias principales

Dependencias y crates principales consolidados durante las fases implementadas:

| Crate                  | Propósito                                                                           |
| ---------------------- | ----------------------------------------------------------------------------------- |
| `axum`                 | Servidor HTTP, rutas y handlers.                                                    |
| `tokio`                | Runtime asíncrono y ejecución del worker.                                           |
| `sqlx`                 | Acceso a PostgreSQL con soporte para `postgres`, `chrono`, `uuid` y `rust_decimal`. |
| `serde` / `serde_json` | Serialización de DTOs, respuestas y payloads PGMQ.                                  |
| `uuid`                 | Generación de `traceId` y correlación técnica.                                      |
| `chrono`               | Fechas, timestamps y campos temporales.                                             |
| `rust_decimal`         | Montos monetarios de facturas.                                                      |
| `validator`            | Validación estructural de DTOs HTTP.                                                |
| `reqwest`              | Cliente HTTP del simulador SET/SIFEN con `json` y `rustls-tls`.                     |
| `quick-xml`            | Construcción de XML simulado determinístico.                                        |
| `sha2` / `hex`         | Marca técnica de firma digital simulada.                                            |
| `tempfile`             | Soporte de pruebas locales.                                                         |
| `thiserror` / `anyhow` | Errores controlados de aplicación e infraestructura.                                |
| `tracing`              | Logging técnico y trazabilidad interna.                                             |
| `dotenvy`              | Carga local de variables de entorno.                                                |

> Nota: las versiones exactas deben validarse contra el `Cargo.toml` real del repositorio. Esta sección documenta el conjunto funcional de dependencias, sin sustituir el archivo de dependencias del proyecto.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

## Estado actual

Estado del proyecto: **Backend implementado hasta Backend-08 — QA local y evidencias técnicas consolidadas**.

El contrato PostgreSQL del proyecto se encuentra cerrado hasta **DB-06**. El backend Rust se encuentra implementado hasta **Backend-08**, incluyendo recepción HTTP, encolado transaccional, worker Tokio, XML, firma simulada, simulador SET/SIFEN, cliente HTTP, retry, backoff, DLQ y evidencias de QA.

Resumen funcional confirmado:

- `GET /health` valida que el proceso HTTP está vivo, sin consultar PostgreSQL.
- `GET /ready` valida de forma read-only el contrato mínimo aprobado en DB-06.
- `POST /facturas` ejecuta insert de factura, evento inicial y enqueue en `sifen_jobs` dentro de una misma transacción.
- `GET /facturas/{id_factura}` consulta una factura existente.
- `GET /facturas/{id_factura}/eventos` consulta su historial cronológico.
- El worker consume mensajes desde `sifen_jobs`, procesa estados, registra eventos y borra mensajes únicamente tras éxito controlado.
- El XML simulado y la firma simulada se persisten en `sifen.facturas`.
- El simulador local SET/SIFEN permite validar respuestas `success`, `reject`, `reject400`, `error` y `timeout`.
- Los rechazos funcionales `400/422` finalizan en `Rechazada` sin retry ni DLQ.
- Los fallos técnicos `500`, timeout o conexión fallida activan retry/backoff y DLQ al superar `SIFEN_MAX_RETRIES`.
- Backend-08 confirma 60 pruebas visibles OK y evidencia funcional para `Aprobada`, `Rechazada` y `Error + sifen_dlq`.
- Los archivos protegidos de `database/` se preservan sin modificaciones durante las fases backend.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

## Arquitectura del repositorio

Estructura principal esperada del repositorio:

```text
sifen-async-bridge/
|
|-- .env.example
|-- .gitignore
|-- README.md
|-- Cargo.toml
|-- Cargo.lock
|
|-- assets/
|   |-- rust_repo.png
|
|-- certs/
|   |-- .gitkeep
|
|-- database/
|   |-- README.md
|   |-- VERSION.md
|   |-- MIGRATION_RULES.md
|   |-- bootstrap/
|   |-- migrations/
|   |-- seeds/
|   |-- verification/
|   |-- status/
|   |-- backups/
|
|-- docs/
|   |-- evidencias/
|       |-- QA_LOCAL_BACKEND_08.md
|       |-- HTTP_EVIDENCE_BACKEND_08.md
|       |-- SQL_EVIDENCE_BACKEND_08.md
|       |-- TEST_SUMMARY_BACKEND_08.md
|
|-- src/
|   |-- api/
|   |-- application/
|   |-- domain/
|   |-- infrastructure/
|   |   |-- queue/
|   |   |-- signer/
|   |   |-- xml/
|   |-- worker/
|   |-- app.rs
|   |-- config.rs
|   |-- error.rs
|   |-- lib.rs
|   |-- main.rs
|   |-- response.rs
|
|-- tests/
    |-- api.rs
    |-- integration.rs
    |-- queue.rs
    |-- simulator.rs
    |-- worker.rs
    |-- api/
    |-- common/
    |-- e2e/
    |-- integration/
    |-- queue/
    |-- simulator/
    |-- worker/
```

### Responsabilidades principales

| Ruta / módulo                | Responsabilidad                                                                |
| ---------------------------- | ------------------------------------------------------------------------------ |
| `src/main.rs`                | Punto de entrada, arranque HTTP y activación opcional del worker.              |
| `src/app.rs`                 | Construcción del router y estado compartido `AppState`.                        |
| `src/config.rs`              | Carga y validación de variables de entorno.                                    |
| `src/error.rs`               | Modelo central de errores públicos y sanitizados.                              |
| `src/response.rs`            | Respuestas estándar y generación/correlación de `traceId`.                     |
| `src/api/`                   | Rutas, DTOs y handlers HTTP.                                                   |
| `src/application/`           | Servicios de aplicación, recepción de facturas y transiciones.                 |
| `src/domain/`                | Reglas de negocio, estados y máquina de transiciones.                          |
| `src/infrastructure/queue/`  | Adapter PGMQ, payloads y operaciones autorizadas sobre colas.                  |
| `src/infrastructure/xml/`    | Generación de XML simulado.                                                    |
| `src/infrastructure/signer/` | Firma digital simulada.                                                        |
| `src/worker/`                | Worker Tokio, `process_once` y procesamiento continuo.                         |
| `database/`                  | Contrato PostgreSQL aprobado, migraciones, verificaciones y estado documental. |
| `docs/evidencias/`           | Evidencias QA, HTTP, SQL y resumen de pruebas Backend-08.                      |
| `tests/`                     | Pruebas automatizadas por API, integración, cola, simulador y worker.          |

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

## Getting Started

Esta sección resume cómo levantar el proyecto localmente desde cero, respetando el contrato PostgreSQL ya aprobado.

### Prerequisites

Antes de ejecutar el backend, se requiere:

- Rust toolchain instalado.
- PostgreSQL 18.x disponible localmente.
- Extensión PGMQ instalada y colas oficiales ya creadas por los scripts aprobados.
- Bases locales `sifen-async-bridge` y `sifen-async-bridge-test` creadas.
- PowerShell, terminal integrada de VS Code o consola equivalente.
- Git instalado si se desea versionar localmente el proyecto.

Verificar Rust:

```powershell
rustc --version
cargo --version
```

Verificar PostgreSQL en Windows, ajustando la ruta si corresponde:

```powershell
& "C:\Program Files\PostgreSQL\18\bin\psql.exe" --version
```

Verificar Git:

```powershell
git --version
```

### Installation

1. Ubicarse en la carpeta del proyecto:

```powershell
cd C:\Proyectos\sifen-async-bridge
```

2. Copiar el archivo de variables de entorno:

```powershell
Copy-Item .env.example .env
```

3. Editar `.env` con los valores locales reales.

4. Validar compilación:

```powershell
cargo check
```

### Environment Variables

Variables principales esperadas:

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
SIFEN_WORKER_POLL_INTERVAL_SECONDS=5
SIFEN_WORKER_VISIBILITY_TIMEOUT_SECONDS=30
SIFEN_MAX_RETRIES=5
SIFEN_CERT_PATH=./certs/certificado_prueba.p12
SIFEN_CERT_PASSWORD=changeit
SIFEN_SIMULATOR_URL=http://127.0.0.1:9090/recepcion
SIFEN_SIMULATOR_TIMEOUT_SECONDS=10
SIFEN_SIMULATOR_HOST=127.0.0.1
SIFEN_SIMULATOR_PORT=9090
SIFEN_SIMULATOR_MODE=success
RUST_LOG=info
```

Notas de seguridad:

- `.env` no debe versionarse.
- `.env.example` sí debe permanecer versionado, pero sin secretos reales.
- `DATABASE_URL`, contraseñas, certificados, tokens y llaves privadas no deben exponerse en documentación pública.
- `SIFEN_CERT_PASSWORD=changeit` es únicamente un valor de prueba local.

### Database Setup

Crear bases locales desde una conexión administrativa:

```powershell
psql -d postgres -f database/bootstrap/000_create_databases.sql
```

Verificar bases:

```sql
SELECT datname
FROM pg_database
WHERE datname IN ('sifen-async-bridge', 'sifen-async-bridge-test')
ORDER BY datname;
```

El contrato aprobado debe conservar:

- schema oficial `sifen`;
- tablas `sifen.facturas` y `sifen.factura_eventos`;
- colas oficiales `sifen_jobs` y `sifen_dlq`;
- índices, constraints y verificaciones de DB-00 a DB-06;
- ausencia de objetos propios del dominio en `public`.

### Run Locally

Ejecutar backend sin worker:

```powershell
cargo run --bin sifen-async-bridge
```

Ejecutar simulador local SET/SIFEN en otra terminal:

```powershell
$env:SIFEN_SIMULATOR_HOST="127.0.0.1"
$env:SIFEN_SIMULATOR_PORT="9090"
$env:SIFEN_SIMULATOR_MODE="success"

cargo run --bin sifen_simulator
```

Ejecutar backend con worker habilitado:

```powershell
$env:SIFEN_WORKER_ENABLED="true"
$env:SIFEN_SIMULATOR_URL="http://127.0.0.1:9090/recepcion"

cargo run --bin sifen-async-bridge
```

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

## Usage

### Endpoints de la API

| Método | Endpoint                         | Propósito                                                           | Depende de PostgreSQL |       Usa PGMQ        | Trazabilidad |
| :----- | :------------------------------- | :------------------------------------------------------------------ | :-------------------: | :-------------------: | :----------: |
| `GET`  | `/health`                        | Confirma que el proceso HTTP está vivo.                             |          No           |          No           |      Sí      |
| `GET`  | `/ready`                         | Valida de forma read-only el contrato DB-06.                        |          Sí           | Sí, solo verificación |      Sí      |
| `POST` | `/facturas`                      | Recibe factura, registra evento inicial y encola job transaccional. |          Sí           |          Sí           |      Sí      |
| `GET`  | `/facturas/{id_factura}`         | Consulta una factura por identificador.                             |          Sí           |          No           |      Sí      |
| `GET`  | `/facturas/{id_factura}/eventos` | Consulta el historial de eventos de una factura.                    |          Sí           |          No           |      Sí      |

No existen endpoints productivos de integración real con SET/SIFEN en esta versión. El envío externo está simulado mediante un binario local controlado.

### Probar `/health`

```powershell
curl.exe -i http://127.0.0.1:8080/health
```

Resultado esperado:

```text
HTTP/1.1 200 OK
```

### Probar `/ready`

```powershell
curl.exe -i http://127.0.0.1:8080/ready
```

Resultado esperado con PostgreSQL/PGMQ disponibles:

```text
HTTP/1.1 200 OK
```

Resultado esperado si el contrato mínimo no está disponible:

```json
{
  "error": {
    "code": "SERVICE_NOT_READY",
    "message": "El servicio no esta listo para operar.",
    "traceId": "..."
  }
}
```

### Probar `POST /facturas`

```powershell
$body = @{
  numeroFactura = "B04-084713399"
  rucEmisor = "80012345-6"
  rucReceptor = "90067890-1"
  fechaEmision = "2026-06-04T14:47:13Z"
  montoTotal = "1500.00"
} | ConvertTo-Json

Invoke-RestMethod `
  -Method Post `
  -Uri http://127.0.0.1:8080/facturas `
  -ContentType "application/json" `
  -Body $body | ConvertTo-Json -Depth 5
```

Respuesta esperada cuando la transacción completa fue exitosa:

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

### Probar `GET /facturas/{id_factura}`

```powershell
curl.exe -i http://127.0.0.1:8080/facturas/3
```

Resultado esperado:

```text
HTTP/1.1 200 OK
```

### Probar historial de eventos

```powershell
curl.exe -i http://127.0.0.1:8080/facturas/3/eventos
```

Resultado esperado:

```text
HTTP/1.1 200 OK
```

### Ejecutar simulador local SET/SIFEN

Modos disponibles:

```powershell
$env:SIFEN_SIMULATOR_MODE="success"   # 200 -> Aprobada
$env:SIFEN_SIMULATOR_MODE="reject"    # 422 -> Rechazada
$env:SIFEN_SIMULATOR_MODE="reject400" # 400 -> Rechazada
$env:SIFEN_SIMULATOR_MODE="error"     # 500 -> retry o DLQ
$env:SIFEN_SIMULATOR_MODE="timeout"   # timeout -> retry o DLQ
```

Arranque:

```powershell
cargo run --bin sifen_simulator
```

### Formato estándar de respuesta exitosa

```json
{
  "data": {},
  "traceId": "..."
}
```

### Formato estándar de respuesta de error

```json
{
  "error": {
    "code": "NOT_FOUND",
    "message": "Recurso no encontrado.",
    "traceId": "..."
  }
}
```

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

## Security Factors

### Reglas vigentes

- No versionar `.env` reales.
- No versionar certificados reales dentro de `certs/`.
- No incluir dumps, backups, tokens, llaves privadas ni credenciales.
- No exponer `DATABASE_URL`, contraseñas, tokens, secretos, SQL crudo ni stack traces en respuestas públicas.
- No modificar el contrato DB-00 a DB-06 durante fases backend salvo fase DB explícitamente aprobada.
- No crear colas físicas desde Rust.
- No crear objetos propios del dominio en `public`.
- Mantener `sifen_jobs` y `sifen_dlq` como colas oficiales.
- Mantener `GET /health` sin dependencia de PostgreSQL.
- Mantener `GET /ready` como validación read-only del contrato mínimo aprobado.
- Mantener `FacturaStateService` como único punto autorizado para cambios reales de estado.
- Tratar `400/422` como rechazos funcionales, no como errores técnicos reintentables.
- Usar DLQ solo para fallos técnicos definitivos.

### Contrato PostgreSQL como fuente de verdad

El backend consume el contrato físico aprobado; no lo redefine. Las fases backend preservan:

- `database/migrations/`;
- `database/status/`;
- `database/verification/`;
- `database/VERSION.md`;
- `database/MIGRATION_RULES.md`;
- schema `sifen`;
- tablas `sifen.facturas` y `sifen.factura_eventos`;
- colas `sifen_jobs` y `sifen_dlq`.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

## Validation

### Validaciones Rust

Ejecutar desde la raíz del repositorio:

```powershell
cargo fmt
cargo fmt --check
cargo check
cargo clippy -- -D warnings
cargo test --all-targets
```

Resultado consolidado de Backend-08:

```text
cargo fmt                 OK
cargo fmt --check         OK
cargo check               OK
cargo clippy -D warnings  OK
cargo test --all-targets  OK
```

### Suite visible de pruebas

Suite visible consolidada en Backend-08:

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

Evolución relevante de pruebas por fase:

| Fase       | Validación visible documentada        |
| ---------- | ------------------------------------- |
| Backend-04 | 25 tests OK.                          |
| Backend-05 | 31 tests OK.                          |
| Backend-06 | 37 tests OK.                          |
| Backend-07 | 60 tests OK.                          |
| Backend-08 | 60 tests OK + evidencias HTTP/SQL/QA. |

### Validaciones HTTP y SQL

Backend-08 consolida evidencias en:

```text
docs/evidencias/
├── QA_LOCAL_BACKEND_08.md
├── HTTP_EVIDENCE_BACKEND_08.md
├── SQL_EVIDENCE_BACKEND_08.md
└── TEST_SUMMARY_BACKEND_08.md
```

Estas evidencias documentan:

- `/health`;
- `/ready`;
- `POST /facturas`;
- `GET /facturas/{id_factura}`;
- `GET /facturas/{id_factura}/eventos`;
- facturas en `sifen.facturas`;
- eventos cronológicos en `sifen.factura_eventos`;
- estado de `sifen_jobs`;
- estado de `sifen_dlq`.

### Flujos funcionales validados

| Flujo                        | Resultado esperado                                                                                     | Dictamen |
| ---------------------------- | ------------------------------------------------------------------------------------------------------ | -------- |
| `200 -> Aprobada`            | Factura finaliza en `Aprobada`, sin residuos en `sifen_jobs` ni `sifen_dlq`.                           | APROBADO |
| `400/422 -> Rechazada`       | Factura finaliza en `Rechazada`, sin retry ni DLQ.                                                     | APROBADO |
| `500/timeout -> retry`       | Se registra `retry_handler`, se incrementa intento y se reencola con backoff.                          | APROBADO |
| `500/timeout -> Error + DLQ` | Al superar intentos, se registra `dlq_handler`, factura pasa a `Error` y payload queda en `sifen_dlq`. | APROBADO |

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

## Alcance no implementado

Esta primera versión funcional no implementa:

- integración real con SET/SIFEN productivo;
- firma digital legal productiva;
- certificados reales;
- validación fiscal real;
- autenticación y autorización;
- frontend;
- dashboard administrativo;
- observabilidad avanzada;
- métricas Prometheus;
- tracing distribuido externo;
- endpoint manual de retry;
- limpieza automática de DLQ;
- reproceso manual de DLQ.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

## Roadmap

### Estado por fases

| Fase       | Capa          | Estado             | Resultado                                                                                                                                                                                                                                                                                                  |
| ---------- | ------------- | ------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DB-00      | Base de datos | Cerrada            | Bootstrap y estructura documental inicial.                                                                                                                                                                                                                                                                 |
| DB-01      | Base de datos | Cerrada            | Schema y objetos base.                                                                                                                                                                                                                                                                                     |
| DB-02      | Base de datos | Cerrada            | Historial de eventos de factura.                                                                                                                                                                                                                                                                           |
| DB-03      | Base de datos | Cerrada            | PGMQ SQL-only y colas oficiales.                                                                                                                                                                                                                                                                           |
| DB-04      | Base de datos | Cerrada            | Índices técnicos y de consulta.                                                                                                                                                                                                                                                                            |
| DB-05      | Base de datos | Cerrada            | Validación de encolado transaccional.                                                                                                                                                                                                                                                                      |
| DB-06      | Base de datos | Cerrada y aprobada | Evidencia final y cierre del contrato PostgreSQL.                                                                                                                                                                                                                                                          |
| Backend-00 | Backend Rust  | Implementada       | Git y estructura base Rust.                                                                                                                                                                                                                                                                                |
| Backend-01 | Backend Rust  | Implementada       | Configuración, PostgreSQL, `/health` y `/ready`.                                                                                                                                                                                                                                                           |
| Backend-02 | Backend Rust  | Implementada       | Dominio y máquina de estados.                                                                                                                                                                                                                                                                              |
| Backend-03 | Backend Rust  | Implementada       | API base de facturas e historial.                                                                                                                                                                                                                                                                          |
| Backend-04 | Backend Rust  | Implementada       | PGMQ y encolado transaccional de `POST /facturas`.                                                                                                                                                                                                                                                         |
| Backend-05 | Backend Rust  | Implementada       | Worker Tokio, `process_once`, transición a `EnProcesoFirma` y delete controlado.                                                                                                                                                                                                                           |
| Backend-06 | Backend Rust  | Implementada       | XML simulado, firma simulada y transición a `Firmada`.                                                                                                                                                                                                                                                     |
| Backend-07 | Backend Rust  | Implementada       | Simulador SET/SIFEN, cliente HTTP, retry, backoff y DLQ.                                                                                                                                                                                                                                                   |
| Backend-08 | Backend Rust  | Implementada       | QA local, evidencias técnicas, pruebas HTTP/SQL y cierre funcional de flujos.                                                                                                                                                                                                                              |
| Backend-09 | Backend Rust  | Implementada       | Documentación operativa final y cierre profesional de portafolio: consolidación del `README.md`, guía de ejecución local, arquitectura backend, decisiones técnicas, guía de testing, cierre técnico y documentación explícita de firma simulada, simulador local SET/SIFEN, worker, colas, backoff y DLQ. |

### Fase de Cierre Completada

La fase final completada es **Backend-09**, orientada a la documentación operativa final y al cierre profesional de portafolio del proyecto `sifen-async-bridge`.

Esta fase consolidó el `README.md` principal, la guía de ejecución local, la arquitectura backend, las decisiones técnicas, la guía de testing y el documento de cierre técnico. También dejó documentados los endpoints disponibles, variables de entorno, ejecución de API, worker Tokio, simulador local SET/SIFEN, flujo asíncrono, XML, firma digital simulada, reintentos, backoff, DLQ y evidencias técnicas generadas en Backend-08.

> [!IMPORTANT]
> Backend-09 no agrega funcionalidad nueva. Su alcance es documental y de cierre de portafolio.

> [!WARNING]
> La firma XAdES-BES documentada en el proyecto es simulada y no productiva. El simulador SET/SIFEN es local y no representa integración oficial real.

Reglas preservadas durante el cierre:

* no se modificó `database/migrations/`;
* no se alteró el contrato DB-06 desde backend;
* no se crearon colas físicas desde Rust;
* se mantuvo `FacturaStateService` como único punto autorizado para cambios de estado;
* se conservaron los procesos oficiales ya validados;
* se referenciaron las evidencias de `docs/evidencias/`;
* se cerró la fase como documentación operativa y de portafolio, sin agregar funcionalidad nueva.

Estado final:

```text
Backend-09 completada.
Backend Rust documentado para ejecución local, revisión técnica y presentación profesional.
Contrato PostgreSQL DB-06 preservado.
Proyecto listo para portafolio técnico.
```

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

## Documentación técnica detallada por fases

El siguiente bloque conserva la explicación técnica extensa del README original de SIFEN, especialmente las fases, reglas, pruebas, comandos, evidencias y dictámenes de validación.

<details>
<summary><strong>Ver detalle técnico completo preservado</strong></summary>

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

El backend Rust representa la capa de aplicación que consume el contrato PostgreSQL existente.

Hasta Backend-08, el backend incorpora:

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
- flujo funcional real de `POST /facturas` con insert de factura, evento inicial y enqueue transaccional en `sifen_jobs`;
- worker asíncrono con Tokio para consumir mensajes desde `sifen_jobs`;
- unidad testeable `SifenWorker::process_once` para procesar un mensaje sin depender del loop infinito;
- transición inicial `Recibida` -> `EnProcesoFirma` mediante `FacturaStateService`;
- registro de evento histórico `worker_pgmq`;
- generación de XML simulado determinístico;
- firma digital simulada tipo XAdES-BES-SIMULADA;
- persistencia de `xml_generado` y `xml_firmado`;
- transición `EnProcesoFirma` -> `Firmada` mediante `FacturaStateService`;
- registro de evento histórico `firma_digital_simulada`;
- borrado controlado del mensaje PGMQ únicamente después de completar el procesamiento autorizado por Backend-06.
- simulador local SET/SIFEN ejecutable como binario independiente `sifen_simulator`;
- cliente HTTP `reqwest` para enviar XML firmado al simulador;
- transición `Firmada` -> `EnviadaSET` mediante `FacturaStateService`;
- manejo de respuesta `200 OK` como `Aprobada` con `proceso_origen = simulador_set_respuesta_200`;
- manejo de respuestas `400/422` como `Rechazada` sin retry ni DLQ con `proceso_origen = simulador_set_rechazo_funcional`;
- manejo de `500`, timeout o fallo de conexión como fallo técnico reintentable;
- retry técnico con `retry_handler`, backoff exponencial y reencolado en `sifen_jobs`;
- envío a `sifen_dlq` al superar `SIFEN_MAX_RETRIES`;
- transición `EnviadaSET` -> `Error` con `proceso_origen = dlq_handler`;
- pruebas automatizadas de simulador, cliente HTTP, cola, worker, rechazo funcional, retry y DLQ;
- consolidación QA local Backend-08 con `cargo fmt`, `cargo fmt --check`, `cargo check`, `cargo clippy -- -D warnings` y `cargo test --all-targets`;
- evidencia funcional manual para flujo feliz hasta `Aprobada`, rechazo funcional hasta `Rechazada` y fallo técnico definitivo hasta `Error + sifen_dlq`;
- documentos de evidencia en `docs/evidencias/` para QA local, HTTP, SQL y resumen de pruebas.

Durante Backend-00, Backend-01, Backend-02, Backend-03, Backend-04, Backend-05, Backend-06, Backend-07 y Backend-08 no se modifica la carpeta `database/`, no se ejecutan migraciones, no se crean colas desde backend y no se agregan objetos propios en `public`.

En Backend-04, el endpoint `POST /facturas` queda habilitado funcionalmente y ejecuta insert de factura, registro de evento inicial y enqueue en `sifen_jobs` dentro de una misma transacción SQL.

En Backend-05, el worker Tokio consume mensajes de `sifen_jobs`, carga la factura relacionada, ejecuta la transición `Recibida` -> `EnProcesoFirma` mediante `FacturaStateService`, registra el evento `worker_pgmq` y borra el mensaje únicamente después del procesamiento exitoso autorizado por la fase.

En Backend-06, el worker amplía el procesamiento autorizado: genera XML simulado, realiza firma digital simulada, persiste `xml_generado` y `xml_firmado`, transiciona `EnProcesoFirma` -> `Firmada` mediante `FacturaStateService`, registra el evento `firma_digital_simulada` y borra el mensaje solo después del éxito completo de la fase.

En Backend-07, el worker completa el envío simulado a SET/SIFEN: envía el XML firmado mediante cliente HTTP al simulador local, transiciona `Firmada` -> `EnviadaSET`, procesa respuestas `200`, `400/422`, `500` y timeout, registra los eventos oficiales `envio_simulador_set`, `simulador_set_respuesta_200`, `simulador_set_rechazo_funcional`, `retry_handler` y `dlq_handler`, reencola fallos técnicos con backoff, y envía a `sifen_dlq` cuando se superan los intentos máximos.

En Backend-08, el proyecto consolida QA local y evidencias técnicas sin introducir funcionalidad nueva. Se ejecuta la suite completa de validaciones `cargo`, se revisa seguridad básica del repositorio, se documentan evidencias HTTP/SQL y se validan los tres flujos principales: `Aprobada`, `Rechazada` y `Error + sifen_dlq`.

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
cargo run --bin sifen-async-bridge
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

| Endpoint                             | Estado Backend-03     | Observación                                                                                     |
| ------------------------------------ | --------------------- | ----------------------------------------------------------------------------------------------- |
| `GET /facturas/{id_factura}`         | Implementado          | Consulta `sifen.facturas` por identificador.                                                    |
| `GET /facturas/{id_factura}/eventos` | Implementado          | Consulta `sifen.factura_eventos` asociado a la factura.                                         |
| `POST /facturas`                     | Preparado y bloqueado | Devuelve servicio no listo hasta Backend-04 para evitar persistencia sin enqueue transaccional. |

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
cargo run --bin sifen-async-bridge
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

| Elemento         | Valor                                  |
| ---------------- | -------------------------------------- |
| Base de datos    | `sifen-async-bridge-test`              |
| Endpoint         | `POST /facturas`                       |
| HTTP             | `202 Accepted`                         |
| `numero_factura` | `B04-084713399`                        |
| `id_factura`     | `3`                                    |
| Estado           | `Recibida`                             |
| `traceId`        | `43494b49-cbaa-408a-a7b3-801da7eaab87` |
| Cola             | `sifen_jobs`                           |
| `msg_id`         | `3`                                    |
| `attempt`        | `0`                                    |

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

| Verificación                   | Resultado |
| ------------------------------ | --------: |
| `facturas_rollback_residuales` |       `0` |
| `eventos_rollback_residuales`  |       `0` |
| `jobs_rollback_residuales`     |       `0` |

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

| Archivo                                  | Cambio                                                         |
| ---------------------------------------- | -------------------------------------------------------------- |
| `src/infrastructure/mod.rs`              | Expone el módulo `queue`.                                      |
| `src/infrastructure/queue/mod.rs`        | Declara `pgmq_queue`.                                          |
| `src/infrastructure/queue/pgmq_queue.rs` | Implementa `PgmqQueue` y `FacturaJobPayload`.                  |
| `src/app.rs`                             | Integra `PgmqQueue` dentro de `AppState`.                      |
| `src/response.rs`                        | Agrega generación de `Uuid` y respuesta con `traceId` externo. |
| `src/api/handlers/factura_handler.rs`    | Conecta `POST /facturas` con el servicio real de creación.     |
| `src/application/factura_service.rs`     | Implementa `crear_factura` con transacción, evento y enqueue.  |
| `README.md`                              | Documenta el cierre funcional de Backend-04.                   |

---


## 11. Backend Fase 05 — Worker asíncrono con Tokio

### 11.1. Alcance implementado

La Fase Backend-05 incorpora el primer consumo funcional controlado de mensajes desde la cola `sifen_jobs`, manteniendo intacto el contrato PostgreSQL DB-06.

El alcance implementado incluye:

- extensión controlada de `PgmqQueue` para lectura y borrado de mensajes;
- método `read_one` para leer un único mensaje desde `sifen_jobs`;
- método `delete` para borrar un mensaje por `msg_id` después del éxito controlado;
- estructura `PgmqMessage<T>` para transportar metadatos PGMQ y payload tipado;
- deserialización del payload `FacturaJobPayload` desde JSON;
- incorporación del módulo `src/worker/`;
- creación de `SifenWorker`;
- creación de `SifenWorker::process_once` como unidad testeable;
- creación de `SifenWorker::run_forever` para ejecución continua;
- integración del worker en `main.rs` mediante `tokio::spawn`;
- ejecución del worker únicamente cuando `SIFEN_WORKER_ENABLED=true`;
- transición `Recibida` -> `EnProcesoFirma` mediante `FacturaStateService`;
- registro de evento histórico con `proceso_origen = worker_pgmq`;
- borrado controlado del mensaje después del `commit` exitoso;
- pruebas automatizadas del worker en `tests/worker.rs` y `tests/worker/sifen_worker_test.rs`.

### 11.2. Flujo funcional implementado

El flujo autorizado en Backend-05 queda definido así:

```text
pgmq.read('sifen_jobs', visibility_timeout, 1)
→ deserializar FacturaJobPayload
→ cargar factura desde sifen.facturas
→ validar que la factura exista
→ validar que la factura esté en estado Recibida
→ BEGIN
    FacturaStateService::transicionar_estado_factura(
      Recibida -> EnProcesoFirma,
      proceso_origen = worker_pgmq
    )
  COMMIT
→ pgmq.delete('sifen_jobs', msg_id)
```

La transición se realiza con:

```text
estado_esperado = Recibida
nuevo_estado    = EnProcesoFirma
proceso_origen  = worker_pgmq
```

El worker no actualiza `sifen.facturas.estado` directamente. Toda transición real pasa por `FacturaStateService`, que ya valida la matriz de estados y el resultado de `rows_affected`.

### 11.3. Adapter PGMQ ampliado

En Backend-05, `src/infrastructure/queue/pgmq_queue.rs` mantiene el método de Backend-04:

```rust
send_in_tx(...)
```

Y agrega los métodos autorizados para worker:

```rust
read_one(...)
delete(...)
```

Reglas implementadas:

- solo se permite operar sobre `sifen_jobs`;
- no se crean colas desde Rust;
- no se usa `pgmq.create`;
- no se usa `pgmq.pop`;
- no se usa `pgmq.archive`;
- el borrado se hace explícitamente con `pgmq.delete`;
- el worker decide cuándo borrar, después del procesamiento exitoso;
- los errores de cola se tratan como `QUEUE_UNAVAILABLE`.

SQL equivalente para lectura:

```sql
SELECT
    msg_id,
    read_ct,
    enqueued_at,
    vt,
    message::text AS message_json
FROM pgmq.read($1, $2, 1);
```

SQL equivalente para borrado:

```sql
SELECT pgmq.delete($1, $2);
```

### 11.4. Worker Tokio

El worker se implementa en:

```text
src/worker/sifen_worker.rs
```

Componentes principales:

| Elemento                       | Propósito                                                   |
| ------------------------------ | ----------------------------------------------------------- |
| `SifenWorker`                  | Orquestar consumo inicial de mensajes.                      |
| `process_once`                 | Procesar una unidad de trabajo de forma testeable.          |
| `run_forever`                  | Ejecutar polling continuo cuando el worker esté habilitado. |
| `ProcessOnceResult::NoMessage` | Indicar que la cola no tenía mensajes visibles.             |
| `ProcessOnceResult::Processed` | Indicar mensaje procesado y borrado correctamente.          |
| `ProcessOnceResult::Skipped`   | Indicar mensaje omitido de forma controlada.                |

El worker usa `AppState`, por lo que reutiliza:

- `PgPool`;
- `AppConfig`;
- `PgmqQueue`.

### 11.5. Integración en `main.rs`

El worker se activa únicamente por configuración:

```env
SIFEN_WORKER_ENABLED=true
```

Si la variable está en `false`, el servidor HTTP inicia normalmente sin worker.

Cuando está habilitado, `main.rs` crea un `SifenWorker` y lo ejecuta con:

```rust
tokio::spawn(...)
```

Esto permite correr el servidor HTTP y el worker en el mismo proceso durante esta fase, sin obligar todavía a crear un binario separado.

### 11.6. Variables de entorno de Backend-05

Variables relevantes:

```env
SIFEN_WORKER_ENABLED=false
SIFEN_WORKER_POLL_INTERVAL_SECONDS=5
SIFEN_WORKER_VISIBILITY_TIMEOUT_SECONDS=30
SIFEN_MAX_RETRIES=5
SIFEN_QUEUE_NAME=sifen_jobs
SIFEN_DLQ_NAME=sifen_dlq
```

Notas:

- `SIFEN_WORKER_ENABLED=false` se mantiene como valor seguro por defecto.
- `SIFEN_MAX_RETRIES` queda cargada por configuración, pero Backend-05 no implementa reintentos funcionales.
- `SIFEN_DLQ_NAME` queda disponible por contrato, pero Backend-05 no implementa DLQ funcional.

### 11.7. Evidencia manual validada en TEST

Se ejecutó el backend contra:

```text
Base de datos: sifen-async-bridge-test
Worker: habilitado
Cola: sifen_jobs
```

Configuración usada:

```powershell
$env:APP_NAME="sifen-async-bridge"
$env:APP_ENV="test"
$env:APP_HOST="127.0.0.1"
$env:APP_PORT="8080"
$env:RUST_LOG="info"
$env:DATABASE_URL="postgres://usuario:password@127.0.0.1:5432/sifen-async-bridge-test"
$env:SIFEN_QUEUE_NAME="sifen_jobs"
$env:SIFEN_DLQ_NAME="sifen_dlq"
$env:SIFEN_WORKER_ENABLED="true"
$env:SIFEN_WORKER_POLL_INTERVAL_SECONDS="5"
$env:SIFEN_WORKER_VISIBILITY_TIMEOUT_SECONDS="30"

cargo run --bin sifen-async-bridge
```

Resultado observado en logs:

```text
Worker SIFEN habilitado
Worker SIFEN iniciado
Mensaje leido desde sifen_jobs
Factura transicionada correctamente por worker SIFEN
Mensaje procesado correctamente por worker SIFEN
```

Facturas procesadas manualmente:

| `msg_id` | `id_factura` | `trace_id`                             | Estado inicial | Estado final     |
| -------: | -----------: | -------------------------------------- | -------------- | ---------------- |
|      `1` |          `1` | `00000000-0000-5000-8000-000000000005` | `Recibida`     | `EnProcesoFirma` |
|      `3` |          `3` | `43494b49-cbaa-408a-a7b3-801da7eaab87` | `Recibida`     | `EnProcesoFirma` |

Validación de estados:

```text
id_factura = 1 -> EnProcesoFirma
id_factura = 3 -> EnProcesoFirma
```

Validación de eventos:

```text
id_factura = 1 -> Recibida -> EnProcesoFirma -> worker_pgmq
id_factura = 3 -> Recibida -> EnProcesoFirma -> worker_pgmq
```

Validación de cola:

```text
pgmq.q_sifen_jobs -> (0 rows)
```

Resultado:

```text
Lectura, transición, evento worker_pgmq y delete controlado validados correctamente.
```

### 11.8. Pruebas automatizadas de Backend-05

Se incorporó la suite:

```text
tests/worker.rs
tests/worker/sifen_worker_test.rs
```

Pruebas principales:

| Prueba                                                       | Propósito                                                                                                                   |
| ------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------- |
| `process_once_result_processed_conserva_factura_y_mensaje`   | Validar estructura de resultado procesado.                                                                                  |
| `process_once_result_no_message_es_comparable`               | Validar resultado sin mensajes.                                                                                             |
| `process_once_result_skipped_permite_factura_opcional`       | Validar resultado omitido controladamente.                                                                                  |
| `process_once_mensaje_valido_transiciona_a_en_proceso_firma` | Validar flujo real contra TEST: insert, evento inicial, enqueue, `process_once`, transición, evento `worker_pgmq` y delete. |

La prueba real contra DB se ejecuta solo cuando:

```powershell
$env:RUN_DB_TESTS="1"
$env:TEST_DATABASE_URL="postgres://usuario:password@127.0.0.1:5432/sifen-async-bridge-test"
```

Validación ejecutada:

```powershell
cargo test --test worker -- --nocapture
```

Resultado:

```text
running 4 tests
test sifen_worker_test::process_once_result_no_message_es_comparable ... ok
test sifen_worker_test::process_once_result_processed_conserva_factura_y_mensaje ... ok
test sifen_worker_test::process_once_result_skipped_permite_factura_opcional ... ok
test sifen_worker_test::process_once_mensaje_valido_transiciona_a_en_proceso_firma ... ok

test result: ok. 4 passed; 0 failed
```

### 11.9. Validaciones de cierre Backend-05

Validaciones ejecutadas:

```powershell
cargo fmt
cargo test --test worker -- --nocapture
cargo fmt --check
cargo clippy -- -D warnings
cargo test --all-targets
```

Resultado:

```text
cargo fmt OK
cargo fmt --check OK
cargo clippy -- -D warnings OK
cargo test --all-targets OK
```

Pruebas visibles:

```text
src/lib.rs               23 tests OK
src/main.rs               0 tests OK
tests/api.rs              3 tests OK
tests/integration.rs      1 test OK
tests/worker.rs           4 tests OK
Total visible            31 tests OK
```

### 11.10. Archivos incorporados o modificados en Backend-05

| Archivo                                  | Cambio                                                                                   |
| ---------------------------------------- | ---------------------------------------------------------------------------------------- |
| `src/infrastructure/queue/pgmq_queue.rs` | Agrega lectura `read_one`, borrado `delete`, `PgmqMessage` y deserialización de payload. |
| `src/lib.rs`                             | Expone el módulo `worker`.                                                               |
| `src/main.rs`                            | Lanza el worker con `tokio::spawn` solo si `SIFEN_WORKER_ENABLED=true`.                  |
| `src/worker/mod.rs`                      | Declara el módulo `sifen_worker`.                                                        |
| `src/worker/sifen_worker.rs`             | Implementa `SifenWorker`, `process_once`, `run_forever` y `ProcessOnceResult`.           |
| `tests/worker.rs`                        | Declara la suite raíz de pruebas del worker.                                             |
| `tests/worker/sifen_worker_test.rs`      | Agrega pruebas unitarias y prueba real gated contra TEST.                                |
| `README.md`                              | Documenta el cierre funcional de Backend-05.                                             |

### 11.11. Fuera de alcance preservado

Backend-05 no implementa:

- generación XML;
- firma digital simulada;
- carga de certificado `.p12` o `.pfx`;
- envío HTTP al simulador SET/SIFEN;
- transición `EnProcesoFirma` -> `Firmada`;
- transición `Firmada` -> `EnviadaSET`;
- estados finales `Aprobada`, `Rechazada` o `Error` como resultado del simulador;
- backoff exponencial;
- reintentos funcionales completos;
- movimiento real a `sifen_dlq`;
- simulador local;
- limpieza destructiva de colas;
- cambios al contrato PostgreSQL.

---



## 12. Backend Fase 06 — XML y firma digital simulada

### 12.1. Alcance implementado

La Fase Backend-06 incorpora la generación de XML simulado y la firma digital simulada dentro del worker asíncrono, manteniendo intacto el contrato PostgreSQL DB-06.

El alcance implementado incluye:

- creación del módulo `src/infrastructure/xml/`;
- creación de `src/infrastructure/xml/factura_xml_builder.rs`;
- creación del módulo `src/infrastructure/signer/`;
- creación de `src/infrastructure/signer/xades_simulated_signer.rs`;
- incorporación de `quick-xml` para construir XML determinístico;
- incorporación de `sha2` y `hex` para generar una marca técnica verificable de firma simulada;
- incorporación de `tempfile` como dependencia de pruebas;
- ampliación controlada de `AppError` con `XML_GENERATION_ERROR` y `SIGNING_ERROR`;
- incorporación de métodos en `FacturaRepository` para persistir `xml_generado` y `xml_firmado`;
- actualización de `SifenWorker::process_once` para continuar desde `EnProcesoFirma` hasta `Firmada`;
- generación de XML simulado con datos mínimos de factura;
- firma digital simulada con marca `XAdES-BES-SIMULADA`;
- persistencia de `xml_generado` y `xml_firmado` en `sifen.facturas`;
- transición `EnProcesoFirma` -> `Firmada` mediante `FacturaStateService`;
- registro del evento histórico con `proceso_origen = firma_digital_simulada`;
- borrado del mensaje PGMQ únicamente después del procesamiento exitoso completo de Backend-06;
- pruebas unitarias de XML;
- pruebas unitarias de firma simulada;
- prueba automatizada del worker para validar XML, firma, persistencia, transición a `Firmada`, evento y borrado de mensaje;
- validación manual contra PostgreSQL TEST.

### 12.2. Flujo funcional implementado

El flujo autorizado en Backend-06 queda definido así:

```text
pgmq.read('sifen_jobs', visibility_timeout, 1)
→ deserializar FacturaJobPayload
→ cargar factura desde sifen.facturas
→ si está en Recibida:
    BEGIN
      FacturaStateService::transicionar_estado_factura(
        Recibida -> EnProcesoFirma,
        proceso_origen = worker_pgmq
      )
    COMMIT
→ si está en EnProcesoFirma:
    continuar procesamiento autorizado de Backend-06
→ generar XML simulado determinístico
→ firmar XML de forma simulada
→ BEGIN
    guardar xml_generado
    guardar xml_firmado
    FacturaStateService::transicionar_estado_factura(
      EnProcesoFirma -> Firmada,
      proceso_origen = firma_digital_simulada
    )
  COMMIT
→ pgmq.delete('sifen_jobs', msg_id)
```

La transición final de esta fase se realiza con:

```text
estado_esperado = EnProcesoFirma
nuevo_estado    = Firmada
proceso_origen  = firma_digital_simulada
```

El worker no actualiza `sifen.facturas.estado` directamente. Toda transición real sigue pasando por `FacturaStateService`, que valida la matriz de estados y el resultado de `rows_affected`.

### 12.3. XML simulado

El builder XML se implementa en:

```text
src/infrastructure/xml/factura_xml_builder.rs
```

Estructura mínima generada:

```xml
<FacturaElectronicaSimulada>
  <IdFactura>...</IdFactura>
  <NumeroFactura>...</NumeroFactura>
  <RucEmisor>...</RucEmisor>
  <RucReceptor>...</RucReceptor>
  <FechaEmision>...</FechaEmision>
  <MontoTotal>...</MontoTotal>
</FacturaElectronicaSimulada>
```

Reglas implementadas:

- XML simulado, no fiscal real.
- XML determinístico para un mismo fixture.
- XML con campos mínimos de factura.
- XML sin secretos, contraseñas, rutas sensibles ni `DATABASE_URL`.
- XML persistido en `sifen.facturas.xml_generado`.

### 12.4. Firma digital simulada

El signer se implementa en:

```text
src/infrastructure/signer/xades_simulated_signer.rs
```

La firma es una simulación técnica para portafolio y pruebas locales. No representa una firma legal, productiva ni válida ante SET/SIFEN.

Marca agregada al XML firmado:

```xml
<FirmaDigitalSimulada algoritmo="SHA256-RSA" tipo="XAdES-BES-SIMULADA">
  <DigestValue>...</DigestValue>
</FirmaDigitalSimulada>
```

Reglas implementadas:

- usa certificado local de prueba definido por `SIFEN_CERT_PATH`;
- usa password local de prueba definido por `SIFEN_CERT_PASSWORD`;
- no imprime ni expone la contraseña;
- no versiona certificados reales;
- maneja certificado faltante como `SIGNING_ERROR` controlado;
- maneja password vacío como `CONFIG_ERROR` controlado;
- persiste el resultado en `sifen.facturas.xml_firmado` únicamente si la firma simulada fue exitosa.

### 12.5. Variables de entorno de Backend-06

Variables relevantes:

```env
SIFEN_CERT_PATH=./certs/certificado_prueba.p12
SIFEN_CERT_PASSWORD=changeit
```

Notas:

- `SIFEN_CERT_PASSWORD=changeit` es un valor local de prueba, no un secreto real.
- El archivo `.env.example` puede contener valores ficticios de estructura.
- El archivo `.env` real no debe versionarse.
- Los certificados reales no deben versionarse.

### 12.6. Protección de certificados y secretos

El repositorio conserva reglas de `.gitignore` para impedir versionar certificados privados:

```gitignore
/certs/*
!/certs/.gitkeep
*.p12
*.pfx
*.key
*.pem
```

Se permite conservar:

```text
certs/.gitkeep
```

Para pruebas locales se puede crear un certificado simulado no productivo:

```powershell
New-Item -ItemType Directory -Force certs | Out-Null
"certificado local simulado no productivo" | Out-File -Encoding utf8 certs\certificado_prueba.p12
```

El archivo `certs/certificado_prueba.p12` no debe aparecer en `git status`.

### 12.7. Repositories ampliados

En `src/infrastructure/db/factura_repository.rs` se agregan métodos controlados:

```rust
guardar_xml_generado(...)
guardar_xml_firmado(...)
```

Reglas implementadas:

- usan `sifen.facturas` con schema calificado;
- no crean ni modifican columnas;
- no ejecutan DDL;
- actualizan `updated_at`;
- retornan error controlado si la factura no existe;
- no guardan `xml_firmado` si la firma simulada falla antes.

### 12.8. Pruebas automatizadas de Backend-06

Backend-06 eleva la suite visible a 37 pruebas ejecutadas correctamente.

Pruebas nuevas o actualizadas:

| Prueba                                                                 | Propósito                                                                                        |
| ---------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| `xml_contiene_campos_minimos`                                          | Valida estructura mínima del XML simulado.                                                       |
| `xml_es_deterministico_para_el_mismo_fixture`                          | Valida determinismo del builder XML.                                                             |
| `xml_no_contiene_secretos`                                             | Verifica que el XML no incluya secretos.                                                         |
| `firma_simulada_agrega_marca_esperada`                                 | Verifica marca `FirmaDigitalSimulada`.                                                           |
| `certificado_faltante_retorna_error_controlado`                        | Valida error controlado sin exponer secretos.                                                    |
| `password_vacio_retorna_error_controlado_sin_exponer_secretos`         | Valida `CONFIG_ERROR` sanitizado.                                                                |
| `process_once_mensaje_valido_genera_xml_firma_y_transiciona_a_firmada` | Valida flujo real del worker: XML, firma, persistencia, transición a `Firmada`, evento y delete. |

Validación ejecutada:

```powershell
cargo test --all-targets
```

Resultado:

```text
src/lib.rs:          29 tests OK
src/main.rs:          0 tests OK
tests/api.rs:         3 tests OK
tests/integration.rs: 1 test OK
tests/worker.rs:      4 tests OK
Total visible:       37 tests OK
0 failed
```

### 12.9. Validación real contra TEST

Se ejecutó la suite del worker contra PostgreSQL TEST:

```powershell
$env:RUN_DB_TESTS="1"
$env:TEST_DATABASE_URL="postgres://postgres:postgres@localhost:5432/sifen-async-bridge-test"
$env:SIFEN_QUEUE_NAME="sifen_jobs"
$env:SIFEN_DLQ_NAME="sifen_dlq"
$env:SIFEN_CERT_PATH="./certs/certificado_prueba.p12"
$env:SIFEN_CERT_PASSWORD="changeit"

cargo test --test worker -- --nocapture
```

Resultado:

```text
running 4 tests
4 passed; 0 failed
```

### 12.10. Evidencia manual validada en TEST

Facturas validadas manualmente:

| `id_factura` | `numero_factura`     | Estado final | `xml_generado` | `xml_firmado` |
| -----------: | -------------------- | ------------ | -------------- | ------------- |
|         `10` | `B06-W-32107c6f139e` | `Firmada`    | `true`         | `true`        |
|          `9` | `B06-W-b09474ff5a87` | `Firmada`    | `true`         | `true`        |
|          `8` | `B06-W-5af529103b2c` | `Firmada`    | `true`         | `true`        |

Eventos validados:

| `id_factura` | `estado_anterior` | `estado_nuevo`   | `proceso_origen`         | `intento` |
| -----------: | ----------------- | ---------------- | ------------------------ | --------: |
|         `10` | `EnProcesoFirma`  | `Firmada`        | `firma_digital_simulada` |       `0` |
|         `10` | `Recibida`        | `EnProcesoFirma` | `worker_pgmq`            |       `0` |
|         `10` | `NULL`            | `Recibida`       | `api_recepcion`          |       `0` |
|          `9` | `EnProcesoFirma`  | `Firmada`        | `firma_digital_simulada` |       `0` |
|          `9` | `Recibida`        | `EnProcesoFirma` | `worker_pgmq`            |       `0` |
|          `9` | `NULL`            | `Recibida`       | `api_recepcion`          |       `0` |
|          `8` | `EnProcesoFirma`  | `Firmada`        | `firma_digital_simulada` |       `0` |
|          `8` | `Recibida`        | `EnProcesoFirma` | `worker_pgmq`            |       `0` |
|          `8` | `NULL`            | `Recibida`       | `api_recepcion`          |       `0` |

Resultado:

```text
Backend-06 validado correctamente en TEST:
- estado final Firmada;
- xml_generado persistido;
- xml_firmado persistido;
- evento worker_pgmq registrado;
- evento firma_digital_simulada registrado;
- trace_id consistente por factura;
- mensaje PGMQ borrado después del procesamiento exitoso.
```

### 12.11. Validaciones de cierre Backend-06

Validaciones ejecutadas:

```powershell
cargo fmt
cargo fmt --check
cargo check
cargo clippy -- -D warnings
cargo test --all-targets
cargo test --test worker -- --nocapture
```

Resultado:

```text
cargo fmt OK
cargo fmt --check OK
cargo check OK
cargo clippy -- -D warnings OK
cargo test --all-targets OK
cargo test --test worker -- --nocapture OK
```

### 12.12. Archivos incorporados o modificados en Backend-06

| Archivo                                               | Cambio                                                                      |
| ----------------------------------------------------- | --------------------------------------------------------------------------- |
| `Cargo.toml`                                          | Agrega dependencias `quick-xml`, `sha2`, `hex` y dev-dependency `tempfile`. |
| `Cargo.lock`                                          | Actualiza lockfile de dependencias.                                         |
| `src/error.rs`                                        | Agrega errores `XmlGenerationError` y `SigningError`.                       |
| `src/infrastructure/mod.rs`                           | Expone módulos `xml` y `signer`.                                            |
| `src/infrastructure/xml/mod.rs`                       | Declara `factura_xml_builder`.                                              |
| `src/infrastructure/xml/factura_xml_builder.rs`       | Implementa XML builder simulado y pruebas unitarias.                        |
| `src/infrastructure/signer/mod.rs`                    | Declara `xades_simulated_signer`.                                           |
| `src/infrastructure/signer/xades_simulated_signer.rs` | Implementa firma simulada y pruebas unitarias.                              |
| `src/infrastructure/db/factura_repository.rs`         | Agrega persistencia de `xml_generado` y `xml_firmado`.                      |
| `src/worker/sifen_worker.rs`                          | Integra XML, firma simulada, transición a `Firmada` y delete final.         |
| `tests/worker/sifen_worker_test.rs`                   | Actualiza prueba del worker para validar Backend-06.                        |
| `README.md`                                           | Documenta el cierre funcional de Backend-06.                                |

### 12.13. Fuera de alcance preservado

Backend-06 no implementa:

- simulador local SET/SIFEN;
- cliente HTTP `reqwest` hacia simulador;
- transición `Firmada` -> `EnviadaSET`;
- transición `EnviadaSET` -> `Aprobada`;
- transición `EnviadaSET` -> `Rechazada`;
- backoff exponencial;
- reintentos técnicos;
- movimiento funcional a `sifen_dlq`;
- firma legal productiva;
- integración real con SET/SIFEN;
- validación fiscal real;
- cambios al contrato PostgreSQL.

---


## 13. Backend Fase 07 — Simulador SET/SIFEN, cliente HTTP, resiliencia y DLQ

### 13.1. Alcance implementado

La Fase Backend-07 incorpora el simulador local SET/SIFEN, el cliente HTTP de envío del XML firmado, la transición hacia `EnviadaSET`, el procesamiento de respuestas funcionales y técnicas, y la resiliencia del flujo asíncrono mediante retry, backoff y DLQ.

El alcance implementado incluye:

- incorporación de `reqwest` con `rustls-tls` y soporte JSON;
- creación del módulo `src/infrastructure/http/`;
- creación de `src/infrastructure/http/sifen_simulator_client.rs`;
- creación del binario local `src/bin/sifen_simulator.rs`;
- implementación del simulador local SET/SIFEN con modos `success`, `reject`, `reject400`, `error` y `timeout`;
- endpoint local del simulador `GET /health`;
- endpoint local del simulador `POST /recepcion`;
- cliente HTTP `SifenSimulatorClient` para enviar el XML firmado;
- DTO interno `SimulatorRequest`;
- resultado tipado `SimulatorOutcome`;
- mapeo de `200 OK` hacia `Accepted`;
- mapeo de `400/422` hacia `Rejected`;
- mapeo de `500`, timeout y errores de conexión hacia `TechnicalFailure`;
- transición `Firmada` -> `EnviadaSET` con `proceso_origen = envio_simulador_set`;
- transición `EnviadaSET` -> `Aprobada` con `proceso_origen = simulador_set_respuesta_200`;
- transición `EnviadaSET` -> `Rechazada` con `proceso_origen = simulador_set_rechazo_funcional`;
- manejo de rechazo funcional `400/422` sin retry y sin DLQ;
- retry técnico con `proceso_origen = retry_handler`;
- cálculo de backoff exponencial controlado;
- reencolado del job en `sifen_jobs` con `attempt + 1`;
- payload de DLQ `DlqPayload`;
- envío a `sifen_dlq` al superar `SIFEN_MAX_RETRIES`;
- transición `EnviadaSET` -> `Error` con `proceso_origen = dlq_handler`;
- pruebas automatizadas para cliente HTTP, simulador, payloads de cola, retry, rechazo funcional y DLQ;
- validaciones reales contra PostgreSQL TEST y simulador local.

### 13.2. Flujo funcional implementado

El flujo completo autorizado en Backend-07 queda definido así:

```text
pgmq.read('sifen_jobs', visibility_timeout, 1)
→ deserializar FacturaJobPayload
→ cargar factura desde sifen.facturas
→ si está en Recibida:
    Recibida -> EnProcesoFirma
→ generar XML simulado
→ firmar XML de forma simulada
→ EnProcesoFirma -> Firmada
→ Firmada -> EnviadaSET
→ enviar XML firmado al simulador local SET/SIFEN
→ evaluar respuesta:
    200:
      EnviadaSET -> Aprobada
      proceso_origen = simulador_set_respuesta_200
      delete del mensaje original
    400/422:
      EnviadaSET -> Rechazada
      proceso_origen = simulador_set_rechazo_funcional
      sin retry
      sin DLQ
      delete del mensaje original
    500/timeout/conexión:
      si next_attempt < SIFEN_MAX_RETRIES:
        EnviadaSET -> EnviadaSET
        proceso_origen = retry_handler
        reencolar en sifen_jobs con attempt + 1 y backoff
        delete del mensaje original
      si next_attempt >= SIFEN_MAX_RETRIES:
        EnviadaSET -> Error
        proceso_origen = dlq_handler
        enviar payload a sifen_dlq
        delete del mensaje original
```

Todas las transiciones reales de estado continúan pasando por `FacturaStateService`.

### 13.3. Simulador local SET/SIFEN

El simulador local se implementa como binario independiente:

```text
src/bin/sifen_simulator.rs
```

Variables principales del simulador:

```env
SIFEN_SIMULATOR_HOST=127.0.0.1
SIFEN_SIMULATOR_PORT=9090
SIFEN_SIMULATOR_MODE=success
```

Modos soportados:

| Modo        | Respuesta simulada          | Uso                                    |
| ----------- | --------------------------- | -------------------------------------- |
| `success`   | `200 OK`                    | Simular aceptación funcional.          |
| `reject`    | `422 Unprocessable Entity`  | Simular rechazo funcional.             |
| `reject400` | `400 Bad Request`           | Simular rechazo funcional alternativo. |
| `error`     | `500 Internal Server Error` | Simular fallo técnico reintentable.    |
| `timeout`   | Respuesta demorada          | Simular timeout del cliente HTTP.      |

Ejecutar simulador en modo `success`:

```powershell
$env:SIFEN_SIMULATOR_HOST="127.0.0.1"
$env:SIFEN_SIMULATOR_PORT="9090"
$env:SIFEN_SIMULATOR_MODE="success"

cargo run --bin sifen_simulator
```

Ejecutar simulador en modo `error`:

```powershell
$env:SIFEN_SIMULATOR_HOST="127.0.0.1"
$env:SIFEN_SIMULATOR_PORT="9090"
$env:SIFEN_SIMULATOR_MODE="error"

cargo run --bin sifen_simulator
```

Validar salud del simulador:

```powershell
curl.exe -i http://127.0.0.1:9090/health
```

Respuesta esperada en modo `error`:

```json
{
  "status": "UP",
  "message": "Simulador local SET/SIFEN activo en modo error."
}
```

### 13.4. Cliente HTTP del simulador

El cliente HTTP se implementa en:

```text
src/infrastructure/http/sifen_simulator_client.rs
```

Componentes principales:

| Elemento                             | Propósito                                          |
| ------------------------------------ | -------------------------------------------------- |
| `SifenSimulatorClient`               | Enviar el XML firmado al simulador local.          |
| `SimulatorRequest`                   | Payload interno de envío.                          |
| `SimulatorOutcome::Accepted`         | Resultado para `200 OK`.                           |
| `SimulatorOutcome::Rejected`         | Resultado para `400/422`.                          |
| `SimulatorOutcome::TechnicalFailure` | Resultado para `500`, timeout o error de conexión. |
| `calcular_backoff_seconds`           | Calcular backoff técnico controlado.               |

El payload enviado al simulador contiene:

```json
{
  "facturaId": 26,
  "traceId": "f3cd090d-c78a-4320-ae9d-ed0999c77d3a",
  "xmlFirmado": "<FacturaElectronicaSimulada>...</FacturaElectronicaSimulada>"
}
```

Reglas implementadas:

- no se envían certificados;
- no se envían contraseñas;
- no se envía `DATABASE_URL`;
- no se imprime el XML firmado como secreto;
- los errores HTTP se traducen a resultados de dominio técnico del cliente;
- el timeout se trata como fallo técnico reintentable.

### 13.5. Variables de entorno de Backend-07

Variables relevantes:

```env
SIFEN_SIMULATOR_URL=http://127.0.0.1:9090/recepcion
SIFEN_SIMULATOR_TIMEOUT_SECONDS=10
SIFEN_SIMULATOR_HOST=127.0.0.1
SIFEN_SIMULATOR_PORT=9090
SIFEN_SIMULATOR_MODE=success
SIFEN_MAX_RETRIES=5
```

Notas:

- `SIFEN_SIMULATOR_URL` es usada por el worker/cliente HTTP.
- `SIFEN_SIMULATOR_HOST`, `SIFEN_SIMULATOR_PORT` y `SIFEN_SIMULATOR_MODE` son usadas por el binario `sifen_simulator`.
- `SIFEN_MAX_RETRIES` define el máximo de intentos técnicos antes de mover a DLQ.
- Los rechazos funcionales `400/422` no consumen retry ni DLQ.

### 13.6. Mapeo de respuestas del simulador

| Respuesta | Resultado interno  | Estado final           | `proceso_origen`                  | Retry | DLQ                      |
| --------- | ------------------ | ---------------------- | --------------------------------- | ----- | ------------------------ |
| `200`     | `Accepted`         | `Aprobada`             | `simulador_set_respuesta_200`     | No    | No                       |
| `400`     | `Rejected`         | `Rechazada`            | `simulador_set_rechazo_funcional` | No    | No                       |
| `422`     | `Rejected`         | `Rechazada`            | `simulador_set_rechazo_funcional` | No    | No                       |
| `500`     | `TechnicalFailure` | `EnviadaSET` o `Error` | `retry_handler` o `dlq_handler`   | Sí    | Solo al superar intentos |
| Timeout   | `TechnicalFailure` | `EnviadaSET` o `Error` | `retry_handler` o `dlq_handler`   | Sí    | Solo al superar intentos |

### 13.7. Retry técnico y backoff

El retry técnico se aplica únicamente para:

```text
500
timeout
error de conexión
```

No se aplica para:

```text
400
422
```

Backoff validado:

| Intento siguiente | Backoff |
| ----------------: | ------: |
|               `1` |    `2s` |
|               `2` |    `4s` |
|               `3` |    `8s` |
|               `4` |   `16s` |
|               `5` |   `32s` |

El backoff se limita a 32 segundos para intentos superiores.

Cuando todavía quedan intentos:

```text
EnviadaSET -> EnviadaSET
proceso_origen = retry_handler
error_codigo = SIMULATOR_TECHNICAL_FAILURE
```

El mensaje original se elimina de `sifen_jobs` después del commit, y se encola un nuevo mensaje con:

```json
{
  "facturaId": 22,
  "traceId": "dc090bfb-0440-4bea-ab26-a48f497323a2",
  "attempt": 1,
  "createdAt": "2026-06-05T17:07:25.372408800Z"
}
```

### 13.8. DLQ funcional

Al superar los intentos máximos, Backend-07 ejecuta:

```text
EnviadaSET -> Error
proceso_origen = dlq_handler
error_codigo = SIMULATOR_TECHNICAL_FAILURE_MAX_RETRIES
```

El payload enviado a `sifen_dlq` es:

```json
{
  "facturaId": 26,
  "traceId": "f3cd090d-c78a-4320-ae9d-ed0999c77d3a",
  "attempt": 5,
  "failedAt": "2026-06-05T18:24:09.921354100Z",
  "reason": "simulator_server_error"
}
```

Reglas implementadas:

- la DLQ oficial es `sifen_dlq`;
- no se crean colas desde Rust;
- no se modifica el contrato PostgreSQL;
- el mensaje original de `sifen_jobs` se elimina después del commit exitoso;
- no se reencola en `sifen_jobs` si ya se alcanzó `SIFEN_MAX_RETRIES`.

### 13.9. Evidencia funcional validada en TEST

#### Caso `200 -> Aprobada`

Simulador en modo `success`:

```text
HTTP/1.1 200 OK
Simulador local SET/SIFEN activo en modo success.
```

Test real ejecutado:

```powershell
$env:RUN_DB_TESTS="1"
$env:SIFEN_SIMULATOR_TEST_MODE="success"
cargo test --test worker process_once_mensaje_valido_genera_xml_firma_envia_y_aprueba -- --nocapture
```

Resultado:

```text
test sifen_worker_test::process_once_mensaje_valido_genera_xml_firma_envia_y_aprueba ... ok
```

#### Caso `400/422 -> Rechazada sin DLQ`

Simulador en modo `reject`:

```text
HTTP/1.1 200 OK
Simulador local SET/SIFEN activo en modo reject.
```

Test real ejecutado:

```powershell
$env:RUN_DB_TESTS="1"
$env:SIFEN_SIMULATOR_TEST_MODE="reject"
cargo test --test worker process_once_mensaje_valido_genera_xml_firma_envia_y_rechaza_sin_dlq -- --nocapture
```

Resultado:

```text
test sifen_worker_test::process_once_mensaje_valido_genera_xml_firma_envia_y_rechaza_sin_dlq ... ok
```

Evidencia SQL validada:

```text
id_factura = 16
estado = Rechazada
intentos_envio = 0
ultimo_error = simulator_functional_rejection
proceso_origen = simulador_set_rechazo_funcional
sifen_jobs = 0 filas
sifen_dlq = 0 filas
```

#### Caso `500 -> retry_handler + reencolado`

Simulador en modo `error`:

```text
HTTP/1.1 200 OK
Simulador local SET/SIFEN activo en modo error.
```

Evidencia SQL validada:

```text
id_factura = 22
estado = EnviadaSET
intentos_envio = 1
ultimo_error = simulator_server_error
proceso_origen = retry_handler
error_codigo = SIMULATOR_TECHNICAL_FAILURE
sifen_jobs contiene nuevo mensaje con attempt = 1
sifen_dlq = 0 filas
```

#### Caso `500 -> Error + DLQ al superar intentos`

Simulador en modo `error` y mensaje preparado con `attempt = 4`.

Test real ejecutado:

```powershell
$env:RUN_DB_TESTS="1"
$env:SIFEN_SIMULATOR_TEST_MODE="error_dlq"
cargo test --test worker process_once_mensaje_en_ultimo_intento_envia_a_dlq -- --nocapture
```

Resultado:

```text
test sifen_worker_test::process_once_mensaje_en_ultimo_intento_envia_a_dlq ... ok
```

Evidencia SQL validada:

```text
id_factura = 26
estado = Error
intentos_envio = 5
ultimo_error = simulator_server_error
proceso_origen = dlq_handler
error_codigo = SIMULATOR_TECHNICAL_FAILURE_MAX_RETRIES
sifen_jobs = 0 filas
sifen_dlq contiene payload con attempt = 5
```

### 13.10. Pruebas automatizadas de Backend-07

Backend-07 eleva la suite visible a 60 pruebas ejecutadas correctamente.

Pruebas nuevas o actualizadas:

| Prueba                                                                 | Propósito                                                  |
| ---------------------------------------------------------------------- | ---------------------------------------------------------- |
| `status_200_mapea_a_accepted`                                          | Verifica mapeo HTTP 200.                                   |
| `status_400_y_422_mapean_a_rejected`                                   | Verifica mapeo funcional 400/422.                          |
| `status_500_mapea_a_technical_failure`                                 | Verifica mapeo técnico 500.                                |
| `cliente_rechaza_timeout_cero`                                         | Valida configuración inválida de timeout.                  |
| `backoff_oficial_devuelve_2_4_8_16_32`                                 | Valida backoff oficial.                                    |
| `simulator_success_retorna_accepted`                                   | Prueba integración del cliente contra simulador `success`. |
| `simulator_reject_400_retorna_rejected`                                | Prueba rechazo funcional 400.                              |
| `simulator_reject_422_retorna_rejected`                                | Prueba rechazo funcional 422.                              |
| `simulator_error_500_retorna_technical_failure`                        | Prueba error técnico 500.                                  |
| `simulator_timeout_retorna_technical_failure`                          | Prueba timeout.                                            |
| `dlq_payload_debe_serializarse_en_camel_case`                          | Valida serialización de payload DLQ.                       |
| `dlq_payload_debe_deserializarse_desde_json_camel_case`                | Valida deserialización DLQ.                                |
| `dlq_payload_no_debe_contener_secretos`                                | Verifica que DLQ no exponga secretos.                      |
| `factura_job_payload_retry_incrementa_attempt`                         | Valida payload de retry.                                   |
| `factura_job_payload_retry_rechaza_attempt_no_incremental`             | Rechaza retry inválido.                                    |
| `factura_job_payload_retry_no_debe_contener_secretos`                  | Verifica que retry no exponga secretos.                    |
| `process_once_mensaje_valido_genera_xml_firma_envia_y_aprueba`         | Valida flujo real `success -> Aprobada`.                   |
| `process_once_mensaje_valido_genera_xml_firma_envia_y_rechaza_sin_dlq` | Valida flujo real `reject -> Rechazada` sin DLQ.           |
| `process_once_mensaje_en_ultimo_intento_envia_a_dlq`                   | Valida flujo real `error -> Error + DLQ`.                  |

Validación general ejecutada:

```powershell
cargo fmt
cargo fmt --check
cargo check
cargo test --all-targets
```

Resultado:

```text
src/lib.rs:                   39 tests OK
src/main.rs:                   0 tests OK
src/bin/sifen_simulator.rs:    3 tests OK
tests/api.rs:                  3 tests OK
tests/integration.rs:          1 test OK
tests/queue.rs:                3 tests OK
tests/simulator.rs:            5 tests OK
tests/worker.rs:               6 tests OK
Total visible:                60 tests OK
```

### 13.11. Archivos incorporados o modificados en Backend-07

| Archivo                                              | Cambio                                                              |
| ---------------------------------------------------- | ------------------------------------------------------------------- |
| `Cargo.toml`                                         | Agrega o ajusta `reqwest` con `json` y `rustls-tls`.                |
| `Cargo.lock`                                         | Actualiza lockfile de dependencias.                                 |
| `src/error.rs`                                       | Agrega o utiliza error controlado para servicio externo.            |
| `src/infrastructure/mod.rs`                          | Expone el módulo `http`.                                            |
| `src/infrastructure/http/mod.rs`                     | Declara `sifen_simulator_client`.                                   |
| `src/infrastructure/http/sifen_simulator_client.rs`  | Implementa cliente HTTP, outcome y backoff.                         |
| `src/bin/sifen_simulator.rs`                         | Implementa simulador local SET/SIFEN.                               |
| `src/infrastructure/db/factura_repository.rs`        | Agrega limpieza/registro de errores e intentos de envío.            |
| `src/infrastructure/db/factura_evento_repository.rs` | Permite evento informativo para retry técnico.                      |
| `src/infrastructure/queue/pgmq_queue.rs`             | Agrega retry con delay, payload DLQ y envío a `sifen_dlq`.          |
| `src/worker/sifen_worker.rs`                         | Integra envío al simulador, success, reject, retry, backoff y DLQ.  |
| `tests/simulator.rs`                                 | Declara suite del simulador.                                        |
| `tests/simulator/sifen_simulator_client_test.rs`     | Pruebas de cliente contra simulador local.                          |
| `tests/queue.rs`                                     | Declara suite de cola.                                              |
| `tests/queue/dlq_payload_test.rs`                    | Pruebas de payload DLQ.                                             |
| `tests/worker/sifen_worker_test.rs`                  | Agrega pruebas reales para `Aprobada`, `Rechazada` y `Error + DLQ`. |
| `README.md`                                          | Documenta el cierre funcional de Backend-07.                        |

### 13.12. Fuera de alcance preservado

Backend-07 no implementa:

- integración real con SET/SIFEN productivo;
- firma digital legal productiva;
- certificados reales;
- validación fiscal real;
- observabilidad avanzada;
- métricas Prometheus;
- tracing distribuido externo;
- dashboard administrativo;
- endpoint manual de retry;
- limpieza automática de DLQ;
- modificación de `database/migrations/`;
- creación de colas desde Rust;
- cambios al contrato PostgreSQL aprobado.

### 13.13. Validaciones de cierre Backend-07

Validaciones ejecutadas:

```powershell
cargo fmt
cargo fmt --check
cargo check
cargo test --all-targets
```

Resultado:

```text
cargo fmt OK
cargo fmt --check OK
cargo check OK
cargo test --all-targets OK
```

Validación de protección de base de datos:

```powershell
git status --short -- database/bootstrap database/migrations database/seeds database/verification database/status database/VERSION.md database/MIGRATION_RULES.md
```

Resultado:

```text
sin salida
```

Esto confirma que Backend-07 no modificó `database/`, no alteró migraciones, no creó colas nuevas y no cambió el contrato PostgreSQL aprobado.

---


## 14. Backend Fase 08 — QA local y evidencias técnicas

### 14.1. Alcance implementado

La Fase Backend-08 consolida la validación local del backend Rust después de Backend-07. Esta fase no agrega funcionalidad nueva, no modifica migraciones y no cambia el contrato PostgreSQL aprobado.

El alcance implementado incluye:

- ejecución de validaciones `cargo fmt`, `cargo fmt --check`, `cargo check`, `cargo clippy -- -D warnings` y `cargo test --all-targets`;
- revisión de seguridad básica del repositorio;
- confirmación de que `certs/certificado_prueba.p12` permanece ignorado por Git;
- creación de la carpeta `docs/evidencias/`;
- creación de evidencia QA general;
- creación de evidencia HTTP;
- creación de evidencia SQL;
- creación de resumen de pruebas;
- validación funcional del flujo feliz hasta `Aprobada`;
- validación funcional del rechazo funcional hasta `Rechazada`;
- validación funcional del fallo técnico definitivo hasta `Error + sifen_dlq`;
- confirmación de eventos cronológicos y `traceId` correlacionable;
- confirmación de que no se modificaron archivos protegidos de `database/`.

### 14.2. Documentos de evidencia generados

Backend-08 incorpora los siguientes documentos:

```text
docs/evidencias/
├── QA_LOCAL_BACKEND_08.md
├── HTTP_EVIDENCE_BACKEND_08.md
├── SQL_EVIDENCE_BACKEND_08.md
└── TEST_SUMMARY_BACKEND_08.md
```

Propósito de cada documento:

| Documento                     | Propósito                                                                                                                |
| ----------------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| `QA_LOCAL_BACKEND_08.md`      | Consolidar el dictamen general de QA local, seguridad, flujos funcionales y resultado de cierre.                         |
| `HTTP_EVIDENCE_BACKEND_08.md` | Registrar evidencias HTTP de `/health`, `/ready`, `POST /facturas`, `GET /facturas/{id}` y `GET /facturas/{id}/eventos`. |
| `SQL_EVIDENCE_BACKEND_08.md`  | Registrar evidencias SQL de facturas, eventos, colas y DLQ en la base TEST.                                              |
| `TEST_SUMMARY_BACKEND_08.md`  | Resumir la suite automatizada, comandos cargo y cobertura funcional observada.                                           |

### 14.3. Validaciones cargo ejecutadas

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

### 14.4. Revisión de seguridad

Se ejecutó inspección local sobre variables, placeholders, certificados y archivos sensibles.

Resultado principal:

```text
certs/certificado_prueba.p12 ignorado por Git
certs/.gitkeep versionado
sin dumps/backups detectados
sin claves privadas versionadas detectadas
```

Confirmación Git:

```text
!! certs/certificado_prueba.p12
certs/.gitkeep
.gitignore:28:*.p12     certs/certificado_prueba.p12
```

Dictamen:

```text
APROBADO
```

### 14.5. Flujo feliz validado — `Aprobada`

Factura validada:

| Campo            | Valor                                  |
| ---------------- | -------------------------------------- |
| `id_factura`     | `27`                                   |
| `numero_factura` | `B08-OK-133612507`                     |
| `trace_id`       | `7d6368d4-f9ff-4323-a7bd-fb7cd2b08af9` |
| Estado final     | `Aprobada`                             |
| `intentos_envio` | `0`                                    |
| `xml_generado`   | Persistido                             |
| `xml_firmado`    | Persistido                             |

Secuencia de eventos:

```text
Recibida        -> api_recepcion
EnProcesoFirma  -> worker_pgmq
Firmada         -> firma_digital_simulada
EnviadaSET      -> envio_simulador_set
Aprobada        -> simulador_set_respuesta_200
```

Validación de colas:

```text
sifen_jobs = 0 filas para factura 27
sifen_dlq  = 0 filas para factura 27
```

Dictamen:

```text
APROBADO
```

### 14.6. Rechazo funcional validado — `Rechazada`

Factura validada:

| Campo            | Valor                                  |
| ---------------- | -------------------------------------- |
| `id_factura`     | `28`                                   |
| `numero_factura` | `B08-RJ-134210458`                     |
| `trace_id`       | `4c7f2d1c-a4a2-41d9-b55b-ee653003cf89` |
| Estado final     | `Rechazada`                            |
| `intentos_envio` | `0`                                    |
| `xml_generado`   | Persistido                             |
| `xml_firmado`    | Persistido                             |

Evento final:

```text
proceso_origen = simulador_set_rechazo_funcional
error_codigo   = HTTP_422
error_detalle  = simulator_functional_rejection
```

Validación de colas:

```text
sifen_jobs = 0 filas para factura 28
sifen_dlq  = 0 filas para factura 28
```

Dictamen:

```text
APROBADO
```

### 14.7. Fallo técnico definitivo validado — `Error + sifen_dlq`

Factura validada:

| Campo            | Valor                                  |
| ---------------- | -------------------------------------- |
| `id_factura`     | `29`                                   |
| `numero_factura` | `B08-ER-135012548`                     |
| `trace_id`       | `eedb65e4-346a-4cd4-8ff8-2d5e0c154100` |
| Estado final     | `Error`                                |
| `intentos_envio` | `1`                                    |
| `ultimo_error`   | `simulator_server_error`               |
| `xml_generado`   | Persistido                             |
| `xml_firmado`    | Persistido                             |

Configuración QA usada para acelerar el cierre técnico:

```text
SIFEN_MAX_RETRIES=1
SIFEN_SIMULATOR_MODE=error
```

Evento final:

```text
proceso_origen = dlq_handler
intento        = 1
error_codigo   = SIMULATOR_TECHNICAL_FAILURE_MAX_RETRIES
error_detalle  = simulator_server_error
```

Payload observado en `sifen_dlq`:

```json
{
  "reason": "simulator_server_error",
  "attempt": 1,
  "traceId": "eedb65e4-346a-4cd4-8ff8-2d5e0c154100",
  "failedAt": "2026-06-05T19:50:12.809895700Z",
  "facturaId": 29
}
```

Validación de colas:

```text
sifen_jobs = 0 filas para factura 29
sifen_dlq  = 1 fila para factura 29
```

Dictamen:

```text
APROBADO
```

### 14.8. Logs técnicos relevantes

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

### 14.9. Fuera de alcance preservado

Backend-08 no implementa:

- nuevas funcionalidades de negocio;
- nuevas tablas o migraciones;
- nuevos estados de factura;
- nuevos procesos de origen;
- nuevas colas;
- autenticación;
- frontend;
- reproceso manual de DLQ;
- integración real con SET/SIFEN;
- firma productiva.

### 14.10. Validaciones de cierre Backend-08

Validaciones ejecutadas después de incorporar los documentos de evidencia:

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

Estado de cierre:

```text
Backend-08 APROBADO.
QA local y evidencias técnicas consolidadas.
Contrato PostgreSQL preservado sin modificaciones.
```

---

## 15. Reglas de integración entre BD y Backend

- El backend consume el contrato PostgreSQL aprobado; no lo redefine.
- La carpeta `database/` se preserva durante Backend-00, Backend-01, Backend-02, Backend-03, Backend-04, Backend-05, Backend-06, Backend-07 y Backend-08.
- No se deben modificar migraciones, scripts de verificación, evidencias de cierre, `VERSION.md` ni `MIGRATION_RULES.md` como parte de fases backend.
- El backend debe usar nombres calificados por schema en consultas consumibles por SQLx, por ejemplo `sifen.facturas`.
- El endpoint `GET /health` no debe consultar PostgreSQL ni PGMQ.
- El endpoint `GET /ready` debe limitarse a validar de forma read-only el contrato mínimo aprobado en DB-06.
- Backend-01, Backend-02 y Backend-03 no deben consumir, borrar, archivar, crear ni enviar mensajes en PGMQ.
- Backend-04 solo puede enviar mensajes mediante `pgmq.send` hacia `sifen_jobs` dentro de la transacción de recepción.
- Backend-05 puede leer y borrar mensajes de `sifen_jobs` únicamente mediante el worker autorizado.
- Backend-05 no debe crear colas físicas PGMQ.
- Backend-05 no debe implementar XML, firma, simulador, reintentos ni DLQ funcional.
- Backend-06 puede generar XML simulado, firmar de forma simulada, persistir `xml_generado` y `xml_firmado`, transicionar a `Firmada` y borrar mensajes procesados.
- Backend-06 no debe implementar envío al simulador, backoff, reintentos técnicos ni DLQ funcional.
- Backend-07 puede implementar envío al simulador local, cliente HTTP, backoff, reintentos técnicos y DLQ funcional, sin modificar el contrato PostgreSQL.
- Backend-08 puede consolidar QA local, evidencias HTTP/SQL/testing y documentación de cierre de fase, sin agregar funcionalidad nueva ni modificar el contrato PostgreSQL.
- Backend-07 debe respetar las colas oficiales `sifen_jobs` y `sifen_dlq`, sin crear colas desde Rust.
- Backend-08 debe preservar los archivos protegidos de `database/` y guardar evidencias fuera de la carpeta de contrato PostgreSQL, por ejemplo en `docs/evidencias/`.
- La capa `src/domain/` debe mantener reglas de negocio internas sin reescribir el contrato físico de PostgreSQL.
- Los secretos reales no deben versionarse en `.env`, `.env.example`, documentación ni commits.

---

## 16. Configuración de entorno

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
SIFEN_WORKER_POLL_INTERVAL_SECONDS=5
SIFEN_WORKER_VISIBILITY_TIMEOUT_SECONDS=30
SIFEN_MAX_RETRIES=5
SIFEN_CERT_PATH=./certs/certificado_prueba.p12
SIFEN_CERT_PASSWORD=changeit
SIFEN_SIMULATOR_URL=http://127.0.0.1:9090/recepcion
SIFEN_SIMULATOR_TIMEOUT_SECONDS=10
SIFEN_SIMULATOR_HOST=127.0.0.1
SIFEN_SIMULATOR_PORT=9090
SIFEN_SIMULATOR_MODE=success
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

cargo run --bin sifen-async-bridge
```

> No versionar credenciales reales. Ajustar usuario y contraseña localmente según el ambiente.

Para ejecutar Backend-05 contra TEST con worker habilitado:

```powershell
$env:APP_NAME="sifen-async-bridge"
$env:APP_ENV="test"
$env:APP_HOST="127.0.0.1"
$env:APP_PORT="8080"
$env:RUST_LOG="info"
$env:DATABASE_URL="postgres://usuario:password@127.0.0.1:5432/sifen-async-bridge-test"
$env:SIFEN_QUEUE_NAME="sifen_jobs"
$env:SIFEN_DLQ_NAME="sifen_dlq"
$env:SIFEN_WORKER_ENABLED="true"
$env:SIFEN_WORKER_POLL_INTERVAL_SECONDS="5"
$env:SIFEN_WORKER_VISIBILITY_TIMEOUT_SECONDS="30"

cargo run --bin sifen-async-bridge
```

> Usar credenciales reales únicamente en variables de entorno locales no versionadas.

Para ejecutar Backend-06 contra TEST con worker habilitado y certificado simulado local:

```powershell
New-Item -ItemType Directory -Force certs | Out-Null
"certificado local simulado no productivo" | Out-File -Encoding utf8 certs\certificado_prueba.p12

$env:APP_NAME="sifen-async-bridge"
$env:APP_ENV="test"
$env:APP_HOST="127.0.0.1"
$env:APP_PORT="8080"
$env:RUST_LOG="info"
$env:DATABASE_URL="postgres://usuario:password@127.0.0.1:5432/sifen-async-bridge-test"
$env:SIFEN_QUEUE_NAME="sifen_jobs"
$env:SIFEN_DLQ_NAME="sifen_dlq"
$env:SIFEN_WORKER_ENABLED="true"
$env:SIFEN_WORKER_POLL_INTERVAL_SECONDS="5"
$env:SIFEN_WORKER_VISIBILITY_TIMEOUT_SECONDS="30"
$env:SIFEN_CERT_PATH="./certs/certificado_prueba.p12"
$env:SIFEN_CERT_PASSWORD="changeit"

cargo run --bin sifen-async-bridge
```

> `SIFEN_CERT_PASSWORD=changeit` es un valor local de prueba. No usar certificados ni contraseñas productivas en este proyecto.

Para ejecutar Backend-07 con simulador local y worker habilitado se recomienda usar dos terminales.

Terminal 1 — simulador local SET/SIFEN:

```powershell
$env:SIFEN_SIMULATOR_HOST="127.0.0.1"
$env:SIFEN_SIMULATOR_PORT="9090"
$env:SIFEN_SIMULATOR_MODE="success"

cargo run --bin sifen_simulator
```

Terminal 2 — backend con worker habilitado:

```powershell
$env:APP_NAME="sifen-async-bridge"
$env:APP_ENV="test"
$env:APP_HOST="127.0.0.1"
$env:APP_PORT="8080"
$env:RUST_LOG="info"
$env:DATABASE_URL="postgres://usuario:password@127.0.0.1:5432/sifen-async-bridge-test"
$env:SIFEN_QUEUE_NAME="sifen_jobs"
$env:SIFEN_DLQ_NAME="sifen_dlq"
$env:SIFEN_WORKER_ENABLED="true"
$env:SIFEN_WORKER_POLL_INTERVAL_SECONDS="5"
$env:SIFEN_WORKER_VISIBILITY_TIMEOUT_SECONDS="30"
$env:SIFEN_MAX_RETRIES="5"
$env:SIFEN_CERT_PATH="./certs/certificado_prueba.p12"
$env:SIFEN_CERT_PASSWORD="changeit"
$env:SIFEN_SIMULATOR_URL="http://127.0.0.1:9090/recepcion"
$env:SIFEN_SIMULATOR_TIMEOUT_SECONDS="10"

cargo run --bin sifen-async-bridge
```

Para validar modos del simulador:

```powershell
$env:SIFEN_SIMULATOR_MODE="success"   # 200 -> Aprobada
$env:SIFEN_SIMULATOR_MODE="reject"    # 422 -> Rechazada
$env:SIFEN_SIMULATOR_MODE="reject400" # 400 -> Rechazada
$env:SIFEN_SIMULATOR_MODE="error"     # 500 -> retry o DLQ
$env:SIFEN_SIMULATOR_MODE="timeout"   # timeout -> retry o DLQ
```

---

## 17. Validaciones de cierre del backend

Ejecutar en PowerShell desde la raíz del repositorio.

### 17.1. Validaciones generales

```powershell
cargo fmt
cargo fmt --check
cargo check
cargo clippy -- -D warnings
cargo test --all-targets
```

### 17.2. Evidencia esperada de Backend-00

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

### 17.3. Evidencia esperada de Backend-01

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

### 17.4. Evidencia esperada de Backend-02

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

### 17.5. Evidencia esperada de Backend-03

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

### 17.6. Evidencia esperada de Backend-04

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


### 17.7. Evidencia esperada de Backend-05

```text
Backend-05:
- PgmqQueue incorpora read_one y delete para consumo controlado desde sifen_jobs;
- src/worker/sifen_worker.rs implementa SifenWorker;
- process_once existe como unidad testeable sin depender del loop infinito;
- main.rs lanza el worker con tokio::spawn solo si SIFEN_WORKER_ENABLED=true;
- worker lee mensajes desde sifen_jobs;
- worker carga factura por facturaId;
- worker transiciona Recibida -> EnProcesoFirma usando FacturaStateService;
- transición usa estado_esperado = Recibida;
- evento worker_pgmq se registra en sifen.factura_eventos;
- mensaje procesado se borra con pgmq.delete después del commit exitoso;
- no se implementan XML, firma, simulador, reintentos ni DLQ funcional;
- no se modifican database/migrations, database/verification, database/status, database/VERSION.md ni database/MIGRATION_RULES.md;
- prueba manual contra TEST valida facturas en EnProcesoFirma, eventos worker_pgmq y cola sifen_jobs vacía;
- tests/worker.rs ejecuta pruebas reales del worker;
- cargo fmt OK;
- cargo fmt --check OK;
- cargo clippy -- -D warnings OK;
- cargo test --all-targets OK.
```


### 17.8. Evidencia esperada de Backend-06

```text
Backend-06:
- src/infrastructure/xml/factura_xml_builder.rs implementa XML builder simulado;
- XML generado incluye id_factura, numero_factura, ruc_emisor, ruc_receptor, fecha_emision y monto_total;
- XML generado es determinístico para fixture controlado;
- XML generado no contiene secretos;
- src/infrastructure/signer/xades_simulated_signer.rs implementa firma digital simulada;
- firma simulada agrega marca FirmaDigitalSimulada con tipo XAdES-BES-SIMULADA;
- certificado faltante se maneja con error controlado sin exponer password;
- password vacío se maneja como configuración inválida sin exponer secretos;
- FacturaRepository permite persistir xml_generado y xml_firmado en sifen.facturas;
- SifenWorker::process_once genera XML, firma, persiste ambos campos y transiciona EnProcesoFirma -> Firmada;
- transición a Firmada usa FacturaStateService con estado_esperado = EnProcesoFirma;
- evento firma_digital_simulada se registra en sifen.factura_eventos;
- mensaje procesado se borra con pgmq.delete después del commit exitoso;
- no se implementan simulador, envío HTTP, backoff, reintentos ni DLQ funcional;
- no se modifican database/migrations, database/verification, database/status, database/VERSION.md ni database/MIGRATION_RULES.md;
- prueba manual contra TEST valida facturas en Firmada, xml_generado, xml_firmado y eventos cronológicos;
- cargo fmt OK;
- cargo fmt --check OK;
- cargo check OK;
- cargo clippy -- -D warnings OK;
- cargo test --all-targets OK.
```


### 17.9. Evidencia esperada de Backend-07

```text
Backend-07:
- src/bin/sifen_simulator.rs implementa simulador local SET/SIFEN;
- src/infrastructure/http/sifen_simulator_client.rs implementa cliente HTTP del simulador;
- SifenWorker::process_once envía XML firmado al simulador local;
- transición Firmada -> EnviadaSET usa proceso_origen = envio_simulador_set;
- respuesta 200 transiciona EnviadaSET -> Aprobada con proceso_origen = simulador_set_respuesta_200;
- respuesta 400/422 transiciona EnviadaSET -> Rechazada con proceso_origen = simulador_set_rechazo_funcional;
- rechazo funcional no genera retry ni DLQ;
- respuesta 500, timeout o error de conexión genera fallo técnico;
- fallo técnico con intentos disponibles registra retry_handler y reencola en sifen_jobs con attempt incrementado;
- backoff técnico validado con 2, 4, 8, 16 y 32 segundos;
- fallo técnico al superar SIFEN_MAX_RETRIES transiciona EnviadaSET -> Error;
- evento dlq_handler se registra con SIMULATOR_TECHNICAL_FAILURE_MAX_RETRIES;
- payload se envía a sifen_dlq con facturaId, traceId, attempt, failedAt y reason;
- mensaje original se elimina de sifen_jobs después del commit exitoso;
- no se modifican database/migrations, database/verification, database/status, database/VERSION.md ni database/MIGRATION_RULES.md;
- cargo fmt OK;
- cargo fmt --check OK;
- cargo check OK;
- cargo test --all-targets OK;
- pruebas reales success, reject y error_dlq ejecutadas contra PostgreSQL TEST y simulador local.
```

### 17.10. Validación real contra DB-06 en TEST

Para activar las pruebas reales contra la base TEST aprobada:

```powershell
$env:RUN_DB_TESTS="1"
$env:TEST_DATABASE_URL="postgres://usuario:password@localhost:5432/sifen-async-bridge-test"
$env:SIFEN_QUEUE_NAME="sifen_jobs"
$env:SIFEN_DLQ_NAME="sifen_dlq"
cargo test --all-targets
```

Para ejecutar específicamente la suite real de Backend-05:

```powershell
$env:RUN_DB_TESTS="1"
$env:TEST_DATABASE_URL="postgres://usuario:password@127.0.0.1:5432/sifen-async-bridge-test"

cargo test --test worker -- --nocapture
```

> Esta validación debe ejecutarse únicamente en un ambiente local o de prueba preparado para verificar el contrato DB-06.

### 17.11. Prueba manual de `POST /facturas` contra TEST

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

## 18. Estado por fases

| Fase       | Componente    | Estado             | Descripción                                                                                                                                                                |
| ---------- | ------------- | ------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DB-00      | Base de datos | Cerrada            | Bootstrap y estructura documental inicial.                                                                                                                                 |
| DB-01      | Base de datos | Cerrada            | Contrato inicial del schema y objetos base.                                                                                                                                |
| DB-02      | Base de datos | Cerrada            | Historial de eventos de factura.                                                                                                                                           |
| DB-03      | Base de datos | Cerrada            | PGMQ SQL-only y colas oficiales.                                                                                                                                           |
| DB-04      | Base de datos | Cerrada            | Índices técnicos y de consulta.                                                                                                                                            |
| DB-05      | Base de datos | Cerrada            | Validación de encolado transaccional.                                                                                                                                      |
| DB-06      | Base de datos | Cerrada y aprobada | Evidencia final y cierre del contrato PostgreSQL.                                                                                                                          |
| Backend-00 | Backend Rust  | Implementada       | Git y estructura base Rust.                                                                                                                                                |
| Backend-01 | Backend Rust  | Implementada       | Configuración, PostgreSQL, `GET /health` y `GET /ready`.                                                                                                                   |
| Backend-02 | Backend Rust  | Implementada       | Dominio y máquina de estados inicial.                                                                                                                                      |
| Backend-03 | Backend Rust  | Implementada       | API base de facturas e historial contra contrato DB-06.                                                                                                                    |
| Backend-04 | Backend Rust  | Implementada       | PGMQ y encolado transaccional real de `POST /facturas`.                                                                                                                    |
| Backend-05 | Backend Rust  | Implementada       | Worker asíncrono Tokio para consumo inicial de `sifen_jobs`, transición `Recibida` -> `EnProcesoFirma`, evento `worker_pgmq` y delete controlado.                          |
| Backend-06 | Backend Rust  | Implementada       | Generación XML simulada, firma digital simulada, persistencia de `xml_generado`/`xml_firmado`, transición `EnProcesoFirma` -> `Firmada` y evento `firma_digital_simulada`. |
| Backend-07 | Backend Rust  | Implementada       | Simulador local SET/SIFEN, cliente HTTP, transición `Firmada` -> `EnviadaSET`, respuestas `Aprobada`/`Rechazada`, retry técnico con backoff y DLQ funcional.               |
| Backend-08 | Backend Rust  | Implementada       | QA local y evidencias técnicas: validaciones `cargo`, seguridad, flujo `Aprobada`, rechazo `Rechazada`, fallo `Error + sifen_dlq` y documentos en `docs/evidencias/`.      |
| Backend-09 | Backend Rust  | Implementada       | Documentación operativa y cierre de portafolio.                                                                                                                            |

---

## 19. Cierre documental y estado final del backend

Las fases del backend se completaron preservando el contrato PostgreSQL DB-06 aprobado, sin modificar migraciones, constraints, índices, schemas ni colas físicas desde Rust.

Después de Backend-08, se ejecutó y completó Backend-09, orientada al cierre operativo y de portafolio del proyecto. Esta fase consolidó la documentación final necesaria para presentar, ejecutar y revisar técnicamente el backend `sifen-async-bridge`.

La Fase Backend-09 incorporó y consolidó:

* documentación operativa final;
* guía de ejecución local;
* arquitectura backend;
* decisiones técnicas consolidadas;
* guía de testing;
* cierre técnico del backend;
* actualización final del `README.md`;
* revisión de `.env.example`;
* actualización de `tests/README.md`;
* documentación de endpoints, payloads, worker, colas, simulador, backoff y DLQ;
* documentación explícita de la firma XAdES-BES simulada;
* documentación explícita del simulador SET/SIFEN local no productivo;
* preparación del proyecto para presentación profesional de portafolio.

Reglas preservadas durante el cierre:

* no se modificó `database/migrations/`;
* no se alteró el contrato DB-06 desde el backend;
* no se crearon colas físicas desde Rust;
* se mantuvo `FacturaStateService` como único punto autorizado para cambios reales de estado;
* se mantuvieron los procesos oficiales ya validados por Backend-07 y Backend-08;
* los rechazos funcionales `400/422` continúan documentados como no reintentables;
* se preservaron y referenciaron las evidencias de `docs/evidencias/`;
* la fase se cerró como documentación operativa y de portafolio, sin agregar funcionalidad nueva.

Estado final:

```text
Backend-09 completada.
Backend Rust documentado para ejecución local, revisión técnica y presentación profesional.
Contrato PostgreSQL DB-06 preservado.
Proyecto listo para portafolio técnico.
```

---

## 20. Criterios de seguridad del repositorio

- No versionar archivos `.env` reales.
- No versionar certificados reales dentro de `certs/`.
- No incluir dumps, backups, tokens, llaves privadas ni credenciales.
- No modificar el contrato DB-00 a DB-06 durante fases backend salvo fase DB explícitamente aprobada.
- Mantener commits pequeños, explicativos y vinculados a la fase correspondiente.

---

## 21. Estado actual resumido

El proyecto `sifen-async-bridge` cuenta con un contrato PostgreSQL cerrado y aprobado hasta DB-06, listo para ser consumido por el backend Rust.

La Fase Backend-00 estableció la estructura base del backend sin tocar la base de datos.

La Fase Backend-01 incorpora la configuración de entorno, el `PgPool`, el endpoint `GET /health` sin dependencia de PostgreSQL y el endpoint `GET /ready` con validación read-only del contrato DB-06.

La Fase Backend-02 incorpora la capa inicial de dominio y la máquina de estados, manteniendo intacto el contrato PostgreSQL aprobado.

La Fase Backend-03 incorpora la API base de facturas e historial, consumiendo `sifen.facturas` y `sifen.factura_eventos` mediante SQLx, validando manualmente `GET /facturas/1` y `GET /facturas/1/eventos`, y dejando `POST /facturas` preparado pero bloqueado hasta Backend-04 para evitar un flujo asíncrono final sin enqueue transaccional.

La Fase Backend-04 habilita `POST /facturas` como flujo funcional real, ejecutando insert de factura, registro de evento inicial y enqueue en `sifen_jobs` dentro de una misma transacción SQL. La fase valida HTTP 202 Accepted, existencia de factura, evento inicial, job PGMQ, coincidencia de traceId y rollback completo ante fallo de enqueue, sin modificar el contrato PostgreSQL ni consumir mensajes como worker.

La Fase Backend-05 incorpora el worker asíncrono con Tokio para el consumo inicial de `sifen_jobs`. El worker lee un mensaje, carga la factura, valida el estado `Recibida`, transiciona a `EnProcesoFirma` mediante `FacturaStateService`, registra el evento `worker_pgmq` y borra el mensaje solo después del procesamiento exitoso. La fase valida manual y automatizadamente el flujo contra TEST, mantiene intacto el contrato PostgreSQL y no adelanta XML, firma, simulador, reintentos ni DLQ funcional.

La Fase Backend-06 incorpora la generación XML simulada y la firma digital simulada. El worker ahora procesa mensajes desde `sifen_jobs`, genera XML, lo firma de forma simulada, persiste `xml_generado` y `xml_firmado`, transiciona `EnProcesoFirma` -> `Firmada` mediante `FacturaStateService`, registra el evento `firma_digital_simulada` y borra el mensaje únicamente después del éxito completo. La fase valida manual y automatizadamente el flujo contra TEST, mantiene intacto el contrato PostgreSQL y no adelanta envío al simulador, backoff, reintentos ni DLQ funcional.

La Fase Backend-07 incorpora el simulador local SET/SIFEN, el cliente HTTP de envío, la transición `Firmada` -> `EnviadaSET`, el procesamiento de respuestas `200`, `400/422`, `500` y timeout, el retry técnico con backoff y el envío a `sifen_dlq` al superar intentos máximos. La fase valida `Aprobada`, `Rechazada` sin DLQ, retry con `retry_handler`, y `Error + dlq_handler`, manteniendo intacto el contrato PostgreSQL aprobado.

La Fase Backend-08 consolida QA local y evidencias técnicas. La fase valida nuevamente `cargo fmt`, `cargo fmt --check`, `cargo check`, `cargo clippy -- -D warnings` y `cargo test --all-targets`; confirma seguridad básica del repositorio; documenta evidencias HTTP y SQL; y valida los flujos `Aprobada`, `Rechazada` y `Error + sifen_dlq`, preservando el contrato PostgreSQL aprobado y sin agregar funcionalidad nueva.

La Fase Backend-09 consolida la documentación operativa y el cierre de portafolio del proyecto. La fase organiza y actualiza el `README.md` principal, la guía de ejecución local, la arquitectura backend, las decisiones técnicas, la guía de testing y el documento de cierre técnico; documenta explícitamente que la firma XAdES-BES y el simulador SET/SIFEN son simulados y no productivos; conserva las evidencias generadas en Backend-08; y deja el proyecto preparado para revisión técnica, ejecución local controlada y presentación profesional, preservando el contrato PostgreSQL DB-06 y sin agregar funcionalidad nueva.



</details>

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

## License

Licencia pendiente de definir formalmente en el repositorio.

Si el proyecto incorpora un archivo `LICENSE`, actualizar esta sección y el badge superior con la licencia oficial correspondiente.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

## Contact

Proyecto desarrollado como parte de un portafolio backend profesional en Rust.

Autor / responsable del proyecto: Ing. Elmer Saucedo.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

## Conclusión técnica

`sifen-async-bridge` queda documentado como un backend Rust asíncrono, verificable y presentable profesionalmente. El proyecto demuestra recepción HTTP, persistencia transaccional, PGMQ, worker Tokio, XML simulado, firma simulada, simulador local SET/SIFEN, retry técnico, backoff, DLQ funcional, trazabilidad por `traceId` y una estrategia de QA con pruebas automatizadas y evidencias manuales.

El README conserva la esencia técnica del documento SIFEN original, pero adopta una estructura visual y operativa más cercana al README de referencia usado como patrón.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>
