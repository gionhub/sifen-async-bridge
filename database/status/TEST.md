# Estado TEST — Base de datos `sifen-async-bridge-test`

## 1. Identificación general

| Campo                           | Valor                     |
| ------------------------------- | ------------------------- |
| Proyecto                        | `sifen-async-bridge`      |
| Ambiente                        | TEST local                |
| Base verificada                 | `sifen-async-bridge-test` |
| Motor                           | PostgreSQL 18             |
| Usuario técnico utilizado       | `postgres`                |
| Contraseña documentada          | No                        |
| Fecha de preparación documental | 01/06/2026                |
| Fecha de ejecución DB-00        | 01/06/2026                |
| Fecha de ejecución DB-01        | 01/06/2026                |

---

# Fase DB-00 — Preparación documental y estructura `database/`

## 2. Estado de la fase

```text
Aprobado para DB-00.
```

## 3. Objetivo de la fase

Preparar la estructura operativa de la carpeta `database/`, crear el bootstrap separado para bases locales y verificar la existencia de las bases requeridas para el proyecto.

## 4. Archivos preparados

| Archivo                                       | Estado                    |
| --------------------------------------------- | ------------------------- |
| `database/README.md`                          | Preparado                 |
| `database/VERSION.md`                         | Preparado                 |
| `database/MIGRATION_RULES.md`                 | Preparado                 |
| `database/bootstrap/000_create_databases.sql` | Preparado y ejecutado     |
| `database/seeds/README.md`                    | Preparado                 |
| `database/status/DEV.md`                      | Actualizado con evidencia |
| `database/status/TEST.md`                     | Actualizado con evidencia |
| `database/backups/README.md`                  | Preparado                 |

## 5. Script bootstrap ejecutado

```text
database/bootstrap/000_create_databases.sql
```

## 6. Comando ejecutado

```powershell
& "C:\Program Files\PostgreSQL\18\bin\psql.exe" `
  -h localhost `
  -p 5432 `
  -U postgres `
  -d postgres `
  -f "database/bootstrap/000_create_databases.sql"
```

## 7. Resultado obtenido

```text
Contraseña para usuario postgres:
CREATE DATABASE
CREATE DATABASE
```

## 8. Consulta de verificación ejecutada

```sql
SELECT datname
FROM pg_database
WHERE datname IN ('sifen-async-bridge', 'sifen-async-bridge-test')
ORDER BY datname;
```

## 9. Comando de verificación utilizado

```powershell
& "C:\Program Files\PostgreSQL\18\bin\psql.exe" `
  -h localhost `
  -p 5432 `
  -U postgres `
  -d postgres `
  -c "SELECT datname FROM pg_database WHERE datname IN ('sifen-async-bridge', 'sifen-async-bridge-test') ORDER BY datname;"
```

## 10. Resultado de verificación

```text
Contraseña para usuario postgres:
         datname
-------------------------
 sifen-async-bridge
 sifen-async-bridge-test
(2 filas)
```

## 11. Evidencia de ejecución DB-00

| Base                      | Estado              |
| ------------------------- | ------------------- |
| `sifen-async-bridge`      | Creada y verificada |
| `sifen-async-bridge-test` | Creada y verificada |

## 12. Hallazgos DB-00

```text
Sin hallazgos técnicos pendientes para TEST.
```

## 13. Observaciones DB-00

* La base local de pruebas `sifen-async-bridge-test` fue creada correctamente.
* El script bootstrap se mantuvo separado de las migraciones internas.
* No se crearon objetos del dominio.
* No se crearon tablas en `public`.
* No se ejecutaron scripts destructivos.
* No se registraron contraseñas, certificados, tokens ni secretos en archivos versionados.

## 14. Criterios de cierre DB-00 TEST

