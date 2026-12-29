# Registro de trabajo v32

Lectura adoptada: atribuir el coste de Vivo antes de optimizar,
recuperar la cadencia de v28 con prioridad urgente y aplicar las
puertas de publicación al candidato exacto.

| Fase | Estado |
|---|---|
| 0. Guardias | `39584cf`; 34 276 712 448 B libres; 39 C# coinciden con el juez y 12 archivos publicados con el inventario anterior. Defender activo, firmas `1.469.10.0`, 10 IDs observados de 14 admitidos. |
| 1. CPU | Segunda ventana válida (185,698 s): el segundo hilo era `macdock-glass` (2 109,375 ms); Dock 3 937,500 ms. Pintar widgets fue la mayor categoría instrumentada de la interfaz (26,19 % de ciclos); afinidad, 0,98 %. Sonda aislada: 16,425 ms de pared media; pintar Dock: p50/p95 6,09/7,61 ms. |
| 2. Optimización | `66f6d96` recupera 250 ms globales tras capturar y 1 000 ms por superficie. La regresión falló con 800 ms globales; después pasaron 18 pruebas dirigidas. Banco de lienzo: nueve fotogramas idénticos, sin ganancia demostrada en CPU de Vivo. |
| 3. Modos con fondo cambiante | 3 ventanas intercaladas por modo. CPU Vivo 0,445391 % (**NO APROBADA** ante 0,1 %), Esmerilado 0,028418 %, Estático 0,015787 %. |
| 4. Candidato | GNU desde `66f6d96`, SHA-256 `C9358A7D…B2CEF4`; estructura, marcadores, hashes y escaneos estáticos aprobados. |
| 5. Regresión | Seis fases con salida 0. A/B exacto, 437/440 unitarias y 22 puertas de escritorio. Baterías: tres ventanas por estado y lectura fresca al reaparecer. Mezclador: 10/10 ciclos con sesión propia. |
| 6. Integridad | Al cierre de la campaña: 39 C# y 12 archivos publicados cotejados, cero IDs nuevos de Defender y ningún MacDock de prueba. |
| 7. Publicación | v32 publicada localmente en `dist-rust` y `Releases-rust`. Respaldo verificado en `RUST-prev-v28`; portable final extraído con humo aprobado. |
| 8–9. Documentación e informe | Guías ES/EN cotejadas; [informe A–K](INFORME-CIERRE-V32.md) con mediciones, hashes y comprobaciones no verificadas. |

Inventarios y TaskList: `%TEMP%\opencode\v32`.
