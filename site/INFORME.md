# A. Interpretación adoptada

La versión actual se abre en [`docs/index.html`](../docs/index.html). GitHub Pages puede servirla desde `main` → `/docs`; sus capturas están en `docs/capturas/`. Las rutas `site/` del resto de este informe corresponden a las rondas anteriores.

Crear una página local bilingüe que explique EDRIONYX mediante una ilustración interactiva del escritorio, con afirmaciones respaldadas por el repositorio. El producto no forma parte de la ejecución.

Fase 0: repositorio canónico confirmado. Rama `main`, HEAD inicial `71eea6d1eb49935beaada86d1c378462872dfbc4`. No había `site/`, ni cambios preparados o modificaciones de archivos rastreados. Existían cuatro documentos sin seguimiento: `docs/INFORME-CIERRE-V39.md`, `docs/NOTAS-v39.md`, `docs/RUST-FONDO-BLOQUEO-V39.md` y `docs/RUST-PENDIENTES-V39.md`. No aparecieron procesos de Git ni de compilación Rust en la comprobación inicial. Se usó la guía del encargo; la guía externa era opcional y no se clonó.

## B. Diseño

| Color | HEX | Función |
|---|---|---|
| Papel mineral | `#F2F0E9` | Fondo de lectura |
| Tinta | `#182C27` | Texto e identidad |
| Pizarra verde | `#203C34` | Superficie del escritorio ilustrado |
| Salvia | `#AFC3AA` | Contornos y plano del fondo |
| Cobre claro | `#FFC991` | Selección y foco en la demostración |
| Marfil | `#FFFDF6` | Superficies elevadas y texto sobre verde |

Georgia en titulares para contrastar con Segoe UI y las fuentes de interfaz del sistema en controles y texto de lectura. Energía 2, ritmo 3, movimiento 1.

```text
Identidad                 Navegación / Idioma
Presentación              Escritorio ilustrado
Acceso a la demo          Dock interactivo
Cristal                   Tres modos, una explicación
Paneles y archivos        Dos formas de recorrer el escritorio
Insignias                 Ajustes y animaciones opcionales
Compatibilidad            Aviso de Defender
Proyecto                  GitHub / independencia
```

1. El escritorio ilustrado concentra contraste y movimiento. El resto da espacio a la lectura.
2. Capas con un propósito: el fondo separa planos; el Dock levanta el icono elegido; las insignias identifican categorías.
3. En móvil el escritorio pasa debajo del texto, el Dock conserva espacio táctil y la información no depende de pasar el ratón.

Crítica previa: se descartó una cuadrícula de tarjetas idénticas y una cabecera con etiquetas promocionales. El motivo geométrico pertenece al escritorio ilustrado y no se repite como fondo decorativo de la página.

Crítica final: las capturas muestran un escritorio protagonista y secciones con ritmos distintos. La etiqueta separa la ilustración de una captura del producto. En móvil la navegación usa una segunda fila, el escritorio se apila y el Dock conserva cinco controles utilizables. El vidrio se concentra en una superficie. Los contornos del fondo expresan capas y no animan por sí solos.

## C. Arquitectura

`index.html` es la única entrada. Contiene CSS por secciones y un script que cambia el idioma y actualiza la demostración. Dos SVG en línea dibujan el fondo del escritorio y la ilustración de archivos. `insignias/` contiene diez SVG originales del proyecto copiados sin cambios: `animation`, `appearance`, `control-center`, `dock`, `glass`, `island`, `launcher`, `player`, `search` y `storage`. Las ilustraciones y el panel de la demo no representan capturas del programa.

## D. Implementación bilingüe

El español es el estado inicial. El botón EN/ES cambia el contenido, los nombres accesibles pertinentes, el atributo `lang` de `<html>` y el título del navegador sin recargar. El foco permanece en el botón; si había un icono seleccionado, el panel conserva su selección y anuncia el texto en el idioma nuevo. No usa almacenamiento. Sin JavaScript se conserva la presentación estática en español.

## E. Exactitud del producto: matriz de fuentes