| Criterio                                   | Estado   |
| ------------------------------------------ | -------- |
| Estructura `database/` preparada           | Cumplido |
| Bootstrap separado de migraciones internas | Cumplido |
| Base principal creada o existente          | Cumplido |
| Base test creada o existente               | Cumplido |
| Consulta de verificación ejecutada         | Cumplido |
| Evidencia documentada                      | Cumplido |
| Sin scripts destructivos                   | Cumplido |
| Sin objetos propios en `public`            | Cumplido |
| Sin secretos versionados                   | Cumplido |

## 15. Estado de cierre DB-00 TEST

```text
Aprobado.
```

---

# Fase DB-01 — Schema `sifen` y tabla `sifen.facturas`

## 16. Estado de la fase

```text
Aprobado en TEST.
```

## 17. Objetivo de la fase

Crear el schema oficial `sifen` y la tabla principal `sifen.facturas` con sus campos mínimos, restricciones de integridad y estados oficiales.

## 18. Archivos creados o actualizados

| Archivo                                                  | Estado                                                      |
| -------------------------------------------------------- | ----------------------------------------------------------- |
| `database/migrations/000_create_schema.sql`              | Creado y ejecutado en TEST                                  |
| `database/migrations/001_create_facturas.sql`            | Creado y ejecutado en TEST                                  |
| `database/verification/001_verify_structure.sql`         | Creado y ejecutado en TEST                                  |
| `database/verification/002_verify_state_constraints.sql` | Creado y ejecutado en TEST                                  |
| `database/status/TEST.md`                                | Actualizado con evidencia DB-01                             |
| `database/VERSION.md`                                    | Pendiente de actualización o actualizado según cierre final |

## 19. Migración ejecutada: `000_create_schema.sql`

### Comando ejecutado

```powershell
& "C:\Program Files\PostgreSQL\18\bin\psql.exe" `
  -h localhost `
  -p 5432 `
  -U postgres `
  -d "sifen-async-bridge-test" `
  -f "database/migrations/000_create_schema.sql"
```

### Resultado obtenido

```text
Password for user postgres:

CREATE SCHEMA
COMMENT
```

## 20. Verificación del schema `sifen`

### Resultado obtenido

```text
Password for user postgres:

 schema_name
-------------
 sifen
(1 row)
```

## 21. Migración ejecutada: `001_create_facturas.sql`

### Resultado obtenido

```text
Password for user postgres:

CREATE TABLE
COMMENT
COMMENT
COMMENT
COMMENT
COMMENT
COMMENT
```

## 22. Verificación de existencia de tabla

### Resultado obtenido

```text
Password for user postgres:

 table_schema | table_name
--------------+------------
 sifen        | facturas
(1 row)
```

## 23. Verificación de estructura de columnas

La verificación confirmó las 13 columnas esperadas:

| Columna          | Tipo                       | Nulo | Valor por defecto |
| ---------------- | -------------------------- | ---- | ----------------- |
| `id_factura`     | `bigint`                   | NO   | Identity          |
| `numero_factura` | `character varying`        | NO   |                   |
| `ruc_emisor`     | `character varying`        | NO   |                   |
| `ruc_receptor`   | `character varying`        | NO   |                   |
| `fecha_emision`  | `timestamp with time zone` | NO   |                   |
| `monto_total`    | `numeric`                  | NO   |                   |
| `estado`         | `character varying`        | NO   | `'Recibida'`      |
| `xml_generado`   | `text`                     | YES  |                   |
| `xml_firmado`    | `text`                     | YES  |                   |
| `intentos_envio` | `integer`                  | NO   | `0`               |
| `ultimo_error`   | `text`                     | YES  |                   |
| `created_at`     | `timestamp with time zone` | NO   | `now()`           |
| `updated_at`     | `timestamp with time zone` | NO   | `now()`           |

## 24. Verificación de constraints

### Resultado resumido

| Constraint                                        | Estado      |
| ------------------------------------------------- | ----------- |
| `ck_facturas_estado_valido`                       | Verificada  |
| `ck_facturas_intentos_envio_no_negativo`          | Verificada  |
| `ck_facturas_monto_total_no_negativo`             | Verificada  |
| `ck_facturas_numero_factura_no_vacio`             | Verificada  |
| `ck_facturas_ruc_emisor_no_vacio`                 | Verificada  |
| `ck_facturas_ruc_receptor_no_vacio`               | Verificada  |
| `pk_facturas`                                     | Verificada  |
| Restricciones `NOT NULL` generadas por PostgreSQL | Verificadas |

Total verificado:

```text
17 rows
```

## 25. Verificación de identidad de `id_factura`

### Resultado obtenido

```text
Password for user postgres:

 column_name | is_identity | identity_generation
