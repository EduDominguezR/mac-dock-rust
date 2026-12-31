MacDock Rust para Windows x64
============================

ESPAÑOL

Comprobado en Windows 11. Windows 10: no verificado.

v28, fondo fijo y perfil COMPLETO: 11,84 MiB de memoria privada y
0,040004 % de CPU. Vivo con fondo cambiante: 0,447464 % de CPU,
NO APROBADA frente al 0,1 %. Vivo limita la frecuencia de recaptura;
un fondo animado que cambie los píxeles capturados puede provocar
ese régimen. El portable completó 203 aperturas en 15 minutos de
uso mixto, sin eventos de aplicación.

Con un fondo animado, elige Esmerilado o Estático si quieres
reducir el uso de CPU. En el banco del candidato v32, con el mismo
fondo cambiante y tres ventanas por modo, la mediana fue 0,445 %
en Vivo, 0,028 % en Esmerilado y 0,016 % en Estático. Son resultados
de ese fondo de prueba. Véase docs/INFORME-CIERRE-V32.md.

En el código del candidato v36, las animaciones de ventana están
desactivadas por defecto. Se activan en Ajustes > Animaciones.
Las animaciones de ventana requieren activarlas en Ajustes de
MacDock y permitir «Efectos de animación» en Windows. La visibilidad
de v33 con ambos activados sigue sin verificar.

Portable: verifica MacDock-Portable.zip con SHA256SUMS.txt de la
misma entrega. Extrae el ZIP completo, comprueba MacDock.exe y
ábrelo. Cierra MacDock desde su menú antes de cambiar de versión.

Datos habituales: %LOCALAPPDATA%\MacDock. El portable también usa
esta carpeta. Para usar datos aparte, ejecuta MacDock.exe --datos
con una carpeta absoluta nueva como primer argumento.

Instalación y desinstalación: MacDock-Instalador.zip incluye
«Instalar MacDock.exe» y «Desinstalar MacDock.exe». Desde la consola,
añade --dry-run para leer sus planes sin aplicar cambios.
Sin --dry-run solicitan confirmación y pueden modificar archivos,
accesos y el registro del usuario. El inicio con Windows es opcional.
La instalación, actualización y desinstalación reales no se han
verificado. Usa el portable si no necesitas esos cambios.

Los ejecutables no están firmados. Si Defender o SmartScreen muestra
un aviso, detente. No restaures archivos, no añadas exclusiones ni
eludas el aviso. Registra SHA-256, hora y DetectionID si aparece.
Revisión de Microsoft: consulta docs/RUST-DEFENDER.md en el proyecto.

Si Inicio y el Lanzador se abren juntos, cierra MacDock y pon
LanzadorTeclaWin=0 en config.ini. Quick Look en el Explorador se
desactiva por separado con QuickLookExplorer=0.
El EXE entregado no usa los toques Win inyectados para abrir el
Lanzador. Win y Espacio físicos, segundo monitor, DPI físico,
hardware/radios, OneDrive a demanda, UNC/USB y juegos reales no
se han verificado. Consulta docs/RUST-PENDIENTES-V28.md.
En v23 se verificaron diez secuencias de apertura y cierre del
desbordamiento de la bandeja desde el Dock y diez desde la barra
superior. Consulta docs/RUST-BARRIDO-V22.md en el proyecto.

ENGLISH

Tested on Windows 11. Windows 10 is unverified.

v28, fixed backdrop with the COMPLETO profile: 11.84 MiB of private
memory and 0.040004% CPU. Live glass with a changing backdrop:
0.447464% CPU, NOT APPROVED against the 0.1% limit. Live glass caps
the capture rate; animated wallpaper that changes captured pixels
can cause that result. The portable build completed 203 panel
openings in 15 minutes of mixed use, with no application events.

With animated wallpaper, choose Frosted or Static to reduce CPU
use. In the v32 candidate benchmark, using the same changing
backdrop and three measurement windows per mode, median CPU was
0.445% for Live, 0.028% for Frosted, and 0.016% for Static. These
results are for that test backdrop. See docs/INFORME-CIERRE-V32.md.

Window animations are off by default in the v36 candidate code.
Turn them on in Settings > Animations.
Window animations require enabling them in MacDock Settings and
allowing Animation effects in Windows. Visibility in v33 with both
enabled is still unverified.

Portable: verify MacDock-Portable.zip against SHA256SUMS.txt from the
same release. Extract the whole ZIP, verify MacDock.exe and open it.
Exit MacDock from its menu before changing versions.

Default data: %LOCALAPPDATA%\MacDock. The portable build uses it too.
For separate data, run MacDock.exe --datos with a new absolute folder
as the first argument.

Setup and removal: MacDock-Instalador.zip includes
“Instalar MacDock.exe” and “Desinstalar MacDock.exe”. Add --dry-run
from a console to read their plans without applying changes.
Without --dry-run they ask for confirmation and can change per-user
files, shortcuts and registry entries. Starting with Windows is
optional. Real installation, updating and removal are unverified.
Use the portable build if you do not need these changes.

The executables are unsigned. If Defender or SmartScreen warns you,
stop. Do not restore files, add exclusions or bypass the warning.
Record the SHA-256, time and DetectionID if shown. For a Microsoft
review, see docs/RUST-DEFENDER.md in the project.

If Start and Launcher open together, exit MacDock and set
LanzadorTeclaWin=0 in config.ini. Disable Quick Look in Explorer
separately with QuickLookExplorer=0.
The released EXE does not use injected Win taps to open Launcher.
Physical Win and Space keys, a secondary monitor, physical DPI,
hardware/radios, OneDrive on-demand, UNC/USB and real games remain
unverified. See docs/RUST-PENDIENTES-V28.md.
In v23, ten tray overflow open-and-close sequences were verified
from the Dock and ten from MenuBar. See docs/RUST-BARRIDO-V22.md
in the project.
