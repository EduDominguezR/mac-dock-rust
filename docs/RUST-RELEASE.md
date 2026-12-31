# RUST-RELEASE — Distribución Rust (experimental hasta paridad)

## v35: candidato de evaluación

`MacDock-v35.zip` está preparado localmente en `dist-rust/` y
`Releases-rust/`. Esas carpetas están ignoradas por Git; el ZIP
no forma parte del repositorio. Si se publica en GitHub, debe
adjuntarse como archivo de una **prepublicación** (*pre-release*),
no presentarse como versión estable.

Para la descripción de GitHub Releases, véanse las
[notas bilingües de v35](NOTAS-v35.md), que incluyen los SHA-256,
y el [informe de validación](INFORME-CIERRE-V35.md).

## Ronda v33

v32 permanece publicada. La [detección de Defender en el EXE
extraído del portable](RUST-DEFENDER.md#detección-en-el-portable-v32)
obliga a tratar sus artefactos publicados como señalados. La
campaña se detuvo antes de crear un candidato de entrega.
Consúltese el [informe v33](INFORME-CIERRE-V33.md).

## Ronda v32

v32 se publicó localmente en `dist-rust` y `Releases-rust`.
El EXE corresponde a `66f6d96`; ambas copias y ambos ZIP se
cotejaron por SHA-256. Ajustes, Lanzador y Spotlight pasaron
desde una extracción limpia con `--datos`. Respaldo de v28:
`%TEMP%\opencode\RUST-prev-v28`. Véase el
[informe de cierre](INFORME-CIERRE-V32.md).

## Ronda v31: compilación retenida

v28 sigue publicada. La identidad y las puertas del candidato v31 se
siguen en el [registro v31](RUST-PENDIENTES-V31.md). El candidato
`d0489f5` y sus ZIP se conservan en `%TEMP%\opencode\v31\candidato-v31`,
con [sus SHA-256](INFORME-CIERRE-V31.md#f-archivos-y-hashes).
La mediana de CPU cambiante, 0,351685 %, solo supuso una reducción
del 4,55 % frente a v28. Ese resultado impide sustituir la entrega.
El EXE intermedio
de cadencia `323208AD3D9C12F258A081722F07BAA843D99FADDB296255974834DDA50B2172`
solo se usó para diagnóstico y no se contempla como sustituto.

## Ronda v30: compilación retenida

**v28 sigue publicada**. El EXE de evaluación de `10951c9` quedó en
`%TEMP%\opencode\v30\candidato-v30`; [notas](NOTAS-v30.md) e
[informe](INFORME-CIERRE-V30.md). Aunque bajó la CPU de Vivo con
fondo cambiante, el tercer tramo dio 0,966 capturas/s, por debajo
del suelo de 1/s. Tampoco se acreditó la reacción inmediata.
No se sustituyeron los paquetes de v28 ni su manifiesto; no se
necesitó crear `RUST-prev-v28`.

| Archivo de evaluación | SHA-256 |
|---|---|
| `MacDock.exe` | `93493A2C917703DE5721FCFD931D606497303C4EEFECE9BD00E78119308BBADD` |
| `MacDock-Portable.zip` | `7DC536082E1851BAAFCAFE1D6B11DEBE464484FE68B81C5916C905A730D3BD5F` |
| `MacDock-Instalador.zip` | `2FA5478C8EE5237A052875FF35B55BC9183D9AAED908FEE742C8DDB9C5FE1E40` |

Los EXE extraídos y el LEEME coinciden con sus orígenes.
Comprobación estática por ruta, no ejecución del instalador ni
del desinstalador. En la fuente archivada, `main.rs` selecciona
mantenimiento por el nombre del ejecutable y `--dry-run` sale
antes de crear el contexto de mantenimiento. Pasaron las unidades
de `setup_plan`; el comportamiento de los ejecutables de
mantenimiento de esta compilación queda sin probar.

## Ronda v29: publicación de v28

Se publicó **v28** en `dist-rust` y `Releases-rust`. El EXE
de `816cb12` se conservó byte por byte. El conductor de prueba
cerró la puerta de Espacio con [20 aperturas y 20 cierres](RUST-PRUEBAS-FINAL.md#puertas-conservadas-y-cierre-de-espacio).
El reposo fijo COMPLETO pasó (11,84 MiB / 0,040004 %). Vivo con
fondo cambiante registró **0,447464 %, NO APROBADA** frente al
0,1 %; v26 registró 0,482231 % en la misma prueba.

| Archivo publicado | SHA-256 |
|---|---|
| `MacDock.exe` | `95DF35F17AB7548C4A4D3A9B32151D9BD5ECF4548BA7039070A75A2008ECB3B5` |
| `MacDock-Portable.zip` | `3000C0811C3118A5A6A9B89E927F8971C179C5EA1996EDB1AA6DA07C42D76999` |
| `MacDock-Instalador.zip` | `A4F91B48322C8AF328D086C8B7D12664CE0606278AA56312A55DCF01AE5643D1` |
| `LEEME.txt` | `419F6DD9848968AB08F73609A824649D8D67803E73A3DC0EE6F0E7ED7A168B61` |

Los ZIP publicados cambian de hash por el LEEME bilingüe.
Se comprobó que el resto de las entradas coincide byte por byte
con los ZIP del candidato conservado. Pasaron 12 cotejos de copia
y se verificaron los LEEME sueltos y embebidos. El instalador se
documenta como plan con `--dry-run`; el mantenimiento real sigue
sin verificar.

Respaldo previo de los 10 archivos sustituidos:
`%TEMP%\opencode\RUST-prev-v26\SHA256SUMS.txt`, SHA-256
`9959C675CF654846A71D5ED77310561C246976D7D8DDF7D2F20050CCE5B15B62`.
Las notas v26 se conservaron en sus rutas; `Releases-rust\anteriores`
queda intacto. [Notas de la entrega](NOTAS-v28.md).

El cotejo final confirmó los 39 C#, las 12 copias publicadas y
el respaldo de 10 archivos. Defender activo (`1.467.201.0`):
10 IDs observados de 14 admitidos, cero nuevos. No quedaron
procesos MacDock de prueba. El área de trabajo antes y después
de Espacio fue idéntica; ese conductor no creó icono de bandeja.
No se cambiaron volumen, brillo ni silencio. Véanse
[las cifras de disco](RUST-ALMACENAMIENTO.md#ronda-v29).

## Ronda v28: retención inicial del candidato

El candidato se compiló desde `git archive 816cb12`, sin
`test-harness` ni `herramientas-elevadas`. Se conserva en
`%TEMP%\opencode\v28\entrega-v28\candidato-v28`.

| Archivo | SHA-256 |
|---|---|
| `MacDock.exe` | `95DF35F17AB7548C4A4D3A9B32151D9BD5ECF4548BA7039070A75A2008ECB3B5` |
| `MacDock-Portable.zip` | `6D2A06C39DF186720D7CB1900169D783E743C44E864F1A2CD7FCA80ACE89E74A` |
| `MacDock-Instalador.zip` | `2D5A13B2C713E4F4E77CC5E97DDF0FC37FD0E4FAEE35C6DB90856EFA582EB0ED` |

Pasaron el cotejo de PE x64, VERSIONINFO, recursos, cadenas del arnés,
LEEME y SHA-256. Defender no detectó amenazas en las rutas escaneadas.
Pasaron el formato, Clippy con `-D warnings` y 433 pruebas por variante
(normal y con arnés, una ignorada en cada una).
El [comparativo del portable](RUST-PRUEBAS-FINAL.md#puertas-del-candidato-exacto-v28)
pasó en reposo fijo: **11,84 MiB y 0,040004 % de CPU**. La prueba
diagnóstica anterior de Vivo con fondo cambiante fue **NO APROBADA**
(0,447464 % frente a 0,1 %). La comprobación de Espacio en Explorer
quedó bloqueada por falta de foco: la ventana y la selección eran
propias, pero no se envió la tecla.

**No publicado.** La excepción de CPU no cubre la puerta pendiente
de Espacio. `dist-rust` y `Releases-rust` conservan v26 y no se
creó `RUST-prev-v26`.

### Cierre de v28

Se cotejaron por SHA-256 los 12 archivos publicados de v26,
los 39 C# y los paquetes retenidos de v27 y v28. No quedó ningún
proceso MacDock de prueba. Defender seguía activo (firmas
`1.467.201.0`): 10 IDs conocidos observados de 14 admitidos y
cero IDs nuevos. No se verificó visualmente el área de notificación
tras el cierre.

Disco C: 36 425 420 800 B libres al entrar; 34 395 381 760 B
tras las pruebas; 34 393 387 008 B en la lectura final, tras
120 s de espera (mínimo observado). Se conservaron candidatos,
evidencias, respaldos y caché. Registros:
`%TEMP%\opencode\v28\cierre-v28.json` y `disco-v28.csv`.

## v27: candidato retenido

El release de `ab6711a`, sin `test-harness` ni
`herramientas-elevadas`, quedó en
`%TEMP%\opencode\v27\entrega-v27\candidato-v27`.
Se verificaron PE x64 GUI, manifiesto `asInvoker`/`PerMonitorV2`,
icono, VERSIONINFO, ausencia de marcas del arnés, identidad de
los LEEME y los cuatro EXE del paquete por SHA-256 y escaneo estático.

| Archivo | SHA-256 |
|---|---|
| `MacDock.exe` | `31B872B76807159B6F47B8F693823A79CD014691C0FFD4B05A5486CF113BDD0E` |
| `MacDock-Portable.zip` | `A8ABB1674386FAD15D01DCBD7281FBA015C16FBB28AD05FFA33D205F4B15DCDF` |
| `MacDock-Instalador.zip` | `1EFD76F8067EBFA236DA64C67282EDCAD8E19AEAC93A187281B3CFDB924BD268` |

**No publicado.** COMPLETO superó el límite de 0,1 % de CPU.
Véase [la prueba del candidato](RUST-PRUEBAS-FINAL.md#puerta-del-candidato-retenido).
`dist-rust` y `Releases-rust` conservan v26.
Al cierre se cotejaron sus 12 archivos y los 39 C# por SHA-256.
No quedaron procesos MacDock de prueba ni nuevos IDs de Defender.
Espacio libre en C: 36 462 174 208 B tras 120 s de espera
(39 332 782 080 B al inicio). Se conservaron el candidato, la
caché, los respaldos y la evidencia. Registro:
`%TEMP%\opencode\v27\cierre-v27.json`.

## Ronda v27: v26 publicada

`dist-rust` y `Releases-rust` contienen la entrega v26 con el EXE
candidato v25 (`1ad7c4f`), SHA-256
`14D7E7FE88501F832D1254C74E8E9A40EFCC9AB0F86ADBA21624E32C5B222B10`.
Se cotejaron las doce copias (EXE, dos ZIP, LEEME, manifiesto y notas
por destino). Los cuatro EXE de prueba pasaron el escaneo estático.
El extraído del portable abrió el Dock, Ajustes y Lanzador y salió con
código 0. Los dos EXE de mantenimiento no se ejecutaron.

Respaldo de los diez archivos v23: `%TEMP%\opencode\RUST-prev-v23`.
SHA-256 de su `SHA256SUMS.txt`:
`53B01A6D96DEA1BE057E635340A29B47749FB1877952B0F2307B65D81DAA0F04`.
La autorización de publicación no cambia la puerta de CPU COMPLETO:
**NO APROBADA** (v23 0,723539 %; v26 0,672074 %; límite 0,1 %).
La [repetición intercalada posterior](RUST-PRUEBAS-FINAL.md#confirmación-intercalada-de-reposo)
sí pasó con el mismo EXE publicado: v26 COMPLETO tuvo una mediana
de 0,037895 % en tres ventanas válidas.

## Ronda v26: validación del candidato v25

La compilación de `git archive 1ad7c4f`, sin `test-harness` ni
`herramientas-elevadas`, reprodujo el SHA-256 del candidato v25:
`14D7E7FE88501F832D1254C74E8E9A40EFCC9AB0F86ADBA21624E32C5B222B10`.
El candidato se conserva en `%TEMP%\opencode\v25\candidato-v25`.
Los tres EXE extraídos coinciden con el suelto y las cuatro rutas
pasaron el escaneo estático. Los dos LEEME son idénticos a
`tools/README-usuario.txt`. **v23 sigue publicada**: v25 no superó
el límite de CPU en reposo COMPLETO (0,672074 % frente a 0,1 %).
La referencia v23 también excedió el límite en esta ronda
(0,723539 %). No se creó `RUST-prev-v23` ni se promovió ningún archivo.

`MacDock-Instalador.zip` contiene dos copias del mismo binario con
nombres de instalación y desinstalación. El nombre selecciona la
operación; `--dry-run` muestra el plan. Las operaciones reales
requieren confirmación y afectan a archivos, accesos y registro del
usuario. No se ejecutaron los dos binarios de mantenimiento.

## v23: publicada en la ronda v24

Se publicaron cinco archivos en cada destino (`dist-rust` y
`Releases-rust`), con cotejo SHA-256 tras cada copia. Sin archivos
bloqueados ni IDs nuevos de Defender. El manifiesto publicado es
`1EADD2FED0D58C3C74B3756B4DBB9B1818A7B600C92475F814B9E6326C3B51F4`;
incluye las notas ampliadas de v23. EXE y ZIP conservan los hashes
del candidato de abajo. El barrido pendiente no condicionó esta
publicación; la tecla Win física sigue sin verificar.
SHA-256 de `NOTAS-v23.md` en ambos destinos:
`6C27FE4AB987A749DD9C12379EA5641CBEBA9662F63491A4DD4CAE5297644C89`.

Respaldo previo en `%TEMP%\opencode\RUST-prev-v21`. SHA-256 del
manifiesto: `EACB8359E121D89FE378F4E3C2E78C0C8B906423981E4ADAE903A190784724B8`.
Cada fila se verificó en ambos directorios del respaldo (diez archivos):

| Archivo en `dist-rust` y `Releases-rust` | SHA-256 de v21 |
|---|---|
| `MacDock.exe` | `CEFC29FAC19C017E5EC64AA580DCADB4A9B3B90C448D48CA056E92418778C746` |
| `MacDock-Portable.zip` | `1209093FD3273023257DE00F7C16E4EF358AA9CE161364C7D9AE28A8A477EFFF` |
| `MacDock-Instalador.zip` | `0D07D3C407F347A7E09F26BC5A81C74CCF7551D3811D2EB0089C9356BABF39DC` |
| `NOTAS-v21.md` | `FCAC34BCB18ED62C9C6D92D80A4693AD3ED0A20DE1BF45BED55C6D3BBF2C133B` |
| `SHA256SUMS.txt` | `3C55543FC3CFC9640562FEA6857CDDA8A449B0F1C4CE6B65A0CB941352746D42` |

## v23: candidato original

Exportación `893191d`, `build-rust.ps1 -SoloCompilar`, GNU x64,
manifiesto `asInvoker`/`PerMonitorV2` y versión 3.7.0.0. El EXE
limpio coincide con el probado para el cierre del menú contextual.
Paquetes en `%TEMP%\opencode\v23\candidato-final`.

| Archivo | SHA-256 |
|---|---|
| `MacDock.exe` | `3D7A5C4CC3965D39B6B26B74F5F2D7530506E9325847D7C6C851315F89781381` |
| `MacDock-Portable.zip` | `16048EC211BB15EFCCAFAB4496EAC68854B2497B6CFE5C6B7600A08146A83FC3` |
| `MacDock-Instalador.zip` | `89BC5398A4D1F87B49A0DAC8657F4C685030C3F841A06D498421D2BD5E775C03` |
| `SHA256SUMS.txt` | `318E8E8275EF46FCFDC1C5F0BAF0CAEA1445CC17AC6E9CAC8740459FEBF3A2A1` |

Los tres EXE extraídos coinciden con el suelto. Se escanearon las
cuatro rutas; cadenas de arnés ausentes en ASCII y UTF-16LE.
`candidato-v23-verificado.json` registra el cotejo; `metadatos-pe-v23.txt`
enumera los recursos de icono, grupo, VERSIONINFO y manifiesto. El ZIP de
mantenimiento no se ejecutó. Al cierre de aquella ronda, v21 seguía
publicada y el candidato quedó retenido.

## v22: candidato retenido

Exportado con `git archive` desde `ee07bc4` y compilado con
`build-rust.ps1 -SoloCompilar`, Rust GNU 1.100.0. Está en
`%TEMP%\opencode\v22\candidato-final`, con notas, LEEME bilingüe y manifiesto.
No se reemplazó v21 ni se creó un respaldo de reemplazo.

| Archivo | SHA-256 |
|---|---|
| `MacDock.exe` | `8AFA6A967A4948FCEFDB1E3A09D6EB76E369F7D11DDF9D04F625B9CC3F29AD59` |
| `MacDock-Portable.zip` | `6C52DB00C851A13372A5508D13E31AD46FCC7FC759E088390C5450150BAF9EAC` |
| `MacDock-Instalador.zip` | `4D7E8B3293B44D395CF2216324D109212FB05EDA2578DE33298F9FE206CB64BC` |

EXE 2 106 368 B, PE32+ x64 GUI, `asInvoker`, `PerMonitorV2`,
versión de archivo 3.7.0.0. `objdump -x` confirma recursos de icono,
grupo de iconos, versión y manifiesto.
Sin marcas `MACDOCK_TEST_` o `PERF_TEST` en ASCII ni UTF-16LE.
El EXE portable y los dos de mantenimiento extraídos tienen el
mismo hash. Las rutas exactas se escanearon sin detecciones nuevas.
Los tres LEEME coinciden con `tools/README-usuario.txt` de `81e43fe`;
el cambio de texto en los ZIP conservó los bytes del EXE del soak.
SHA-256 de `SHA256SUMS.txt`:
`5286D5DE83E4BEF5F65CCDD4AF7AAC0DC2D4752433275624F16E34E3C57F27EF`.

La puerta Win física no se acreditó. Mantenimiento real no
verificado: el ZIP contiene dos ejecutables por usuario con
confirmación, y `--dry-run` permite consultar sus planes.

## v21: publicado el 26/12/2026

Se publican los bytes del candidato v20, fuente `5586c94`, sin nueva
compilación. La comparación de reposo v21 pasa; las demás puertas se
reutilizan de v20. Entrega en `dist-rust/` y `Releases-rust/`:

| Archivo | SHA-256 |
|---|---|
| `MacDock.exe` | `CEFC29FAC19C017E5EC64AA580DCADB4A9B3B90C448D48CA056E92418778C746` |
| `MacDock-Portable.zip` | `1209093FD3273023257DE00F7C16E4EF358AA9CE161364C7D9AE28A8A477EFFF` |
| `MacDock-Instalador.zip` | `0D07D3C407F347A7E09F26BC5A81C74CCF7551D3811D2EB0089C9356BABF39DC` |
| `NOTAS-v21.md` | `FCAC34BCB18ED62C9C6D92D80A4693AD3ED0A20DE1BF45BED55C6D3BBF2C133B` |
| `SHA256SUMS.txt` | `3C55543FC3CFC9640562FEA6857CDDA8A449B0F1C4CE6B65A0CB941352746D42` |

Diez copias cotejadas archivo a archivo, guardas Defender antes y
después de copiar. Respaldo verificado de los diez archivos publicados
v18 en `%TEMP%\opencode\RUST-prev-v18`, con manifiesto de origen.
Los ZIP conservan documentación interna v20; NOTAS-v21 identifica la
publicación. Notas antiguas conservadas como historia.

BASE: 9,51 MiB / 0,00214 %. COMPLETO: 12,91 MiB / 0,03634 %,
sin regresión frente a v18. Prueba independiente MenuBar pendiente;
Windows 10 y monitor secundario NO VERIFICADOS.
El «Instalador» ofrece planes en seco, no instalación real validada.
CoreMessaging sigue abierto. Más límites en NOTAS-v21.

Las secciones siguientes conservan el estado de sus rondas originales.

## v20: candidato retenido

`%TEMP%\opencode\v20\candidato-final`, árbol limpio exportado
`5586c94e8a651e970aefbe3b8075990b8cb277fa`; `rustc 1.100.0`,
GNU `x86_64-pc-windows-gnu`. Compilación `build-rust.ps1 -SoloCompilar`,
sin `test-harness` ni `herramientas-elevadas`.

| Archivo | SHA-256 |
|---|---|
| `MacDock.exe` | `CEFC29FAC19C017E5EC64AA580DCADB4A9B3B90C448D48CA056E92418778C746` |
| `MacDock-Portable.zip` | `1209093FD3273023257DE00F7C16E4EF358AA9CE161364C7D9AE28A8A477EFFF` |
| `MacDock-Instalador.zip` | `0D07D3C407F347A7E09F26BC5A81C74CCF7551D3811D2EB0089C9356BABF39DC` |
| `NOTAS-v20.md` | `5F24400B52940547D62DFA6BC121761C49DD4E3571C17CF969554EDE42D126E3` |

El EXE mide 2 102 272 B, es PE x64 GUI con icono de aplicación,
`asInvoker`, `PerMonitorV2` y `VERSIONINFO 3.7.0.0`; las marcas de
arnés están ausentes en ASCII y UTF-16LE. Coinciden los EXE extraídos
de ambos ZIP. Se escaneó cada ruta exacta. El portable extraído
completó 1 829,01 s y cerró con código 0. El ZIP de instalador
permite consultar los planes en seco; las operaciones reales de
instalación, actualización y desinstalación no se validaron.

**v18 sigue publicada.** La puerta de reposo quedó sin medición y la
repetición física desde MenuBar queda pendiente. No se sustituyó ni
respaldó para reemplazo ningún archivo publicado.

## v19: candidato sin publicar

El candidato de `f8c041d` está en
`%TEMP%\opencode\v19\revision-cierre\candidato-final`. Se compiló desde
`git archive` mediante `build-rust.ps1 -SoloCompilar`, sin `test-harness`
ni `herramientas-elevadas`.

| Archivo | SHA-256 |
|---|---|
| `MacDock.exe` | `83857081B48B78C4DAE5DBB3886E5A1A08524CC7B1248FBBB326116746C457D5` |
| `MacDock-Portable.zip` | `859EBC09C9E931BFD85B56503514479E62E7127028D8A4F540326F13A285A116` |
| `MacDock-Instalador.zip` | `BC910B269BE40FD6046324784F79D0ED917E8B64E8944F0FD3B73BC0FF3A3299` |

El directorio incluye `SHA256SUMS.txt` y `NOTAS-v19.md`. El EXE mide
2 082 304 B, es x64 GUI, contiene icono, `asInvoker`, `PerMonitorV2` y
versión 3.7.0.0. No contiene las marcas de prueba en ASCII ni UTF-16LE.
Se cotejaron los tres EXE extraídos por SHA-256 y se escanearon por ruta
exacta. El portable extraído completó 1 806,50 s y salió con código 0.

**Se conserva v18 publicada.** Quedaron pendientes el cierre de `^`
en escritorio real y la comparación de reposo BASE/COMPLETO. Al no
publicarse v19, no se creó un respaldo de reemplazo de v18.
Véase [Ronda v19](RUST-PRUEBAS-FINAL.md#ronda-v19).

## v9: entrega Rust

- El Dock escribe la columna de fondo con alfa premultiplicado. La
  prueba aislada eliminó los píxeles casi blancos del borde que se
  reproducían en Static, Frosted y Live.
- Cápsulas usa grises neutros en el fondo y en los tintes fijos.
  El color del fondo capturado sigue dependiendo del escritorio.
- GNU x64, 1 970 176 bytes, SHA-256
  `30DC8DBF54F58FCE9F12E49A345A9A9FFEB10A8D32E5E8A182076F41034E9388`.
  El ZIP portable tiene 998 306 bytes y SHA-256
  `FE710E67829F0DD7FA2BEE8D5B1917B41C4DFC12BFCAAF08E6BB8920A7D4E911`.
  No incluye un instalador Rust real.
- La cobertura, las limitaciones y los resultados medidos se
  registran en [RUST-PRUEBAS-FINAL.md](RUST-PRUEBAS-FINAL.md).
- Copias publicadas en `dist-rust` y `Releases-rust`; los archivos
  anteriores se respaldaron en `%TEMP%\opencode\RUST-prev`.
  El EXE extraído del ZIP completó 1810,27 s de prueba, con 99
  ciclos de Ajustes, Lanzador y Spotlight por ventana y salida 0.

## Candidato aislado v5 (21/12/2026)

Sustituye al candidato parcial anterior (`bf0042d`, SHA-256
`1ACC031099760FB45C6A5D25371FB0C3B5D34C7B7E402C7AA5B089DFE785908B`), que no
incluía las animaciones; no se publicó.

- Árbol exportado con `git archive`: `f6c4ccabc38a00ae62b410ffbf6f08896ccd3246`
  (código en `4807163`, documentación en `f6c4cca`).
- Ruta: `%TEMP%\opencode\candidato-20261221-190737-127\MacDock.exe`.
- SHA-256: `2EF12567C935EECEE43567F6564FD630BDFBCADC41C40ED6B524D9439770945A`.
- 1 956 352 B, GNU x64 (PE32+), compilación release sin `test-harness`,
  Rust 1.100.0 `x86_64-pc-windows-gnu`; recursos incrustados con `windres`.
- Manifiesto `MacDock` 3.7.0.0, `amd64`, `asInvoker`, `PerMonitorV2`,
  con `dock.ico`.
- Sin `MACDOCK_TEST_` ni `PERF_TEST` en ASCII o UTF-16LE.
- `Start-MpScan` sobre el archivo exacto: sin detecciones observadas.
  El candidato no se ejecutó y no está publicado.
- Limpieza: exportación fuente (39,3 MB) y target aislado (190,8 MB)
  eliminados; quedan 40 500 408 320 B (37,72 GiB) libres en C:.

**Incluye** las animaciones de `4807163` (motor de ventanas externas,
Cápsulas y Lanzador), aprobadas en arnés aislado. La paridad visual real,
los cajones reales y el coste en primer plano (CPU/Private/handles/GDI)
siguen **NO VERIFICADOS**, igual que BASE y COMPLETO interactivos.

## Histórico · Prueba manual v3 (20/12/2026)

`prueba\MacDock.exe` se recompiló desde `7726a49` con Rust 1.100.0
(`x86_64-pc-windows-gnu`) en release, sin `test-harness`. Son 1 903 104 B,
PE x64 GUI con icono y manifiesto `asInvoker`/`PerMonitorV2`. No contiene
`MACDOCK_TEST_` ni `PERF_TEST` en ASCII o UTF-16LE.

- SHA-256: `9960671B1765DE762607BE130D5E6C5B5EF66863D690BFCAFDA978F7BDF66F4C`.
- Defender escaneó la compilación y la copia final; ambas dieron el mismo
  SHA-256. No se ejecutó el release.
- Respaldo anterior: `%TEMP%\opencode\v2-entrega-final-20261220-210143\previo.bak`.
  SHA-256 `9F0867CD95F03E737C1B3F5C4DCFC12AE6A968667C853537C94F5659F7AF3D1B`.
- Los 39 archivos `src\*.cs` conservan sus hashes. Al borrar el target y
  los datos temporales de las pruebas quedaron 48 611 459 072 B (45,27 GiB)
  libres en C:. No se modificaron `dist-rust\` ni `Releases-rust\`.

La ruta histórica está fuera de uso tras la alerta de Defender.

## Histórico · Plan P2 (suspendido)

Este plan no se ejecutó en la ronda de candidatos v5.
Instalación, actualización y desinstalación reales: **NO VERIFICADAS**.

1. Exportar `HEAD` limpio con `git archive` a `%TEMP%\opencode` y
   anotar el commit, la versión de Rust y el target de compilación.
   Un candidato GNU x64 no acredita MSVC. Usar el único target aislado
   y `-p macdock-app`, sin `test-harness` y con el espacio mínimo exigido.
2. Verificar PE x64 GUI, manifiesto `asInvoker`/`PerMonitorV2`, recursos
   y cero `MACDOCK_TEST_`/`PERF_TEST` en ASCII y UTF-16LE. Registrar el
   SHA-256 y escanear la ruta exacta con Defender sin lanzar el release.
3. Preparar los ZIP en la carpeta temporal. Extraer y escanear el
   ejecutable de cada ZIP; comprobar que su SHA-256 coincide con el
   candidato y anotar también el hash de cada ZIP.
4. Respaldar los archivos anteriores de `dist-rust\` y `Releases-rust\`
   en `%TEMP%\opencode\RUST-prev\` con sus rutas y hashes. Verificar ese
   respaldo y sustituir archivos solo después de aprobar el candidato.
5. Registrar `PERF: Memory and rendering optimization` si hubo cambios
   de código de optimización y `RELEASE: Rust package 2.0` al publicar.
   No versionar ejecutables ni ZIP.

## Histórico: B12 · Prueba manual del 20/12/2026

`prueba\MacDock.exe`, compilado desde `d7694ec` con Rust GNU x64 1.100.0
en release sin arnés. PE x64 de escritorio, manifiesto `asInvoker` y
`PerMonitorV2`, 1 899 520 bytes.

SHA-256: `A997D27096DAE683FF419760FBC3AF064C0162C16A279A5FED5843F39E65CCFB`.
Defender escaneó la salida del compilador y la copia final por sus rutas
exactas. Sus hashes coinciden y no se encontraron `MACDOCK_TEST_` ni
`PERF_TEST` en ASCII o UTF-16LE. El ejecutable de entrega no se ejecutó
y no se actualizó ningún paquete.

Respaldo anterior verificado en
`%TEMP%\opencode\v2-entrega-20261220-114415\previo.bak`.
Los 39 SHA-256 de `src/*.cs` siguen siendo idénticos a `874ba8e`.
Se retiraron el target de Cargo y los tres árboles sintéticos de Finder;
quedaron 49 253 568 512 bytes libres en C: tras la limpieza.

Base: commit anterior + Ola S (Stability). Salida:
**`dist-rust\`** y **`Releases-rust\`** (nunca se mezclan con
`dist\`/`Releases\` C#; `build-rust.ps1` se actualiza en la Ola 0 para
escribir ahí).

## Cierre del 18/12/2026

El cierre prepara un único ejecutable para prueba manual bajo
`%TEMP%\opencode`. Los paquetes de `dist-rust\` y `Releases-rust\` son
históricos y no se actualizan durante esta ronda. Los resultados actuales
de pruebas y memoria están en `RUST-PROGRESO.md` y `RUST-MEMORIA.md`.

**Candidato:** `%TEMP%\opencode\MacDock-prueba-manual-20261218-210906\MacDock.exe`.
PE x64, subsistema GUI, manifiesto `asInvoker`/`PerMonitorV2`, 1 876 992
bytes, sin firma digital. SHA-256:
`FEEF0745A3A8CF76B1AD2A53AC0781D100CEBEDC9929D79E62E20A56441ADDBB`.
El archivo exacto pasó el escaneo estático de Defender y no contiene
`MACDOCK_TEST_` ni `PERF_TEST` en ASCII o UTF-16LE. El candidato con
recursos no se ejecutó; el release de medición de `RUST-MEMORIA.md` es
otro archivo.

Para probarlo con datos separados y sin otra instancia de MacDock:

```powershell
$carpeta = Join-Path $env:TEMP 'opencode\MacDock-prueba-manual-20261218-210906'
& (Join-Path $carpeta 'MacDock.exe') --datos (Join-Path $carpeta 'datos')
```

Comprobar en Finder una carpeta grande, el desplazamiento, la búsqueda y
una copia entre carpetas de prueba. Revisar el texto y la carga del
Lanzador y comparar los widgets sobre el fondo real. Las pruebas de
reproducción quedan pendientes de una sesión SMTC propia y un tono de
prueba. No hay instalador en esta entrega.

## Último paquete (Ola K2: motor de cristal ligero, en `dist-rust\`/`Releases-rust\`)

- `MacDock.exe` (1.541.120 B) SHA-256 `B20AE4BBE3D36369EF23B6B5CCB53736B1C2F228DEEBF71B1E027A8EEB802E12`
- `MacDock-Portable.zip` (784.997 B) SHA-256 `9A6BE26F272C0B19FA45A5DE4D79C669F2034B7E20575439159A903D93055A63`
- Smoke Ola 0 (Defender limpio, ventana, `--exit` 0); 218 tests.
  PE x64, manifiesto incrustado, exe del zip idéntico, MpCmdRun
  limpio en ambos exe; cadenas del arnés 0 ASCII/UTF-16LE.
  BASE 180 s con protocolo P1: 10,23 MiB (banda P1: 10,46-11,29).

## Paquete anterior (Ola S P3: arnés tras feature)

- `MacDock.exe` (1.533.440 B) SHA-256 `5CB3CA3F2EB38D05C9F2F9C4EA34A99D8B43ED59CD9D7C44D8A7249C92CC7EA4`
- `MacDock-Portable.zip` (782.029 B) SHA-256 `926F5C08EFE8A601EAD2C403235C63104E4FDAF3BDDACAF46E185066A1043EA8`
- Smoke Ola 0 superado dentro de `build-rust.ps1` (Defender limpio,
  ventana presente a los 10 s, `--exit` salida 0); 216 tests.
  PE x64 (0x8664), manifiesto PerMonitorV2/asInvoker incrustado,
  exe del zip idéntico al de `dist-rust\`; MpCmdRun limpio en ambos
  exe. Cadenas del arnés en el exe: **0** ASCII y **0** UTF-16LE
  (`MACDOCK_TEST_*` y `PERF_TEST`). Paquete anterior (Ola S) en
  `%TEMP%\opencode\RUST-prev\` (hashes en `hashes.txt`) y en
  `Releases-rust\anteriores\`.

## Paquete anterior (Ola S Stability)

- `MacDock.exe` (1.631.744 B) SHA-256 `DD41D5D660F3EC7EAD5B4AD3A7A87E211E865BA0D14477AE5EACFCCDA97D8636`
- `MacDock-Portable.zip` (831.850 B) SHA-256 `7CE66F08817A09826015087D5FC695AEAF4C33259B4C39DCFACD84C88919B53F`
- Puerta visual del Dock tras la ola: reposo 0,331 % / lupa 0,879 % /
  vista 0,487 % / pila 0,877 % (OK). Cadenas `MACDOCK_TEST_*`: 24
  (preexistentes del arnés); `PERF_TEST`: 0.

## Paquete anterior (bandeja del sistema: `ShowTray`)

- `MacDock.exe` (1.585.664 B, opt `z`) SHA-256 `417E7823495DE297A79F20445756351BDED596960EFCB5239359A05000B00776`
- `MacDock-Portable.zip` (811.617 B) SHA-256 `C0AB8FF9A5D32AA9532C6B33FE1BDC06A00A1FB107B22A7DB3B0C95945734A83`
- Smoke Ola 0 superado dentro de `build-rust.ps1` (Defender limpio,
  ventana presente a los 10 s, `--exit` salida 0); 209 tests. El
  paquete anterior se conserva en `Releases-rust\anteriores\` (rollback).

## Paquete anterior (barra de tareas: `HideTaskbar`)

- `MacDock.exe` (1.579.008 B, opt `z`) SHA-256 `0B98159907384372361A5CD09C265129225833C44CA7A6CBC42CD14C7A9E497E`
- `MacDock-Portable.zip` (808.170 B) SHA-256 `33C981631658B4B9DD55D28E99C1AAD516E9323831AFFA859D5743845F2F3C19`
- Smoke Ola 0 superado dentro de `build-rust.ps1` (Defender limpio,
  ventana presente a los 10 s, `--exit` salida 0); 207 tests. El
  paquete anterior se conserva en `Releases-rust\anteriores\` (rollback).

## Paquete anterior (Dock con menú del sistema en barra mínima)

- `MacDock.exe` (1.566.208 B, opt `z`) SHA-256 `7A44DA558778B55A5CCE5891E049D97B3A9AB5E90DE55FF6B351A75B20C8F73C`
- `MacDock-Portable.zip` (801.385 B) SHA-256 `69BC40983C12DF677641FF195DD543CEA25CE304CD3BD9A21121E4EE6B035D07`
- Smoke Ola 0 superado dentro de `build-rust.ps1` (Defender limpio,
  ventana presente a los 10 s, `--exit` salida 0); 204 tests. El
  paquete anterior se conserva en `Releases-rust\anteriores\` (rollback).

## Paquete anterior (menús MenuBar)

- `MacDock.exe` (1.565.696 B, opt `z`) SHA-256 `24C38EB6AC8002AB3A46661D4DB312D430EAA86EDF3560DFFAB2457EC2E52B7B`
- `MacDock-Portable.zip` (800.908 B) SHA-256 `84F63884001A8D278D2EBDDCC0E01ECED6FD8454A70D46040EF51314C1DC6007`

## Paquete anterior (puerta Dock: cursor/guarda)

- `MacDock.exe` (1.560.064 B, opt `z`) SHA-256 `B116F19F268B8BBE8A5DDF5CBC1F58EF24EB4A776A20DC2A7A01A4372371A380`
- `MacDock-Portable.zip` (798.888 B) SHA-256 `2EDBCF669B57C2D91680B8B15F645DE7E6AD24B98A9B099197EE63B7309F210F`

## Paquete anterior (ShellIconRecovery)

- `MacDock.exe` (1.560.064 B, opt `z`) SHA-256 `2BF3558695D4B849EB84D2301646EDADCC46821A0E97E57031C7DCC1B7094B87`
- `MacDock-Portable.zip` (798.720 B) SHA-256 `FAEFFB74BDDE23F5D992DC1AB903085F61274860A0E0A1A75BCC2CD64A660A9D`

## Paquete anterior (AdminRestart)

- `MacDock.exe` (1.536.000 B, opt `z`) SHA-256 `6B5C81138D7E7D9EDB9E217E2714C73DC80937F63704DA6B4F9EDBCFBB256A99`
- `MacDock-Portable.zip` (785.831 B) SHA-256 `A0E3A87E3C5FF096103AB12D40F8F4DEAA8AD913838E1E457D6DED9CA1C68DCF`

## Paquete anterior (brillo DDC completo)

- `MacDock.exe` (1.529.856 B, opt `z`) SHA-256 `D22ABD3FAB5E73F67FCADF328949CFD0F6ADEE76D7E56351D5C411F25CC9909C`
- `MacDock-Portable.zip` (782.454 B) SHA-256 `C443D42F6C4A1AE73CF0635E161704D610B22867A196AA18394CD485794C9BD6`

## Paquete anterior (brillo LCD)

- `MacDock.exe` (1.529.856 B, opt `z`) SHA-256 `757AE07FD1C44F3B1F81567D6F502B5ED3A685E03EF3BC778D76E8D3E9668B26`
- `MacDock-Portable.zip` (782.569 B) SHA-256 `8EADEC47B5F855E77EBCADBA752AF7EF9C6B4871B366B13E88DBA56AFD321E43`

## Paquete anterior (pila: menú contextual)

- `MacDock.exe` (1.528.832 B, opt `z`) SHA-256 `5A30D5A00412C73F8D1229A3ED9674155F91F83C3DE4A29F45EAC97D2126D552`
- `MacDock-Portable.zip` (782.017 B) SHA-256 `D66F43BE53A0C10C6CA135DB6E5B68658860F4225C825115F1EC4725F772E432`

## Paquete anterior (menú de escritorio)

- `MacDock.exe` (1.526.272 B, opt `z`) SHA-256 `CB2BF2412B9134613AACD05DC23EB8387D3E367757EF6B13676CBE473FAE4A2A`
- `MacDock-Portable.zip` (780.602 B) SHA-256 `662804EE01253576317EE5D3B6BF2F3017AB55DE3E5728A988EEAEC83818CD9F`

## Paquete anterior (marcador gamma)

- `MacDock.exe` (1.500.160 B, opt `z`) SHA-256 `B01BF360CB2B8D171AA77F50F35C6BD82643F8420727A64D66D26797696E9ACA`
- `MacDock-Portable.zip` (769.465 B) SHA-256 `497AEBA3D06ABD722138B65CDC8064F881BAC1B8C908D4D2078884B5786F235A`

## Paquete anterior (trabajadores volumen/brillo)

- `MacDock.exe` (1.492.992 B, opt `z`) SHA-256 `FC0883394202ABCCB9855578E25D5FA7CD65F77DDD480062ED7432F88EAC56EA`
- `MacDock-Portable.zip` (765.417 B) SHA-256 `A04F3DE690FCDB2CE19051BEDB6A3BCDAE61541E45ED1A378B4AF2DD6A372472`

## Paquete anterior (Isla: letras compactas)

- `MacDock.exe` (1.486.336 B, opt `z`) SHA-256 `97323F1CBCA23693F4849EC1EC61AA4803A6598C035A9B99F6B99FE7187F3CC6`
- `MacDock-Portable.zip` (762.089 B) SHA-256 `59976DE66BDF1E7C127D75D8C5D22AEC2466B92989EE9141505EC65F9C65B0EF`

## Paquete anterior (Isla compacta con música)

- `MacDock.exe` (1.483.776 B, opt `z`) SHA-256 `187E273A1489EB3F4C4A1083DA403768371FC87F2A400525B4002F741F0D9600`
- `MacDock-Portable.zip` (760.751 B) SHA-256 `9B69ED4D9F2311270054390CF17801E852A9017E3F28D50C35CD9529F29A5276`

## Paquete anterior (PeakMeter/ecualizador)

- `MacDock.exe` (1.482.240 B, opt `z`) SHA-256 `2B9E3002AC83D20712838EDB7033FEA9FCE9541807101F4FECC0949E38791CC2`
- `MacDock-Portable.zip` (759.505 B) SHA-256 `4BBA7ED99BD6BD96EFF02502494C84D044BB5B0D298469E9FC1275300EFE45A0`

## Paquete anterior (BatteryHub: reconexión)

- `MacDock.exe` (1.479.680 B, opt `z`) SHA-256 `7803B46866E6F665C49A3AFB54D2F1CDE2877ABF31E5F1EAFDC96AE0964B01D3`
- `MacDock-Portable.zip` (758.338 B) SHA-256 `6457908E3B28134E65E423CCA69E6DF314628A7160744CDD78ACC93E51A7CEE4`

## Paquete anterior (BatteryHub periódico)

- `MacDock.exe` (1.479.680 B, opt `z`) SHA-256 `FAA3605ABEF25168ABB6161A4CF1AF65E1A68F8AE288984AFD17F5F316586D70`
- `MacDock-Portable.zip` (758.347 B) SHA-256 `EAF8DD6F3093D015EE1B88EBAC9C5FC63AB80F5366550BA66B2FCF6A7FB76479`

## Paquete anterior (dedup de Program.Log)

- `MacDock.exe` (1.480.192 B, opt `z`) SHA-256 `357AA0B7C20BCB1D87F4482E70CD90A583CC1E61E2E516319C1E3882F8D2CDC3`
- `MacDock-Portable.zip` (758.115 B) SHA-256 `5EAC27E2C8CD4D15DC5DB69EE333BF29DD8EE5C2A3F50303A33C095691B4B634`

## Paquete anterior (Ajustes: Windows y energía)

- `MacDock.exe` (1.478.656 B, opt `z`) SHA-256 `C5DD08D7E31851674B540E76DC7B6B33DB4CBE851DC1DA663080D681A2A6AF78`
- `MacDock-Portable.zip` (757.163 B) SHA-256 `0F8E8B860F9EB6D0FF311F9464198154C99B7558E37BDA4EBF5DA293BF740B00`

## Paquete anterior (Ajustes: vista previa de tema de la isla)

- `MacDock.exe` (1.442.304 B, opt `z`) SHA-256 `D0CD0F398BE54804219D698642509E3A78EE8BCE9F977EE96109E7958024E0E6`
- `MacDock-Portable.zip` (740.125 B) SHA-256 `295099A2B91B9559619DA4BD4DBAB69B978AA71E4D192E9454F5015891FEED9D`

## Paquete anterior (Ajustes: radios verticales)

- `MacDock.exe` (1.439.744 B, opt `z`) SHA-256 `229D4FFE54E62DA0FFB1B802C3D8677DE92C119F389CD15BF73280C57A11DA15`
- `MacDock-Portable.zip` (738.399 B) SHA-256 `DC06FA0983FB28E27262345AE66CE208F57E22F0B52062978E5F0F954004B6B3`

## Paquete anterior (Finder: menú de barra lateral y favoritos)

- `MacDock.exe` (1.437.696 B, opt `z`) SHA-256 `845CEF599D963369DDAEA4B8031E07B9AA035FD9BEEAD9DFABFE8F19BCCC64AD`
- `MacDock-Portable.zip` SHA-256 `4500EBA6E18B82960E09598B7454072F231711B16B273D50D992AE00977D8A59`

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