-------------+-------------+---------------------
 id_factura  | YES         | ALWAYS
(1 row)
```

## 26. Evidencia principal DB-01 TEST

* Schema `sifen` creado correctamente.
* Tabla `sifen.facturas` creada correctamente.
* Tabla ubicada en schema `sifen`, no en `public`.
* Se verificaron 13 columnas esperadas.
* Se verificaron 17 constraints.
* `id_factura` fue validado como `GENERATED ALWAYS AS IDENTITY`.
* No se crearon objetos fuera del contrato de DB-01.
* No se registraron secretos ni credenciales en scripts versionados.

## 27. Hallazgos DB-01 TEST

```text
Sin hallazgos técnicos pendientes para TEST.
```

## 28. Criterios de cierre DB-01 TEST

| Criterio                                        | Estado   |
| ----------------------------------------------- | -------- |
| Schema `sifen` creado                           | Cumplido |
| Tabla `sifen.facturas` creada                   | Cumplido |
| Tabla creada dentro de `sifen` y no en `public` | Cumplido |
| `id_factura` generado por PostgreSQL            | Cumplido |
| Estado por defecto `Recibida` definido          | Cumplido |
| Constraint de estados oficiales definida        | Cumplido |
| Constraint de monto no negativo definida        | Cumplido |
| Constraint de intentos no negativos definida    | Cumplido |
| Constraints de campos no vacíos definidas       | Cumplido |
| Verificaciones SQL ejecutadas                   | Cumplido |
| Evidencia documentada                           | Cumplido |
| Sin secretos versionados                        | Cumplido |

## 29. Estado de cierre DB-01 TEST

```text
Aprobado.
```

---

# Cierre DB-02 - Tabla sifen.factura_eventos

## Estado

Aprobado en TEST.

## Objetivo de la fase

Crear la tabla historica `sifen.factura_eventos` en la base de pruebas local para registrar eventos cronologicos, transiciones de estado, procesos de origen, errores sanitizados y trazabilidad mediante `trace_id`.

## Archivos ejecutados o actualizados

| Archivo                                                  | Estado                          |
| -------------------------------------------------------- | ------------------------------- |
| `database/migrations/002_create_factura_eventos.sql`     | Ejecutado en TEST               |
| `database/verification/001_verify_structure.sql`         | Actualizado y ejecutado en TEST |
| `database/verification/002_verify_state_constraints.sql` | Actualizado y ejecutado en TEST |

## Objetos creados o verificados

| Objeto                                      | Estado     |
| ------------------------------------------- | ---------- |
| `sifen.factura_eventos`                     | Creado     |
| `pk_factura_eventos`                        | Verificada |
| `fk_factura_eventos_facturas`               | Verificada |
| `ck_factura_eventos_estado_anterior_valido` | Verificada |
| `ck_factura_eventos_estado_nuevo_valido`    | Verificada |
| `ck_factura_eventos_proceso_origen_valido`  | Verificada |
| `ck_factura_eventos_intento_no_negativo`    | Verificada |
| `ck_factura_eventos_descripcion_no_vacia`   | Verificada |

## Evidencia principal

* El schema `sifen` existe.
* Las tablas `sifen.facturas` y `sifen.factura_eventos` existen.
* La verificacion de estructura devolvio 2 tablas.
* La verificacion de columnas devolvio 24 columnas en total.
* `id_factura_evento` fue validado como `GENERATED ALWAYS AS IDENTITY`.
* `id_factura` en `sifen.facturas` se mantiene como `GENERATED ALWAYS AS IDENTITY`.
* La verificacion de constraints devolvio 30 filas.
* La FK `fk_factura_eventos_facturas` referencia correctamente `sifen.facturas(id_factura)`.
* No se crearon objetos propios del dominio en `public`.
* No se registraron secretos, contrasenas, certificados ni stack traces.

## Resultado resumido de estructura

```text
schema_name
-----------
sifen
(1 row)

