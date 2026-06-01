# Base de datos — `sifen-async-bridge`

## 1. Propósito

Esta carpeta contiene los archivos operativos mínimos para implementar, versionar, ejecutar y verificar la base de datos PostgreSQL del proyecto `sifen-async-bridge`.

La base de datos es el contrato físico que será consumido por el backend Rust usando SQLx. En esta fase DB-00 solo se prepara la estructura documental y el bootstrap inicial; todavía no se crean tablas propias del dominio.

## 2. Motor y dependencias

| Elemento | Valor |
|---|---|
| Motor objetivo | PostgreSQL |
| Extensión principal futura | `pgmq` |
| Backend consumidor | Rust · Axum · SQLx · Tokio |
| Schema oficial futuro | `sifen` |
| Base local principal | `sifen-async-bridge` |
| Base local de pruebas | `sifen-async-bridge-test` |

## 3. Estructura de carpetas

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
│   └── TEST.md
└── backups/
    └── README.md
```

## 4. Responsabilidad por carpeta

| Carpeta | Responsabilidad |
|---|---|
| `bootstrap/` | Crear las bases locales desde una conexión administrativa, normalmente contra la base `postgres`. |
| `migrations/` | Crear schema, tablas, constraints, extensión, colas e índices en fases posteriores. |
| `verification/` | Guardar scripts de validación SQL en fases posteriores. |
| `seeds/` | Guardar datos simulados opcionales, nunca necesarios para crear la estructura base. |
| `status/` | Registrar estado de ejecución por ambiente. |
| `backups/` | Documentar reglas de respaldo local sin incluir dumps ni datos sensibles por defecto. |

## 5. Reglas obligatorias

- No crear tablas propias del dominio en `public`.
- No mezclar `CREATE DATABASE` dentro de `database/migrations/`.
- No versionar credenciales, certificados, `DATABASE_URL` reales, tokens ni secretos.
- No usar Docker como requisito obligatorio.
- Usar nombres calificados por schema en consultas consumibles por SQLx cuando existan objetos del dominio, por ejemplo `sifen.facturas`.
- Mantener el schema oficial `sifen` para tablas propias en fases posteriores.
- Mantener las colas oficiales futuras `sifen_jobs` y `sifen_dlq`.
- Mantener evidencia SQL antes de cerrar cada fase.

## 6. Ejecución inicial del bootstrap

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

## 7. Estado de esta fase

La Fase DB-00 queda preparada a nivel documental y operativo. Su cierre final requiere ejecutar el bootstrap localmente y registrar la evidencia en:

- `database/status/DEV.md`
- `database/status/TEST.md`