| Función | Comportamiento y estado | Evidencia | Redacción pública prevista |
|---|---|---|---|
| Dock | Abre o activa ventanas, amplía iconos y reordena favoritos | `README.md`, Primer inicio y controles | Dock con lupa y favoritos |
| Cristal | Perfiles Estático, Esmerilado y Vivo; Vivo recaptura con cambios y puede elevar CPU | `README.md`, Datos y rendimiento; `docs/RUST-PROGRESO.md`, K2/K3 | Modos por superficie, sin cifras ni garantías |
| Isla | Se activa en Ajustes; compacta y expandida; información de reproducción | `README.md`, Primer inicio; `docs/RUST-PROGRESO.md`, Ola H y notas de medios | Cápsula de escritorio; sin prometer notificaciones generales de Windows |
| Centro de Control | Clásico y Cápsulas; salida y volumen por aplicación; hardware con cobertura limitada | `README.md`, Primer inicio; `docs/RUST-VERIFICACION-MANUAL.md`, filas de Centro y volumen | Dos disposiciones; ajuste de volumen por aplicación |
| Lanzador y Spotlight | Buscar apps desde el Dock; búsqueda y calculadora en Spotlight | `README.md`, Primer inicio | Dos destinos con funciones distintas |
| Finder | Iconos, lista, columnas y galería; Quick Look con archivos admitidos | `README.md`, Primer inicio; `docs/RUST-VERIFICACION-MANUAL.md`, OneDrive | Organizar la vista y previsualizar archivos admitidos |
| Animaciones | Apagadas en v37; requieren Efectos de animación de Windows | `README.md`, Datos y rendimiento; `docs/RUST-PROGRESO.md`, animaciones v5 | Activación opcional de apertura, minimizar (Genie) y cierre |
| Ajustes | Categorías con insignias originales | Commit local `230bb45`, documentación y archivos de recursos; `docs/RUST-PROGRESO.md`, Ajustes | Muestra de insignias de Ajustes |
| Nombre | EDRIONYX, aplicación independiente; candidato local | `README.md`, Qué es y Requisitos; commit local `5fe5934`, documentación bilingüe | Nombre y lema oficiales; sin descarga |
| Fondo y bloqueo | Sin evidencia autorizada de selector que aplique estilos | `docs/RUST-VERIFICACION-MANUAL.md`, ronda v38b | Omitido |
| Multimedia | Información de reproducción en Centro e Isla; no se promete compatibilidad universal | `docs/RUST-PROGRESO.md`, Ola H; `docs/RUST-VERIFICACION-MANUAL.md`, Clásico y Cápsulas | Información de reproducción |

No se localizaron notas v36/v37 independientes en el historial canónico. Se localizaron las incorporaciones locales en los commits citados y su documentación en el README. El README también conserva estados de rondas anteriores; la página distingue funciones documentadas, pruebas acotadas y compatibilidad pendiente sin extrapolar esos resultados.

## F. Aviso de Defender

`docs/RUST-DEFENDER.md`, «Detecciones de v32 y cuarentena» y las rondas posteriores, documenta el EXE extraído del portable y dos copias de distribución v32. Documenta escaneos estáticos posteriores, pero ninguna clasificación de Microsoft como falso positivo para esos archivos. El aviso acota la cuarentena a v32, distingue los escaneos posteriores y deja explícita la ausencia de una decisión documentada. No publica rutas locales, identificadores ni una afirmación de inocuidad.

## G. Accesibilidad

- Se verificaron Tab, Mayús+Tab, Enter y Espacio, el orden desde el enlace de salto y el foco de 3 px. No hay diálogos que cerrar con Escape.
- El Dock usa botones nativos, `aria-pressed` y una región de estado para la selección. Los SVG ornamentales no se anuncian; la ilustración informativa tiene nombre traducido. Navegación y contenido tienen regiones semánticas.
- Se verificaron activación táctil emulada y previsualización por ratón, incluido el desplazamiento de los vecinos. Con `prefers-reduced-motion`, la ampliación, el desplazamiento y las transiciones se suprimen.
- Contrastes medidos: tinta sobre papel, 12,89:1; tinta sobre marfil, 14,44:1; marfil sobre verde, 11,74:1; cobre sobre tinta, 9,81:1; tinta sobre salvia, 7,85:1. Los controles de la demo y del idioma miden al menos 44 × 44 px en los anchos probados.
- Se inspeccionaron nombres y estados accesibles en el DOM. No se ejecutó un lector de pantalla.

