# RUST-RELEASE — Distribución Rust (experimental hasta paridad)

Base: commit `182debf` + barra de filtros y búsqueda avanzada del Finder. Salida: **`dist-rust\`** y
**`Releases-rust\`** (nunca se mezclan con `dist\`/`Releases\` C#;
`build-rust.ps1` se actualiza en la Ola 0 para escribir ahí).

## Último paquete (Finder: barra de filtros y búsqueda avanzada, en `dist-rust\`/`Releases-rust\`)

- `MacDock.exe` (1.432.576 B, opt `z`) SHA-256 `E9608C169D2B5B36A22E3C1027758CA4A42841170B9B4D47F1E4465A23C9A202`
- `MacDock-Portable.zip` SHA-256 `657FA03D2F977DBE8FEB7CC2D265C9CBF48BFC144CFF23F98C346F659C54C88F`
- Smoke Ola 0 superado dentro de `build-rust.ps1` (Defender limpio,
  ventana presente a los 10 s, `--exit` salida 0) y arnés
  `MACDOCK_TEST_FINDER_WINDOW=1` con `--datos` temporal salida 0
  (161 tests). El paquete anterior se conserva en
  `Releases-rust\anteriores\` (rollback).

## Checklist por release

- [ ] `cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace`
- [ ] `cargo build --release` + tamaño y SHA-256 registrados aquí
- [ ] Manifiesto PerMonitorV2 asInvoker + `dock.ico` incrustados (windres)
- [ ] `Start-MpScan` del exe temporal sin detecciones (si detecta: parar)
- [ ] Smoke test Ola 0: arranca con `--datos` temporal, ventana
      `MacDockWindow` presente a los 10 s, `--exit` → salida 0 sin restos
- [ ] `tools/medir.ps1` 3×60 s sobre la app completa (agregado)
- [ ] Puerta visual del Dock verde (reposo/lupa ≤1 %)
- [ ] Datos/config antiguos: mismo `config.ini`, sin migración
- [ ] Rollback: el paquete anterior queda en `Releases-rust\anteriores\`
      (pendiente de crear el mecanismo en `build-rust.ps1`)

## NO VERIFICADO

- Firma digital (sin certificado), MSVC x64 (sin link.exe), Windows 10,
  instalador/actualizador/desinstalador ejecutables (solo planes en seco).
