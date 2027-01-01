# v39: guardia histórica y validación

Lectura adoptada: verificar las tres cuarentenas históricas, actualizar
solo la lista de la guardia y retomar la validación, la integración y
la auditoría del fondo y bloqueo.

Fases: 0 guardas, 1 lista histórica, 2 regresión base, 3 integración,
4 fondo y bloqueo, 5 candidato y 6 informe.

HEAD inicial `9af358ea2ba553194100ebad0996755c43303612`, 567 commits por
delante y 0 por detrás de la referencia local `origin/main`.
Disco C: 38 714 576 896 bytes libres al entrar.
Defender: firmas `1.469.58.0`, tiempo real activo, 13 IDs observados y
0 amenazas activas. Inventario exacto y eventos en
`%TEMP%\opencode\v39\defender-entrada.csv` y `defender-eventos.csv`.

Se buscaron los 39 nombres C# bajo `OneDrive\Documentos`, sin hidratar
archivos ni recorrer carpetas de referencias. Solo coincidieron los
`src` de los dos clones Rust. Los blobs C# del clon canónico no difieren
de `c18c8f9`; la comparación SHA-256 con un juez independiente sigue
**NO VERIFICADA**. Rutas encontradas en `v39\busqueda-juez.txt`.
Los 39 SHA-256 de los archivos canónicos coinciden con el inventario
v38b; el cotejo está en `v39\csharp-clon.csv`.

La lista histórica real dio 13 IDs observados, 17 aceptados y 0 nuevos.
El caso sintético de 17 conocidos más un ID desconocido lanzó la parada
obligatoria. Cambio aislado en `465de92`; cotejo del historial en
[RUST-DEFENDER](RUST-DEFENDER.md#ronda-v39-lista-histórica-de-17-id).

Base: formato y Clippy con `-D warnings` aprobados. Unitarias con
escaneo por ruta: 440 aprobadas sin arnés y 443 con arnés, en 15
binarios por variante, con 0 fallos y 1 caso ignorado en cada suite
(Finder grande, que va por separado).

Finder grande: 20 000 filas, primer lote comunicado en 0 ms y 91 ms
de búsqueda; el proceso de prueba tardó 15,25 s con la preparación.
Pasaron también 60 ciclos, 300 reentradas por clase (15 clases),
Centro (48 casos), `TaskbarCreated`, ModoJuego, los tres perfiles de
CristalPaneles, Isla (300 ciclos), Win por mensaje y los dos planes en seco.

Los respaldos previstos `RUST-prev-v28` y `v28\entrega-v28\candidato-v28`
no contienen un EXE o ZIP utilizable en esta sesión. No se puede
cotejar el halo ni medir A/B contra el binario v28 de confianza.

El primer ensayo de v36 detectó una diferencia de la fusión: Ajustes
tiene 18 secciones, con «Sistema» entre Centro de Control y Lanzador.
La prueba recuperada esperaba 17. «Sistema» reutiliza la insignia de
«Windows y energía» y su caché: 18 filas cubiertas con los mismos
17 diseños y 34 PNG.

v36: las pruebas de primer arranque, persistencia, inventario, las
animaciones de ventana y la edición de ajustes pasaron; `230bb45`.
Se aplicó el parche incremental de v37 después de ese commit. La
guardia de pruebas reconoce el nuevo nombre de proceso, binario
unitario y título de ventana. Conserva los 17 DetectionID exactos.
VERSIONINFO, consola y mantenimiento en seco pasaron; `5fe5934`.
El EXE combinado se compiló con GNU y tiene SHA-256
`D56C9ED0EC9B20B2125E09E33704D442A7A4E651F7C62391B70655A501624FA4`.
Escaneos, recursos PE y salidas de consola bajo `%TEMP%\opencode\v39`.

La regresión descubrió que el arnés aún buscaba títulos anteriores
a v37. La corrección por clase Win32 y PID pasó CristalPaneles, los
60 ciclos, 300 reentradas por clase, reversión y cesión (`71eea6d`).
El release reconstruido conserva `.text` y recursos; su nuevo SHA-256
es `1D9DF0D0678D585C2F4ECD29EC2B2FEFF82F104FA33790B11A8708C5F2533AC3`.
