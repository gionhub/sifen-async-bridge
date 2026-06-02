# VERSION — Contrato PostgreSQL `sifen-async-bridge`

## Versión actual

| Campo                               | Valor                  |
| ----------------------------------- | ---------------------- |
| Proyecto                            | `sifen-async-bridge`   |
| Fase actual cerrada                 | DB-05                  |
| Versión documental de base de datos | `0.5.0-db05`           |
| Estado                              | Aprobado en DEV y TEST |
| Motor objetivo                      | PostgreSQL 18.3        |
| Componente de colas                 | PGMQ SQL-only          |
| Versión PGMQ documentada            | `1.11.2`               |
| Schema oficial del dominio          | `sifen`                |
| Schema operativo de colas           | `pgmq`                 |
| Fecha de emisión inicial            | 01/06/2026             |
| Fecha de último cierre              | 02/06/2026             |

---

## Historial de versión

| Versión      | Fase  | Fecha      | Descripción                                                                                                               | Estado                 |
| ------------ | ----- | ---------- | ------------------------------------------------------------------------------------------------------------------------- | ---------------------- |
| `0.0.0-db00` | DB-00 | 01/06/2026 | Preparación documental, estructura `database/` y bootstrap de bases locales.                                              | Aprobado en DEV y TEST |
| `0.1.0-db01` | DB-01 | 01/06/2026 | Creación del schema oficial `sifen` y tabla principal `sifen.facturas`.                                                   | Aprobado en DEV y TEST |
| `0.2.0-db02` | DB-02 | 01/06/2026 | Creación de la tabla histórica `sifen.factura_eventos` con PK, FK, estados, procesos oficiales y trazabilidad.           | Aprobado en DEV y TEST |
| `0.3.0-db03` | DB-03 | 02/06/2026 | Instalación de PGMQ en modo SQL-only y creación de las colas oficiales `sifen_jobs` y `sifen_dlq` en DEV y TEST.         | Aprobado en DEV y TEST |
| `0.4.0-db04` | DB-04 | 02/06/2026 | Creación de índices técnicos y de consulta sobre `sifen.facturas` y `sifen.factura_eventos` en DEV y TEST.               | Aprobado en DEV y TEST |
| `0.5.0-db05` | DB-05 | 02/06/2026 | Verificación transaccional de insert de factura, evento inicial y enqueue en `sifen_jobs`, con rollback controlado.      | Aprobado en DEV y TEST |

---

## Objetos PostgreSQL vigentes

| Objeto                                                | Tipo                   | Fase  | Estado              |
| ----------------------------------------------------- | ---------------------- | ----- | ------------------- |
| `sifen`                                               | Schema                 | DB-01 | Creado y verificado |
| `sifen.facturas`                                      | Tabla                  | DB-01 | Creada y verificada |
| `sifen.factura_eventos`                               | Tabla                  | DB-02 | Creada y verificada |
| `pgmq`                                                | Schema SQL-only        | DB-03 | Creado y verificado |
| `pgmq.q_sifen_jobs`                                   | Tabla interna de cola  | DB-03 | Creada y verificada |
| `pgmq.q_sifen_dlq`                                    | Tabla interna de cola  | DB-03 | Creada y verificada |
| `sifen_jobs`                                          | Cola PGMQ oficial      | DB-03 | Creada y verificada |
| `sifen_dlq`                                           | Cola PGMQ oficial      | DB-03 | Creada y verificada |
| `pk_facturas`                                         | Primary Key            | DB-01 | Verificada          |
| `pk_factura_eventos`                                  | Primary Key            | DB-02 | Verificada          |
| `fk_factura_eventos_facturas`                         | Foreign Key            | DB-02 | Verificada          |
| `idx_facturas_estado_created_at`                      | Índice técnico         | DB-04 | Creado y verificado |
| `idx_facturas_fecha_emision`                          | Índice técnico         | DB-04 | Creado y verificado |
| `idx_facturas_numero_factura`                         | Índice técnico         | DB-04 | Creado y verificado |
| `idx_factura_eventos_id_factura_created_at`           | Índice técnico         | DB-04 | Creado y verificado |
| `idx_factura_eventos_trace_id_not_null`               | Índice técnico parcial | DB-04 | Creado y verificado |
| `idx_factura_eventos_proceso_origen_created_at`       | Índice técnico         | DB-04 | Creado y verificado |
| `idx_factura_eventos_estado_nuevo_created_at`         | Índice técnico         | DB-04 | Creado y verificado |

