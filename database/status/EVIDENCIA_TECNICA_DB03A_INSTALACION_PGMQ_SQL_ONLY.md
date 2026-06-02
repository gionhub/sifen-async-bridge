# Evidencia técnica — Instalación de PGMQ para DB-03A

**Proyecto:** `sifen-async-bridge`  
**Componente:** Base de datos PostgreSQL  
**Fase relacionada:** DB-03 — Habilitación de `pgmq` y colas oficiales  
**Subpaso técnico documentado:** DB-03A — Instalación y validación de PGMQ  
**Motor local:** PostgreSQL 18.3  
**Base DEV:** `sifen-async-bridge`  
**Fecha de documentación:** 02/06/2026  

---

## 1. Propósito del documento

Este documento registra por qué fue necesario instalar PGMQ antes de continuar con la Fase DB-03 del proyecto `sifen-async-bridge`, qué validaciones se realizaron, qué alternativas se analizaron y cuál fue el modo de instalación aplicado en el entorno local DEV.

La finalidad es dejar evidencia clara para no perder el contexto técnico antes de continuar con los archivos oficiales de DB-03:

- `database/migrations/003_enable_pgmq_and_queues.sql`
- `database/verification/003_verify_pgmq_queues.sql`

---

## 2. Contexto inicial

El contrato de base de datos del proyecto define que la Fase DB-03 debe habilitar PGMQ y crear las colas oficiales:

| Cola | Propósito |
|---|---|
| `sifen_jobs` | Cola principal de trabajos asincrónicos del integrador SIFEN. |
| `sifen_dlq` | Cola de mensajes fallidos o no procesables después de los reintentos definidos. |

El script inicialmente esperado para DB-03 era:

```text
 database/migrations/003_enable_pgmq_and_queues.sql
```

La primera propuesta asumía que PGMQ estaría disponible como extensión PostgreSQL y que podría habilitarse con:

```sql
CREATE EXTENSION IF NOT EXISTS pgmq;
```

Sin embargo, antes de ejecutar DB-03 se realizó una validación previa de disponibilidad de la extensión.

---

## 3. Validación inicial de disponibilidad de PGMQ

Se ejecutó la siguiente consulta contra la base DEV:

```sql
SELECT name, default_version, installed_version
FROM pg_available_extensions
WHERE name = 'pgmq';
```

Resultado obtenido:

```text
 name | default_version | installed_version
------+-----------------+-------------------
(0 rows)
```

Luego se ejecutó una segunda validación más amplia:

```sql
SELECT name, default_version, installed_version
FROM pg_available_extensions
WHERE name ILIKE '%pgmq%';
```

Resultado obtenido:

```text
 name | default_version | installed_version
------+-----------------+-------------------
(0 rows)
```

### Interpretación

La extensión `pgmq` no estaba disponible en la instalación local de PostgreSQL 18.3.

Esto no significaba que PostgreSQL estuviera mal instalado. Significaba que PGMQ no había sido instalado como paquete/extensión adicional en el servidor local.

Por esta razón, no era correcto ejecutar todavía la migración DB-03 original, porque habría fallado con un error similar a:

```text
ERROR: extension "pgmq" is not available
```

---

## 4. Decisión metodológica

Se decidió no cerrar DB-03 ni avanzar a TEST mientras la dependencia PGMQ no estuviera instalada o validada.

Se abrió un subpaso técnico previo:

```text
DB-03A — Instalación y validación de PGMQ
```

Este subpaso no sustituye a DB-03. Su objetivo es preparar el entorno local DEV/TEST para que DB-03 pueda ejecutarse correctamente.

---

## 5. Validación de herramientas locales

Se revisaron las herramientas disponibles en el entorno Windows local.

### PostgreSQL

```powershell
& "C:\Program Files\PostgreSQL\18\bin\pg_config.exe" --version
& "C:\Program Files\PostgreSQL\18\bin\pg_config.exe" --sharedir
& "C:\Program Files\PostgreSQL\18\bin\pg_config.exe" --pkglibdir
```

Resultado relevante:

```text
PostgreSQL 18.3
C:/PROGRA~1/POSTGR~1/18/share
C:/PROGRA~1/POSTGR~1/18/lib
```

### Git

```powershell
git --version
```

Resultado:

```text
git version 2.54.0.windows.1
```

### Rust y Cargo

Inicialmente `cargo` y `rustc` no aparecían en el `PATH` de PowerShell. Luego se verificó su existencia en la ruta de usuario:

```powershell
& "$env:USERPROFILE\.cargo\bin\cargo.exe" --version
& "$env:USERPROFILE\.cargo\bin\rustc.exe" --version
& "$env:USERPROFILE\.cargo\bin\rustup.exe" --version
```

Resultado:

```text
cargo 1.95.0
rustc 1.95.0
rustup 1.29.0
```

### Visual Studio Build Tools

Se confirmó que Visual Studio Build Tools estaba instalado:

```text
C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools
```

También se confirmó la disponibilidad del compilador MSVC x64:

```text
C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.44.35207\bin\Hostx64\x64\cl.exe
```

### cargo-pgrx

Se instaló/verificó `cargo-pgrx`:

```powershell
cargo pgrx --version
```

Resultado:

```text
cargo-pgrx 0.18.1
```

También se inicializó `pgrx` contra PostgreSQL 18:

```powershell
cargo pgrx init --pg18 "C:\Program Files\PostgreSQL\18\bin\pg_config.exe"
```

Resultado relevante:

```text
Creating PGRX_HOME at `C:\Users\Administrador\.pgrx`
Validating C:\Program Files\PostgreSQL\18\bin\pg_config.exe
Initializing data directory at C:\Users\Administrador\.pgrx\data-18
```

### Conclusión de herramientas

Aunque Rust, MSVC y cargo-pgrx estaban disponibles, posteriormente se determinó que la carpeta `pgmq-extension` descargada no contenía un `Cargo.toml`, por lo cual no correspondía instalarla con `cargo pgrx install --release`.

---

## 6. Descarga del código fuente externo de PGMQ

Para no ensuciar el repositorio del proyecto `sifen-async-bridge`, se decidió descargar PGMQ fuera del repositorio principal, en una carpeta de dependencias externas:

```powershell
cd C:\Proyectos\externos
git clone https://github.com/pgmq/pgmq.git
cd pgmq\pgmq-extension
```

Ruta final utilizada:

```text
C:\Proyectos\externos\pgmq\pgmq-extension
```

Esto mantiene separada la responsabilidad:

| Ruta | Responsabilidad |
|---|---|
| `C:\Proyectos\sifen-async-bridge` | Proyecto principal del integrador SIFEN. |
| `C:\Proyectos\externos\pgmq` | Código fuente externo usado solo para instalar o validar PGMQ. |

---

## 7. Análisis de la carpeta `pgmq-extension`

Al listar el contenido de:

```text
C:\Proyectos\externos\pgmq\pgmq-extension
```

se observó que contenía:

```text
Makefile
META.json.in
pgmq.control
README.md
UPDATING.md
sql/
test/
client-tests/
```

No se observó `Cargo.toml` en esa carpeta.

Luego se buscó `Cargo.toml` en todo el repositorio descargado:

```powershell
Get-ChildItem C:\Proyectos\externos\pgmq -Recurse -Filter Cargo.toml | Select-Object FullName
```

Resultado:

```text
C:\Proyectos\externos\pgmq\pgmq-rs\Cargo.toml
```

### Interpretación

El `Cargo.toml` pertenece a `pgmq-rs`, no a `pgmq-extension`.

Por tanto, `pgmq-extension` no se debía tratar como un proyecto Rust/PGRX instalable directamente mediante:

```powershell
cargo pgrx install --release
```

---

## 8. Análisis del Makefile

Se verificó la disponibilidad de herramientas `make`:

```powershell
where.exe make
where.exe mingw32-make
where.exe nmake
```

Resultado:

```text
make          no encontrado
mingw32-make  no encontrado
nmake         encontrado
```

Se identificó `nmake.exe`, pero el `Makefile` de PGMQ usa sintaxis GNU/Unix:

```makefile
EXTENSION     = pgmq
EXTVERSION    = $(shell grep "^default_version" pgmq.control | sed -r "s/default_version[^']+'([^']+).*/\1/")
DATA          = $(wildcard sql/*--*.sql)
PG_CONFIG   ?= pg_config
PGXS := $(shell $(PG_CONFIG) --pgxs)
include $(PGXS)
```

También usa herramientas como:

- `grep`
- `sed`
- `awk`
- `cp`
- sintaxis `ifeq`
- `include $(PGXS)`

### Interpretación

`nmake` no era una herramienta adecuada para este `Makefile`.

Se descartó continuar con `nmake` para evitar errores de compilación/instalación no relacionados con el proyecto.

---

## 9. Análisis de `pgmq.control`

Se leyó el archivo:

```powershell
Get-Content .\pgmq.control
```

Contenido obtenido:

```text
comment = 'A lightweight message queue. Like AWS SQS and RSMQ but on Postgres.'
default_version = '1.11.2'
module_pathname = '$libdir/pgmq'
schema = 'pgmq'
relocatable = false
superuser = false
```

### Dato importante

La versión declarada en el control file es:

```text
PGMQ 1.11.2
```

Sin embargo, como no se instaló mediante `CREATE EXTENSION`, este valor se tomó como referencia del paquete fuente descargado, no como `installed_version` de una extensión PostgreSQL registrada.

---

## 10. Verificación de viabilidad SQL-only

Para confirmar si el archivo SQL principal dependía de una librería nativa, se ejecutó:

```powershell
Select-String -Path .\sql\pgmq.sql -Pattern "MODULE_PATHNAME|LANGUAGE C|module_pathname|\$libdir|pgmq\."
```

Resultado:

```text
Sin coincidencias.
```

### Interpretación

El archivo `sql\pgmq.sql` no tenía referencias directas a:

- `MODULE_PATHNAME`
- `LANGUAGE C`
- `$libdir`
- llamadas a una DLL nativa

Esto permitió concluir que era viable aplicar una instalación **SQL-only** en la base DEV.

---

## 11. Modo de instalación seleccionado

Se seleccionó el modo:

```text
PGMQ SQL-only
```

Este modo instala los objetos SQL directamente dentro de la base de datos, normalmente en el schema `pgmq`, sin registrar una extensión formal en `pg_available_extensions`.

### Diferencia con instalación formal como extensión

| Característica | Extensión formal | SQL-only |
|---|---:|---:|
| Usa `CREATE EXTENSION pgmq` | Sí | No |
| Aparece en `pg_available_extensions` | Sí | No necesariamente |
| Requiere archivos en `share/extension` | Sí | No |
| Requiere `make` o instalación de extensión | Normalmente sí | No |
| Instala objetos `pgmq.*` en la base | Sí | Sí |
| Adecuado para DEV/TEST local | Sí | Sí, especialmente cuando la extensión no está disponible |

---

## 12. Instalación SQL-only en DEV

La instalación SQL-only se realizó ejecutando el script externo de PGMQ contra la base DEV:

```powershell
& "C:\Program Files\PostgreSQL\18\bin\psql.exe" `
  -h localhost `
  -p 5432 `
  -U postgres `
  -d "sifen-async-bridge" `
  -f "C:\Proyectos\externos\pgmq\pgmq-extension\sql\pgmq.sql"
```

---

## 13. Evidencia posterior: schema `pgmq`

Se verificó la existencia del schema:

```sql
SELECT nspname
FROM pg_namespace
WHERE nspname = 'pgmq';
```

Resultado:

```text
 nspname
---------
 pgmq
(1 row)
```

### Interpretación

El schema `pgmq` fue creado correctamente en la base DEV.

---

## 14. Evidencia posterior: funciones PGMQ

Se verificaron las funciones instaladas dentro del schema `pgmq`:

```sql
SELECT p.proname,
       pg_get_function_arguments(p.oid) AS argumentos