table_schema | table_name
-------------+-----------------
sifen        | factura_eventos
sifen        | facturas
(2 rows)

Total columnas verificadas: 24 rows
```

## Resultado resumido de constraints

```text
Constraints verificadas: 30 rows

Incluye:
- pk_facturas
- pk_factura_eventos
- fk_factura_eventos_facturas
- ck_facturas_estado_valido
- ck_factura_eventos_estado_anterior_valido
- ck_factura_eventos_estado_nuevo_valido
- ck_factura_eventos_proceso_origen_valido
- ck_factura_eventos_descripcion_no_vacia
```

## Hallazgos

```text
Sin hallazgos tecnicos pendientes para TEST.
```

## Criterios de cierre DB-02 TEST

| Criterio                                              | Estado   |
| ----------------------------------------------------- | -------- |
| Tabla `sifen.factura_eventos` creada                  | Cumplido |
| Tabla creada dentro de `sifen` y no en `public`       | Cumplido |
| `id_factura_evento` generado por PostgreSQL           | Cumplido |
| FK hacia `sifen.facturas(id_factura)` definida        | Cumplido |
| Estados oficiales validados por constraint            | Cumplido |
| Procesos de origen oficiales validados por constraint | Cumplido |
| Constraint de intento no negativo definida            | Cumplido |
| Constraint de descripcion no vacia definida           | Cumplido |
| Verificaciones SQL ejecutadas                         | Cumplido |
| Evidencia documentada                                 | Cumplido |
| Sin secretos versionados                              | Cumplido |

## Estado de cierre DB-02 TEST

```text
Aprobado.
```

---

# Cierre DB-03 - PGMQ SQL-only y colas oficiales

## Estado

Aprobado en DEV.

## Objetivo de la fase

Habilitar la capacidad de colas asincrónicas mediante PGMQ en modo SQL-only y crear las colas oficiales del contrato de base de datos para el proyecto `sifen-async-bridge`.

## Contexto técnico

Durante la preparación de DB-03 se verificó que la extensión `pgmq` no estaba disponible en la instalación local de PostgreSQL 18.3 mediante `pg_available_extensions`.

Por esta razón, se instaló PGMQ en modo SQL-only ejecutando el script externo:

```text
C:\Proyectos\externos\pgmq\pgmq-extension\sql\pgmq.sql
```

La instalación SQL-only fue documentada en el archivo de evidencia técnica:

```text
EVIDENCIA_TECNICA_DB03A_INSTALACION_PGMQ_SQL_ONLY.md
```

## Archivos ejecutados o actualizados

| Archivo                                                  | Estado                                       |
| -------------------------------------------------------- | -------------------------------------------- |
| `database/migrations/003_enable_pgmq_and_queues.sql`     | Ejecutado en DEV                             |
| `database/verification/003_verify_pgmq_queues.sql`       | Creado y ejecutado en DEV                    |
| `C:\Proyectos\externos\pgmq\pgmq-extension\sql\pgmq.sql` | Ejecutado como prerrequisito SQL-only en DEV |
| `EVIDENCIA_TECNICA_DB03A_INSTALACION_PGMQ_SQL_ONLY.md`   | Creado como evidencia técnica de instalación |

## Prerrequisito ejecutado: instalación PGMQ SQL-only

### Comando ejecutado

```powershell
& "C:\Program Files\PostgreSQL\18\bin\psql.exe" `
  -h localhost `
  -p 5432 `
  -U postgres `
  -d "sifen-async-bridge" `
  -f "C:\Proyectos\externos\pgmq\pgmq-extension\sql\pgmq.sql"
```