## H. Validación técnica

Edge Chromium 159 en modo headless y vista integrada de Chromium, abriendo el archivo por `file://`. Se probaron 360, 390, 768, 1024 y 1440 px en español e inglés: sin desbordamiento horizontal, texto cortado ni imágenes rotas. Pasaron el selector de idioma por teclado, los cinco iconos, el toque emulado, las anclas y el modo de movimiento reducido. El enlace externo se verificó por su destino, sin abrirlo.

Con la red deshabilitada en el navegador de prueba se observaron 13 solicitudes, todas a archivos locales, y cero errores de consola o recursos fallidos. El único enlace externo navegable es el GitHub indicado por el proyecto. Las declaraciones `xmlns` de los SVG identifican su formato y no cargan recursos.

## I. Capturas

- `%TEMP%\opencode\site-v1\escritorio-1440.png`
- `%TEMP%\opencode\site-v1\funciones-1440.png`
- `%TEMP%\opencode\site-v1\movil-390.png`

Las capturas se revisaron localmente y no forman parte del sitio.

## J. Vista previa local

Abrir `site\index.html` en un navegador. No requiere servidor, compilación, dependencias instaladas ni conexión.

## K. Git

Se comprobó el HEAD inicial de la fase 0 antes de preparar el commit. El conjunto propuesto se limita a `site/index.html`, `site/INFORME.md` y `site/insignias/*.svg`, con los cuatro documentos previos fuera del índice. La referencia exacta al commit de este informe se obtiene con `git log -1 --format=%H -- site/INFORME.md`; el cierre de entrega indica el hash final. No se contactó con el remoto ni se publicó el sitio.

## L. Límites

Las comprobaciones móviles usan emulación; no se probó un dispositivo físico. La página no distribuye ejecutables ni reproduce la interfaz instalada. Las pruebas descritas comprueban la web, no el producto.

## V2 · 31/12/2026

### Fase 0: base y alcance

Repositorio canónico confirmado, rama `main`, HEAD inicial `af801dc6ec4596b092a732680ae667a8eb5be8d3`. `site/` ya existía y no tenía cambios. No había archivos preparados ni cambios rastreados; seguían sin seguimiento los cuatro documentos v39 de la fase 0 anterior. No se observaron procesos Git, Cargo o rustc en la comprobación inicial. Se leyó la página y este informe como base de contenido; el aviso de Defender, la declaración de independencia y las afirmaciones sobre el programa se conservan.

### Pase 1: diseño

| Color | HEX | Función |
|---|---|---|
| Pizarra de escritorio | `#B8CADA` | Lienzo frío predominante |
| Azul intermedio | `#63849B` | Pliegues y bordes del fondo |
| Cristal de hielo | `#DFEDF5` | Superficies con alfa variable y desenfoque detrás |
| Tinta de interfaz | `#172D40` | Texto, planos de contraste y pie |
| Petróleo del Dock | `#087D78` | Acción, foco y selección; tomado de la insignia original |
| Blanco frío | `#F4FAFF` | Texto sobre petróleo y tinta; brillos localizados |

Segoe UI Variable Display y Segoe UI, con respaldo de sistema, para que el nombre y el texto se lean como parte de un escritorio. Energía 2, ritmo 3, movimiento 1.

```text
Barra de navegación / idioma
Nombre y entrada        Escritorio en capas / Dock
Cristal                 Tres láminas sobre un fondo compartido
Finder y Centro         Ventanas cruzadas con una vista previa
Ajustes                 Insignias en tiras flotantes escalonadas
Compatibilidad          Aviso de Defender
```

El mismo motivo de pliegues de escritorio ayuda a ver el efecto de cada material. El texto y los iconos se separan del vidrio con velos de contraste. Las ventanas y las insignias cambian de orden espacial sin alterar el orden de lectura; el Dock concentra el movimiento.

### Pase 2: crítica antes de escribir

