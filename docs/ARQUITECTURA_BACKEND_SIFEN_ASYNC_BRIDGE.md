# Arquitectura Backend — sifen-async-bridge

**Proyecto:** `sifen-async-bridge`  
**Componente:** Backend Rust  
**Stack:** Rust · Axum · SQLx · PostgreSQL · PGMQ · Tokio  
**Fase documental:** Backend-09 — Documentación operativa y cierre de portafolio  
**Estado:** Documento operativo de arquitectura  
**Ambiente objetivo:** Local / Portafolio técnico  
**Contrato PostgreSQL consumido:** DB-06 cerrado y aprobado  

---

## 1. Propósito del documento

Este documento describe la arquitectura final del backend `sifen-async-bridge`.

Explica cómo se conectan:

- API HTTP con Axum;
- PostgreSQL;
- PGMQ;
- worker Tokio;
- XML builder;
- firma digital simulada;
- simulador local SET/SIFEN;
- reintentos, backoff y DLQ;
- trazabilidad con `traceId`.

---

## 2. Advertencia de simulación

Este proyecto es un simulador técnico local.

No integra servicios oficiales reales de SET/SIFEN.

La firma XAdES-BES es simulada y no tiene validez legal productiva.

---

## 3. Diagrama general

```mermaid
flowchart LR
    A[Cliente] --> B[API Rust Axum]
    B --> C[(PostgreSQL)]
    C --> D[PGMQ: sifen_jobs]
    D --> E[Worker Tokio]
    E --> F[XML Builder]
    F --> G[Firma simulada]
    G --> H[Simulador SET/SIFEN local]
    H --> I[Estado final]
    E --> J[PGMQ: sifen_dlq]
```

---

## 4. Flujo completo

```text
POST /facturas
-> sifen.facturas
-> sifen.factura_eventos
-> sifen_jobs
-> Worker Tokio
-> XML simulado
-> Firma simulada
-> Envío a simulador local
-> Aprobada / Rechazada / Error
-> sifen_dlq si aplica
```

---

## 5. Capas

| Capa | Carpeta | Responsabilidad |
|---|---|---|
| API | `src/api/` | Rutas, handlers y DTOs. |
| Aplicación | `src/application/` | Servicios y casos de uso. |
| Dominio | `src/domain/` | Estados, procesos y reglas puras. |
| DB | `src/infrastructure/db/` | Repositories SQLx. |
| Cola | `src/infrastructure/queue/` | PGMQ. |
| XML | `src/infrastructure/xml/` | XML simulado. |
| Firma | `src/infrastructure/signer/` | Firma digital simulada. |
| HTTP | `src/infrastructure/http/` | Cliente del simulador. |
| Worker | `src/worker/` | Proceso asíncrono. |
| Simulador | `src/bin/sifen_simulator.rs` | Simulador local SET/SIFEN. |

---

## 6. PostgreSQL y PGMQ

Objetos consumidos:

| Objeto | Propósito |
|---|---|
| `sifen.facturas` | Estado actual y datos de factura. |
| `sifen.factura_eventos` | Historial cronológico. |
| `pgmq.q_sifen_jobs` | Cola principal. |
| `pgmq.q_sifen_dlq` | Dead Letter Queue. |

Regla:

```text
El backend consume el contrato PostgreSQL DB-06, no lo modifica.
```

---

## 7. Estados

```text
Recibida
EnProcesoFirma
Firmada
EnviadaSET
Aprobada
Rechazada
Error
```

Terminales:

```text
Aprobada
Rechazada
Error
```

---

## 8. Procesos de origen

```text
api_recepcion
worker_pgmq
generador_xml
firma_digital_simulada
envio_simulador_set
simulador_set_respuesta_200
simulador_set_rechazo_funcional
retry_handler
dlq_handler
```

---

## 9. Trazabilidad

El `traceId` conecta:

- respuesta HTTP;
- evento inicial;
- payload de cola;
- eventos posteriores;
- logs;
- evidencia QA.

---

## 10. Seguridad

No versionar:

- `.env`;
- `.p12`;
- `.pfx`;
- `.key`;
- `.pem`;
- credenciales;
- dumps;
- secretos.

---

## 11. Estado arquitectónico final

```text
ARQUITECTURA BACKEND-09 DOCUMENTADA
```
