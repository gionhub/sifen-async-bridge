# VERSION — Contrato PostgreSQL `sifen-async-bridge`

## Versión actual

| Campo                               | Valor                  |
| ----------------------------------- | ---------------------- |
| Proyecto                            | `sifen-async-bridge`   |
| Fase actual cerrada                 | DB-02                  |
| Versión documental de base de datos | `0.2.0-db02`           |
| Estado                              | Aprobado en DEV y TEST |
| Motor objetivo                      | PostgreSQL 18          |
| Extensión principal futura          | `pgmq`                 |
| Schema oficial                      | `sifen`                |
| Fecha de emisión inicial            | 01/06/2026             |
| Fecha de último cierre              | 01/06/2026             |

---

## Historial de versión

| Versión      | Fase  |      Fecha | Descripción                                                                                                    | Estado                 |
| ------------ | ----- | ---------: | -------------------------------------------------------------------------------------------------------------- | ---------------------- |
| `0.0.0-db00` | DB-00 | 01/06/2026 | Preparación documental, estructura `database/` y bootstrap de bases locales.                                   | Aprobado en DEV y TEST |
| `0.1.0-db01` | DB-01 | 01/06/2026 | Creación del schema oficial `sifen` y tabla principal `sifen.facturas`.                                        | Aprobado en DEV y TEST |
| `0.2.0-db02` | DB-02 | 01/06/2026 | Creación de la tabla histórica `sifen.factura_eventos` con PK, FK, estados, procesos oficiales y trazabilidad. | Aprobado en DEV y TEST |

---

## Objetos PostgreSQL vigentes

| Objeto                        | Tipo        | Fase  | Estado              |
| ----------------------------- | ----------- | ----- | ------------------- |
| `sifen`                       | Schema      | DB-01 | Creado y verificado |
| `sifen.facturas`              | Tabla       | DB-01 | Creada y verificada |
| `sifen.factura_eventos`       | Tabla       | DB-02 | Creada y verificada |
| `pk_facturas`                 | Primary Key | DB-01 | Verificada          |
| `pk_factura_eventos`          | Primary Key | DB-02 | Verificada          |
| `fk_factura_eventos_facturas` | Foreign Key | DB-02 | Verificada          |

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

## Evidencia resumida

| Fase  | Evidencia                                                                                                 |
| ----- | --------------------------------------------------------------------------------------------------------- |
| DB-00 | Bases `sifen-async-bridge` y `sifen-async-bridge-test` creadas y verificadas.                             |
| DB-01 | Schema `sifen`, tabla `sifen.facturas`, 13 columnas y 17 constraints verificadas en DEV y TEST.           |
| DB-02 | Tabla `sifen.factura_eventos`, 24 columnas totales del schema y 30 constraints verificadas en DEV y TEST. |

---

## Archivos de evidencia relacionados

| Archivo                                                  | Propósito                                               |
| -------------------------------------------------------- | ------------------------------------------------------- |
| `database/status/DEV.md`                                 | Evidencia de ejecución y cierre en ambiente DEV local.  |
| `database/status/TEST.md`                                | Evidencia de ejecución y cierre en ambiente TEST local. |
| `database/verification/001_verify_structure.sql`         | Verificación de schema, tablas, columnas e identity.    |
| `database/verification/002_verify_state_constraints.sql` | Verificación de constraints, PK y FK.                   |

---

## Próxima versión esperada

| Versión esperada | Fase  | Alcance                                                                          |
| ---------------- | ----- | -------------------------------------------------------------------------------- |
| `0.3.0-db03`     | DB-03 | Habilitación de `pgmq` y creación de colas oficiales `sifen_jobs` y `sifen_dlq`. |

---

## Regla de actualización

Este archivo debe actualizarse al finalizar cada fase DB, indicando:

1. fase ejecutada;
2. versión documental correspondiente;
3. scripts creados o modificados;
4. ambiente utilizado;
5. estado final;
6. referencia a evidencia en `database/status/` o documento de cierre correspondiente.