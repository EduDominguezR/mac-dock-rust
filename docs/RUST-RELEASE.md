# RUST-RELEASE — Distribución Rust (experimental hasta paridad)

Base: commit `8afd7a6` (franja directa) + menú contextual del Finder. Salida: **`dist-rust\`** y
**`Releases-rust\`** (nunca se mezclan con `dist\`/`Releases\` C#;
`build-rust.ps1` se actualiza en la Ola 0 para escribir ahí).

## Último paquete (menú contextual del Finder, en `dist-rust\`/`Releases-rust\`)

- `MacDock.exe` (1.323.520 B, opt `z`) SHA-256 `ABEC01BF74C61A0D88EDDE2B0E58F5B8EE16F40EE7A4A697210BE1954E631B7E`
- `MacDock-Portable.zip` SHA-256 `5CEFCB0D2AE6DF82F5949BFBAF67072E228B594AC2605976C698872D7233285B`
- Smoke Ola 0 superado dentro de `build-rust.ps1` (Defender limpio,
  ventana presente a los 10 s, `--exit` salida 0). El paquete anterior
  se conserva en `Releases-rust\anteriores\` (rollback).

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
