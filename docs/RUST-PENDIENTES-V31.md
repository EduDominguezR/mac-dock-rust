# Registro de trabajo v31

Interpretación: corregir primero la cadencia y comprobar el efecto de
cada cambio por separado. v28 permanece publicada hasta que se
acrediten todas las condiciones de publicación.

| Fase | Estado |
|---|---|
| 0. Guardias | `master` en `21bfbc2`; coinciden 39 C# con el juez y los 12 archivos publicados con el inventario v30. Defender activo, 10 IDs observados de 14 admitidos, 0 nuevos. Disco inicial: 34 887 467 008 B libres al cotejo. |
| 1. Cadencia Vivo | 249 pruebas de aplicación superadas, 1 ignorada. Primer par de 186 s con `07934c0`: 2,507 → 1,444 capturas/s, mínimo por tramo de un minuto en v31 de 1,350/s. CPU de MacDock: 0,354922 → 0,365849 %. Solo diagnóstico: el arranque heredado usaba `--primer-plano`. |
| 2. Coste por captura | Sin variante de producto: reutilización sin ahorro en 300 capturas; la reducción en origen cambia píxeles. CAPTUREBLT no cambió píxeles en el fondo opaco; parpadeo y ventanas en capa NO VERIFICADA. [Banco](RUST-PRUEBAS-FINAL.md#captura-gdi-en-el-arnés). |
| 3. Mezclador Vivo | 10/10 aperturas con fotograma inicial en 51–54 ms y cierre normal confirmado, con fondo propio y cupo de captura disponible. Audio de sesión real y la matriz de paneles del candidato: NO VERIFICADA. |
| 4. Baterías | Pasó una transición con periférico simulado en ventana propia. Comparación visible/oculto en reposo y hardware real: NO VERIFICADA. |
| 5. Halo, hooks y CoreMessaging | Halo y hash de Estático pasaron sus referencias unitarias; comparación directa con v28 pendiente. Tres procedimientos de hook, 300 reentradas cada uno, aprobados. Eventos históricos `28246–28248`, sin recurrencia en el cotejo inicial de v31; no hay pila atribuible. |
| 6. Regresión | 440 pruebas del arnés en 15 ejecutables sobre un árbol intermedio; 1 ignorada. Regresión completa del candidato exacto pendiente. |
| 7. Candidato | Compilado desde `d0489f5` con GNU. EXE `6824493CB77DB0D18A87E6FC165D596801AAA4978E84EABCA270D480E58C0D0A`; PE x64, versión y recursos comprobados. Sin marcas de arnés en ASCII ni UTF-16LE. Ambos ZIP extraídos y cotejados; falta aprobar sus puertas de ejecución. |
| 8. Publicación | v28 intacta; no procede respaldar ni sustituir el paquete todavía. |
| 9. Documentación | En curso. |
| 10. Cierre | Pendiente. |

Inventarios y lista de tareas: `%TEMP%\opencode\v31`.