---

## Constraints principales vigentes

| Constraint                                  | Objeto                  | Propósito                                                      | Estado     |
| ------------------------------------------- | ----------------------- | -------------------------------------------------------------- | ---------- |
| `ck_facturas_estado_valido`                 | `sifen.facturas`        | Validar estados oficiales de factura.                          | Verificada |
| `ck_facturas_monto_total_no_negativo`       | `sifen.facturas`        | Evitar montos negativos.                                       | Verificada |
| `ck_facturas_intentos_envio_no_negativo`    | `sifen.facturas`        | Evitar intentos negativos.                                     | Verificada |
| `ck_facturas_numero_factura_no_vacio`       | `sifen.facturas`        | Evitar número de factura vacío.                                | Verificada |
| `ck_facturas_ruc_emisor_no_vacio`           | `sifen.facturas`        | Evitar RUC emisor vacío.                                       | Verificada |
| `ck_facturas_ruc_receptor_no_vacio`         | `sifen.facturas`        | Evitar RUC receptor vacío.                                     | Verificada |
| `ck_factura_eventos_estado_anterior_valido` | `sifen.factura_eventos` | Validar estado anterior o permitir `NULL` para evento inicial. | Verificada |
| `ck_factura_eventos_estado_nuevo_valido`    | `sifen.factura_eventos` | Validar estado nuevo oficial.                                  | Verificada |
| `ck_factura_eventos_proceso_origen_valido`  | `sifen.factura_eventos` | Validar procesos de origen oficiales.                          | Verificada |
| `ck_factura_eventos_intento_no_negativo`    | `sifen.factura_eventos` | Evitar intentos negativos.                                     | Verificada |
| `ck_factura_eventos_descripcion_no_vacia`   | `sifen.factura_eventos` | Evitar descripciones vacías.                                   | Verificada |

---

## Funciones PGMQ verificadas

| Función                         | Estado     |
| ------------------------------- | ---------- |
| `pgmq.create(queue_name text)`  | Verificada |
| `pgmq.send(...)`                | Verificada |
| `pgmq.read(...)`                | Verificada |
| `pgmq.archive(...)`             | Verificada |
| `pgmq.delete(...)`              | Verificada |
| `pgmq.pop(...)`                 | Verificada |
| `pgmq.metrics(queue_name text)` | Verificada |
| `pgmq.list_queues()`            | Verificada |

---

## Evidencia resumida

| Fase  | Evidencia                                                                                                                                                                                                                                    |
| ----- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| DB-00 | Bases `sifen-async-bridge` y `sifen-async-bridge-test` creadas y verificadas.                                                                                                                                                               |
| DB-01 | Schema `sifen`, tabla `sifen.facturas`, 13 columnas y 17 constraints verificadas en DEV y TEST.                                                                                                                                              |
| DB-02 | Tabla `sifen.factura_eventos`, 24 columnas totales del schema y 30 constraints verificadas en DEV y TEST.                                                                                                                                    |
| DB-03 | PGMQ SQL-only instalado, 76 funciones verificadas, colas `sifen_jobs` y `sifen_dlq` creadas y verificadas en DEV y TEST.                                                                                                                     |
| DB-04 | Siete índices técnicos y de consulta creados y verificados en DEV y TEST sobre `sifen.facturas` y `sifen.factura_eventos`; conteo `7/7`, sin índices fuera de `sifen`, sin objetos en `public` y sin modificación de objetos `pgmq`.         |
| DB-05 | Operación transaccional `insert + evento inicial + enqueue` validada en DEV y TEST; payload confirmado en `pgmq.q_sifen_jobs`; prueba controlada de rollback sin residuos de factura, evento ni job.                                       |

