# RUST-RELEASE — Distribución Rust (experimental hasta paridad)

Base: commit `eb912ed` + menú de barra lateral y favoritos del Finder. Salida: **`dist-rust\`** y
**`Releases-rust\`** (nunca se mezclan con `dist\`/`Releases\` C#;
`build-rust.ps1` se actualiza en la Ola 0 para escribir ahí).

## Último paquete (Finder: menú de barra lateral y favoritos, en `dist-rust\`/`Releases-rust\`)

- `MacDock.exe` (1.437.696 B, opt `z`) SHA-256 `845CEF599D963369DDAEA4B8031E07B9AA035FD9BEEAD9DFABFE8F19BCCC64AD`
- `MacDock-Portable.zip` SHA-256 `4500EBA6E18B82960E09598B7454072F231711B16B273D50D992AE00977D8A59`
- Smoke Ola 0 superado dentro de `build-rust.ps1` (Defender limpio,
  ventana presente a los 10 s, `--exit` salida 0) y arnés
  `MACDOCK_TEST_FINDER_WINDOW=1` con `--datos` temporal salida 0
  (162 tests). El paquete anterior se conserva en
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
