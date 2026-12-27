MacDock Rust para Windows x64
============================

ESPAÑOL

Comprobado en Windows 11. Windows 10: no verificado.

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
En v23 se verificaron diez secuencias de apertura y cierre del
desbordamiento de la bandeja desde el Dock y diez desde la barra
superior. Consulta docs/RUST-BARRIDO-V22.md en el proyecto.

ENGLISH

Tested on Windows 11. Windows 10 is unverified.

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
In v23, ten tray overflow open-and-close sequences were verified
from the Dock and ten from MenuBar. See docs/RUST-BARRIDO-V22.md
in the project.
