# Backups locales — `sifen-async-bridge`

## Propósito

Esta carpeta documenta reglas mínimas para respaldos locales de la base de datos del proyecto.

En la Fase DB-00 no se generan respaldos porque aún no existen objetos del dominio.

## Reglas

- No versionar dumps con datos sensibles.
- No guardar contraseñas en comandos o archivos.
- No incluir certificados, llaves privadas ni secretos.
- Preferir respaldos locales fuera del repositorio Git.
- Documentar fecha, ambiente y finalidad del respaldo si se crea uno en el futuro.

## Comando de referencia futuro

Ejemplo orientativo para uso local, sin contraseña en el archivo:

```powershell
pg_dump -d "sifen-async-bridge" -F c -f "C:espaldos\sifen-async-bridge-dev.backup"
```

## Estado actual

```txt
Pendiente. No aplica en DB-00.
```