- Se rechaza el papel crema, el cobre y la serif de V1. El fondo será azul grisáceo y la acción verde petróleo, con titulares de sistema.
- Se rechaza sustituir ese aspecto por negro y un color ácido: el lienzo sigue siendo claro y cromático, y el petróleo de la insignia es moderado.
- Se rechazan las tarjetas clonadas: el muestrario usa tres láminas escalonadas, las funciones usan dos ventanas solapadas y las insignias se organizan en tiras cortas con distintos anchos.
- Se rechaza concentrar el vidrio en el Dock. Las láminas, las ventanas y Ajustes tendrán fondos translúcidos con `backdrop-filter` sobre motivos visibles. Los perfiles son muestras visuales de la web, no una reproducción del motor ni controles del programa.

### Resultado y comprobaciones

La composición final muestra cuatro usos del vidrio: escritorio y Dock, láminas de los perfiles, ventanas de Finder y Centro de Control, y tres tiras escalonadas de Ajustes. Los pliegues del fondo pasan de nítidos a difusos al cruzar las superficies. Estático es opaco y no aplica filtro; Esmerilado y Vivo tienen desenfoques CSS distintos (21 y 7 px). Son valores de la ilustración. Las diez insignias originales pasaron a símbolos SVG internos, cotejados con los archivos de V1; esos archivos se conservaron intactos. El HTML es autónomo incluso si se separa de la carpeta de insignias.

**Accesibilidad.** En Edge Chromium 159 en modo headless se probaron 360, 390, 768, 1024 y 1440 px, en ambos idiomas, sin desbordamiento ni texto cortado en los elementos comprobados. Los botones de la demo y de idioma conservan un mínimo de 44 × 44 px. Se verificaron el orden de Tab, Mayús+Tab, activación con Enter y Espacio, focos de 3 px, toque emulado, desplazamiento de iconos vecinos con ratón, `aria-pressed`, selección persistente al cambiar de idioma y actualización de nombres accesibles. El modo de movimiento reducido deja los iconos quietos. No se probó con lector de pantalla ni con móvil físico.

| Par comprobado | Contraste |
|---|---:|
| Tinta sobre lienzo | 8,41:1 |
| Tinta sobre vidrio, tomando como fondo la tinta más oscura del motivo | 7,19:1 |
| Tinta sobre el vidrio Vivo en el mismo caso desfavorable | 5,40:1 |
| Blanco sobre acción petróleo | 4,74:1 |
| Blanco sobre tinta | 13,44:1 |
| Marco de selección y foco sobre vidrio en el caso desfavorable | 7,19:1 |

El primer ensayo dio 2,54:1 para el petróleo sobre el vidrio más oscuro. Se reservó el petróleo para la raya interior, sobre blanco, y se cambió el marco exterior a tinta.

**Puerta técnica y revisión de contenido.** Se probaron `file://`, las anclas, los seis botones, los enlaces internos de SVG, el cambio de idioma y los filtros efectivos. Con el navegador sin red se registró una sola solicitud local (el documento), cero errores de consola y cero recursos fallidos. Solo GitHub queda como navegación externa intencionada; no se abrió durante la prueba. El texto de producto, el carácter opcional de las animaciones, las limitaciones y los avisos de Defender e independencia se mantuvieron. No se ejecutó la aplicación. La revisión de capturas confirmó la jerarquía, las diferencias entre láminas, el solapamiento de ventanas y la disposición móvil. Sigue disponible la vista estática sin JavaScript.

**Capturas nuevas, sin incluir en Git:**

- `%TEMP%\opencode\site-v2\escritorio-1440.png`
- `%TEMP%\opencode\site-v2\capas-1440.png`
- `%TEMP%\opencode\site-v2\movil-390.png`

**Git.** Los únicos archivos del rediseño son `site/index.html` y `site/INFORME.md`. Se verificaron HEAD e índice antes del commit; los cuatro documentos v39 siguen ajenos al cambio. El hash del commit que incorpora esta sección se consulta con `git log -1 --format=%H -- site/INFORME.md`. No se contactó con el remoto ni se publicó el sitio.

## Tema oscuro y capturas del proyecto

