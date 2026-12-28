# MacDock Rust v31

**Sin publicar.** v28 sigue siendo la entrega de `dist-rust` y
`Releases-rust`. Las puertas de esta ronda se registran en
[RUST-PENDIENTES-V31](RUST-PENDIENTES-V31.md).

Con fondo cambiante, el EXE de evaluación midió 0,351685 % de CPU
frente a 0,368432 % en v28. La mejora del 4,55 % no cumple la
puerta de publicación. COMPLETO fijo: 11,28 MiB privados y
0,032646 % de CPU.

- Vivo da prioridad a las solicitudes de primera captura y a los
  cambios notificados. Conserva un límite global de cuatro inicios
  de captura por segundo.
- El mezclador por aplicación inicia la toma cuando su ventana ya
  está visible. Baterías prepara el primer fotograma al reaparecer
  con la última lectura del hub que conserva el Dock.
- El paquete de evaluación debe cotejarse
  con sus propios `HEAD.txt` y `SHA256SUMS.txt`. Los resultados de
  reposo y uso mixto de v28 no se atribuyen a v31.
