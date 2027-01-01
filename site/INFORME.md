# A. Interpretación adoptada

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