---

## Archivos de evidencia relacionados

| Archivo                                                                | Propósito                                                            |
| ---------------------------------------------------------------------- | -------------------------------------------------------------------- |
| `database/status/DEV.md`                                               | Evidencia de ejecución y cierre en ambiente DEV local.               |
| `database/status/TEST.md`                                              | Evidencia de ejecución y cierre en ambiente TEST local.              |
| `database/verification/001_verify_structure.sql`                       | Verificación de schema, tablas, columnas e identity.                 |
| `database/verification/002_verify_state_constraints.sql`               | Verificación de constraints, PK y FK.                                |
| `database/migrations/003_enable_pgmq_and_queues.sql`                   | Migración DB-03 para creación de colas oficiales PGMQ.               |
| `database/verification/003_verify_pgmq_queues.sql`                     | Verificación DB-03 de PGMQ SQL-only y colas oficiales.               |
| `database/status/EVIDENCIA_TECNICA_DB03A_INSTALACION_PGMQ_SQL_ONLY.md` | Evidencia técnica de instalación y validación de PGMQ SQL-only.      |
| `database/migrations/004_create_indexes.sql`                           | Migración DB-04 para creación de índices técnicos y de consulta.     |
| `database/verification/004_verify_indexes.sql`                         | Verificación DB-04 de existencia, conteo, schema y ubicación de índices. |
| `database/verification/005_verify_transactional_enqueue.sql`           | Verificación DB-05 de operación transaccional `insert + evento + enqueue` y rollback controlado. |

---

## Nota técnica sobre PGMQ

En el entorno local DEV/TEST, PGMQ fue instalado en modo SQL-only ejecutando el script externo:

```text
<workspace_externo>\pgmq\pgmq-extension\sql\pgmq.sql
```

La versión declarada en `pgmq.control` del código fuente descargado es:

```text
1.11.2
```

Debido a que la instalación se realizó en modo SQL-only, PGMQ no se valida mediante `pg_available_extensions` ni mediante `CREATE EXTENSION pgmq`.

La evidencia válida de DB-03 se basa en:

1. existencia del schema `pgmq`;
2. existencia de funciones principales `pgmq.*`;
3. existencia de `pgmq.create(queue_name text)`;
4. existencia de las tablas internas `pgmq.q_sifen_jobs` y `pgmq.q_sifen_dlq`;
5. listado correcto de colas mediante `pgmq.list_queues()`;
6. ausencia de colas oficiales en el schema `public`.

---

## Nota técnica sobre DB-04

La Fase DB-04 incorporó únicamente índices técnicos y de consulta sobre tablas propias del dominio `sifen`.

No se crearon índices sobre tablas internas de PGMQ, tales como:

```text
pgmq.q_sifen_jobs
pgmq.q_sifen_dlq
```

Tampoco se crearon objetos en el schema `public`, ni se modificaron tablas, columnas, constraints, datos, funciones, procedimientos, triggers, colas o lógica funcional.

Los índices DB-04 vigentes son:

| Índice                                          | Tabla                   | Propósito principal                                      |
| ----------------------------------------------- | ----------------------- | -------------------------------------------------------- |
| `idx_facturas_estado_created_at`                | `sifen.facturas`        | Consultas por estado y fecha de creación.                |
| `idx_facturas_fecha_emision`                    | `sifen.facturas`        | Consultas por rango de fecha de emisión.                 |
| `idx_facturas_numero_factura`                   | `sifen.facturas`        | Búsqueda por número de factura.                          |
| `idx_factura_eventos_id_factura_created_at`     | `sifen.factura_eventos` | Historial cronológico de eventos por factura.            |
| `idx_factura_eventos_trace_id_not_null`         | `sifen.factura_eventos` | Búsqueda por identificador de correlación no nulo.       |
| `idx_factura_eventos_proceso_origen_created_at` | `sifen.factura_eventos` | Diagnóstico por proceso técnico de origen.               |
| `idx_factura_eventos_estado_nuevo_created_at`   | `sifen.factura_eventos` | Consulta de eventos por estado resultante y fecha.       |