## Migración ejecutada: `003_enable_pgmq_and_queues.sql`

### Comando ejecutado

```powershell
& "C:\Program Files\PostgreSQL\18\bin\psql.exe" `
  -h localhost `
  -p 5432 `
  -U postgres `
  -d "sifen-async-bridge" `
  -v ON_ERROR_STOP=1 `
  -f "database/migrations/003_enable_pgmq_and_queues.sql"
```

### Resultado obtenido

```text
Password for user postgres:

DO
```

## Verificación ejecutada: `003_verify_pgmq_queues.sql`

### Comando ejecutado

```powershell
& "C:\Program Files\PostgreSQL\18\bin\psql.exe" `
  -h localhost `
  -p 5432 `
  -U postgres `
  -d "sifen-async-bridge" `
  -v ON_ERROR_STOP=1 `
  -f "database/verification/003_verify_pgmq_queues.sql"
```

## Evidencia principal

* El schema `pgmq` existe en DEV.
* La función `pgmq.create(queue_name text)` existe.
* Las funciones principales `pgmq.send`, `pgmq.read`, `pgmq.archive`, `pgmq.delete`, `pgmq.pop`, `pgmq.metrics` y `pgmq.list_queues` existen.
* Se verificaron 76 funciones instaladas dentro del schema `pgmq`.
* La cola oficial `sifen_jobs` fue creada correctamente.
* La cola oficial `sifen_dlq` fue creada correctamente.
* Las tablas internas `pgmq.q_sifen_jobs` y `pgmq.q_sifen_dlq` existen.
* `pgmq.list_queues()` lista ambas colas oficiales.
* No se crearon colas oficiales ni tablas asociadas en el schema `public`.

## Resultado resumido de verificación

### Schema PGMQ

```text
schema_name
-----------
pgmq
(1 row)
```

### Funciones principales

```text
Funciones principales verificadas: 15 rows
Total funciones PGMQ instaladas: 76
```

### Colas oficiales

```text
schemaname | tablename
-----------+--------------
pgmq       | q_sifen_dlq
pgmq       | q_sifen_jobs
(2 rows)
```

### Verificación por `to_regclass`

```text
objeto            | existe
------------------+--------
pgmq.q_sifen_dlq  | t
pgmq.q_sifen_jobs | t
(2 rows)
```

### Verificación con `pgmq.list_queues()`

```text
queue_name | is_partitioned | is_unlogged | created_at
-----------+----------------+-------------+-------------------------------
sifen_dlq  | f              | f           | 2026-06-02 08:55:57.505778-06
sifen_jobs | f              | f           | 2026-06-02 08:55:57.505778-06
(2 rows)
```

### Ausencia de colas oficiales en `public`

```text
schemaname | tablename
-----------+----------
(0 rows)
```

## Objetos creados o verificados

| Objeto                         | Tipo                  | Estado              |
| ------------------------------ | --------------------- | ------------------- |
| `pgmq`                         | Schema                | Verificado          |
| `pgmq.create(queue_name text)` | Función               | Verificada          |
| `pgmq.q_sifen_jobs`            | Tabla interna de cola | Creada y verificada |
| `pgmq.q_sifen_dlq`             | Tabla interna de cola | Creada y verificada |
| `sifen_jobs`                   | Cola PGMQ oficial     | Creada y verificada |
| `sifen_dlq`                    | Cola PGMQ oficial     | Creada y verificada |

## Hallazgos

```text
Sin hallazgos técnicos pendientes para DEV.
```

## Observación técnica

PGMQ fue instalado en modo SQL-only en DEV, por lo que no aparece como extensión instalada mediante `pg_available_extensions`.

