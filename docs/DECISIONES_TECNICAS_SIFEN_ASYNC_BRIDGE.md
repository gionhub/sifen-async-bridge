# Decisiones técnicas — sifen-async-bridge

**Proyecto:** `sifen-async-bridge`  
**Fase documental:** Backend-09  
**Propósito:** Registrar decisiones técnicas vigentes del backend Rust.  

---

## 1. Rust como lenguaje principal

Se eligió Rust por:

- seguridad de memoria;
- buen rendimiento;
- ecosistema async sólido;
- tipado fuerte;
- robustez para backends técnicos.

---

## 2. Axum como framework HTTP

Axum permite construir una API HTTP con integración natural con Tokio y Tower.

Endpoints oficiales:

```text
GET /health
GET /ready
POST /facturas
GET /facturas/{id_factura}
GET /facturas/{id_factura}/eventos
```

---

## 3. Tokio como runtime asíncrono

Tokio gobierna:

- servidor HTTP;
- worker asíncrono;
- polling controlado;
- ejecución concurrente de tareas.

---

## 4. PostgreSQL como contrato físico

La base de datos se cerró hasta DB-06.

El backend consume el contrato, no lo modifica.

Esta decisión evita mezclar responsabilidades entre fases DB y fases backend.

---

## 5. SQLx como acceso a datos

SQLx permite trabajar con PostgreSQL desde Rust de forma controlada.

Reglas:

- usar schema calificado;
- no ejecutar DDL correctivo desde backend;
- mapear errores de forma sanitizada;
- validar `rows_affected` en transiciones.

---

## 6. PGMQ como cola transaccional

PGMQ se usa porque permite encolar dentro de PostgreSQL.

Ventaja principal:

```text
INSERT factura + INSERT evento + pgmq.send
```

pueden ejecutarse dentro de una misma transacción.

Esto evita facturas sin job o jobs sin factura.

---

## 7. POST /facturas responde 202 Accepted

La recepción es asíncrona.

La API no espera:

- generación XML;
- firma;
- envío al simulador;
- estado final.

Esta decisión desacopla recepción y procesamiento.

---

## 8. Worker Tokio

El worker procesa mensajes de `sifen_jobs`.

Se diseñó con una unidad testeable:

```text
process_once
```

Esto evita depender de un loop infinito para probar.

---

## 9. FacturaStateService como punto central de transición

Toda transición real de estado debe pasar por `FacturaStateService`.

Reglas:

- validar transición;
- usar estado esperado;
- actualizar condicionalmente;
- validar `rows_affected`;
- registrar evento histórico.

---

## 10. Máquina de estados cerrada

Estados oficiales:

```text
Recibida
EnProcesoFirma
Firmada
EnviadaSET
Aprobada
Rechazada
Error
```

Estados terminales:

```text
Aprobada
Rechazada
Error
```

---

## 11. Historial de eventos

`sifen.factura_eventos` permite trazabilidad completa.

Cada transición relevante registra:

- estado anterior;
- estado nuevo;
- proceso origen;
- descripción;
- intento;
- error controlado;
- `traceId`.

---

## 12. XML simulado

El XML es técnico y determinístico.

No representa un documento fiscal real validado por SET/SIFEN.

---

## 13. Firma digital simulada

La firma es XAdES-BES-SIMULADA.

Decisión:

- demostrar arquitectura de firma;
- no implementar firma legal productiva;
- evitar manejo de certificados reales;
- documentar claramente la simulación.

---

## 14. Simulador local SET/SIFEN

El simulador local permite probar:

- éxito;
- rechazo funcional;
- fallo técnico;
- timeout.

No es SET/SIFEN real.

---

## 15. Rechazo funcional sin retry

Los códigos 400/422 representan rechazo funcional.

Decisión:

```text
No reintentar y no mover a DLQ.
```

Estado final:

```text
Rechazada
```

---

## 16. Fallo técnico con retry y DLQ

Los errores 500, timeout y conexión rechazada se tratan como fallos técnicos.

Decisión:

- retry técnico;
- backoff exponencial;
- DLQ al superar máximo de intentos;
- estado final `Error`.

---

## 17. Seguridad de secretos

Decisión:

- `.env` no versionado;
- `.env.example` con placeholders;
- certificados reales ignorados;
- sin dumps en Git;
- sin stack traces al cliente.

---

## 18. Testing por capas

La suite cubre:

- dominio;
- API;
- integración;
- queue;
- worker;
- simulador;
- e2e.

Validación final esperada:

```powershell
cargo fmt
cargo fmt --check
cargo check
cargo clippy -- -D warnings
cargo test --all-targets
```

---

## 19. Documentación de portafolio

Backend-09 consolida:

- README final;
- arquitectura;
- ejecución local;
- decisiones técnicas;
- testing guide;
- cierre técnico.

---

## 20. Estado

```text
DECISIONES TECNICAS DOCUMENTADAS PARA BACKEND-09
```
