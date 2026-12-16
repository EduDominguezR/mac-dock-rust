# RUST-RELEASE — Distribución Rust (experimental hasta paridad)

Base: commit `9f8b134` (Etiquetas del Finder) + AppNap. Salida: **`dist-rust\`** y
**`Releases-rust\`** (nunca se mezclan con `dist\`/`Releases\` C#;
`build-rust.ps1` se actualiza en la Ola 0 para escribir ahí).

## Último paquete (AppNap, en `dist-rust\`/`Releases-rust\`)

- `MacDock.exe` (1.342.464 B, opt `z`) SHA-256 `C721A93BD16418FB65D4DD50821EE7A1BEFFD576B98E276E4956E1CCA626B537`
- `MacDock-Portable.zip` SHA-256 `86D62F7A7A591F4A45840D967249F5A28023CCA3535B166ACD5FC9F211328635`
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