La evidencia válida para esta fase no es `CREATE EXTENSION pgmq`, sino la existencia del schema `pgmq`, sus funciones principales y las colas oficiales creadas dentro de PGMQ.

## Criterios de cierre DB-03 DEV

| Criterio                                          | Estado   |
| ------------------------------------------------- | -------- |
| PGMQ SQL-only instalado en DEV                    | Cumplido |
| Instalación documentada como DB-03A               | Cumplido |
| Migración DB-03 ejecutada con `ON_ERROR_STOP=1`   | Cumplido |
| Schema `pgmq` verificado                          | Cumplido |
| Función `pgmq.create(queue_name text)` verificada | Cumplido |
| Cola `sifen_jobs` creada                          | Cumplido |
| Cola `sifen_dlq` creada                           | Cumplido |
| Tabla `pgmq.q_sifen_jobs` verificada              | Cumplido |
| Tabla `pgmq.q_sifen_dlq` verificada               | Cumplido |
| `pgmq.list_queues()` lista ambas colas oficiales  | Cumplido |
| No existen colas oficiales en `public`            | Cumplido |
| Verificación SQL ejecutada                        | Cumplido |
| Evidencia documentada                             | Cumplido |
| Sin secretos versionados                          | Cumplido |

## Estado de cierre DB-03 DEV

```text
Aprobado.
```

---

## DB-04 — Creación de índices técnicos y de consulta

**Fecha de ejecución:** 02/06/2026
**Entorno:** DEV
**Base de datos:** `sifen-async-bridge`
**Fase:** DB-04
**Estado:** Aprobado
**Commit base:** `912a279 feat(db-fase-03): habilitar pgmq y colas oficiales`

### Objetivo de la fase

Implementar los índices técnicos y de consulta aprobados para la Fase DB-04 sobre las tablas del dominio `sifen`:

* `sifen.facturas`
* `sifen.factura_eventos`

La fase se limitó exclusivamente a la creación y verificación de índices, sin modificar tablas, columnas, constraints, datos, funciones, colas PGMQ ni lógica funcional.

### Archivo de migración ejecutado

```text
database/migrations/004_create_indexes.sql
```

### Comando ejecutado

```powershell
& "C:\Program Files\PostgreSQL\18\bin\psql.exe" `
  -h localhost `
  -p 5432 `
  -U postgres `
  -d "sifen-async-bridge" `
  -v ON_ERROR_STOP=1 `
  -f "database/migrations/004_create_indexes.sql"
```

### Resultado de migración

La migración fue ejecutada correctamente en DEV.

Resultado resumido:

```text
CREATE INDEX
CREATE INDEX
CREATE INDEX
CREATE INDEX
CREATE INDEX
CREATE INDEX
CREATE INDEX
```

### Índices creados

Sobre `sifen.facturas`:

* `idx_facturas_estado_created_at`
* `idx_facturas_fecha_emision`
* `idx_facturas_numero_factura`

Sobre `sifen.factura_eventos`:

* `idx_factura_eventos_id_factura_created_at`
* `idx_factura_eventos_trace_id_not_null`
* `idx_factura_eventos_proceso_origen_created_at`
* `idx_factura_eventos_estado_nuevo_created_at`

### Archivo de verificación ejecutado

```text
database/verification/004_verify_indexes.sql
```

### Comando de verificación ejecutado

```powershell
& "C:\Program Files\PostgreSQL\18\bin\psql.exe" `
  -h localhost `
  -p 5432 `
  -U postgres `
  -d "sifen-async-bridge" `
  -v ON_ERROR_STOP=1 `
  -f "database/verification/004_verify_indexes.sql"
```

### Resultado de verificación

La verificación fue ejecutada correctamente en DEV.

Resultado resumido:

```text
Todos los índices esperados aparecen en estado OK.
indices_encontrados = 7
indices_esperados = 7
No existen índices DB-04 fuera del schema sifen.
Los bloques DO de validación finalizaron sin excepción.
```