---

## Nota técnica sobre DB-05

La Fase DB-05 no incorporó migraciones estructurales ni objetos permanentes nuevos.

Su alcance fue exclusivamente verificativo y confirmó que la recepción inicial de una factura puede ejecutarse como operación atómica:

```text
INSERT en sifen.facturas
INSERT en sifen.factura_eventos
pgmq.send('sifen_jobs', payload)
```

La prueba exitosa confirmó:

| Ambiente | `id_factura` | `id_factura_evento` | `msg_id` | `numero_factura` | `trace_id` |
| -------- | ------------ | ------------------- | -------- | ---------------- | ---------- |
| DEV      | `1`          | `1`                 | `1`      | `DB05-111011970` | `00000000-0000-5000-8000-000000000005` |
| TEST     | `1`          | `1`                 | `1`      | `DB05-111111104` | `00000000-0000-5000-8000-000000000005` |

También se ejecutó una prueba controlada de rollback con el `trace_id`:

```text
00000000-0000-5000-8000-000000000105
```

Resultado esperado y verificado en DEV/TEST:

| Verificación | Total |
| ------------ | ----: |
| `facturas_rollback_residuales` | `0` |
| `eventos_rollback_residuales`  | `0` |
| `jobs_rollback_residuales`     | `0` |

DB-05 no ejecutó `pgmq.archive`, `pgmq.delete`, `pgmq.pop` ni lógica de worker. La lectura de `pgmq.q_sifen_jobs` se realizó únicamente con propósito diagnóstico.

---

## Próxima versión esperada

| Versión esperada | Fase  | Alcance                                                           |
| ---------------- | ----- | ----------------------------------------------------------------- |
| `0.6.0-db06`     | DB-06 | Siguiente alcance definido por el contrato PostgreSQL del proyecto. |

---

## Regla de actualización

Este archivo debe actualizarse al finalizar cada fase DB, indicando:

1. fase ejecutada;
2. versión documental correspondiente;
3. scripts creados o modificados;
4. ambiente utilizado;
5. estado final;
6. referencia a evidencia en `database/status/` o documento de cierre correspondiente.


---

## Version 0.6.0-db06 - Cierre del contrato PostgreSQL

| Campo | Valor |
|---|---|
| Fase cerrada | DB-06 |
| Version documental | 0.6.0-db06 |
| Fecha de cierre | 02/06/2026 |
| Commit base | 4738ee8 test(db-fase-05): validar encolado transaccional |
| Estado | Aprobado en DEV y TEST |

### Resumen de cierre

La Fase DB-06 consolida la evidencia final del contrato PostgreSQL construido desde DB-00 hasta DB-05.

Se valido correctamente:

- schema oficial `sifen`;
- tablas `sifen.facturas` y `sifen.factura_eventos`;
- constraints principales del contrato;
- indices tecnicos y de consulta DB-04;
- PGMQ SQL-only;
- colas oficiales `sifen_jobs` y `sifen_dlq`;
- ausencia de objetos propios del contrato en `public`;
- verificacion final mediante `database/verification/006_verify_final_contract.sql`.

### Evidencia resumida

| Fase | Resultado |
|---|---|
| DB-06 | Contrato PostgreSQL final validado en DEV y TEST; estructura, constraints, indices, PGMQ, colas y evidencia transaccional consolidadas. |

### Proxima version esperada

Sin fase DB posterior definida en este contrato inicial.