El lienzo es `#101923`; el fondo más profundo, `#0C141C`; el cristal, `#1D303F` con transparencias; y el texto, `#C4D2DD`. Las superficies de la web no usan fondos claros. Se preservaron los colores originales de los iconos y las capturas. No se añadió conmutador de tema.

Las tres imágenes locales en `site/capturas/` proceden de pruebas del programa:

| Imagen | Procedencia |
|---|---|
| `dock-lupa-rust.png` | Recorte de `docs/img/rust-vs-original/lupa-rust.png`, la toma del Dock de Rust con la lupa activa. |
| `centro-capsulas-rust.png` | Copia de `%TEMP%\opencode\v39\escritorio-Centro-154728645\capsulas-oscuro-static-100-con-mascara.png`. |
| `isla-compacta-rust.png` | Recorte convertido a PNG de `%TEMP%\opencode\v39\escritorio-Isla-155038997\isla-compacta.bmp`. |

Los pies distinguen las capturas de la demo interactiva y no las presentan como una versión distribuida. Se usaron archivos existentes sin ejecutar el programa. El sitio conserva una sola entrada HTML y funciona sin conexión con las tres imágenes locales.

En Edge headless, por `file://`, se comprobaron español e inglés a 360, 390, 768, 1024 y 1440 px: imágenes cargadas, controles de al menos 44 px, sin recortes ni desbordamiento horizontal. Se comprobó activación con Enter, conservación de la selección y traducción de las descripciones al cambiar de idioma, y ausencia de transición con movimiento reducido. Cuatro solicitudes locales y cero errores de consola o solicitudes externas. Contrastes: texto en el lienzo 11,48:1; texto sobre la mezcla más clara de la superficie de cristal comprobada 7,26:1; texto en el botón principal 6,98:1; foco sobre cristal 5,93:1; texto secundario de la captura 7,89:1. Se revisó la captura de validación `%TEMP%\opencode\site-oscuro\escritorio.png`.

## V3 — 2026-12-31

1. **Fondo.** Los pliegues SVG quedan solo en el escritorio de la portada. La bandeja de cristal, las capturas y Ajustes usan un fondo liso.
2. **Enlace a la demo.** Se quitó la flecha final. El texto bilingüe, el destino, el borde y el estado al pasar el puntero se conservan.
3. **Insignias.** Las tres filas de Ajustes arrancan en el mismo margen en todos los tamaños. Se mantuvieron el orden y los iconos.
4. **Elevación.** La sombra principal queda en el escritorio y la barra del Dock. Las capturas tienen una sombra más corta y las insignias, una sombra de contacto. La muestra Vivo ya no lleva sombra.
5. **Composición.** «Todo cerca del Dock» presenta el texto encima de la galería. En pantallas anchas, la Isla se inclina un grado y pisa el marco del Centro de Control sin tapar la captura ni el pie. En móvil, las figuras se apilan sin inclinación ni solapamiento.

**Verificación.** Edge headless, `file://` sin conexión, español e inglés a 360, 390, 768, 1024 y 1440 px: sin desbordamiento ni texto cortado en los elementos comprobados. Tab recorrió las anclas, el selector de idioma, los cinco botones del Dock y el enlace a GitHub con un foco visible de 3 px; Mayús+Tab retrocedió. Enter activó las anclas y el idioma; Espacio seleccionó la Isla y actualizó el estado anunciado. Los cinco botones actualizaron la selección. El Dock conservó la ampliación y el desplazamiento de vecinos por ratón y foco, y desactivó ambos efectos con movimiento reducido. Las tres imágenes cargaron; cuatro solicitudes locales, cero errores de consola y cero solicitudes externas. Se comprobó el destino de GitHub sin abrirlo.

**Contraste recalculado:** texto/lienzo 11,48:1; texto/botón principal 6,98:1; texto/cristal Vivo 9,74:1; foco/cristal del Dock tomando el tono más claro de los pliegues 6,49:1; pie del Dock 7,89:1; pie de las capturas en la galería 9,30:1.

**Capturas revisadas:** `%TEMP%\opencode\site-v3\secciones-1440.png` y `%TEMP%\opencode\site-v3\espacio-390.png`.
