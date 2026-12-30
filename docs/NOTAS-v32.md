# MacDock Rust v32

v32 restablece la espera de captura ordinaria de v28 y conserva
la prioridad de las solicitudes urgentes y el límite de cuatro
capturas por segundo. En cinco pares de mediciones con fondo
cambiante, la cadencia mediana pasó de 2,290 a 2,399 capturas/s.

En reposo fijo, v32 midió 7,42 MiB y 0 % de CPU en BASE, y
11,78 MiB y 0,054728 % en COMPLETO. Vivo con fondo cambiante
superó el 0,1 % de CPU. Para un fondo animado, considera
Esmerilado o Estático.

Consulta el [informe v32](INFORME-CIERRE-V32.md) para las
mediciones, los hashes y el alcance de las pruebas.
