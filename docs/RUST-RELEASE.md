# RUST-RELEASE — Distribución Rust (experimental hasta paridad)

Base: commit `8325fdd` + alineación de geometría y barra superior del Finder. Salida: **`dist-rust\`** y
**`Releases-rust\`** (nunca se mezclan con `dist\`/`Releases\` C#;
`build-rust.ps1` se actualiza en la Ola 0 para escribir ahí).

## Último paquete (Finder: geometría y barra superior del juez, en `dist-rust\`/`Releases-rust\`)

- `MacDock.exe` (1.415.680 B, opt `z`) SHA-256 `5F5E53F0B8478A2FFD05E6D90E6967365E18DD96CE275AB12C9EBA2C792BA027`
- `MacDock-Portable.zip` SHA-256 `AC531A8EAB3B37950A1E386C621971A3676DDC5D772970AEF4489F28ABE50536`
- Smoke Ola 0 superado dentro de `build-rust.ps1` (Defender limpio,
  ventana presente a los 10 s, `--exit` salida 0) y arnés
  `MACDOCK_TEST_FINDER_WINDOW=1` con `--datos` temporal salida 0
  (160 tests). El paquete anterior se conserva en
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
