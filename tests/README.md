# Pruebas Backend-00

Esta carpeta contiene la estructura inicial de pruebas del backend Rust del proyecto `sifen-async-bridge`.

En Backend-00 solo se incluye una prueba smoke real que no depende de PostgreSQL, PGMQ, red, certificados ni servicios externos.

## Validaciones esperadas

```powershell
cargo check
cargo fmt --check
cargo clippy -- -D warnings
cargo test --all-targets
```
