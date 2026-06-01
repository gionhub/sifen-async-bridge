# Reglas de migración — PostgreSQL `sifen-async-bridge`

## 1. Propósito

Este documento define las reglas mínimas para crear, revisar, ejecutar y verificar scripts SQL del proyecto `sifen-async-bridge`.

## 2. Separación obligatoria

| Tipo de archivo | Carpeta | Regla |
|---|---|---|
| Bootstrap de bases | `database/bootstrap/` | Puede contener `CREATE DATABASE`. Se ejecuta conectado a `postgres` u otra base administrativa. |
| Migraciones internas | `database/migrations/` | No debe contener `CREATE DATABASE`. Se ejecuta conectado a la base del proyecto. |
| Verificaciones | `database/verification/` | Debe validar estructura, constraints, índices, colas o pruebas transaccionales según fase. |
| Seeds | `database/seeds/` | Solo datos simulados opcionales. No deben ser necesarios para crear la estructura. |
| Backups | `database/backups/` | Documentación de respaldo local. No versionar dumps por defecto. |

## 3. Orden de ejecución previsto

```text
DB-00  bootstrap/000_create_databases.sql
DB-01  migrations/000_create_schema.sql
DB-01  migrations/001_create_facturas.sql
DB-02  migrations/002_create_factura_eventos.sql
DB-03  migrations/003_enable_pgmq_and_queues.sql
DB-04  migrations/004_create_indexes.sql
DB-05  verification/004_verify_transactional_enqueue.sql
DB-06  verification/* y cierre documental
```

## 4. Convenciones de nombres

- Scripts bootstrap: `000_create_databases.sql`.
- Migraciones internas: `NNN_nombre_descriptivo.sql`.
- Verificaciones: `NNN_verify_objetivo.sql`.
- Tablas propias: dentro del schema `sifen`.
- Claves primarias: `id_<singular_tabla>`.
- Constraints: `pk_`, `fk_`, `ck_`, `uq_`.
- Índices: `idx_<tabla>_<campo_o_proposito>`.

## 5. Reglas de seguridad

Queda prohibido versionar:

- contraseñas reales;
- certificados productivos;
- llaves privadas;
- tokens;
- `DATABASE_URL` reales;
- rutas sensibles completas;
- datos fiscales reales;
- dumps con datos reales.

## 6. Reglas para cambios estructurales

Antes de crear o modificar una migración:

1. Confirmar fase DB activa.
2. Confirmar que el cambio pertenece al alcance de la fase.
3. Validar que no contradice el Skill PostgreSQL rector.
4. Validar impacto sobre backend Rust/SQLx cuando aplique.
5. Crear script claro, comentado y ejecutable manualmente.
6. Crear o actualizar script de verificación asociado.
7. Registrar evidencia en `database/status/`.

## 7. Rollback manual

En esta etapa inicial no se automatizan rollbacks destructivos.

Cualquier script de reversión debe:

- estar fuera de `database/migrations/`;
- tener advertencia clara;
- estar limitado a entorno local o test;
- ser aprobado antes de ejecutarse;
- no borrar datos sin confirmación explícita.

## 8. Regla de cierre de fase

Ninguna fase DB se considera cerrada si falta:

- script revisado;
- ejecución local o limitación documentada;
- consulta de verificación;
- evidencia guardada;
- estado final asignado.
