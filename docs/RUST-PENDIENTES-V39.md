# Lista de tareas v39

- [x] 0: guardar la línea base de Git, disco y Defender.
- [x] 1: actualizar y probar la lista histórica con Defender real y el ID sintético.
- [ ] 2: validar la base.
  - [x] Formato, Clippy y unitarias de los 15 crates en las dos variantes.
  - [x] Finder grande (20 000).
  - [x] Núcleo de escritorio: ciclos, reentradas, Isla, Centro, TaskbarCreated,
    ModoJuego, CristalPaneles, Win por mensaje y planes en seco.
  - [ ] Lupa, teclado marcado, Lanzador, soak y reposo.
  - A/B y halo contra v28: comparador ejecutable no localizado.
- [x] 3: integrar v36 y v37.
  - [x] v36: pruebas dirigidas y commit `230bb45`.
  - [x] v37: VERSIONINFO, consola, planes en seco y commit `5fe5934`.
- [x] 4: auditar fondo y bloqueo; [rutas y conclusión](RUST-FONDO-BLOQUEO-V39.md).
- [ ] Regresión combinada.
  - [x] Formato, Clippy, unitarias en ambas variantes y Finder 20 000.
  - [x] Escritorio: incluidos CristalPaneles, 60 ciclos y 15 × 300
    reentradas después de corregir el arnés (`71eea6d`).
  - [ ] Lupa, teclado marcado, Lanzador, soak y reposo.
- [ ] 5: preparar candidato local.
- [ ] 6: registrar resultados y pendientes.