### Hallazgos

No se identificaron hallazgos técnicos negativos durante la ejecución en DEV.

No se crearon índices sobre objetos internos de `pgmq`.

No se crearon objetos en `public`.

No se modificaron tablas, columnas, constraints ni datos.

### Criterios de cierre DEV

| Criterio                                     | Estado   |
| -------------------------------------------- | -------- |
| Script `004_create_indexes.sql` creado       | Cumplido |
| Migración ejecutada con `ON_ERROR_STOP=1`    | Cumplido |
| Siete índices creados en schema `sifen`      | Cumplido |
| Script `004_verify_indexes.sql` creado       | Cumplido |
| Verificación ejecutada con `ON_ERROR_STOP=1` | Cumplido |
| Conteo de índices encontrados igual a 7      | Cumplido |
| No existen índices DB-04 fuera de `sifen`    | Cumplido |
| No se tocaron objetos internos de `pgmq`     | Cumplido |
| No se crearon objetos en `public`            | Cumplido |
| No se modificaron estructuras ni datos       | Cumplido |

### Estado final DEV

La Fase DB-04 queda aprobada en entorno DEV.

---

## Fase DB-05 — Verificación transaccional `insert + evento + enqueue`

**Fecha de ejecución:** 02/06/2026
**Ambiente:** TEST
**Base de datos:** `sifen-async-bridge-test`
**Estado:** Aprobado

### Objetivo

Validar que la recepción inicial de una factura puede ejecutarse como una operación atómica compuesta por:

1. inserción de factura en `sifen.facturas`;
2. registro de evento inicial en `sifen.factura_eventos`;
3. encolado de job en la cola oficial `sifen_jobs` mediante `pgmq.send`.

La fase DB-05 no creó ni modificó tablas, columnas, constraints, índices, funciones, triggers, schemas, colas ni lógica permanente de base de datos.

### Archivo de verificación ejecutado

```text
database/verification/005_verify_transactional_enqueue.sql
```

### Comando ejecutado

```powershell
& "C:\Program Files\PostgreSQL\18\bin\psql.exe" `
  -h localhost `
  -p 5432 `
  -U postgres `
  -d "sifen-async-bridge-test" `
  -v ON_ERROR_STOP=1 `
  -f "database/verification/005_verify_transactional_enqueue.sql"
```

### Resultado de operación transaccional exitosa

La operación `insert factura + evento inicial + enqueue` fue ejecutada correctamente dentro de una transacción.

Evidencia obtenida:

| Campo               | Valor                                  |
| ------------------- | -------------------------------------- |
| `id_factura`        | `1`                                    |
| `numero_factura`    | `DB05-111111104`                       |
| `estado`            | `Recibida`                             |
| `id_factura_evento` | `1`                                    |
| `estado_nuevo`      | `Recibida`                             |
| `proceso_origen`    | `api_recepcion`                        |
| `trace_id`          | `00000000-0000-5000-8000-000000000005` |
| `msg_id`            | `1`                                    |

### Payload encolado en `sifen_jobs`

```json
{
  "attempt": 0,
  "traceId": "00000000-0000-5000-8000-000000000005",
  "createdAt": "2026-06-02T17:11:11Z",
  "facturaId": 1
}
```

El payload quedó visible mediante lectura diagnóstica sobre `pgmq.q_sifen_jobs`, sin consumir, archivar, borrar ni modificar mensajes de PGMQ.

### Puerta de validación

La puerta de validación con `RAISE EXCEPTION` finalizó correctamente.

Resultado:

```text
DO
```

No se detectó ausencia de factura, evento inicial ni job encolado.

### Prueba controlada de rollback

La prueba de rollback controlado fue ejecutada mediante fallo simulado con el `trace_id`:

```text
00000000-0000-5000-8000-000000000105
```

Resultado:

```text
NOTICE: DB-05 OK: rollback controlado validado; no quedaron residuos para trace_id=00000000-0000-5000-8000-000000000105
```

### Verificación final de residuos del rollback

| Verificación                   | Total |
| ------------------------------ | ----: |
| `facturas_rollback_residuales` |   `0` |
| `eventos_rollback_residuales`  |   `0` |
| `jobs_rollback_residuales`     |   `0` |

### Hallazgos

No se identificaron errores en TEST.

La validación confirma que:

* la factura simulada fue insertada correctamente;
* el evento inicial fue registrado correctamente;
* el job inicial fue encolado correctamente en `sifen_jobs`;
* el payload contiene `facturaId`, `traceId`, `attempt` y `createdAt`;
* el evento y el job quedaron vinculados por `facturaId` y `traceId`;
* el rollback controlado no dejó residuos;
* no se crearon objetos en `public`;
* no se modificaron estructuras del contrato físico;
* no se modificaron objetos internos de PGMQ.

### Criterios de cierre TEST

| Criterio                                                                      | Estado   |
| ----------------------------------------------------------------------------- | -------- |
| Script `005_verify_transactional_enqueue.sql` ejecutado con `ON_ERROR_STOP=1` | Cumplido |
| Factura simulada insertada en `sifen.facturas`                                | Cumplido |
| Evento inicial registrado en `sifen.factura_eventos`                          | Cumplido |
| Job inicial encolado en `sifen_jobs`                                          | Cumplido |
| Payload validado en `pgmq.q_sifen_jobs`                                       | Cumplido |
| Puerta `RAISE EXCEPTION` sin errores                                          | Cumplido |
| Rollback controlado ejecutado                                                 | Cumplido |
| Rollback sin residuos de factura                                              | Cumplido |
| Rollback sin residuos de evento                                               | Cumplido |
| Rollback sin residuos de job                                                  | Cumplido |
| Sin migración estructural DB-05                                               | Cumplido |
| Sin modificación de objetos PGMQ                                              | Cumplido |

### Estado final TEST

**TEST aprobado para DB-05.**

---

---

## DB-06 - Evidencia final y cierre del contrato PostgreSQL

**Fecha de verificacion:** 02/06/2026
**Base de datos:** `sifen-async-bridge-test`
**Script ejecutado:** `database/verification/006_verify_final_contract.sql`
**Estado:** **APROBADO**
**Commit base DB-05:** `4738ee8 test(db-fase-05): validar encolado transaccional`

### Resultado de la verificacion

La verificacion final del contrato PostgreSQL fue ejecutada correctamente en el ambiente TEST utilizando `ON_ERROR_STOP=1`.

Se validaron correctamente los siguientes elementos:

- existencia de los schemas `sifen` y `pgmq`;
- existencia de las tablas `sifen.facturas` y `sifen.factura_eventos`;
- existencia de las constraints principales del contrato;
- existencia de los indices tecnicos y de consulta definidos en DB-04;
- existencia de las colas oficiales `sifen_jobs` y `sifen_dlq`;
- listado correcto de las colas mediante `pgmq.list_queues()`;
- ausencia de objetos propios del contrato en el schema `public`;
- ejecucion correcta de la puerta final de validacion.

### Evidencia final observada

El script finalizo con el siguiente resultado:

```text
NOTICE:  DB-06 OK: contrato PostgreSQL final validado correctamente.
DO
```

### Observacion tecnica

Durante la captura de salida con PowerShell y `Tee-Object`, el mensaje `NOTICE` fue mostrado como `RemoteException`. Este comportamiento no representa un error SQL, ya que el script no emitio `ERROR`, no activo ningun `RAISE EXCEPTION` y termino correctamente con `DO`.

### Dictamen TEST

El contrato PostgreSQL final queda **APROBADO en TEST** para consumo posterior desde el backend Rust con SQLx.

Referencia documental de cierre:

```text
database/status/DB_CONTRACT_CLOSURE.md
```
