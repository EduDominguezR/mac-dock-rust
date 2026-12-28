# MacDock Rust v28

Entrega de Windows x64 basada en `816cb12`. SHA-256 de `MacDock.exe`:
`95DF35F17AB7548C4A4D3A9B32151D9BD5ECF4548BA7039070A75A2008ECB3B5`.

- Fondo fijo, perfil COMPLETO: **11,84 MiB de memoria privada y 0,040004 % de CPU**. Los límites son 13,5 MiB y 0,1 %.
- Cristal Vivo con fondo cambiante: **0,447464 % de CPU, NO APROBADA** frente al 0,1 %. v26 midió 0,482231 % con el mismo fondo de prueba. Vivo limita la frecuencia, pero un cambio de píxeles detectado provoca una recaptura. Un fondo animado que cambie los píxeles capturados puede provocar este régimen.
- El portable extraído pasó la prueba de uso mixto de 15 minutos, con 203 aperturas y ningún evento de aplicación.
- El arnés de la misma fuente abrió y cerró Quick Look desde un Explorer de prueba en 20 rondas. También pasaron los 300 toques Win marcados. Un toque Win reenviado como entrada inyectada no activa el Lanzador en el EXE entregado.
- Los dos ejecutables de `MacDock-Instalador.zip` muestran sus planes con `--dry-run`. Instalación, actualización y desinstalación reales: no verificadas.

Win y Espacio físicos, Windows 10, monitor secundario, DPI físico,
hardware y radios, OneDrive a demanda, UNC/USB y juegos reales
siguen sin verificar.
