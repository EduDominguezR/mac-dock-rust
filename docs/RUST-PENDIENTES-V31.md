# Registro de trabajo v31

Interpretación: corregir primero la cadencia y comprobar el efecto de
cada cambio por separado. v28 permanece publicada hasta que se
acrediten todas las condiciones de publicación.

| Fase | Estado |
|---|---|
| 0. Guardias | `master` en `21bfbc2`; coinciden 39 C# con el juez y los 12 archivos publicados con el inventario v30. Defender activo, 10 IDs observados de 14 admitidos, 0 nuevos. Disco inicial: 34 887 467 008 B libres al cotejo. |
| 1. Cadencia Vivo | Candidato exacto: mediana 1,401 capturas/s, peor ventana 1,354/s y peor tramo de un minuto 1,300/s. CPU cambiante **NO APROBADA**: 0,351685 %, mejora del 4,55 % frente a v28. |
| 2. Coste por captura | Sin variante de producto: reutilización sin ahorro en 300 capturas; la reducción en origen cambia píxeles. CAPTUREBLT no cambió píxeles en el fondo opaco; parpadeo y ventanas en capa NO VERIFICADA. [Banco](RUST-PRUEBAS-FINAL.md#captura-gdi-en-el-arnés). |
| 3. Mezclador Vivo | 10/10 aperturas con fotograma inicial en 51–54 ms con fondo propio. Con sesión real del tono propio y lectura limitada a su PID, 10/10 en 54–87 ms. Cierre normal confirmado en ambas series. CristalPaneles aprobado. |
| 4. Baterías | Reactivación con periférico simulado: 19 % sin carga y dato antiguo → 68 % cargando y dato fresco. En tres ventanas ocultas y tres visibles de al menos 180 s, mediana CPU 0,001053 → 0,060204 % (oculto → visible); sin temporizadores de widgets en oculto. Hardware real: NO VERIFICADA. |
| 5. Halo, hooks y CoreMessaging | Hashes de Estático iguales entre `816cb12` y `d0489f5`: `55eb3f27809f577e` y `2978ad7c2ba50919`. Ningún PArgb inválido ni blanco exterior en 18 renders por árbol. Tres procedimientos de hook, 300 reentradas cada uno, aprobados. CoreMessaging sigue sin pila atribuible. |
| 6. Regresión | En la fuente exacta `d0489f5`: formato, Clippy, 437 pruebas normales, 440 con arnés y Finder 20 000 (13,55 s). Regresión de escritorio y 899 s de portable aprobados; Lupa al 150 % pasó en la única repetición. Ver [matriz y límites](INFORME-CIERRE-V31.md#d-puertas). |
| 7. Candidato | Compilado desde `d0489f5` con GNU. EXE `6824493CB77DB0D18A87E6FC165D596801AAA4978E84EABCA270D480E58C0D0A`; PE x64, versión y recursos comprobados. Sin marcas de arnés en ASCII ni UTF-16LE. Ambos ZIP extraídos y cotejados; falta aprobar sus puertas de ejecución. |
| 8. Publicación | **RETENIDA**. La CPU cambiante excede el 0,1 % y no alcanza la mejora alternativa del 30 %. BASE y COMPLETO fijo aprueban. v28 sigue publicada. |
| 9. Documentación | [Informe final](INFORME-CIERRE-V31.md), notas y guías bilingües contrastadas. |
| 10. Cierre | 12 archivos publicados y 39 C# sin cambios; 0 nuevos IDs de Defender y 0 procesos de prueba. Candidato y evidencia conservados; se retiró el destino de compilación regenerable de v31. |

Inventarios y lista de tareas: `%TEMP%\opencode\v31`.