FROM pg_proc p
JOIN pg_namespace n ON n.oid = p.pronamespace
WHERE n.nspname = 'pgmq'
ORDER BY p.proname, argumentos;
```

Resultado resumido:

```text
(76 rows)
```

Entre las funciones relevantes detectadas se encuentran:

| Función | Propósito general |
|---|---|
| `pgmq.create(queue_name text)` | Crear una cola PGMQ. |
| `pgmq.send(...)` | Enviar mensajes a una cola. |
| `pgmq.read(...)` | Leer mensajes con visibility timeout. |
| `pgmq.archive(...)` | Archivar mensajes procesados. |
| `pgmq.delete(...)` | Eliminar mensajes. |
| `pgmq.pop(...)` | Extraer mensajes. |
| `pgmq.metrics(...)` | Consultar métricas de una cola. |
| `pgmq.list_queues()` | Listar colas. |

### Interpretación

PGMQ quedó instalado y funcional en modo SQL-only en DEV, con las funciones necesarias para que DB-03 pueda crear las colas oficiales.

---

## 15. PGMQ instalado

El PGMQ utilizado corresponde al código fuente clonado desde el repositorio oficial:

```text
https://github.com/pgmq/pgmq.git
```

Ruta local:

```text
C:\Proyectos\externos\pgmq
```

Archivo SQL aplicado:

```text
C:\Proyectos\externos\pgmq\pgmq-extension\sql\pgmq.sql
```

Archivo de control analizado:

```text
C:\Proyectos\externos\pgmq\pgmq-extension\pgmq.control
```

Versión declarada en `pgmq.control`:

```text
1.11.2
```

Modo de instalación aplicado:

```text
SQL-only
```

Base donde fue instalado:

```text
sifen-async-bridge
```

Ambiente:

```text
DEV local
```

---

## 16. Implicación para la migración DB-03

Debido a que PGMQ fue instalado en modo SQL-only, la migración:

```text
database/migrations/003_enable_pgmq_and_queues.sql
```

no debe ejecutar:

```sql
CREATE EXTENSION IF NOT EXISTS pgmq;
```

En su lugar, debe validar previamente que exista:

- schema `pgmq`;
- función `pgmq.create(queue_name text)`.

Luego debe crear, si no existen, las colas oficiales:

```text
sifen_jobs
sifen_dlq
```

Las tablas internas esperadas después de crear las colas son:

```text
pgmq.q_sifen_jobs
pgmq.q_sifen_dlq
```

---

## 17. Estado actual

| Elemento | Estado |
|---|---|
| PostgreSQL 18.3 | Disponible |
| Base DEV `sifen-async-bridge` | Disponible |
| PGMQ en `pg_available_extensions` | No disponible |
| PGMQ SQL-only | Instalado en DEV |
| Schema `pgmq` | Verificado |
| Funciones `pgmq.*` | Verificadas, 76 funciones |
| Colas `sifen_jobs` y `sifen_dlq` | Pendientes de crear en DB-03 |
| DB-03 | Pendiente de ejecutar |
| TEST | Pendiente |

---

## 18. Recomendación de continuidad

Continuar con DB-03 siguiendo este orden:

1. Actualizar el archivo `database/migrations/003_enable_pgmq_and_queues.sql` para modo SQL-only.
2. Ejecutar la migración en DEV.
3. Crear `database/verification/003_verify_pgmq_queues.sql`.
4. Verificar en DEV:
   - schema `pgmq`;
   - función `pgmq.create(queue_name text)`;
   - tabla `pgmq.q_sifen_jobs`;
   - tabla `pgmq.q_sifen_dlq`;
   - funciones operativas principales.
5. Repetir instalación SQL-only en TEST.
6. Ejecutar DB-03 en TEST.
7. Verificar en TEST.
8. Actualizar `DEV.md`.
9. Actualizar `TEST.md`.
10. Actualizar `VERSION.md`.
11. Hacer commit de cierre DB-03.

---

## 19. Nota metodológica

Este documento debe entenderse como evidencia técnica de preparación de entorno, no como cierre de fase DB-03.

La fase DB-03 solo podrá cerrarse cuando se hayan creado y verificado las colas oficiales en DEV y TEST, y se hayan actualizado los documentos de estado y versión correspondientes.
