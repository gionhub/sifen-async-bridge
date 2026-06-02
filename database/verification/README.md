# Verificaciones de base de datos - sifen-async-bridge

Esta carpeta contiene scripts SQL de verificacion para las fases del contrato PostgreSQL del proyecto `sifen-async-bridge`.

Los scripts de esta carpeta sirven para validar estructura, constraints, indices, PGMQ, colas oficiales y comportamiento controlado de la base de datos durante las fases DB-00 a DB-06.

## Orden recomendado de ejecucion

| Script | Fase | Proposito | Tipo |
|---|---|---|---|
| `001_verify_structure.sql` | DB-01 / DB-02 | Verificar schema, tablas y columnas principales. | Read-only |
| `002_verify_state_constraints.sql` | DB-01 / DB-02 | Verificar constraints de estados, procesos y reglas principales. | Read-only |
| `003_verify_pgmq_queues.sql` | DB-03 | Verificar PGMQ SQL-only y colas oficiales. | Read-only |
| `004_verify_indexes.sql` | DB-04 | Verificar indices tecnicos y de consulta. | Read-only |
| `005_verify_transactional_enqueue.sql` | DB-05 | Validar transaccion `insert + evento + enqueue`. | Inserta datos de prueba |
| `006_verify_final_contract.sql` | DB-06 | Validar el contrato PostgreSQL final DB-00 a DB-05. | Read-only |

## Advertencia sobre DB-05

El script:

```text
005_verify_transactional_enqueue.sql

inserta una factura simulada, registra un evento inicial y encola un mensaje en sifen_jobs.

Este script no debe considerarse puramente read-only.

No consume, archiva ni borra mensajes de PGMQ, pero si deja evidencia controlada de prueba en la base validada.

Verificacion final DB-06

El script:

006_verify_final_contract.sql

es de solo lectura y valida:

schema sifen;
tablas sifen.facturas y sifen.factura_eventos;
constraints principales;
indices DB-04;
schema pgmq;
colas oficiales sifen_jobs y sifen_dlq;
listado de colas mediante pgmq.list_queues();
ausencia de objetos propios del contrato en public.
Reglas generales
Ejecutar con ON_ERROR_STOP=1.
No ejecutar verificaciones sobre datos productivos.
No guardar contrasenas, tokens, certificados ni secretos.
No modificar objetos internos de PGMQ desde scripts de verificacion.
No usar scripts de verificacion como migraciones estructurales.
No crear objetos propios del proyecto en el schema public.
Estado DB-06

La verificacion final del contrato PostgreSQL fue aprobada en DEV y TEST durante la Fase DB-06.

La evidencia consolidada se documenta en:

database/status/DB_CONTRACT_CLOSURE.md
rn