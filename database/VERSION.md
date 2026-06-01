# VERSION — Contrato PostgreSQL `sifen-async-bridge`

## Versión actual

| Campo                               | Valor                        |
| ----------------------------------- | ---------------------------- |
| Proyecto                            | `sifen-async-bridge`         |
| Fase actual preparada               | DB-00                        |
| Versión documental de base de datos | `0.0.0-db00`                 |
| Estado                              | Pendiente de ejecución local |
| Motor objetivo                      | PostgreSQL                   |
| Extensión principal futura          | `pgmq`                       |
| Schema oficial futuro               | `sifen`                      |
| Fecha de emisión                    | 01/06/2026                   |

## Historial de versión

| Versión      | Fase  |      Fecha | Descripción                                                                  | Estado                       |
| ------------ | ----- | ---------: | ---------------------------------------------------------------------------- | ---------------------------- |
| `0.0.0-db00` | DB-00 | 01/06/2026 | Preparación documental, estructura `database/` y bootstrap de bases locales. | Pendiente de ejecución local |

## Próxima versión esperada

| Versión esperada | Fase  | Alcance                                        |
| ---------------- | ----- | ---------------------------------------------- |
| `0.1.0-db01`     | DB-01 | Crear schema `sifen` y tabla `sifen.facturas`. |

## Regla de actualización

Este archivo debe actualizarse al finalizar cada fase DB, indicando:

1. fase ejecutada;
2. scripts creados o modificados;
3. ambiente utilizado;
4. estado final;
5. referencia a evidencia en `database/status/` o documento de cierre correspondiente.

---

# Avance DB-01

## Fase

DB-01 - Schema sifen y tabla sifen.facturas

## Estado

Aprobado en DEV y TEST.

## Archivos incorporados

- database/migrations/000_create_schema.sql
- database/migrations/001_create_facturas.sql
- database/verification/001_verify_structure.sql
- database/verification/002_verify_state_constraints.sql

## Objetos creados

- Schema sifen
- Tabla sifen.facturas
- Primary key pk_facturas
- Constraints de estado, monto, intentos y campos no vacios
- id_factura generado por PostgreSQL como GENERATED ALWAYS AS IDENTITY

## Evidencia resumida

- Schema sifen verificado en DEV y TEST.
- Tabla sifen.facturas verificada en DEV y TEST.
- 13 columnas verificadas.
- 17 constraints verificadas.
- id_factura verificado como identity ALWAYS en DEV y TEST.

## Fecha de cierre

01/06/2026