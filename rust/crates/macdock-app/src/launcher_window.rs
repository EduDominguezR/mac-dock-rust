//! Ventana del Lanzador (Ola F): panel centrado con buscador,
//! chips de categorías (`LanzadorCategorias`) y cuadrícula de
//! aplicaciones (accesos del menú Inicio y el Escritorio).
//! Anclados, recientes, pie, apps empaquetadas y menús de opciones
//! y de celda integrados.

use macdock_core::power::{confirm_text, confirm_title, needs_confirm, PowerKind};
use macdock_native::gdiplus::{BitmapImage, RectF};
use macdock_native::window::{activate_window, LayeredWindow};
use macdock_render::canvas::{Canvas, FontKind};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;

#[path = "launcher_icon_cache.rs"]
mod icon_cache;

const WM_CLOSE: u32 = 0x0010;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_KEYDOWN: u32 = 0x0100;
const WM_CHAR: u32 = 0x0102;

/// URL del buscador web (`LauncherActions.Web`): motor 0=Bing,
/// 1=Google, 2=DuckDuckGo, otro (3=Ninguno) sin resultado. La
/// consulta va con percent-encoding estilo `EscapeDataString`
/// (reservados = %XX en mayúsculas, espacio = %20).
fn web_url(query: &str, engine: i32) -> Option<String> {
    let root = match engine {
        0 => "https://www.bing.com/search?q=",
        1 => "https://www.google.com/search?q=",
        2 => "https://duckduckgo.com/?q=",
        _ => return None,
    };
    let mut out = String::from(root);
    for b in query.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    Some(out)
}

/// ¿Ruta de app para el historial (`LauncherData.AppPath`):
/// unidad absoluta corta sin caracteres inválidos y extensión
/// .lnk/.exe/.appref-ms. Las URL y rutas empaquetadas no valen.
fn launcher_app_path(path: &str) -> bool {
    if macdock_native::shell_com::packaged_path_valid(path) {
        return true;
    }
    let b = path.as_bytes();
    if path.is_empty() || path.len() > 259 || path.len() <= 3 {
        return false;
    }
    if b[1] != b':' || b[2] != b'\\' {
        return false;
    }
    if path
        .chars()
        .any(|c| c < ' ' || matches!(c, '<' | '>' | '"' | '|' | '?' | '*'))
    {
        return false;
    }
    let low = path.to_lowercase();
    low.ends_with(".lnk") || low.ends_with(".exe") || low.ends_with(".appref-ms")
}

/// Lee una lista de rutas del Lanzador (recientes/anclados):
/// válidas, sin duplicar, con límite; BOM consumida.
fn read_path_list(data_dir: &str, name: &str, limit: usize) -> Vec<String> {
    let file = Path::new(data_dir).join(name);
    let Ok(text) = std::fs::read_to_string(&file) else {
        return Vec::new();
    };
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        // El lector del juez consume la BOM UTF-8 si la hay.
        let row = line.trim().trim_start_matches('\u{FEFF}');
        if launcher_app_path(row) && !out.iter().any(|p| p.eq_ignore_ascii_case(row)) {
            out.push(row.to_string());
            if out.len() >= limit {
                break;
            }
        }
    }
    out
}

/// Escribe una lista de rutas (temporal + reemplazo, como
/// `LauncherData.Write`).
fn write_path_list(data_dir: &str, name: &str, rows: &[String]) {
    let _ = std::fs::create_dir_all(data_dir);
    let file = Path::new(data_dir).join(name);
    let tmp = file.with_extension("txt.tmp");
    if std::fs::write(&tmp, rows.join("\n")).is_ok() {
        let _ = std::fs::remove_file(&file);
        let _ = std::fs::rename(&tmp, &file);
    }
}

fn read_recent_paths(data_dir: &str) -> Vec<String> {
    read_path_list(data_dir, "lanzador-recientes.txt", 24)
}

/// Registra una apertura al frente del historial (dedup sin
/// mayúsculas, límite 24, escritura atómica vía temporal).
fn record_recent(data_dir: &str, path: &str) {
    if !launcher_app_path(path) {
        return;
    }
    let mut rows = read_recent_paths(data_dir);
    rows.retain(|p| !p.eq_ignore_ascii_case(path));
    rows.insert(0, path.to_string());
    rows.truncate(24);
    write_path_list(data_dir, "lanzador-recientes.txt", &rows);
}

/// Persistencia de `ChangeRecentVisibility`: marca o borra
/// `lanzador-ocultar-recientes.txt` (juez: escribe "1").
fn set_recent_hidden(data_dir: &str, hidden: bool) {
    let file = Path::new(data_dir).join("lanzador-ocultar-recientes.txt");
    if hidden {
        let _ = std::fs::create_dir_all(data_dir);
        let _ = std::fs::write(file, "1");
    } else {
        let _ = std::fs::remove_file(file);
    }
}

/// `ClearRecent`: borra `lanzador-recientes.txt`.
fn clear_recent_file(data_dir: &str) {
    let _ = std::fs::remove_file(Path::new(data_dir).join("lanzador-recientes.txt"));
}

/// Siembra inicial de anclados (`SeedPins` del juez): primera
/// app del catálogo por cada nombre preferido (Explorador,
/// Configuración, navegador por defecto, Terminal,
/// Calculadora, Bloc de notas), solo rutas de app.
fn seed_pins(entries: &[(String, String, String)]) -> Vec<String> {
    let browser =
        macdock_native::shell_com::assoc_friendly_app_name_for("https", 0x1000).unwrap_or_default();
    let preferred: [&[&str]; 6] = [
        &["Explorador de archivos", "File Explorer"],
        &["Configuración", "Settings"],
        &[browser.as_str()],
        &["Terminal", "Windows Terminal"],
        &["Calculadora", "Calculator"],
        &["Bloc de notas", "Notepad"],
    ];
    let mut pins: Vec<String> = Vec::new();
    for names in preferred {
        if let Some((_, path, _)) = entries.iter().find(|(n, p, _)| {
            names.iter().any(|w| n.eq_ignore_ascii_case(w)) && launcher_app_path(p)
        }) {
            if !pins.iter().any(|p| p.eq_ignore_ascii_case(path)) {
                pins.push(path.clone());
            }
        }
    }
    pins
}

/// Ancla/desancla una ruta en la lista (límite 96). Devuelve
/// true si la lista cambió (`ChangePin` del juez).
fn toggle_pin(pins: &mut Vec<String>, path: &str) -> bool {
    if let Some(i) = pins.iter().position(|p| p.eq_ignore_ascii_case(path)) {
        pins.remove(i);
        true
    } else if pins.len() < 96 {
        pins.push(path.to_string());
        true
    } else {
        false
    }
}

/// Chip de categoría activo (`AddChips` del juez).
#[derive(Clone, PartialEq)]
enum Chip {
    All,
    Group(String),
    Other,
    /// Salta a la sección Recientes (sin filtrar, como el juez).
    Recent,
}

/// Máximo de grupos con chip propio (`CategoryLimit`).
const CATEGORY_LIMIT: usize = 5;

/// Alto del pie (perfil + Bloquear/Energía), en puntos lógicos.
const FOOTER_H: f32 = 48.0;

/// Elementos del menú Energía (`ShowPower` del juez): Suspender
/// solo si el equipo puede suspender; el resto siempre.
fn power_menu_items_for(can_suspend: bool) -> Vec<(PowerKind, &'static str)> {
    let mut items: Vec<(PowerKind, &'static str)> = Vec::new();
    if can_suspend {
        items.push((PowerKind::Suspend, "Suspender"));
    }
    items.push((PowerKind::Restart, "Reiniciar…"));
    items.push((PowerKind::Shutdown, "Apagar…"));
    items.push((PowerKind::Logoff, "Cerrar sesión…"));
    items
}

/// Acción del menú «…» (`ShowOptions` del juez).
#[derive(Clone, Copy, PartialEq, Debug)]
enum OptCmd {
    ToggleView,
    ToggleOrder,
    ToggleRecent,
    ClearRecent,
}

/// Elementos del menú de opciones: vista, orden, recientes.
fn options_menu(
    list_view: bool,
    reverse_order: bool,
    hidden_recent: bool,
    has_recent: bool,
) -> Vec<(OptCmd, &'static str)> {
    let mut items = vec![
        (
            OptCmd::ToggleView,
            if list_view {
                "Vista en cuadrícula"
            } else {
                "Vista en lista"
            },
        ),
        (
            OptCmd::ToggleOrder,
            if reverse_order {
                "Orden A-Z"
            } else {
                "Orden Z-A"
            },
        ),
        (
            OptCmd::ToggleRecent,
            if hidden_recent {
                "Mostrar recientes"
            } else {
                "Ocultar recientes"
            },
        ),
    ];
    if has_recent {
        items.push((OptCmd::ClearRecent, "Borrar recientes"));
    }
    items
}

/// Objetivo del menú contextual de celda (`ShowItemMenu` del juez).
#[derive(Clone, PartialEq, Debug)]
struct MenuTarget {
    path: String,
    packaged: bool,
    /// App real; false para el resultado web (Destination en el juez).
    app: bool,
    file: bool,
}

/// Acción del menú contextual de celda.
#[derive(Clone, Copy, PartialEq, Debug)]
enum ItemCmd {
    Open,
    OpenWith,
    #[cfg(feature = "herramientas-elevadas")]
    RunAs,
    TogglePin,
    ShowLocation,
    Uninstall,
}

/// Elementos del menú contextual de una celda, en el orden del juez.
fn item_menu(target: &MenuTarget, pinned: bool) -> Vec<(ItemCmd, &'static str)> {
    let mut items = vec![(ItemCmd::Open, "Abrir")];
    if target.file {
        items.push((ItemCmd::OpenWith, "Abrir con…"));
    }
    if target.app {
        #[cfg(feature = "herramientas-elevadas")]
        if !target.packaged {
            items.push((ItemCmd::RunAs, "Ejecutar como administrador"));
        }
        items.push((
            ItemCmd::TogglePin,
            if pinned { "Quitar anclado" } else { "Anclar" },
        ));
        if !target.packaged {
            items.push((ItemCmd::ShowLocation, "Abrir ubicación del acceso directo"));
        }
        items.push((ItemCmd::Uninstall, "Desinstalar…"));
    }
    items
}

fn local_file(path: &str) -> bool {
    use std::path::{Component, Prefix};
    let path = Path::new(path);
    path.is_absolute()
        && matches!(path.components().next(), Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_)))
        && path.is_file()
}

/// Botón «…» a la derecha del buscador (mismo alto que la caja).
fn options_button_rect(width: i32, s: f32) -> Rect4 {
    let bx = 24.0 * s;
    let by = 16.0 * s;
    let bw = width as f32 - 48.0 * s;
    (bx + bw - 40.0 * s, by, 40.0 * s, 34.0 * s)
}

/// Alto de una fila de la rejilla: 44 lógicos en lista, 108 en cuadrícula.
fn grid_row_h(st: &LauncherState, s: f32) -> f32 {
    if st.list_view {
        44.0 * s
    } else {
        108.0 * s
    }
}

/// Cabecera «Todas las aplicaciones» (36 lógicos) más su margen
/// superior (10), como `Heading` + `content + Px(10)` del juez.
const APPS_HEADING_H: f32 = 46.0;

/// Botón A-Z/Z-A de la cabecera de aplicaciones.
fn order_button_rect(width: i32, s: f32, grid_top_y: f32) -> Rect4 {
    (
        width as f32 - 24.0 * s - 90.0 * s,
        grid_top_y - 36.0 * s,
        90.0 * s,
        32.0 * s,
    )
}

/// Iniciales del usuario para el círculo del perfil: primeras
/// letras de las dos primeras palabras separadas por espacio,
/// punto, guion bajo, guion o barra (como `Launcher.cs:568`).
fn user_initials(name: &str) -> String {
    let initials: String = name
        .split([' ', '.', '_', '-', '\\'])
        .filter(|w| !w.is_empty())
        .take(2)
        .filter_map(|w| w.chars().next())
        .flat_map(char::to_uppercase)
        .collect();
    if initials.is_empty() {
        "?".to_string()
    } else {
        initials
    }
}

/// Rectángulo (x, y, ancho, alto) en px de ventana.
type Rect4 = (f32, f32, f32, f32);

/// Rectángulos del pie: (perfil, bloquear, ajustes, energía).
fn footer_rects(width: i32, height: i32, s: f32) -> (Rect4, Rect4, Rect4, Rect4) {
    let fy = height as f32 - FOOTER_H * s;
    let action = 112.0 * s;
    let right = width as f32 - 24.0 * s;
    let gear_x = right - action - 44.0 * s;
    let lock_x = gear_x - action - 8.0 * s;
    (
        (
            24.0 * s,
            fy + 6.0 * s,
            (lock_x - 32.0 * s).clamp(0.0, 180.0 * s),
            36.0 * s,
        ),
        (lock_x, fy + 6.0 * s, action, 36.0 * s),
        (gear_x, fy + 6.0 * s, 36.0 * s, 36.0 * s),
        (right - action, fy + 6.0 * s, action, 36.0 * s),
    )
}

/// Carpetas con al menos 3 aplicaciones, ordenadas por nombre
/// (`foldersWithApps` del juez, sin distinguir mayúsculas).
fn launcher_groups(entries: &[(String, String, String)]) -> Vec<String> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for (_, _, folder) in entries {
        if folder.is_empty() {
            continue;
        }
        if let Some((_, n)) = counts
            .iter_mut()
            .find(|(f, _)| f.eq_ignore_ascii_case(folder))
        {
            *n += 1;
        } else {
            counts.push((folder.clone(), 1));
        }
    }
    let mut groups: Vec<String> = counts
        .into_iter()
        .filter(|(_, n)| *n >= 3)
        .map(|(f, _)| f)
        .collect();
    groups.sort_by_key(|f| f.to_lowercase());
    groups
}

/// Nombre visible de una carpeta (`CategoryLabel` del juez).
fn category_label(folder: &str) -> String {
    match folder.to_uppercase().as_str() {
        "ACCESSIBILITY" | "WINDOWS EASE OF ACCESS" => "Accesibilidad".into(),
        "ACCESSORIES" | "WINDOWS ACCESSORIES" => "Accesorios".into(),
        "ADMINISTRATIVE TOOLS" | "WINDOWS ADMINISTRATIVE TOOLS" => {
            "Herramientas administrativas".into()
        }
        "SYSTEM TOOLS" | "WINDOWS SYSTEM" => "Sistema".into(),
        "WINDOWS POWERSHELL" => "PowerShell".into(),
        "GAMES" => "Juegos".into(),
        "UTILITIES" => "Utilidades".into(),
        _ => folder.to_string(),
    }
}

/// ¿La carpeta de una entrada pasa el chip activo? En "Otras"
/// solo entran los grupos más allá del límite (índice ausente
/// no cuenta, como `FindIndex >= CategoryLimit` del juez).
fn chip_matches(chip: &Chip, folder: &str, groups: &[String]) -> bool {
    match chip {
        Chip::All | Chip::Recent => true,
        Chip::Group(g) => folder.eq_ignore_ascii_case(g),
        Chip::Other => groups
            .iter()
            .position(|g| g.eq_ignore_ascii_case(folder))
            .is_some_and(|i| i >= CATEGORY_LIMIT),
    }
}

struct LauncherState {
    entries: Vec<(String, String, String)>,
    filtered: Vec<usize>,
    query: String,
    selected: usize,
    scroll_row: usize,
    icons: HashMap<String, Option<BitmapImage>>,
    icon_requests: Vec<String>,
    #[cfg(feature = "test-harness")]
    frame_icons: (usize, usize),
    light: bool,
    closed: bool,
    dirty: bool,
    pending_open: Option<(String, bool)>,
    #[cfg(feature = "herramientas-elevadas")]
    pending_runas: Option<String>,
    groups: Vec<String>,
    show_categories: bool,
    hidden_tools: HashSet<String>,
    chip: Chip,
    web_engine: i32,
    /// Resultado web sintético (etiqueta, URL) al final de la
    /// lista cuando hay consulta y motor activo.
    web: Option<(String, String)>,
    /// Recientes resueltos (nombre, ruta) para las píldoras.
    recent: Vec<(String, String)>,
    hidden_recent: bool,
    /// Rutas ancladas (Favoritos), en orden guardado.
    pins: Vec<String>,
    show_all_pins: bool,
    list_view: bool,
    reverse_order: bool,
    user: String,
    confirm: Option<PowerKind>,
    pending_power: Option<PowerKind>,
    pending_power_menu: Option<(i32, i32)>,
    pending_options_menu: Option<(i32, i32)>,
    pending_item_menu: Option<(i32, i32, MenuTarget)>,
    // Sin catálogo tras 3 s (Ola S/P2): aviso «no disponible».
    catalog_failed: bool,
    pending_catalog_retry: bool,
    settings_hover: bool,
    settings_focus: bool,
    pending_settings: bool,
}

impl LauncherState {
    fn icon(&mut self, path: &str) -> Option<&BitmapImage> {
        if !self.icons.contains_key(path) {
            self.icons.insert(path.to_owned(), None);
            self.icon_requests.push(path.to_owned());
        }
        let icon = self.icons.get(path).and_then(Option::as_ref);
        #[cfg(feature = "test-harness")]
        {
            self.frame_icons.0 += usize::from(icon.is_some());
            self.frame_icons.1 += 1;
        }
        icon
    }

    fn refilter(&mut self) {
        let q = self.query.to_lowercase();
        let groups = self.groups.clone();
        self.filtered = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, (t, path, folder))| {
                (if q.is_empty() {
                    !self.hidden_tools.contains(path)
                } else {
                    app_name_matches(t, path, &q)
                }) && chip_matches(&self.chip, folder, &groups)
            })
            .map(|(i, _)| i)
            .collect();
        if self.reverse_order {
            self.filtered.reverse();
        }
        self.web = {
            let q = self.query.trim();
            if local_file(q) {
                Some((
                    format!(
                        "Abrir archivo: {}",
                        Path::new(q)
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                    ),
                    q.into(),
                ))
            } else if q.is_empty() {
                None
            } else {
                web_url(q, self.web_engine).map(|u| (format!("Buscar en la web: {q}"), u))
            }
        };
        self.selected = 0;
        self.scroll_row = 0;
    }

    fn result_count(&self) -> usize {
        self.filtered.len() + usize::from(self.web.is_some())
    }

    /// Ruta a abrir para el índice de resultado `vi` (entrada o
    /// la URL web final).
    fn open_target(&self, vi: usize) -> Option<String> {
        if vi < self.filtered.len() {
            self.filtered.get(vi).map(|&ei| self.entries[ei].1.clone())
        } else {
            self.web.as_ref().map(|(_, url)| url.clone())
        }
    }

    /// Sección Recientes visible: sin búsqueda, con recientes y
    /// sin el marcador de ocultación del juez.
    fn recent_visible(&self) -> bool {
        self.query.trim().is_empty() && !self.hidden_recent && !self.recent.is_empty()
    }

    /// Anclados resueltos contra el catálogo (nombre, ruta).
    fn fav_entries(&self) -> Vec<(String, String)> {
        self.pins
            .iter()
            .filter_map(|p| {
                self.entries
                    .iter()
                    .find(|(_, ep, _)| ep.eq_ignore_ascii_case(p))
                    .map(|(n, ep, _)| (n.clone(), ep.clone()))
            })
            .collect()
    }

    /// Sección Favoritos visible: solo explorando (sin búsqueda).
    fn fav_visible(&self) -> bool {
        self.query.trim().is_empty()
    }
}

/// Rectángulo de chip: (chip, x, y, ancho, alto) en px de ventana.
type ChipRect = (Chip, f32, f32, f32, f32);

/// Rectángulos de chips y alto total que ocupan. Estimación
/// determinista del ancho por carácter, compartida entre dibujo
/// y clics.
fn chip_rects(st: &LauncherState, width: i32, s: f32) -> (Vec<ChipRect>, f32) {
    let mut out: Vec<ChipRect> = Vec::new();
    if !st.show_categories || (st.groups.is_empty() && !st.recent_visible()) {
        return (out, 0.0);
    }
    let content_w = width as f32 - 48.0 * s;
    let (h, gap) = (30.0 * s, 6.0 * s);
    let mut chips: Vec<(Chip, String)> = vec![(Chip::All, "Todas".into())];
    for g in st.groups.iter().take(CATEGORY_LIMIT) {
        chips.push((Chip::Group(g.clone()), category_label(g)));
    }
    if st.groups.len() > CATEGORY_LIMIT {
        chips.push((Chip::Other, "Otras".into()));
    }
    if st.recent_visible() {
        chips.push((Chip::Recent, "Recientes".into()));
    }
    let (mut x, mut y) = (24.0 * s, 56.0 * s);
    for (chip, label) in chips {
        let w = ((label.chars().count() as f32 * 7.4 + 24.0) * s).min(content_w);
        if x > 24.0 * s && x + w > 24.0 * s + content_w {
            x = 24.0 * s;
            y += h + gap;
        }
        out.push((chip, x, y, w, h));
        x += w + gap;
    }
    let total = if out.is_empty() {
        0.0
    } else {
        y + h + gap - 56.0 * s
    };
    (out, total)
}

/// Rectángulos de tiles de Favoritos (ruta, x, y, ancho, alto):
/// los anclados resueltos, recortados a 2 filas salvo
/// "Ver todos" (`limit = 2 * Columns(width)` del juez).
fn fav_tile_rects(st: &LauncherState, width: i32, s: f32) -> Vec<PillRect> {
    let mut out = Vec::new();
    if !st.fav_visible() {
        return out;
    }
    let cols = grid_cols(width, s);
    let favs = st.fav_entries();
    let shown = if st.show_all_pins {
        favs.len()
    } else {
        favs.len().min(2 * cols)
    };
    let top = 66.0 * s + chip_rects(st, width, s).1 + 36.0 * s;
    for (i, (_, path)) in favs.iter().take(shown).enumerate() {
        let x = 24.0 * s + (i % cols) as f32 * 110.0 * s;
        let y = top + (i / cols) as f32 * 108.0 * s;
        out.push((path.clone(), x, y, 110.0 * s - 4.0 * s, 108.0 * s - 3.0 * s));
    }
    out
}

/// Botón «Ver todos/menos» de Favoritos si sobran anclados.
fn fav_more_rect(st: &LauncherState, width: i32, s: f32) -> Option<(f32, f32, f32, f32)> {
    if !st.fav_visible() {
        return None;
    }
    let cols = grid_cols(width, s);
    if st.fav_entries().len() > 2 * cols {
        let top = 66.0 * s + chip_rects(st, width, s).1;
        Some((
            width as f32 - 24.0 * s - 102.0 * s,
            top + 2.0 * s,
            102.0 * s,
            32.0 * s,
        ))
    } else {
        None
    }
}

fn fav_block_h(st: &LauncherState, width: i32, s: f32) -> f32 {
    if !st.fav_visible() {
        return 0.0;
    }
    let tiles = fav_tile_rects(st, width, s);
    if tiles.is_empty() {
        // Encabezado + leyenda «Ancla apps con clic derecho».
        36.0 * s + 27.0 * s
    } else {
        let bottom = tiles.iter().map(|t| t.2 + t.4).fold(0.0f32, f32::max);
        bottom - (66.0 * s + chip_rects(st, width, s).1)
    }
}

/// Rectángulos de píldoras de Recientes (máx. 4): (ruta, x, y,
/// ancho, alto). Columnas como `Style.Pill` del juez.
type PillRect = (String, f32, f32, f32, f32);

fn recent_pill_rects(st: &LauncherState, width: i32, s: f32) -> Vec<PillRect> {
    let mut out = Vec::new();
    if !st.recent_visible() {
        return out;
    }
    let content_w = width as f32 - 48.0 * s;
    let cols = (((content_w / (146.0 * s)) as usize).clamp(1, 4)).max(1);
    let cell_w = content_w / cols as f32;
    let top = 66.0 * s + chip_rects(st, width, s).1 + fav_block_h(st, width, s) + 42.0 * s;
    for (i, (_, path)) in st.recent.iter().take(4).enumerate() {
        let x = 24.0 * s + (i % cols) as f32 * cell_w;
        let y = top + (i / cols) as f32 * 44.0 * s;
        out.push((path.clone(), x, y, cell_w - 4.0 * s, 36.0 * s));
    }
    out
}

fn recent_block_h(st: &LauncherState, width: i32, s: f32) -> f32 {
    let pills = recent_pill_rects(st, width, s);
    if pills.is_empty() {
        return 0.0;
    }
    let bottom = pills.iter().map(|p| p.2 + p.4).fold(0.0f32, f32::max);
    bottom - (66.0 * s + chip_rects(st, width, s).1 + fav_block_h(st, width, s))
}

/// Orden del catálogo del juez (`LauncherCatalog.Read` y
/// `LauncherPackaged.Append`): nombre y luego ruta, sin mayúsculas.
fn sort_catalog(entries: &mut [(String, String, String)]) {
    entries.sort_by(|a, b| {
        a.0.to_lowercase()
            .cmp(&b.0.to_lowercase())
            .then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase()))
    });
}

/// `LauncherPackaged.Append`: añade apps empaquetadas al catálogo sin
/// duplicar nombre ni ruta (sin mayúsculas) y ordena por nombre/ruta.
fn merge_packaged(
    entries: &mut Vec<(String, String, String)>,
    packaged: &[(String, String)],
) -> usize {
    let before = entries.len();
    for (name, path) in packaged {
        let dup_name = entries.iter().any(|(n, _, _)| n.eq_ignore_ascii_case(name));
        let dup_path = entries.iter().any(|(_, p, _)| p.eq_ignore_ascii_case(path));
        if !dup_name && !dup_path {
            entries.push((name.clone(), path.clone(), String::new()));
        }
    }
    sort_catalog(entries);
    entries.len() - before
}

/// `LauncherActions.Open` sin elevación: las rutas empaquetadas se
/// abren con explorer.exe (como el juez); el resto con ShellExecute.
fn open_launcher_target(path: &str) -> bool {
    if macdock_native::shell_com::packaged_path_valid(path) {
        let explorer = std::env::var("WINDIR")
            .map(|w| Path::new(&w).join("explorer.exe"))
            .unwrap_or_else(|_| Path::new("explorer.exe").to_path_buf());
        macdock_native::shell_execute_open_args(&explorer, path)
    } else {
        macdock_native::shell_execute_open(Path::new(path))
    }
}

fn grid_top(st: &LauncherState, width: i32, s: f32) -> f32 {
    66.0 * s
        + chip_rects(st, width, s).1
        + fav_block_h(st, width, s)
        + recent_block_h(st, width, s)
        + APPS_HEADING_H * s
}

fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

fn grid_cols(width: i32, s: f32) -> usize {
    // Como el juez: hasta 6 columnas y 54 lógicos reservados a la
    // derecha para el índice alfabético (`RefreshList`).
    (((width as f32 - 48.0 * s - 54.0 * s) / (110.0 * s)).floor() as usize).clamp(1, 6)
}

/// Cabecera de grupo de cada app del catálogo filtrado: (índice
/// visible, letra). Como `AddEntries(..., groups: true)` del juez:
/// primera letra en mayúscula o '#' si no es letra.
fn group_letters(entries: &[(String, String, String)], filtered: &[usize]) -> Vec<(usize, char)> {
    let mut out = Vec::new();
    let mut prev = '\0';
    for (vi, &ei) in filtered.iter().enumerate() {
        let Some((name, _, _)) = entries.get(ei) else {
            continue;
        };
        let first = name.chars().next();
        let ch = match first {
            Some(c) if c.is_alphabetic() => c.to_uppercase().next().unwrap_or(c),
            _ => '#',
        };
        if ch != prev {
            out.push((vi, ch));
            prev = ch;
        }
    }
    out
}

/// Botones del índice alfabético lateral (`AddAlphabet`): fila
/// destino, letra y rectángulo. Vacío si la vista es corta o hay
/// más letras que dos columnas.
fn alphabet_index_rects(
    width: i32,
    height: i32,
    s: f32,
    letters: &[(usize, char)],
    cols: usize,
) -> Vec<(usize, char, Rect4)> {
    let size = 22.0 * s;
    let view_top = 66.0 * s;
    let view_bottom = height as f32 - (FOOTER_H + 8.0) * s;
    let view_h = view_bottom - view_top;
    if view_h < size || letters.is_empty() {
        return Vec::new();
    }
    let per_col = ((view_h / size).floor() as usize).max(1);
    if letters.len() > per_col * 2 {
        return Vec::new();
    }
    let view_right = width as f32 - 24.0 * s;
    let mut out = Vec::new();
    for (i, (vi, ch)) in letters.iter().enumerate() {
        let col = i / per_col;
        let row = i % per_col;
        let x = view_right - 6.0 * s - (col as f32 + 1.0) * size;
        let y = view_top + row as f32 * size;
        out.push((vi / cols.max(1), *ch, (x, y, size, size)));
    }
    out
}

/// Fila destino del índice alfabético bajo el punto (px, py).
fn alphabet_hit(rects: &[(usize, char, Rect4)], px: f32, py: f32) -> Option<usize> {
    rects.iter().find_map(|(row, _, (x, y, w, h))| {
        if px >= *x && px < *x + *w && py >= *y && py < *y + *h {
            Some(*row)
        } else {
            None
        }
    })
}

fn draw_launcher(
    canvas: &Canvas,
    st: &mut LauncherState,
    width: i32,
    height: i32,
    s: f32,
    glass: Option<&BitmapImage>,
    glass_alpha: u8,
) {
    #[cfg(feature = "test-harness")]
    {
        st.frame_icons = (0, 0);
    }
    let (bg, fg, sub, box_bg) = if st.light {
        (
            argb(255, 246, 246, 248),
            argb(255, 28, 28, 30),
            argb(255, 120, 120, 128),
            argb(255, 226, 226, 232),
        )
    } else {
        (
            argb(255, 40, 40, 44),
            argb(255, 236, 236, 240),
            argb(255, 150, 150, 160),
            argb(255, 56, 56, 62),
        )
    };
    let accent = argb(255, 10, 132, 255);
    canvas.clear(0, width, height);
    if let Some(img) = glass {
        // Cristal ligero (K): fondo difuminado capturado al abrir,
        // velo de color según la intensidad configurada.
        canvas
            .graphics()
            .draw_image_full(img, (0, 0, width, height));
        let (r, g, b) = if st.light {
            (246, 246, 248)
        } else {
            (40, 40, 44)
        };
        canvas.fill_rounded_rect(
            argb(glass_alpha, r, g, b),
            RectF {
                x: 0.0,
                y: 0.0,
                width: width as f32,
                height: height as f32,
            },
            18.0 * s,
        );
    }
    canvas.fill_rounded_rect(
        if glass.is_some() {
            argb(0, 0, 0, 0)
        } else {
            bg
        },
        RectF {
            x: 0.0,
            y: 0.0,
            width: width as f32,
            height: height as f32,
        },
        18.0 * s,
    );
    // Buscador superior y botón «…» de opciones.
    let bx = 24.0 * s;
    let by = 16.0 * s;
    let bw = width as f32 - 48.0 * s - 48.0 * s;
    canvas.fill_rounded_rect(
        box_bg,
        RectF {
            x: bx,
            y: by,
            width: bw,
            height: 34.0 * s,
        },
        10.0 * s,
    );
    let (cx, cy, r) = (bx + 18.0 * s, by + 17.0 * s, 6.0 * s);
    canvas.stroke_ellipse(
        sub,
        2.0 * s,
        (cx - r) as i32,
        (cy - r) as i32,
        (r * 2.0) as i32,
        (r * 2.0) as i32,
    );
    canvas.draw_line(
        sub,
        2.0 * s,
        (cx + r * 0.7) as i32,
        (cy + r * 0.7) as i32,
        (cx + r * 1.5) as i32,
        (cy + r * 1.5) as i32,
    );
    let qtext = if st.query.is_empty() {
        "Buscar aplicaciones"
    } else {
        &st.query
    };
    canvas.draw_text(
        qtext,
        FontKind::Regular,
        14.0 * s,
        RectF {
            x: bx + 32.0 * s,
            y: by + 6.0 * s,
            width: bw - 44.0 * s,
            height: 22.0 * s,
        },
        if st.query.is_empty() { sub } else { fg },
        false,
    );
    let (obx, oby, obw, obh) = options_button_rect(width, s);
    canvas.fill_rounded_rect(
        box_bg,
        RectF {
            x: obx,
            y: oby,
            width: obw,
            height: obh,
        },
        10.0 * s,
    );
    let dot = 1.8 * s;
    let dot_y = oby + obh / 2.0 - dot;
    for dx in [-7.0 * s, 0.0, 7.0 * s] {
        canvas.fill_ellipse(
            fg,
            (obx + obw / 2.0 + dx - dot) as i32,
            dot_y as i32,
            (dot * 2.0) as i32,
            (dot * 2.0) as i32,
        );
    }
    // Chips de categorías entre el buscador y la cuadrícula.
    let (rects, _chips_h) = chip_rects(st, width, s);
    for (chip, cx0, cy0, cw0, ch0) in &rects {
        let active = *chip == st.chip;
        canvas.fill_rounded_rect(
            if active { accent } else { box_bg },
            RectF {
                x: *cx0,
                y: *cy0,
                width: *cw0,
                height: *ch0,
            },
            ch0 / 2.0,
        );
        let label = match chip {
            Chip::All => "Todas".to_string(),
            Chip::Group(g) => category_label(g),
            Chip::Other => "Otras".to_string(),
            Chip::Recent => "Recientes".to_string(),
        };
        canvas.draw_text(
            &label,
            FontKind::Regular,
            12.5 * s,
            RectF {
                x: *cx0,
                y: cy0 + 6.0 * s,
                width: *cw0,
                height: 18.0 * s,
            },
            if active { argb(255, 255, 255, 255) } else { fg },
            true,
        );
    }
    // Sección Favoritos: encabezado, tiles anclados y leyenda
    // si no hay ninguno (solo explorando, sin búsqueda).
    if st.fav_visible() {
        let base = 66.0 * s + chip_rects(st, width, s).1;
        canvas.draw_text(
            "Favoritos",
            FontKind::SemiBold,
            13.5 * s,
            RectF {
                x: 24.0 * s,
                y: base + 6.0 * s,
                width: width as f32 - 48.0 * s,
                height: 20.0 * s,
            },
            fg,
            false,
        );
        if let Some((mx, my, mw, mh)) = fav_more_rect(st, width, s) {
            canvas.fill_rounded_rect(
                box_bg,
                RectF {
                    x: mx,
                    y: my,
                    width: mw,
                    height: mh,
                },
                8.0 * s,
            );
            canvas.draw_text(
                if st.show_all_pins {
                    "Ver menos"
                } else {
                    "Ver todos"
                },
                FontKind::Regular,
                12.0 * s,
                RectF {
                    x: mx,
                    y: my + 7.0 * s,
                    width: mw,
                    height: 18.0 * s,
                },
                fg,
                true,
            );
        }
        let tiles = fav_tile_rects(st, width, s);
        if tiles.is_empty() {
            canvas.draw_text(
                "Ancla apps con clic derecho",
                FontKind::Regular,
                12.5 * s,
                RectF {
                    x: 24.0 * s,
                    y: base + 36.0 * s,
                    width: width as f32 - 48.0 * s,
                    height: 20.0 * s,
                },
                sub,
                false,
            );
        }
        let favs_now = st.fav_entries();
        let name_of = |path: &str| -> String {
            favs_now
                .iter()
                .find(|(_, p)| p == path)
                .map(|(n, _)| n.clone())
                .unwrap_or_default()
        };
        for (path, tx0, ty0, tw0, _th0) in tiles {
            let isz = 48.0 * s;
            if let Some(img) = st.icon(&path) {
                canvas.graphics().draw_image_full(
                    img,
                    (
                        (tx0 + (tw0 - isz) / 2.0) as i32,
                        (ty0 + 10.0 * s) as i32,
                        isz as i32,
                        isz as i32,
                    ),
                );
            }
            canvas.draw_text_named_default(
                &name_of(&path),
                "Inter",
                11.5 * s,
                RectF {
                    x: tx0 + 6.0 * s,
                    y: ty0 + 64.0 * s,
                    width: tw0 - 12.0 * s,
                    height: 34.0 * s,
                },
                fg,
                true,
                false,
                false,
            );
        }
    }
    // Sección Recientes: encabezado + píldoras (máx. 4).
    if st.recent_visible() {
        let hy = 66.0 * s + chip_rects(st, width, s).1 + fav_block_h(st, width, s) + 6.0 * s;
        canvas.draw_text(
            "Recientes",
            FontKind::SemiBold,
            13.5 * s,
            RectF {
                x: 24.0 * s,
                y: hy,
                width: width as f32 - 48.0 * s,
                height: 20.0 * s,
            },
            fg,
            false,
        );
        for (path, px0, py0, pw0, ph0) in recent_pill_rects(st, width, s) {
            let name = st
                .recent
                .iter()
                .find(|(_, p)| p == &path)
                .map(|(name, _)| name.clone())
                .unwrap_or_default();
            canvas.fill_rounded_rect(
                box_bg,
                RectF {
                    x: px0,
                    y: py0,
                    width: pw0,
                    height: ph0,
                },
                10.0 * s,
            );
            let isz = 24.0 * s;
            if let Some(img) = st.icon(&path) {
                canvas.graphics().draw_image_full(
                    img,
                    (
                        (px0 + 8.0 * s) as i32,
                        (py0 + (ph0 - isz) / 2.0) as i32,
                        isz as i32,
                        isz as i32,
                    ),
                );
            }
            canvas.draw_text(
                &name,
                FontKind::Regular,
                12.5 * s,
                RectF {
                    x: px0 + 40.0 * s,
                    y: py0 + 9.0 * s,
                    width: pw0 - 48.0 * s,
                    height: 18.0 * s,
                },
                fg,
                false,
            );
        }
    }
    // Cuadrícula o lista.
    let top = grid_top(st, width, s);
    // Cabecera «Todas las aplicaciones» y botón de orden A-Z/Z-A.
    let heading_y = top - 36.0 * s;
    canvas.draw_text(
        "Todas las aplicaciones",
        FontKind::SemiBold,
        13.5 * s,
        RectF {
            x: 24.0 * s,
            y: heading_y + 6.0 * s,
            width: width as f32 - 48.0 * s - 96.0 * s,
            height: 20.0 * s,
        },
        fg,
        false,
    );
    let (ord_x, ord_y, ord_w, ord_h) = order_button_rect(width, s, top);
    canvas.fill_rounded_rect(
        box_bg,
        RectF {
            x: ord_x,
            y: ord_y,
            width: ord_w,
            height: ord_h,
        },
        8.0 * s,
    );
    let order_label = if st.reverse_order {
        "Z-A \u{2191}"
    } else {
        "A-Z \u{2193}"
    };
    canvas.draw_text(
        order_label,
        FontKind::Regular,
        12.0 * s,
        RectF {
            x: ord_x,
            y: ord_y + 7.0 * s,
            width: ord_w,
            height: 18.0 * s,
        },
        fg,
        true,
    );
    let cols = grid_cols(width, s);
    let cell_w = 110.0 * s;
    let cell_h = 108.0 * s;
    let show_groups = !st.list_view && st.query.trim().is_empty();
    let letters = if show_groups {
        group_letters(&st.entries, &st.filtered)
    } else {
        Vec::new()
    };
    let index_rects = if show_groups {
        alphabet_index_rects(width, height, s, &letters, cols)
    } else {
        Vec::new()
    };
    let start = if st.list_view {
        st.scroll_row
    } else {
        st.scroll_row * cols
    };
    let total = st.result_count();
    for vi in start..total {
        let (cx0, cy0, cw0, ch0) = if st.list_view {
            (
                24.0 * s,
                top + (vi - st.scroll_row) as f32 * 44.0 * s,
                width as f32 - 48.0 * s - 10.0 * s,
                44.0 * s,
            )
        } else {
            let row = vi / cols;
            let col = vi % cols;
            (
                24.0 * s + col as f32 * cell_w,
                top + (row - st.scroll_row) as f32 * cell_h,
                cell_w,
                cell_h,
            )
        };
        if cy0 + ch0 > height as f32 - (FOOTER_H + 8.0) * s {
            break;
        }
        let (title, path) = if vi < st.filtered.len() {
            let (t, p, _folder) = st.entries[st.filtered[vi]].clone();
            (t, p)
        } else if let Some((label, url)) = &st.web {
            (label.clone(), url.clone())
        } else {
            break;
        };
        if vi == st.selected {
            canvas.fill_rounded_rect(
                accent,
                RectF {
                    x: cx0 + 4.0 * s,
                    y: cy0 + 4.0 * s,
                    width: cw0 - 8.0 * s,
                    height: ch0 - 8.0 * s,
                },
                12.0 * s,
            );
        }
        let list_view = st.list_view;
        let web = vi >= st.filtered.len();
        let icon = if web { None } else { st.icon(&path) };
        if list_view {
            let isz = 32.0 * s;
            if let Some(img) = icon {
                canvas.graphics().draw_image_full(
                    img,
                    (
                        (cx0 + 12.0 * s) as i32,
                        (cy0 + (ch0 - isz) / 2.0) as i32,
                        isz as i32,
                        isz as i32,
                    ),
                );
            } else if web {
                let (mx, my, mr) = (cx0 + 12.0 * s + isz / 2.0, cy0 + ch0 / 2.0, 7.0 * s);
                canvas.stroke_ellipse(
                    sub,
                    2.0 * s,
                    (mx - mr) as i32,
                    (my - mr) as i32,
                    (mr * 2.0) as i32,
                    (mr * 2.0) as i32,
                );
            }
            canvas.draw_text_named_default(
                &title,
                "Inter",
                12.5 * s,
                RectF {
                    x: cx0 + 54.0 * s,
                    y: cy0 + 12.0 * s,
                    width: cw0 - 66.0 * s,
                    height: 20.0 * s,
                },
                if vi == st.selected {
                    argb(255, 255, 255, 255)
                } else {
                    fg
                },
                false,
                false,
                true,
            );
        } else {
            let isz = 48.0 * s;
            if let Some(img) = icon {
                canvas.graphics().draw_image_full(
                    img,
                    (
                        (cx0 + (cell_w - isz) / 2.0) as i32,
                        (cy0 + 10.0 * s) as i32,
                        isz as i32,
                        isz as i32,
                    ),
                );
            } else if web {
                // Celda web sin icono de Shell: lupa sencilla.
                let (mx, my, mr) = (
                    cx0 + cell_w / 2.0 - 3.0 * s,
                    cy0 + 10.0 * s + isz / 2.0 - 3.0 * s,
                    11.0 * s,
                );
                canvas.stroke_ellipse(
                    sub,
                    2.5 * s,
                    (mx - mr) as i32,
                    (my - mr) as i32,
                    (mr * 2.0) as i32,
                    (mr * 2.0) as i32,
                );
                canvas.draw_line(
                    sub,
                    2.5 * s,
                    (mx + mr * 0.7) as i32,
                    (my + mr * 0.7) as i32,
                    (mx + mr * 1.6) as i32,
                    (my + mr * 1.6) as i32,
                );
            }
            canvas.draw_text_named_default(
                &title,
                "Inter",
                11.5 * s,
                RectF {
                    x: cx0 + 6.0 * s,
                    y: cy0 + 64.0 * s,
                    width: cell_w - 12.0 * s,
                    height: 34.0 * s,
                },
                if vi == st.selected {
                    argb(255, 255, 255, 255)
                } else {
                    fg
                },
                true,
                false,
                false,
            );
        }
        if show_groups {
            if let Some(&(_, ch)) = letters.iter().find(|(idx, _)| *idx == vi) {
                let color = if vi == st.selected {
                    argb(255, 255, 255, 255)
                } else {
                    accent
                };
                canvas.draw_text(
                    &ch.to_string(),
                    FontKind::Regular,
                    12.0 * s,
                    RectF {
                        x: cx0 + 3.0 * s,
                        y: cy0,
                        width: 20.0 * s,
                        height: 22.0 * s,
                    },
                    color,
                    false,
                );
            }
        }
    }
    // Índice alfabético lateral (solo cuadrícula explorando).
    for (_row, ch, (ix, iy, iw, ih)) in &index_rects {
        canvas.draw_text(
            &ch.to_string(),
            FontKind::Regular,
            11.5 * s,
            RectF {
                x: *ix,
                y: *iy + 4.0 * s,
                width: *iw,
                height: *ih,
            },
            accent,
            true,
        );
    }
    // Pie: perfil (iniciales + nombre), Bloquear y Energía.
    let fy = height as f32 - FOOTER_H * s;
    canvas.fill_rect(
        if st.light {
            argb(255, 216, 216, 222)
        } else {
            argb(255, 70, 70, 78)
        },
        0,
        fy as i32,
        width,
        1,
    );
    let ((prx, pry, prw, prh), (lrx, lry, lrw, lrh), (gx, gy, gw, gh), (erx, ery, erw, erh)) =
        footer_rects(width, height, s);
    let d = 32.0 * s;
    canvas.fill_ellipse(
        accent,
        prx as i32,
        (pry + (prh - d) / 2.0) as i32,
        d as i32,
        d as i32,
    );
    canvas.draw_text(
        &user_initials(&st.user),
        FontKind::SemiBold,
        13.0 * s,
        RectF {
            x: prx,
            y: pry + (prh - d) / 2.0 + 7.0 * s,
            width: d,
            height: 18.0 * s,
        },
        argb(255, 255, 255, 255),
        true,
    );
    canvas.draw_text(
        &st.user,
        FontKind::Regular,
        13.0 * s,
        RectF {
            x: prx + d + 10.0 * s,
            y: pry + 9.0 * s,
            width: (prw - d - 10.0 * s).max(1.0),
            height: 20.0 * s,
        },
        fg,
        false,
    );
    for (label, bx, by, bw, bh) in [
        ("Bloquear", lrx, lry, lrw, lrh),
        ("Energía", erx, ery, erw, erh),
    ] {
        canvas.fill_rounded_rect(
            box_bg,
            RectF {
                x: bx,
                y: by,
                width: bw,
                height: bh,
            },
            10.0 * s,
        );
        canvas.draw_text(
            label,
            FontKind::Regular,
            13.0 * s,
            RectF {
                x: bx,
                y: by + 9.0 * s,
                width: bw,
                height: 20.0 * s,
            },
            fg,
            true,
        );
    }
    let gear = RectF {
        x: gx,
        y: gy,
        width: gw,
        height: gh,
    };
    canvas.fill_rounded_rect(box_bg, gear, 10.0 * s);
    if st.settings_hover {
        canvas.fill_rounded_rect(
            macdock_core::tokens::hover(st.light).to_u32_argb(),
            gear,
            10.0 * s,
        );
    }
    if st.settings_focus {
        canvas.stroke_rounded_rect(fg, 2.0 * s, gear, 10.0 * s);
    }
    canvas.draw_text_named_styled(
        crate::settings_window::SHORTCUT_GLYPH,
        "Segoe MDL2 Assets",
        15.0 * s,
        0,
        gear,
        fg,
        true,
        true,
    );
    if st.confirm.is_none() && (st.settings_hover || st.settings_focus) {
        crate::settings_window::draw_shortcut_hint(canvas, gear, width, s, st.light);
    }
    // Confirmación de energía (overlay, como en Ajustes).
    if let Some(kind) = st.confirm {
        let pw = 400.0 * s;
        let ph = 190.0 * s;
        let px0 = (width as f32 - pw) / 2.0;
        let py0 = (height as f32 - ph) / 2.0;
        canvas.fill_rounded_rect(
            if st.light {
                argb(255, 255, 255, 255)
            } else {
                argb(255, 56, 56, 62)
            },
            RectF {
                x: px0,
                y: py0,
                width: pw,
                height: ph,
            },
            12.0 * s,
        );
        canvas.draw_text(
            confirm_title(kind),
            FontKind::SemiBold,
            15.0 * s,
            RectF {
                x: px0 + 20.0 * s,
                y: py0 + 16.0 * s,
                width: pw - 40.0 * s,
                height: 24.0 * s,
            },
            fg,
            true,
        );
        let mut wrapped: Vec<String> = Vec::new();
        for para in confirm_text(kind).lines() {
            if para.is_empty() {
                wrapped.push(String::new());
                continue;
            }
            let mut cur = String::new();
            for word in para.split_whitespace() {
                if cur.len() + word.len() + 1 > 52 && !cur.is_empty() {
                    wrapped.push(std::mem::take(&mut cur));
                }
                if !cur.is_empty() {
                    cur.push(' ');
                }
                cur.push_str(word);
            }
            if !cur.is_empty() {
                wrapped.push(cur);
            }
        }
        for (i, line) in wrapped.iter().enumerate() {
            if line.is_empty() {
                continue;
            }
            canvas.draw_text(
                line,
                FontKind::Regular,
                12.0 * s,
                RectF {
                    x: px0 + 20.0 * s,
                    y: py0 + 52.0 * s + i as f32 * 18.0 * s,
                    width: pw - 40.0 * s,
                    height: 18.0 * s,
                },
                fg,
                true,
            );
        }
        for (label, bx) in [("Cancelar", px0 + 30.0 * s), ("Sí", px0 + pw - 130.0 * s)] {
            canvas.fill_rounded_rect(
                if label == "Sí" { accent } else { box_bg },
                RectF {
                    x: bx,
                    y: py0 + ph - 48.0 * s,
                    width: 100.0 * s,
                    height: 32.0 * s,
                },
                8.0 * s,
            );
            canvas.draw_text(
                label,
                FontKind::SemiBold,
                13.0 * s,
                RectF {
                    x: bx,
                    y: py0 + ph - 41.0 * s,
                    width: 100.0 * s,
                    height: 20.0 * s,
                },
                if label == "Sí" {
                    argb(255, 255, 255, 255)
                } else {
                    fg
                },
                true,
            );
        }
    }
    if st.catalog_failed {
        let nr = RectF {
            x: width as f32 / 2.0 - 180.0 * s,
            y: height as f32 / 2.0 - 16.0 * s,
            width: 360.0 * s,
            height: 32.0 * s,
        };
        canvas.fill_rounded_rect(box_bg, nr, 16.0 * s);
        canvas.draw_text(
            "Catálogo no disponible · Reintentar",
            FontKind::SemiBold,
            13.0 * s,
            nr,
            fg,
            true,
        );
    }
}

struct CatalogData {
    entries: Vec<(String, String, String)>,
    hidden_tools: HashSet<String>,
    groups: Vec<String>,
    recent: Vec<(String, String)>,
}

fn launcher_icon(path: &str, size: i32) -> Option<icon_cache::Pixels> {
    #[cfg(feature = "test-harness")]
    launcher_probe::delay_icon();
    macdock_native::shell_com::shell_icon(path, size, 4)
}

type IconReply = (String, Option<icon_cache::Pixels>);

fn accept_launcher_icons(
    receive: std::sync::mpsc::Receiver<IconReply>,
    state: &mut LauncherState,
) -> Option<std::sync::mpsc::Receiver<IconReply>> {
    use std::sync::mpsc::TryRecvError;
    loop {
        match receive.try_recv() {
            Ok((path, Some((w, h, pixels)))) => {
                if let Some(image) = BitmapImage::from_argb_pixels(w, h, &pixels) {
                    state.icons.insert(path, Some(image));
                    state.dirty = true;
                }
            }
            Ok((_, None)) => {}
            Err(TryRecvError::Empty) => return Some(receive),
            Err(TryRecvError::Disconnected) => return None,
        }
    }
}

fn neighbor_icons(st: &LauncherState, width: i32, height: i32, scale: f32) -> Vec<String> {
    let cols = if st.list_view {
        1
    } else {
        grid_cols(width, scale)
    };
    let row_height = if st.list_view { 44.0 } else { 108.0 } * scale;
    let bottom = height as f32 - (FOOTER_H + 8.0) * scale;
    let rows = ((bottom - grid_top(st, width, scale)) / row_height) as usize;
    let page = rows * cols;
    let count = st.filtered.len();
    let start = (st.scroll_row * cols).min(count);
    let end = (start + page).min(count);
    st.filtered[start.saturating_sub(page)..start]
        .iter()
        .chain(&st.filtered[end..(end + page).min(count)])
        .map(|&index| &st.entries[index].1)
        .filter(|path| !st.icons.contains_key(*path))
        .cloned()
        .collect()
}

fn system_tool(folder: &str, target: &str, windows: &str) -> bool {
    const SYSTEM_FOLDERS: &[&str] = &[
        "accessibility",
        "accesibilidad",
        "facilidad de acceso",
        "ease of access",
        "accessories",
        "accesorios",
        "windows accessories",
        "accesorios de windows",
        "administrative tools",
        "herramientas administrativas",
        "windows administrative tools",
        "system tools",
        "herramientas del sistema",
        "windows system",
        "sistema windows",
        "systemprogramme",
        "zubehör",
        "verwaltung",
        "outils système",
        "accessoires",
        "outils d'administration",
    ];
    let target = target.to_lowercase();
    let windows = windows.trim_end_matches('\\').to_lowercase();
    SYSTEM_FOLDERS.contains(&folder.to_lowercase().as_str())
        || target.ends_with(".msc")
        || target.ends_with(".cpl")
        || (!windows.is_empty()
            && (target.starts_with(&format!("{windows}\\system32\\"))
                || target.starts_with(&format!("{windows}\\syswow64\\"))
                || target == format!("{windows}\\regedit.exe")
                || target == format!("{windows}\\explorer.exe")))
}

fn app_name_matches(display: &str, path: &str, query: &str) -> bool {
    display.to_lowercase().contains(query)
        || path
            .rsplit(['\\', '/'])
            .next()
            .is_some_and(|name| name.to_lowercase().contains(query))
}

fn shortcut_name_stamp(path: &Path) -> Option<String> {
    let stamp = |metadata: std::fs::Metadata| {
        let modified = metadata
            .modified()
            .ok()?
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?;
        Some(format!("{}:{}", metadata.len(), modified.as_nanos()))
    };
    let link = stamp(path.metadata().ok()?)?;
    let folder = path.parent()?.join("desktop.ini");
    let resources = folder.metadata().ok().and_then(stamp).unwrap_or_default();
    Some(format!("{link}:{resources}"))
}

fn localize_shortcuts(
    entries: &mut [(String, String, String)],
    cache_file: &Path,
    ui_language: u16,
    write_cache: bool,
    shell_name: impl Fn(&str) -> Option<String>,
) {
    const MAX_CACHE: u64 = 512 * 1024;
    let header = format!("1:{ui_language}");
    let raw = cache_file
        .metadata()
        .ok()
        .filter(|file| file.len() <= MAX_CACHE)
        .and_then(|_| std::fs::read_to_string(cache_file).ok())
        .unwrap_or_default();
    let mut lines = raw.lines();
    let cached: HashMap<_, _> = if lines.next() == Some(header.as_str()) {
        lines
            .filter_map(|line| {
                let mut fields = line.splitn(3, '\t');
                let (path, stamp, name) = (fields.next()?, fields.next()?, fields.next()?);
                (!name.is_empty()).then_some((path, (stamp, name)))
            })
            .collect()
    } else {
        HashMap::new()
    };
    let mut updated = header + "\n";
    for (display, path, _) in entries {
        let stamp = shortcut_name_stamp(Path::new(path));
        let resolved = cached
            .get(path.as_str())
            .filter(|(saved, _)| stamp.as_deref() == Some(*saved))
            .map(|(_, name)| (*name).to_owned())
            .or_else(|| shell_name(path));
        let Some(name) = resolved.filter(|name| !name.trim().is_empty()) else {
            continue;
        };
        *display = name;
        if let Some(stamp) = stamp.filter(|_| {
            write_cache
                && !path.chars().any(char::is_control)
                && !display.chars().any(char::is_control)
        }) {
            use std::fmt::Write;
            let _ = writeln!(updated, "{path}\t{stamp}\t{display}");
        }
    }
    if write_cache && updated.len() as u64 <= MAX_CACHE && updated != raw {
        let _ = std::fs::write(cache_file, updated);
    }
}

use std::fmt::Write as _;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;

const CATALOG_CACHE: &str = "lanzador-catalogo.txt";
const CATALOG_CACHE_MAX: u64 = 2 * 1024 * 1024;
const CATALOG_CACHE_VERSION: &str = "2";

fn catalog_roots(data_dir: &str) -> Vec<(String, bool)> {
    let mut dirs = Vec::new();
    if let Ok(pd) = std::env::var("ProgramData") {
        dirs.push((format!(r"{pd}\Microsoft\Windows\Start Menu\Programs"), true));
    }
    if let Ok(ad) = std::env::var("APPDATA") {
        dirs.push((format!(r"{ad}\Microsoft\Windows\Start Menu\Programs"), true));
    }
    if let Some(desktop) = macdock_native::desktop_folder() {
        dirs.push((desktop.to_string_lossy().into_owned(), false));
    }
    dirs.push((format!(r"{data_dir}\Apps"), false));
    dirs
}

fn catalog_stamp(data_dir: &str) -> String {
    fn walk(dir: &str, deep: bool, depth: usize, hasher: &mut impl Hasher) {
        let Ok(reader) = std::fs::read_dir(dir) else {
            return;
        };
        let mut children: Vec<PathBuf> = reader.flatten().map(|entry| entry.path()).collect();
        children.sort();
        for path in children {
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            let is_dir = meta.file_type().is_dir();
            if !is_dir
                && !path.extension().is_some_and(|ext| {
                    ext.eq_ignore_ascii_case("lnk") || ext.eq_ignore_ascii_case("url")
                })
            {
                continue;
            }
            if !is_dir {
                path.to_string_lossy().hash(hasher);
                meta.len().hash(hasher);
            }
            meta.modified()
                .ok()
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|elapsed| elapsed.as_nanos())
                .hash(hasher);
            if is_dir && !meta.file_type().is_symlink() && deep && depth <= 6 {
                walk(&path.to_string_lossy(), deep, depth + 1, hasher);
            }
        }
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for (root, deep) in catalog_roots(data_dir) {
        root.hash(&mut hasher);
        Path::new(&root).is_dir().hash(&mut hasher);
        walk(&root, deep, 0, &mut hasher);
    }
    format!("{:016x}", hasher.finish())
}

fn cache_stamp_from_header(header: &str, language: u16, show_system_tools: bool) -> Option<&str> {
    let mut fields = header.split('\t');
    if fields.next()? != CATALOG_CACHE_VERSION || fields.next()? != language.to_string() {
        return None;
    }
    let stamp = fields.next()?;
    let tools = if show_system_tools { "1" } else { "0" };
    (fields.next()? == tools && fields.next().is_none()).then_some(stamp)
}

fn read_catalog_cache_fast(
    data_dir: &str,
    show_system_tools: bool,
) -> Option<(CatalogData, String)> {
    let language = macdock_native::shell_com::user_ui_language();
    let path = Path::new(data_dir).join(CATALOG_CACHE);
    let meta = std::fs::metadata(&path).ok()?;
    if meta.len() > CATALOG_CACHE_MAX {
        return None;
    }
    let text = std::fs::read_to_string(&path).ok()?;
    let mut lines = text.lines();
    let stamp = cache_stamp_from_header(lines.next()?, language, show_system_tools)?.to_owned();
    let mut entries = Vec::new();
    let mut hidden_tools = HashSet::new();
    for line in lines {
        let mut fields = line.split('\t');
        match fields.next()? {
            "E" => {
                let name = fields.next()?.to_owned();
                let entry_path = fields.next()?.to_owned();
                let folder = fields.next()?.to_owned();
                if fields.next().is_some() || name.is_empty() || entry_path.is_empty() {
                    return None;
                }
                entries.push((name, entry_path, folder));
            }
            "H" => {
                let hidden = fields.next()?;
                if fields.next().is_some() || hidden.is_empty() {
                    return None;
                }
                hidden_tools.insert(hidden.to_owned());
            }
            _ => return None,
        }
    }
    let grouped: Vec<_> = entries
        .iter()
        .filter(|(_, path, _)| !hidden_tools.contains(path))
        .cloned()
        .collect();
    let groups = launcher_groups(&grouped);
    let recent = resolve_recent_paths(&entries, data_dir);
    Some((
        CatalogData {
            entries,
            hidden_tools,
            groups,
            recent,
        },
        stamp,
    ))
}

#[allow(dead_code)]
fn read_catalog_cache(data_dir: &str, show_system_tools: bool) -> Option<CatalogData> {
    let (data, stamp) = read_catalog_cache_fast(data_dir, show_system_tools)?;
    (stamp == catalog_stamp(data_dir)).then_some(data)
}

fn write_catalog_cache(data_dir: &str, data: &CatalogData, show_system_tools: bool) {
    let cache_file = Path::new(data_dir).join(CATALOG_CACHE);
    let language = macdock_native::shell_com::user_ui_language();
    let stamp = catalog_stamp(data_dir);
    let tools = u8::from(show_system_tools);
    let mut text = format!("{CATALOG_CACHE_VERSION}\t{language}\t{stamp}\t{tools}\n");
    for (name, path, folder) in &data.entries {
        if [name, path, folder]
            .iter()
            .any(|value| value.contains(['\t', '\n', '\r']))
        {
            let _ = std::fs::remove_file(&cache_file);
            return;
        }
        let _ = writeln!(text, "E\t{name}\t{path}\t{folder}");
    }
    for hidden in &data.hidden_tools {
        if hidden.contains(['\t', '\n', '\r']) {
            let _ = std::fs::remove_file(&cache_file);
            return;
        }
        let _ = writeln!(text, "H\t{hidden}");
    }
    if text.len() as u64 > CATALOG_CACHE_MAX {
        let _ = std::fs::remove_file(&cache_file);
        return;
    }
    let pending = Path::new(data_dir).join("lanzador-catalogo.tmp");
    if std::fs::write(&pending, text).is_ok() {
        let _ = std::fs::rename(&pending, &cache_file);
    }
}

fn load_catalog(data_dir: &str, show_system_tools: bool, write_cache: bool) -> CatalogData {
    let mut entries = crate::collect_shortcuts(data_dir);
    if !crate::stability_fixture() {
        use macdock_native::shell_com::{shortcut_display_name, user_ui_language};
        localize_shortcuts(
            &mut entries,
            &Path::new(data_dir).join("lanzador-nombres.txt"),
            user_ui_language(),
            write_cache,
            shortcut_display_name,
        );
    }
    let windows = std::env::var("WINDIR").unwrap_or_default();
    let hidden_tools = if show_system_tools {
        HashSet::new()
    } else {
        entries
            .iter()
            .filter_map(|(_, path, folder)| {
                let tool = system_tool(folder, path, &windows)
                    || (path.to_ascii_lowercase().ends_with(".lnk")
                        && macdock_native::shell_com::read_lnk(Path::new(path))
                            .is_some_and(|(target, _, _)| system_tool(folder, &target, &windows)));
                tool.then(|| path.clone())
            })
            .collect()
    };
    let mut category_names = HashMap::new();
    for (_, path, folder) in entries
        .iter_mut()
        .filter(|(_, _, folder)| !folder.is_empty())
    {
        let Some(directory) = Path::new(path).ancestors().skip(1).find(|ancestor| {
            ancestor
                .file_name()
                .is_some_and(|name| name == folder.as_str())
        }) else {
            continue;
        };
        let name = category_names
            .entry(directory.to_owned())
            .or_insert_with(|| {
                macdock_native::shell_com::shortcut_display_name(&directory.to_string_lossy())
                    .unwrap_or_else(|| folder.clone())
            });
        folder.clone_from(name);
    }
    let packaged = if crate::stability_fixture() {
        Vec::new()
    } else {
        macdock_native::shell_com::packaged_apps().unwrap_or_default()
    };
    merge_packaged(&mut entries, &packaged);
    let grouped: Vec<_> = entries
        .iter()
        .filter(|(_, path, _)| !hidden_tools.contains(path))
        .cloned()
        .collect();
    let groups = launcher_groups(&grouped);
    let recent = resolve_recent_paths(&entries, data_dir);
    let data = CatalogData {
        entries,
        hidden_tools,
        groups,
        recent,
    };
    if write_cache && !crate::stability_fixture() {
        write_catalog_cache(data_dir, &data, show_system_tools);
    }
    data
}

/// Recientes resueltos contra el catálogo conocido (o el archivo si
/// existe), en orden guardado. Con catálogo vacío (esqueleto inicial)
/// solo entran los que existen en disco.
fn resolve_recent_paths(
    entries: &[(String, String, String)],
    data_dir: &str,
) -> Vec<(String, String)> {
    read_recent_paths(data_dir)
        .into_iter()
        .filter_map(|p| {
            if let Some((n, ep, _)) = entries
                .iter()
                .find(|(_, ep, _)| ep.eq_ignore_ascii_case(&p))
            {
                Some((n.clone(), ep.clone()))
            } else if Path::new(&p).exists() {
                let n = Path::new(&p)
                    .file_stem()
                    .map(|v| v.to_string_lossy().into_owned())
                    .unwrap_or_else(|| p.clone());
                Some((n, p))
            } else {
                None
            }
        })
        .collect()
}

/// Lanzador del runtime: panel centrado (`layout_bounds` del
/// modelo) con buscador y cuadrícula; Enter/clic abre y cierra.
pub fn run_launcher_window(
    data_dir: &str,
    other_open: &dyn Fn() -> bool,
    request_settings: &dyn Fn(),
    take_reopen: &dyn Fn() -> bool,
    take_win_toggle: &dyn Fn() -> bool,
) -> i32 {
    let opened_at = std::time::Instant::now();
    let _ = std::fs::create_dir_all(data_dir);
    let monitors: Vec<macdock_core::geometry::MonitorGeometry> = macdock_native::monitors()
        .iter()
        .map(|m| macdock_core::geometry::MonitorGeometry {
            bounds: macdock_core::geometry::Rect {
                x: m.bounds.left,
                y: m.bounds.top,
                w: m.bounds.right - m.bounds.left,
                h: m.bounds.bottom - m.bounds.top,
            },
            work: macdock_core::geometry::Rect {
                x: m.work.left,
                y: m.work.top,
                w: m.work.right - m.work.left,
                h: m.work.bottom - m.work.top,
            },
            scale: m.scale(),
            primary: m.primary,
        })
        .collect();
    let (wl, wt, ww, wh, scale0) = crate::primary_work();
    #[cfg(feature = "test-harness")]
    let matrix_case = launcher_probe::matrix_case();
    #[cfg(feature = "test-harness")]
    let (monitors, scale0) = if let Some((scale, _)) = matrix_case {
        let mut monitors = monitors;
        for monitor in &mut monitors {
            monitor.scale = scale;
        }
        (monitors, scale)
    } else {
        (monitors, scale0)
    };
    let center_pt = (wl + ww / 2, wt + wh / 2);
    let (rect, scale) =
        macdock_launcher::layout_bounds(&monitors, center_pt.0, center_pt.1, scale0);
    let (x, y, width, height) = if rect.w > 0 {
        (rect.x, rect.y, rect.w, rect.h)
    } else {
        let w = (820.0 * scale0) as i32;
        let h = (640.0 * scale0) as i32;
        (wl + (ww - w) / 2, wt + (wh - h) / 2, w, h)
    };
    // Cristal líquido del Lanzador (config del juez): la captura y
    // el desenfoque van al trabajador (Ola S); aquí solo van los
    // parámetros. Hasta que llegue, la ventana se pinta sólida.
    let cfg = crate::load_or_create_config(data_dir);
    use crate::glass_engine::{GlassMode, GlassProfile};
    let mode = crate::glass_engine::mode(&cfg, macdock_core::glass::Surface::Launcher);
    let glass_alpha: u8 = if mode != GlassMode::Static {
        (cfg.lanzador_vidrio_intensidad.clamp(0, 100) as u32 * 255 / 100) as u8
    } else {
        0
    };
    let mut glass_img: Option<BitmapImage> = None;
    // Esqueleto (Ola S): el catálogo se carga en el trabajador tras
    // mostrar la ventana; recientes/favoritos se resuelven al llegar.
    let entries: Vec<(String, String, String)> = Vec::new();
    let groups: Vec<String> = Vec::new();
    let recent = Vec::new();
    let hidden_recent = Path::new(data_dir)
        .join("lanzador-ocultar-recientes.txt")
        .exists();
    // Anclados: siembra única si el juez la tenía activa y aún
    // no hay archivo; si no, lectura del guardado.
    let pins_file = Path::new(data_dir).join("lanzador-anclados.txt");
    let mut pending_seed = cfg.lanzador_anclados_iniciales && !pins_file.exists();
    let pins = if pins_file.exists() {
        read_path_list(data_dir, "lanzador-anclados.txt", 96)
    } else {
        Vec::new()
    };
    let show_categories = cfg.lanzador_categorias;
    let show_system_tools = cfg.lanzador_herramientas;
    let light = macdock_native::registry::system_uses_light_theme();
    #[cfg(feature = "test-harness")]
    let light = matrix_case.map_or(light, |(_, light)| light);
    let mut state = LauncherState {
        entries,
        filtered: Vec::new(),
        query: String::new(),
        selected: 0,
        scroll_row: 0,
        icons: HashMap::new(),
        icon_requests: Vec::new(),
        #[cfg(feature = "test-harness")]
        frame_icons: (0, 0),
        catalog_failed: false,
        pending_catalog_retry: false,
        light,
        closed: false,
        dirty: true,
        pending_open: None,
        #[cfg(feature = "herramientas-elevadas")]
        pending_runas: None,
        groups,
        show_categories,
        hidden_tools: HashSet::new(),
        chip: Chip::All,
        web_engine: cfg.lanzador_buscador_web,
        web: None,
        recent,
        hidden_recent,
        pins,
        show_all_pins: false,
        list_view: false,
        reverse_order: false,
        user: std::env::var("USERNAME").unwrap_or_else(|_| "Usuario".into()),
        settings_hover: false,
        settings_focus: false,
        pending_settings: false,
        confirm: None,
        pending_power: None,
        pending_power_menu: None,
        pending_options_menu: None,
        pending_item_menu: None,
    };
    state.refilter();
    let state = Rc::new(RefCell::new(state));
    let state_handler = state.clone();
    #[cfg(feature = "test-harness")]
    let probe_pending = Rc::new(std::cell::Cell::new(false));
    #[cfg(feature = "test-harness")]
    let probe_handler = probe_pending.clone();
    let cols0 = grid_cols(width, scale);
    let Some(mut window) = LayeredWindow::create(
        "MacDockLauncher",
        "Lanzador de EDRIONYX",
        x,
        y,
        width,
        height,
        Box::new(move |hwnd, msg, w, l| {
            #[cfg(feature = "test-harness")]
            if msg == launcher_probe::PING {
                if w == 1
                    && l != 0
                    && macdock_native::win32::window_process_id(l) == std::process::id()
                {
                    activate_window(l);
                }
                probe_handler.set(true);
                return Some(0);
            }
            if msg == WM_LBUTTONDOWN {
                // Activar puede entregar mensajes síncronos al mismo manejador.
                activate_window(hwnd);
            }
            let mut st = state_handler.try_borrow_mut().ok()?;
            let px = (l & 0xFFFF) as i16 as i32 as f32;
            let py = ((l >> 16) & 0xFFFF) as i16 as i32 as f32;
            let cell_at = |st: &LauncherState| -> Option<usize> {
                let top = grid_top(st, width, scale);
                if py < top || px < 24.0 * scale {
                    return None;
                }
                let vi = if st.list_view {
                    if px > width as f32 - 24.0 * scale - 10.0 * scale {
                        return None;
                    }
                    st.scroll_row + ((py - top) / (44.0 * scale)) as usize
                } else {
                    let col = ((px - 24.0 * scale) / (110.0 * scale)) as usize;
                    if col >= cols0 {
                        return None;
                    }
                    let row = st.scroll_row + ((py - top) / (108.0 * scale)) as usize;
                    row * cols0 + col
                };
                if vi < st.result_count() {
                    Some(vi)
                } else {
                    None
                }
            };
            match msg {
                WM_CLOSE => {
                    st.closed = true;
                    Some(0)
                }
                0x0200 | 0x02A3 => {
                    let (_, _, (gx, gy, gw, gh), _) = footer_rects(width, height, scale);
                    let hover = msg == 0x0200
                        && st.confirm.is_none()
                        && px >= gx
                        && px < gx + gw
                        && py >= gy
                        && py < gy + gh;
                    if hover && !st.settings_hover {
                        macdock_native::window::track_mouse_leave(hwnd);
                    }
                    st.dirty |= hover != st.settings_hover;
                    st.settings_hover = hover;
                    Some(0)
                }
                WM_LBUTTONDOWN => {
                    st.dirty = true;
                    st.settings_focus = false;
                    // Aviso «no disponible» (P2): clic reintenta.
                    if st.catalog_failed {
                        let cx0 = width as f32 / 2.0 - 180.0 * scale;
                        let cy0 = height as f32 / 2.0 - 16.0 * scale;
                        if px >= cx0
                            && px < cx0 + 360.0 * scale
                            && py >= cy0
                            && py < cy0 + 32.0 * scale
                        {
                            st.pending_catalog_retry = true;
                            return Some(0);
                        }
                    }
                    // Confirmación de energía abierta: solo Sí/No.
                    if let Some(kind) = st.confirm {
                        let pw = 400.0 * scale;
                        let ph = 190.0 * scale;
                        let px0 = (width as f32 - pw) / 2.0;
                        let py0 = (height as f32 - ph) / 2.0;
                        let by = py0 + ph - 48.0 * scale;
                        let in_btn = |bx: f32| {
                            px >= bx
                                && px < bx + 100.0 * scale
                                && py >= by
                                && py < by + 32.0 * scale
                        };
                        if in_btn(px0 + 30.0 * scale) {
                            st.confirm = None;
                        } else if in_btn(px0 + pw - 130.0 * scale) {
                            st.confirm = None;
                            st.pending_power = Some(kind);
                        }
                        return Some(0);
                    }
                    // Botón «…» de opciones, a la derecha del buscador.
                    let (obx, oby, obw, obh) = options_button_rect(width, scale);
                    if px >= obx && px < obx + obw && py >= oby && py < oby + obh {
                        st.pending_options_menu =
                            Some((x + obx as i32, y + oby as i32 + obh as i32));
                        return Some(0);
                    }
                    // Botón A-Z/Z-A de la cabecera de aplicaciones.
                    let (ord_x, ord_y, ord_w, ord_h) =
                        order_button_rect(width, scale, grid_top(&st, width, scale));
                    if px >= ord_x && px < ord_x + ord_w && py >= ord_y && py < ord_y + ord_h {
                        st.reverse_order = !st.reverse_order;
                        st.refilter();
                        return Some(0);
                    }
                    // Índice alfabético lateral: salta a la fila de la letra.
                    if !st.list_view && st.query.trim().is_empty() {
                        let letters = group_letters(&st.entries, &st.filtered);
                        let rects = alphabet_index_rects(width, height, scale, &letters, cols0);
                        if let Some(row) = alphabet_hit(&rects, px, py) {
                            st.scroll_row = row;
                            return Some(0);
                        }
                    }
                    // Pie: perfil, Bloquear, Energía.
                    {
                        let (
                            (prx, pry, prw, prh),
                            (lrx, lry, lrw, lrh),
                            (gx, gy, gw, gh),
                            (erx, ery, erw, erh),
                        ) = footer_rects(width, height, scale);
                        let in_r = |rx: f32, ry: f32, rw: f32, rh: f32| {
                            px >= rx && px < rx + rw && py >= ry && py < ry + rh
                        };
                        if in_r(prx, pry, prw, prh) {
                            st.pending_open = Some(("ms-settings:yourinfo".to_string(), false));
                            return Some(0);
                        }
                        if in_r(lrx, lry, lrw, lrh) {
                            st.pending_power = Some(PowerKind::Lock);
                            return Some(0);
                        }
                        if in_r(gx, gy, gw, gh) {
                            st.pending_settings = true;
                            st.closed = true;
                            return Some(0);
                        }
                        if in_r(erx, ery, erw, erh) {
                            st.pending_power_menu =
                                Some((x + erx as i32, y + ery as i32 - (170.0 * scale) as i32));
                            return Some(0);
                        }
                        if py >= height as f32 - FOOTER_H * scale {
                            return Some(0);
                        }
                    }
                    // Chips de categorías primero.
                    for (chip, cx0, cy0, cw0, ch0) in chip_rects(&st, width, scale).0 {
                        if px >= cx0 && px < cx0 + cw0 && py >= cy0 && py < cy0 + ch0 {
                            if chip == Chip::Recent {
                                // Salto a la sección (sin filtrar).
                                st.scroll_row = 0;
                            } else {
                                st.chip = chip;
                                st.refilter();
                            }
                            return Some(0);
                        }
                    }
                    // Píldoras de Recientes: un clic abre.
                    for (path, px0, py0, pw0, ph0) in recent_pill_rects(&st, width, scale) {
                        if px >= px0 && px < px0 + pw0 && py >= py0 && py < py0 + ph0 {
                            st.pending_open = Some((path, true));
                            return Some(0);
                        }
                    }
                    // Favoritos: «Ver todos» y tiles (un clic abre).
                    if let Some((mx, my, mw, mh)) = fav_more_rect(&st, width, scale) {
                        if px >= mx && px < mx + mw && py >= my && py < my + mh {
                            st.show_all_pins = !st.show_all_pins;
                            return Some(0);
                        }
                    }
                    for (path, tx0, ty0, tw0, th0) in fav_tile_rects(&st, width, scale) {
                        if px >= tx0 && px < tx0 + tw0 && py >= ty0 && py < ty0 + th0 {
                            st.pending_open = Some((path, true));
                            return Some(0);
                        }
                    }
                    if let Some(vi) = cell_at(&st) {
                        st.selected = vi;
                        // Un clic abre, como `Activate` al soltar en
                        // `LauncherSurface.cs`.
                        let app = vi < st.filtered.len();
                        st.pending_open = st.open_target(vi).map(|p| (p, app));
                    }
                    Some(0)
                }
                WM_RBUTTONUP => {
                    st.dirty = true;
                    if st.confirm.is_some() || py >= height as f32 - FOOTER_H * scale {
                        return Some(0);
                    }
                    // Menú contextual de la celda (Favoritos, Recientes o
                    // cuadrícula), como `ShowItemMenu` del juez.
                    let as_target = |path: &str| MenuTarget {
                        path: path.to_string(),
                        packaged: macdock_native::shell_com::packaged_path_valid(path),
                        app: true,
                        file: false,
                    };
                    let mut target: Option<MenuTarget> = None;
                    for (path, tx0, ty0, tw0, th0) in fav_tile_rects(&st, width, scale) {
                        if px >= tx0 && px < tx0 + tw0 && py >= ty0 && py < ty0 + th0 {
                            target = Some(as_target(&path));
                            break;
                        }
                    }
                    if target.is_none() {
                        for (path, px0, py0, pw0, ph0) in recent_pill_rects(&st, width, scale) {
                            if px >= px0 && px < px0 + pw0 && py >= py0 && py < py0 + ph0 {
                                target = Some(as_target(&path));
                                break;
                            }
                        }
                    }
                    if target.is_none() {
                        if let Some(vi) = cell_at(&st) {
                            if vi < st.filtered.len() {
                                let p = st.entries[st.filtered[vi]].1.clone();
                                target = Some(as_target(&p));
                            } else if let Some((_, url)) = &st.web {
                                target = Some(MenuTarget {
                                    path: url.clone(),
                                    packaged: false,
                                    app: false,
                                    file: local_file(url),
                                });
                            }
                        }
                    }
                    if let Some(t) = target {
                        st.pending_item_menu = Some((x + px as i32, y + py as i32, t));
                    }
                    Some(0)
                }
                WM_MOUSEWHEEL => {
                    let d = ((w >> 16) & 0xFFFF) as i16 as i32;
                    st.dirty = true;
                    if st.confirm.is_some() {
                        return Some(0);
                    }
                    if d > 0 {
                        st.scroll_row = st.scroll_row.saturating_sub(1);
                    } else {
                        let per_row = if st.list_view { 1 } else { cols0.max(1) };
                        let max_row = st.result_count().div_ceil(per_row).saturating_sub(1);
                        st.scroll_row = (st.scroll_row + 1).min(max_row);
                    }
                    Some(0)
                }
                WM_KEYDOWN => {
                    st.dirty = true;
                    // Confirmación modal: Esc y Enter cancelan
                    // (Enter sobre Cancelar es el valor por defecto
                    // del diálogo del juez); el resto no pasa.
                    if st.confirm.is_some() || st.closed {
                        if w == 0x1B || w == 0x0D {
                            st.confirm = None;
                        }
                        return Some(0);
                    }
                    if w == 9 {
                        st.settings_focus = !st.settings_focus;
                        return Some(0);
                    }
                    if st.settings_focus {
                        if matches!(w, 13 | 32) {
                            st.pending_settings = true;
                            st.closed = true;
                            return Some(0);
                        }
                        st.settings_focus = false;
                        if w == 0x1B {
                            return Some(0);
                        }
                    }
                    let cols = if st.list_view { 1 } else { cols0.max(1) };
                    let rows_visible =
                        (((height as f32 - grid_top(&st, width, scale) - FOOTER_H * scale)
                            / grid_row_h(&st, scale)) as usize)
                            .max(1);
                    let fix_scroll = |st: &mut LauncherState| {
                        let row = st.selected / cols;
                        if row < st.scroll_row {
                            st.scroll_row = row;
                        } else if row >= st.scroll_row + rows_visible {
                            st.scroll_row = row + 1 - rows_visible;
                        }
                    };
                    match w {
                        0x1B => {
                            if st.confirm.is_some() {
                                st.confirm = None;
                            } else if !st.query.is_empty() {
                                st.query.clear();
                                st.refilter();
                            } else {
                                st.closed = true;
                            }
                        }
                        0x08 => {
                            st.query.pop();
                            st.refilter();
                        }
                        0x0D => {
                            let app = st.selected < st.filtered.len();
                            st.pending_open = st.open_target(st.selected).map(|p| (p, app));
                        }
                        0x24 => st.selected = 0,
                        0x23 => {
                            if st.result_count() > 0 {
                                st.selected = st.result_count() - 1;
                            }
                        }
                        0x25 => st.selected = st.selected.saturating_sub(1),
                        0x27 => {
                            if st.selected + 1 < st.result_count() {
                                st.selected += 1;
                            }
                        }
                        0x26 => st.selected = st.selected.saturating_sub(cols),
                        0x28 => {
                            if st.result_count() > 0 {
                                st.selected = (st.selected + cols).min(st.result_count() - 1);
                            }
                        }
                        0x21 => st.selected = st.selected.saturating_sub(cols * 3),
                        0x22 if st.result_count() > 0 => {
                            st.selected = (st.selected + cols * 3).min(st.result_count() - 1);
                        }
                        _ => {}
                    }
                    fix_scroll(&mut st);
                    Some(0)
                }
                WM_CHAR => {
                    st.dirty = true;
                    if st.confirm.is_some() || st.closed {
                        return Some(0);
                    }
                    let c = char::from_u32(w as u32).unwrap_or('\0');
                    if !c.is_control() {
                        st.query.push(c);
                        st.refilter();
                    }
                    Some(0)
                }
                _ => None,
            }
        }),
    ) else {
        return 1;
    };
    #[cfg(feature = "test-harness")]
    let probe = launcher_probe::start(data_dir, window.hwnd(), opened_at);
    let Some(dc) = window.dc() else {
        window.destroy();
        return 1;
    };
    let Some(canvas) = Canvas::from_hdc(dc) else {
        window.destroy();
        return 1;
    };
    let glass_wda = mode != GlassMode::Static
        && macdock_native::win32::set_window_display_affinity(window.hwnd(), 0x11);
    let icon_size = (48.0 * scale).round().clamp(48.0, 96.0) as i32;
    let icon_dir = Path::new(data_dir).join("lanzador-iconos");
    let mut current_catalog_stamp = String::new();
    let mut pack_saved_once = false;
    if !crate::game_mode::effects().active
        && !crate::stability_fixture()
        && icon_cache::pack_path(&icon_dir, icon_size).is_file()
    {
        if let Some((data, stamp)) = read_catalog_cache_fast(data_dir, show_system_tools) {
            if let Some((_, icons)) = icon_cache::read_pack(
                &icon_dir,
                icon_size,
                macdock_native::shell_com::user_ui_language(),
                show_system_tools,
                Some(&stamp),
            ) {
                #[cfg(feature = "test-harness")]
                if let Some(probe) = &probe {
                    probe.catalog_ready();
                }
                let mut st = state.borrow_mut();
                st.entries = data.entries;
                st.groups = data.groups;
                st.hidden_tools = data.hidden_tools;
                st.recent = data.recent;
                for (path, (w, h, pixels)) in icons {
                    if let Some(image) = BitmapImage::from_argb_pixels(w, h, &pixels) {
                        st.icons.insert(path, Some(image));
                    }
                }
                st.refilter();
                current_catalog_stamp = stamp;
                pack_saved_once = true;
            }
        }
    }
    #[cfg(feature = "test-harness")]
    launcher_probe::mark(|| "dibujar y presentar ventana".into());
    draw_launcher(
        &canvas,
        &mut state.borrow_mut(),
        width,
        height,
        scale,
        glass_img.as_ref(),
        glass_alpha,
    );
    state.borrow_mut().dirty = false;
    let animate = crate::panel_motion::allowed(&cfg);
    let mut motion = crate::panel_motion::PanelMotion::opening(animate, 8.0 * scale);
    let mut frame = motion.frame();
    window.present(x, y + frame.dy, frame.alpha);
    window.show_no_activate();
    window.activate();
    #[cfg(feature = "test-harness")]
    if let Some(probe) = &probe {
        probe.presented(&state.borrow());
    }
    if cfg.diagnostico {
        crate::log_error(
            data_dir,
            &format!(
                "lanzador paso mostrar {} ms",
                opened_at.elapsed().as_millis()
            ),
        );
    }
    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let pause_warm = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let request_catalog = |use_cache: bool| {
        let dd = data_dir.to_string();
        let icon_dir = icon_dir.clone();
        let write_cache = !crate::game_mode::effects().active;
        let hwnd = window.hwnd();
        let cancel = cancel.clone();
        let (send, receive) = std::sync::mpsc::channel();
        let _ = crate::ui_worker::submit(move || {
            let cached = (use_cache && write_cache && !crate::stability_fixture())
                .then(|| read_catalog_cache_fast(&dd, show_system_tools))
                .flatten();
            let data = match cached {
                Some((data, stamp)) => {
                    let language = macdock_native::shell_com::user_ui_language();
                    let pack = icon_cache::read_pack(
                        &icon_dir,
                        icon_size,
                        language,
                        show_system_tools,
                        Some(&stamp),
                    )
                    .map(|(_, items)| items);
                    (data, true, stamp, pack)
                }
                None => {
                    let fresh = load_catalog(&dd, show_system_tools, write_cache);
                    let stamp = if write_cache && !crate::stability_fixture() {
                        catalog_stamp(&dd)
                    } else {
                        String::new()
                    };
                    (fresh, false, stamp, None)
                }
            };
            if send.send(data).is_ok()
                && !cancel.load(std::sync::atomic::Ordering::Relaxed)
                && macdock_native::win32::window_process_id(hwnd) == std::process::id()
            {
                macdock_native::post_message(hwnd, 0, 0, 0);
            }
        });
        receive
    };
    let mut catalog_rx = (!pack_saved_once).then(|| request_catalog(true));
    let mut reconcile_catalog = pack_saved_once;
    let mut pack_dirty = false;
    let optics = crate::glass_engine::optics(&cfg, macdock_core::glass::Surface::Launcher);
    let glass_profile = GlassProfile {
        mode,
        divisor: 8.0,
        blur_radius: (cfg.lanzador_vidrio_desenfoque * (50 + i32::from(optics.intensity)) / 100)
            .clamp(1, 24),
        blur_passes: 2,
        upscale: false,
        saturation: 1.0,
        optics,
    };
    let mut glass_rx = None;
    let mut glass_seen: Option<std::sync::Arc<crate::glass_engine::GlassFrame>> = None;
    let mut glass_capture = crate::glass_engine::CaptureStream::default();
    let mut glass_at: Option<std::time::Instant> = None;
    if glass_wda {
        let rect = macdock_native::Rect {
            left: x,
            top: y,
            right: x + width,
            bottom: y + height,
        };
        glass_rx = Some(glass_capture.request(window.hwnd(), rect, glass_profile));
        glass_at = Some(std::time::Instant::now() + std::time::Duration::from_secs(1));
    }
    let mut icons_rx = None;
    let mut warm_neighbors = true;
    loop {
        // Otra ventana modal pidió paso (Ola S): cerrar y ceder.
        if other_open() {
            break;
        }
        let (closed, handoff) = {
            let st = state.borrow();
            (st.closed, st.pending_settings)
        };
        if !handoff && take_win_toggle() {
            state.borrow_mut().closed = !closed;
            if closed {
                window.activate();
            }
            continue;
        }
        if closed {
            let reopened = !handoff
                && animate
                && motion.close_or_reopen(
                    || !other_open() && crate::panel_motion::allowed(&cfg),
                    || take_win_toggle() || take_reopen(),
                    |frame| {
                        window.present(x, y + frame.dy, frame.alpha);
                    },
                );
            if !reopened {
                if handoff && animate {
                    motion.close(
                        || crate::panel_motion::allowed(&cfg),
                        |frame| {
                            window.present(x, y + frame.dy, frame.alpha);
                        },
                    );
                }
                break;
            }
            state.borrow_mut().closed = false;
            window.activate();
        } else if take_reopen() {
            window.activate();
        }
        let game_active = crate::game_mode::effects().active;
        pause_warm.store(game_active, std::sync::atomic::Ordering::Relaxed);
        motion.advance(&cfg, &mut frame, |frame| {
            window.present(x, y + frame.dy, frame.alpha);
        });
        if state.borrow().pending_catalog_retry {
            state.borrow_mut().pending_catalog_retry = false;
            state.borrow_mut().catalog_failed = false;
            reconcile_catalog = false;
            catalog_rx = Some(request_catalog(false));
        }
        // Catálogo del trabajador (Ola S): aplicar y repintar.
        if let Some(rx) = &catalog_rx {
            match rx.try_recv() {
                Ok((data, cached, stamp, pack_icons)) => {
                    #[cfg(feature = "test-harness")]
                    launcher_probe::mark(|| "aplicar catálogo".into());
                    #[cfg(feature = "test-harness")]
                    if let Some(probe) = &probe {
                        probe.catalog_ready();
                    }
                    let catalog_changed = !cached
                        && (stamp != current_catalog_stamp
                            || state.borrow().entries != data.entries);
                    if !stamp.is_empty() {
                        current_catalog_stamp = stamp;
                    }
                    if let Some(items) = pack_icons {
                        let mut st = state.borrow_mut();
                        for (p, (w, h, pixels)) in items {
                            if let Some(image) = BitmapImage::from_argb_pixels(w, h, &pixels) {
                                st.icons.insert(p, Some(image));
                            }
                        }
                        pack_saved_once = true;
                    } else if catalog_changed {
                        state.borrow_mut().icons.clear();
                        pack_dirty = true;
                        pack_saved_once = false;
                    }
                    let seeded_pins = {
                        let mut st = state.borrow_mut();
                        st.catalog_failed = false;
                        st.entries = data.entries;
                        st.groups = data.groups;
                        st.hidden_tools = data.hidden_tools;
                        st.recent = data.recent;
                        let mut seeded = None;
                        if pending_seed && !cached {
                            pending_seed = false;
                            let sp = seed_pins(&st.entries);
                            st.pins = sp.clone();
                            seeded = Some(sp);
                        }
                        st.refilter();
                        st.dirty = true;
                        seeded
                    };
                    if let Some(sp) = seeded_pins {
                        write_path_list(data_dir, "lanzador-anclados.txt", &sp);
                    }
                    if cfg.diagnostico {
                        crate::log_error(
                            data_dir,
                            &format!(
                                "lanzador paso catalogo {} ms",
                                opened_at.elapsed().as_millis()
                            ),
                        );
                    }
                    catalog_rx = None;
                    reconcile_catalog = cached;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    catalog_rx = None;
                    let mut st = state.borrow_mut();
                    st.catalog_failed = true;
                    st.dirty = true;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(rx) = &glass_rx {
            match rx.try_recv() {
                Ok(Some(frame)) => {
                    glass_at = Some(std::time::Instant::now() + rx.interval());
                    let changed = glass_seen
                        .as_ref()
                        .map(|old| {
                            !std::sync::Arc::ptr_eq(old, &frame)
                                && (old.w != frame.w || old.h != frame.h || old.px != frame.px)
                        })
                        .unwrap_or(true);
                    if changed {
                        if let Some(image) =
                            BitmapImage::from_argb_pixels(frame.w, frame.h, &frame.px)
                        {
                            glass_img = Some(image);
                            glass_seen = Some(frame);
                            state.borrow_mut().dirty = true;
                        } else {
                            glass_at = Some(
                                std::time::Instant::now() + crate::glass_engine::CAPTURE_RETRY,
                            );
                        }
                    }
                    glass_rx = None;
                }
                Ok(None) | Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    glass_rx = None;
                    glass_at = Some(std::time::Instant::now() + crate::glass_engine::CAPTURE_RETRY);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if glass_wda
            && (mode == GlassMode::Live || glass_img.is_none())
            && macdock_native::win32::is_window_visible(window.hwnd())
            && glass_rx.is_none()
            && motion.wake().is_none()
            && (mode == GlassMode::Live && glass_capture.hinted()
                || glass_at
                    .map(|t| std::time::Instant::now() >= t)
                    .unwrap_or(true))
        {
            let rect = macdock_native::Rect {
                left: x,
                top: y,
                right: x + width,
                bottom: y + height,
            };
            glass_rx = Some(glass_capture.request(window.hwnd(), rect, glass_profile));
            glass_at = Some(std::time::Instant::now() + std::time::Duration::from_secs(1));
        }
        if let Some(rx) = icons_rx.take() {
            icons_rx = accept_launcher_icons(rx, &mut state.borrow_mut());
        }
        if icons_rx.is_none() {
            let write_cache = !game_active;
            let (paths, display) = {
                let mut st = state.borrow_mut();
                let paths = std::mem::take(&mut st.icon_requests);
                if paths.is_empty() && reconcile_catalog && !st.dirty {
                    // Los iconos visibles preceden al rescan en el trabajador compartido.
                    reconcile_catalog = false;
                    catalog_rx = Some(request_catalog(false));
                    (paths, true)
                } else if paths.is_empty()
                    && warm_neighbors
                    && write_cache
                    && !st.dirty
                    && !st.filtered.is_empty()
                {
                    warm_neighbors = false;
                    (neighbor_icons(&st, width, height, scale), false)
                } else {
                    (paths, true)
                }
            };
            if !paths.is_empty() {
                let cancel = cancel.clone();
                let pause_warm = pause_warm.clone();
                let directory = icon_dir.clone();
                let size = icon_size;
                let hwnd = window.hwnd();
                let save_pack_stamp = (display
                    && write_cache
                    && !crate::stability_fixture()
                    && (pack_dirty || !pack_saved_once)
                    && !current_catalog_stamp.is_empty())
                .then(|| current_catalog_stamp.clone());
                if save_pack_stamp.is_some() {
                    pack_dirty = false;
                    pack_saved_once = true;
                }
                let (send, receive) = std::sync::mpsc::channel();
                let _done = crate::ui_worker::submit(move || {
                    use std::sync::atomic::Ordering::Relaxed;
                    let notify = || {
                        if !cancel.load(Relaxed)
                            && macdock_native::win32::window_process_id(hwnd) == std::process::id()
                        {
                            macdock_native::post_message(hwnd, 0, 0, 0);
                        }
                    };
                    let mut pack_buf: Vec<(String, icon_cache::Pixels)> =
                        if save_pack_stamp.is_some() {
                            Vec::with_capacity(paths.len())
                        } else {
                            Vec::new()
                        };
                    macdock_native::win32::with_lower_thread_priority(|| {
                        for path in paths {
                            let paused = pause_warm.load(Relaxed);
                            if cancel.load(Relaxed) || (!display && paused) {
                                break;
                            }
                            let icon = icon_cache::load(&directory, &path, size, !paused, || {
                                launcher_icon(&path, size)
                            });
                            if save_pack_stamp.is_some() && !paused {
                                if let Some(ref px) = icon {
                                    pack_buf.push((path.clone(), px.clone()));
                                }
                            }
                            if display {
                                if send.send((path, icon)).is_err() {
                                    break;
                                }
                                notify();
                            }
                        }
                        if let Some(stamp) = save_pack_stamp {
                            if !pack_buf.is_empty() && !pause_warm.load(Relaxed) {
                                let language = macdock_native::shell_com::user_ui_language();
                                let _ = icon_cache::write_pack(
                                    &directory,
                                    size,
                                    language,
                                    show_system_tools,
                                    &stamp,
                                    &pack_buf,
                                );
                            }
                        }
                    });
                    drop(send);
                    notify();
                });
                icons_rx = Some(receive);
            }
        }
        // Menú Energía (modal propio, con la guarda del estado
        // suelta para no reentrar en el manejador). El `take` va
        // en una sentencia aparte: en `if let` el RefMut temporal
        // seguiría vivo y el borrow siguiente daría pánico.
        let pending_power_menu = state.borrow_mut().pending_power_menu.take();
        if let Some((mx, my)) = pending_power_menu {
            let items = power_menu_items_for(macdock_native::sys::sleep_supported());
            let labels: Vec<crate::context_menu::CtxItem> = items
                .iter()
                .map(|(_, label)| crate::context_menu::CtxItem::new(label))
                .collect();
            let light_m = state.borrow().light;
            let menu_result = crate::context_menu::run_context_menu(mx, my, &labels, light_m);
            if let Some(idx) = menu_result {
                let kind = items[idx].0;
                if needs_confirm(kind) {
                    let mut st = state.borrow_mut();
                    st.confirm = Some(kind);
                    st.dirty = true;
                } else {
                    state.borrow_mut().pending_power = Some(kind);
                }
            }
        }
        if let Some(kind) = state.borrow_mut().pending_power.take() {
            let code = match kind {
                PowerKind::Lock => 0,
                PowerKind::Suspend => 1,
                PowerKind::Restart => 2,
                PowerKind::Shutdown => 3,
                PowerKind::Logoff => 4,
            };
            macdock_native::win32::power_perform(code);
            break;
        }
        // Menú «…» de opciones (vista, orden, recientes).
        let pending_options = state.borrow_mut().pending_options_menu.take();
        if let Some((mx, my)) = pending_options {
            let (list_view, reverse_order, hidden_recent, has_recent) = {
                let st = state.borrow();
                (
                    st.list_view,
                    st.reverse_order,
                    st.hidden_recent,
                    !st.recent.is_empty(),
                )
            };
            let items = options_menu(list_view, reverse_order, hidden_recent, has_recent);
            let labels: Vec<crate::context_menu::CtxItem> = items
                .iter()
                .map(|(_, label)| crate::context_menu::CtxItem::new(label))
                .collect();
            let light_m = state.borrow().light;
            if let Some(idx) = crate::context_menu::run_context_menu(mx, my, &labels, light_m) {
                match items[idx].0 {
                    OptCmd::ToggleView => {
                        let mut st = state.borrow_mut();
                        st.list_view = !st.list_view;
                        st.selected = 0;
                        st.scroll_row = 0;
                        st.dirty = true;
                    }
                    OptCmd::ToggleOrder => {
                        let mut st = state.borrow_mut();
                        st.reverse_order = !st.reverse_order;
                        st.refilter();
                        st.dirty = true;
                    }
                    OptCmd::ToggleRecent => {
                        let hidden = {
                            let mut st = state.borrow_mut();
                            st.hidden_recent = !st.hidden_recent;
                            st.scroll_row = 0;
                            st.dirty = true;
                            st.hidden_recent
                        };
                        set_recent_hidden(data_dir, hidden);
                    }
                    OptCmd::ClearRecent => {
                        state.borrow_mut().recent.clear();
                        state.borrow_mut().scroll_row = 0;
                        state.borrow_mut().dirty = true;
                        clear_recent_file(data_dir);
                    }
                }
            }
        }
        // Menú contextual de la celda.
        let pending_item = state.borrow_mut().pending_item_menu.take();
        if let Some((mx, my, target)) = pending_item {
            let pinned = {
                let st = state.borrow();
                st.pins.iter().any(|p| p.eq_ignore_ascii_case(&target.path))
            };
            let items = item_menu(&target, pinned);
            let labels: Vec<crate::context_menu::CtxItem> = items
                .iter()
                .map(|(_, label)| crate::context_menu::CtxItem::new(label))
                .collect();
            let light_m = state.borrow().light;
            if let Some(idx) = crate::context_menu::run_context_menu(mx, my, &labels, light_m) {
                match items[idx].0 {
                    ItemCmd::Open => {
                        state.borrow_mut().pending_open = Some((target.path, target.app));
                    }
                    ItemCmd::OpenWith => {
                        if local_file(&target.path) {
                            macdock_native::fileops::open_with_dialog(&target.path);
                        }
                    }
                    #[cfg(feature = "herramientas-elevadas")]
                    ItemCmd::RunAs => {
                        if launcher_app_path(&target.path) {
                            state.borrow_mut().pending_runas = Some(target.path);
                        }
                    }
                    ItemCmd::TogglePin => {
                        let mut st = state.borrow_mut();
                        if toggle_pin(&mut st.pins, &target.path) {
                            let pins = st.pins.clone();
                            st.dirty = true;
                            drop(st);
                            write_path_list(data_dir, "lanzador-anclados.txt", &pins);
                        }
                    }
                    ItemCmd::ShowLocation => {
                        macdock_native::fileops::show_in_explorer(&target.path);
                    }
                    ItemCmd::Uninstall => {
                        state.borrow_mut().pending_open =
                            Some(("ms-settings:appsfeatures".to_string(), false));
                    }
                }
            }
        }
        #[cfg(feature = "herramientas-elevadas")]
        let pending_runas = state.borrow_mut().pending_runas.take();
        #[cfg(feature = "herramientas-elevadas")]
        if let Some(p) = pending_runas {
            if macdock_native::shell_execute_runas(Path::new(&p)) {
                if launcher_app_path(&p) {
                    record_recent(data_dir, &p);
                }
                break;
            }
        }
        let pending_open = state.borrow_mut().pending_open.take();
        if let Some((p, app)) = pending_open {
            #[cfg(feature = "test-harness")]
            if let Some(probe) = &probe {
                probe.clicked(app);
                break;
            }
            if open_launcher_target(&p) {
                if app {
                    record_recent(data_dir, &p);
                }
                break;
            }
        }
        {
            let st = state.borrow();
            if st.closed {
                continue;
            }
            if st.dirty {
                drop(st);
                #[cfg(feature = "test-harness")]
                launcher_probe::mark(|| "dibujar y presentar resultados".into());
                #[cfg(feature = "test-harness")]
                let paint_started = std::time::Instant::now();
                draw_launcher(
                    &canvas,
                    &mut state.borrow_mut(),
                    width,
                    height,
                    scale,
                    glass_img.as_ref(),
                    glass_alpha,
                );
                window.present(x, y + frame.dy, frame.alpha);
                #[cfg(feature = "test-harness")]
                crate::glass_panel_probe::painted(paint_started);
                #[cfg(feature = "test-harness")]
                if let Some(probe) = &probe {
                    probe.presented(&state.borrow());
                }
                state.borrow_mut().dirty = false;
                continue;
            }
        }
        #[cfg(feature = "test-harness")]
        if let Some(probe) = &probe {
            if probe_pending.replace(false) {
                probe.reply(&state.borrow(), width, height, scale);
            }
        }
        #[cfg(feature = "test-harness")]
        launcher_probe::mark(|| "bucle modal".into());
        let pending = catalog_rx.is_some();
        if !crate::modal_loop::pump(motion.wake().unwrap_or(if pending { 50 } else { 250 })) {
            if !other_open() && take_reopen() {
                window.activate();
                continue;
            }
            break;
        }
    }
    cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    if animate && other_open() {
        motion.close(
            || crate::panel_motion::allowed(&cfg),
            |frame| {
                window.present(x, y + frame.dy, frame.alpha);
            },
        );
    }
    window.destroy();
    if state.borrow().pending_settings {
        request_settings();
    }
    #[cfg(feature = "test-harness")]
    if let Some(probe) = probe {
        return probe.finish();
    }
    0
}

#[cfg(feature = "test-harness")]
#[path = "launcher_probe.rs"]
mod launcher_probe;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_tools_include_localized_folders_and_windows_targets() {
        let windows = r"C:\Windows";
        assert!(system_tool("Zubehör", "", windows));
        assert!(system_tool("", r"C:\Tools\custom.MSC", windows));
        assert!(system_tool("", r"c:\windows\System32\cmd.exe", windows));
        assert!(system_tool("", r"c:\windows\explorer.exe", windows));
        assert!(!system_tool(
            "Apps",
            r"c:\windows\System32Backup\app.exe",
            windows
        ));
    }

    fn entry(folder: &str) -> (String, String, String) {
        (format!("App{folder}"), String::new(), folder.to_string())
    }

    #[test]
    fn warm_catalog_header_matches_language_and_tools_setting() {
        let header = "2\t3082\tstamp\t0";
        assert_eq!(cache_stamp_from_header(header, 3082, false), Some("stamp"));
        assert_eq!(cache_stamp_from_header(header, 3082, true), None);
        assert_eq!(cache_stamp_from_header(header, 1033, false), None);
        assert_eq!(cache_stamp_from_header("1\t3082\tstamp", 3082, false), None);
    }

    #[test]
    fn catalog_stamp_changes_when_an_isolated_shortcut_is_added_or_removed() {
        let dir =
            std::env::temp_dir().join(format!("macdock-catalog-stamp-{}", std::process::id()));
        let apps = dir.join("Apps");
        std::fs::create_dir_all(&apps).unwrap();
        let data_dir = dir.to_str().unwrap();
        let before = catalog_stamp(data_dir);
        let shortcut = apps.join("MacDock-prueba.lnk");
        std::fs::write(&shortcut, b"fixture").unwrap();
        let installed = catalog_stamp(data_dir);
        assert_ne!(installed, before);
        std::fs::write(&shortcut, b"fixture actualizado").unwrap();
        let changed = catalog_stamp(data_dir);
        assert_ne!(changed, installed);
        std::fs::remove_file(shortcut).unwrap();
        assert_ne!(catalog_stamp(data_dir), changed);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn damaged_catalog_is_rejected_without_rewriting_it() {
        use std::os::windows::fs::OpenOptionsExt;

        let dir =
            std::env::temp_dir().join(format!("macdock-cache-damaged-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let data = dir.to_str().unwrap();
        let path = dir.join(CATALOG_CACHE);
        let language = macdock_native::shell_com::user_ui_language();
        let header = format!("{CATALOG_CACHE_VERSION}\t{language}\tprueba\t0\n");
        let valid = format!("{header}E\tPrueba\t{}\t\n", dir.join("app.lnk").display());
        std::fs::write(&path, &valid).unwrap();
        assert!(read_catalog_cache_fast(data, false).is_some());
        let lock = std::fs::OpenOptions::new()
            .write(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        assert!(read_catalog_cache_fast(data, false).is_none());
        drop(lock);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), valid);
        let truncated = format!("{valid}E\tEntrada sin ruta");
        std::fs::write(&path, &truncated).unwrap();
        assert!(read_catalog_cache_fast(data, false).is_none());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), truncated);
    }

    #[test]
    fn load_catalog_completes_off_ui_thread() {
        // El trabajo del trabajador termina (no cuelga) y devuelve
        // el catálogo del sistema de esta máquina.
        let dir = std::env::temp_dir().join(format!("macdock-s-catalog-{}", std::process::id()));
        let dir_s = dir.to_string_lossy().into_owned();
        let rx = crate::ui_worker::submit(move || load_catalog(&dir_s, true, false));
        let data = rx
            .recv_timeout(std::time::Duration::from_secs(30))
            .expect("catalogo sin entregar en 30 s");
        assert!(!data.entries.is_empty(), "sin entradas del catálogo");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn localized_names_are_cached_per_language_and_original_filenames_are_searchable() {
        let dir = std::env::temp_dir().join(format!("macdock-nombres-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let shortcut = dir.join("Calculator.lnk");
        std::fs::write(&shortcut, b"fixture").unwrap();
        let path = shortcut.to_string_lossy().into_owned();
        let cache = dir.join("names.txt");
        let mut entries = [("Calculator".to_owned(), path.clone(), String::new())];
        localize_shortcuts(&mut entries, &cache, 0x0c0a, true, |_| {
            Some("Calculadora".to_owned())
        });
        assert_eq!(entries[0].0, "Calculadora");
        assert!(app_name_matches(&entries[0].0, &path, "calculadora"));
        assert!(app_name_matches(&entries[0].0, &path, "calculator"));
        localize_shortcuts(&mut entries, &cache, 0x0c0a, true, |_| {
            panic!("se debía reutilizar el nombre del mismo idioma")
        });
        localize_shortcuts(&mut entries, &cache, 0x0409, true, |_| {
            Some("Calculator".to_owned())
        });
        assert_eq!(entries[0].0, "Calculator");
        std::fs::write(&shortcut, b"fixture modificado").unwrap();
        localize_shortcuts(&mut entries, &cache, 0x0409, true, |_| {
            Some("Calculator 2".to_owned())
        });
        assert_eq!(entries[0].0, "Calculator 2");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn groups_need_three_and_sort() {
        let mut entries: Vec<(String, String, String)> = Vec::new();
        for _ in 0..3 {
            entries.push(entry("Zeta"));
            entries.push(entry("alfa"));
        }
        entries.push(entry("Solitaria"));
        entries.push(entry(""));
        assert_eq!(launcher_groups(&entries), vec!["alfa", "Zeta"]);
    }

    #[test]
    fn category_labels_match_judge() {
        assert_eq!(category_label("WINDOWS ACCESSORIES"), "Accesorios");
        assert_eq!(category_label("Games"), "Juegos");
        assert_eq!(category_label("Mi Carpeta"), "Mi Carpeta");
    }

    #[test]
    fn other_chip_only_beyond_limit() {
        let groups: Vec<String> = (0..7).map(|i| format!("Grupo{i}")).collect();
        assert!(!chip_matches(&Chip::Other, "Grupo4", &groups));
        assert!(chip_matches(&Chip::Other, "Grupo5", &groups));
        // Sin grupo (índice -1) no entra en Otras, como el juez.
        assert!(!chip_matches(&Chip::Other, "Menor", &groups));
        assert!(!chip_matches(&Chip::Other, "", &groups));
        assert!(chip_matches(
            &Chip::Group("grupo5".into()),
            "GRUPO5",
            &groups
        ));
        assert!(chip_matches(&Chip::All, "", &groups));
    }

    #[test]
    fn web_url_engines_and_encoding() {
        assert_eq!(
            web_url("hola mundo", 0).as_deref(),
            Some("https://www.bing.com/search?q=hola%20mundo")
        );
        assert_eq!(
            web_url("qué?", 1).as_deref(),
            Some("https://www.google.com/search?q=qu%C3%A9%3F")
        );
        assert_eq!(
            web_url("a+b/c", 2).as_deref(),
            Some("https://duckduckgo.com/?q=a%2Bb%2Fc")
        );
        assert_eq!(web_url("x", 3), None);
        assert_eq!(web_url("x", 9), None);
    }

    #[test]
    fn web_result_appended_last() {
        let mut st = LauncherState {
            entries: vec![("Hola Mundo".into(), "C:\\hola.lnk".into(), String::new())],
            filtered: Vec::new(),
            query: "hola mundo".into(),
            selected: 0,
            scroll_row: 0,
            icons: HashMap::new(),
            icon_requests: Vec::new(),
            #[cfg(feature = "test-harness")]
            frame_icons: (0, 0),
            catalog_failed: false,
            pending_catalog_retry: false,
            light: true,
            closed: false,
            dirty: false,
            pending_open: None,
            #[cfg(feature = "herramientas-elevadas")]
            pending_runas: None,
            groups: Vec::new(),
            show_categories: true,
            hidden_tools: HashSet::new(),
            chip: Chip::All,
            web_engine: 0,
            web: None,
            recent: Vec::new(),
            hidden_recent: false,
            pins: Vec::new(),
            show_all_pins: false,
            list_view: false,
            reverse_order: false,
            user: "Test".into(),
            settings_hover: false,
            settings_focus: false,
            pending_settings: false,
            confirm: None,
            pending_power: None,
            pending_power_menu: None,
            pending_options_menu: None,
            pending_item_menu: None,
        };
        st.refilter();
        assert_eq!(st.result_count(), 2);
        assert_eq!(st.open_target(0).as_deref(), Some("C:\\hola.lnk"));
        assert_eq!(
            st.open_target(1).as_deref(),
            Some("https://www.bing.com/search?q=hola%20mundo")
        );
        st.web_engine = 3;
        st.refilter();
        assert_eq!(st.result_count(), 1);
        assert_eq!(st.open_target(1), None);
    }

    #[test]
    fn app_path_rules() {
        assert!(launcher_app_path("C:\\Apps\\algo.lnk"));
        assert!(launcher_app_path("D:\\herramienta.EXE"));
        assert!(launcher_app_path("C:\\x.appref-ms"));
        assert!(!launcher_app_path("https://www.bing.com/search?q=x"));
        assert!(!launcher_app_path("C:\\carpeta\\"));
        assert!(!launcher_app_path("ruta\\relativa.lnk"));
        assert!(!launcher_app_path("C:\\mal|nombre.lnk"));
        assert!(!launcher_app_path("C:\\doc.txt"));
        // Empaquetadas: mismas reglas que `LauncherData.AppPath`.
        assert!(launcher_app_path(
            "shell:AppsFolder\\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"
        ));
        assert!(!launcher_app_path("shell:AppsFolder\\sin-id"));
        assert!(!launcher_app_path("shell:AppsFolder\\a!b con espacio"));
    }

    #[test]
    fn packaged_merge_dedups_and_sorts() {
        let mut entries = vec![
            ("Zeta".into(), "C:\\z.lnk".into(), "Grupo".into()),
            ("Calculadora".into(), "C:\\calc.lnk".into(), String::new()),
        ];
        let packaged = vec![
            ("Reloj".into(), "shell:AppsFolder\\R!App".into()),
            // Nombre ya existente: no entra aunque la ruta sea nueva.
            ("calculadora".into(), "shell:AppsFolder\\C!App".into()),
            // Ruta ya existente: no duplica.
            ("Otro".into(), "C:\\Z.LNK".into()),
            ("Fotos".into(), "shell:AppsFolder\\F!App".into()),
        ];
        assert_eq!(merge_packaged(&mut entries, &packaged), 2);
        let names: Vec<&str> = entries.iter().map(|e| e.0.as_str()).collect();
        assert_eq!(names, vec!["Calculadora", "Fotos", "Reloj", "Zeta"]);
        // Volver a fusionar no añade nada.
        assert_eq!(merge_packaged(&mut entries, &packaged), 0);
        // Una entrada empaquetada conserva su ruta para anclados/recientes.
        assert_eq!(entries[1].1, "shell:AppsFolder\\F!App");
        assert_eq!(entries[1].2, "");
    }

    #[test]
    fn recent_record_roundtrip() {
        let dir =
            std::env::temp_dir().join(format!("macdock-recientes-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let d = dir.to_string_lossy().into_owned();
        record_recent(&d, "C:\\Apps\\uno.lnk");
        record_recent(&d, "C:\\Apps\\dos.exe");
        // Repetir (distinta capitalización) lo mueve al frente.
        record_recent(&d, "c:\\apps\\UNO.lnk");
        record_recent(&d, "https://ejemplo.com"); // no es AppPath
        assert_eq!(
            read_recent_paths(&d),
            vec!["c:\\apps\\UNO.lnk", "C:\\Apps\\dos.exe"]
        );
        // Límite 24: 30 registros dejan los 24 últimos.
        for i in 0..30 {
            record_recent(&d, &format!("C:\\Apps\\a{i}.lnk"));
        }
        let rows = read_recent_paths(&d);
        assert_eq!(rows.len(), 24);
        assert_eq!(rows[0], "C:\\Apps\\a29.lnk");
        // Una BOM UTF-8 inicial no invalida la primera ruta.
        std::fs::write(
            dir.join("lanzador-recientes.txt"),
            "\u{FEFF}C:\\Apps\\bom.lnk\r\nC:\\Apps\\otra.lnk\n",
        )
        .unwrap();
        assert_eq!(
            read_recent_paths(&d),
            vec!["C:\\Apps\\bom.lnk", "C:\\Apps\\otra.lnk"]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn seed_and_toggle_pins() {
        let entries = vec![
            ("Terminal".into(), "C:\\Apps\\wt.exe".into(), String::new()),
            (
                "Bloc de notas".into(),
                "C:\\Apps\\notepad.exe".into(),
                String::new(),
            ),
            (
                "Calculadora".into(),
                "C:\\Apps\\calc.txt".into(),
                String::new(),
            ),
            (
                "Terminal".into(),
                "C:\\Apps\\otra.exe".into(),
                String::new(),
            ),
        ];
        let pins = seed_pins(&entries);
        // Sin navegador real en el entorno de test, solo entran
        // los preferidos presentes con ruta de app, sin duplicar.
        assert!(pins.contains(&"C:\\Apps\\wt.exe".to_string()));
        assert!(pins.contains(&"C:\\Apps\\notepad.exe".to_string()));
        assert!(!pins.contains(&"C:\\Apps\\calc.txt".to_string()));
        assert_eq!(pins.iter().filter(|p| *p == "C:\\Apps\\wt.exe").count(), 1);
        let mut list: Vec<String> = Vec::new();
        assert!(toggle_pin(&mut list, "C:\\Apps\\wt.exe"));
        assert!(toggle_pin(&mut list, "c:\\apps\\WT.exe"));
        assert!(list.is_empty());
        for i in 0..96 {
            assert!(toggle_pin(&mut list, &format!("C:\\Apps\\p{i}.lnk")));
        }
        assert!(!toggle_pin(&mut list, "C:\\Apps\\extra.lnk"));
        assert_eq!(list.len(), 96);
    }

    #[test]
    fn power_menu_and_footer_geometry() {
        let with_suspend = power_menu_items_for(true);
        assert_eq!(with_suspend.len(), 4);
        assert_eq!(with_suspend[0].0, PowerKind::Suspend);
        let without = power_menu_items_for(false);
        assert_eq!(without.len(), 3);
        assert_eq!(without[0].0, PowerKind::Restart);
        assert_eq!(user_initials("Ada Lovelace"), "AL");
        assert_eq!(user_initials("Ada Maria Lovelace"), "AM");
        assert_eq!(user_initials("ana.maria-lopez"), "AM");
        assert_eq!(user_initials("reyes"), "R");
        assert_eq!(user_initials(""), "?");
        assert_eq!(user_initials(" . _ - "), "?");
        // Pie: energía pegado al borde derecho, sin solapar.
        let ((_px0, py0, _pw0, ph0), (lx, ly, lw, lh), (gx, gy, gw, gh), (ex, ey, ew, eh)) =
            footer_rects(820, 640, 1.0);
        assert!((ex + ew - 796.0).abs() < 0.01);
        assert_eq!(lx + lw + 8.0, gx);
        assert_eq!(gx + gw + 8.0, ex);
        assert_eq!((gy, gh), (ey, eh));
        assert!(py0 >= 640.0 - FOOTER_H && ph0 > 0.0);
        assert!(ly == ey && lh == eh);
    }

    #[test]
    fn options_and_item_menus_match_judge() {
        let opts = options_menu(false, false, false, true);
        let labels: Vec<&str> = opts.iter().map(|(_, l)| *l).collect();
        assert_eq!(
            labels,
            vec![
                "Vista en lista",
                "Orden Z-A",
                "Ocultar recientes",
                "Borrar recientes"
            ]
        );
        let opts = options_menu(true, true, true, false);
        let labels: Vec<&str> = opts.iter().map(|(_, l)| *l).collect();
        assert_eq!(
            labels,
            vec!["Vista en cuadrícula", "Orden A-Z", "Mostrar recientes"]
        );
        assert_eq!(opts[0].0, OptCmd::ToggleView);
        assert_eq!(opts[1].0, OptCmd::ToggleOrder);
        assert_eq!(opts[2].0, OptCmd::ToggleRecent);

        let normal = MenuTarget {
            path: "C:\\Apps\\uno.lnk".into(),
            packaged: false,
            app: true,
            file: false,
        };
        let labels = |t: &MenuTarget, pinned: bool| -> Vec<&'static str> {
            item_menu(t, pinned).into_iter().map(|(_, l)| l).collect()
        };
        assert_eq!(
            labels(&normal, false),
            vec![
                "Abrir",
                #[cfg(feature = "herramientas-elevadas")]
                "Ejecutar como administrador",
                "Anclar",
                "Abrir ubicación del acceso directo",
                "Desinstalar…"
            ]
        );
        assert_eq!(
            labels(&normal, true),
            vec![
                "Abrir",
                #[cfg(feature = "herramientas-elevadas")]
                "Ejecutar como administrador",
                "Quitar anclado",
                "Abrir ubicación del acceso directo",
                "Desinstalar…"
            ]
        );
        let packaged = MenuTarget {
            path: "shell:AppsFolder\\A!App".into(),
            packaged: true,
            app: true,
            file: false,
        };
        assert_eq!(
            labels(&packaged, false),
            vec!["Abrir", "Anclar", "Desinstalar…"]
        );
        let web = MenuTarget {
            path: "https://www.bing.com/search?q=x".into(),
            packaged: false,
            app: false,
            file: false,
        };
        assert_eq!(labels(&web, false), vec!["Abrir"]);
        let local = MenuTarget {
            path: "C:\\Datos\\nota.txt".into(),
            file: true,
            ..web
        };
        assert_eq!(labels(&local, false), vec!["Abrir", "Abrir con…"]);
    }

    fn launcher_with_three_entries() -> LauncherState {
        LauncherState {
            entries: vec![
                ("Alfa".into(), "C:\\a.lnk".into(), String::new()),
                ("Beta".into(), "C:\\b.lnk".into(), String::new()),
                ("Gamma".into(), "C:\\g.lnk".into(), String::new()),
            ],
            filtered: Vec::new(),
            query: String::new(),
            selected: 0,
            scroll_row: 0,
            icons: HashMap::new(),
            icon_requests: Vec::new(),
            #[cfg(feature = "test-harness")]
            frame_icons: (0, 0),
            catalog_failed: false,
            pending_catalog_retry: false,
            light: true,
            closed: false,
            dirty: false,
            pending_open: None,
            #[cfg(feature = "herramientas-elevadas")]
            pending_runas: None,
            groups: Vec::new(),
            show_categories: true,
            hidden_tools: HashSet::new(),
            chip: Chip::All,
            web_engine: 3,
            web: None,
            recent: Vec::new(),
            hidden_recent: false,
            pins: Vec::new(),
            show_all_pins: false,
            list_view: false,
            reverse_order: false,
            user: "Test".into(),
            settings_hover: false,
            settings_focus: false,
            pending_settings: false,
            confirm: None,
            pending_power: None,
            pending_power_menu: None,
            pending_options_menu: None,
            pending_item_menu: None,
        }
    }

    #[test]
    fn search_text_paints_in_both_themes_and_three_scales() {
        for scale in [1.0, 1.25, 1.5] {
            let width = (820.0 * scale) as i32;
            let height = (640.0 * scale) as i32;
            let surface = macdock_native::LayeredSurface::create(0, width, height).unwrap();
            for light in [true, false] {
                let mut st = launcher_with_three_entries();
                st.light = light;
                let mut render = |query: &str| {
                    st.query = query.into();
                    st.refilter();
                    let canvas = Canvas::from_hdc(surface.dc()).unwrap();
                    draw_launcher(&canvas, &mut st, width, height, scale, None, 0);
                    drop(canvas);
                    let (_, _, pixels) =
                        macdock_native::capture::bitmap_to_argb(surface.dib_handle()).unwrap();
                    let left = (56.0 * scale) as usize;
                    let right = (180.0 * scale) as usize;
                    let top = (22.0 * scale) as usize;
                    let bottom = (44.0 * scale) as usize;
                    pixels
                        .chunks_exact(width as usize)
                        .skip(top)
                        .take(bottom - top)
                        .flat_map(|row| row[left..right].iter().copied())
                        .collect::<Vec<_>>()
                };
                let empty = render("");
                let typed = render("Alfa");
                assert_ne!(empty, typed, "escala={scale} claro={light}");
                assert_eq!(typed, render("Alfa"));
            }
        }
    }

    #[test]
    fn reverse_order_and_recent_files() {
        let mut st = launcher_with_three_entries();
        st.refilter();
        assert_eq!(st.filtered, vec![0, 1, 2]);
        st.reverse_order = true;
        st.refilter();
        assert_eq!(st.filtered, vec![2, 1, 0]);
        st.reverse_order = false;
        st.refilter();
        assert_eq!(st.filtered, vec![0, 1, 2]);

        let dir =
            std::env::temp_dir().join(format!("macdock-opciones-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let d = dir.to_string_lossy().into_owned();
        let hidden = dir.join("lanzador-ocultar-recientes.txt");
        let recent = dir.join("lanzador-recientes.txt");
        set_recent_hidden(&d, true);
        assert_eq!(std::fs::read_to_string(&hidden).unwrap(), "1");
        set_recent_hidden(&d, false);
        assert!(!hidden.exists());
        std::fs::write(&recent, "C:\\Apps\\uno.lnk").unwrap();
        clear_recent_file(&d);
        assert!(!recent.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn alphabet_groups_index_and_hit() {
        let entries = vec![
            ("Alfa".into(), "C:\\a.lnk".into(), String::new()),
            ("Beta".into(), "C:\\b.lnk".into(), String::new()),
            ("beta2".into(), "C:\\b2.lnk".into(), String::new()),
            ("123".into(), "C:\\n.lnk".into(), String::new()),
            (String::new(), "C:\\v.lnk".into(), String::new()),
            ("Gamma".into(), "C:\\g.lnk".into(), String::new()),
        ];
        let filtered: Vec<usize> = (0..entries.len()).collect();
        assert_eq!(
            group_letters(&entries, &filtered),
            vec![(0, 'A'), (1, 'B'), (3, '#'), (5, 'G')]
        );
        // Orden invertido: las letras siguen el orden filtrado.
        let rev: Vec<usize> = (0..entries.len()).rev().collect();
        assert_eq!(
            group_letters(&entries, &rev),
            vec![(0, 'G'), (1, '#'), (3, 'B'), (5, 'A')]
        );
        let letters = group_letters(&entries, &filtered);
        let rects = alphabet_index_rects(1025, 800, 1.25, &letters, 2);
        assert_eq!(rects.len(), 4);
        assert_eq!(rects[0].0, 0);
        assert_eq!(rects[2].0, 1);
        assert_eq!(rects[3].0, 2);
        let (_, _, (x, y, w, _h)) = rects[0];
        assert!((x + w - (1025.0 - 30.0 - 7.5)).abs() < 0.01);
        assert!((y - 82.5).abs() < 0.01);
        assert_eq!(alphabet_hit(&rects, x + 1.0, y + 1.0), Some(0));
        assert_eq!(alphabet_hit(&rects, 5.0, 5.0), None);
        // Ventana corta o demasiadas letras: sin índice.
        assert!(alphabet_index_rects(1025, 80, 1.25, &letters, 6).is_empty());
        let many: Vec<(usize, char)> = (0..30).map(|i| (i, 'A')).collect();
        assert!(alphabet_index_rects(1025, 300, 1.0, &many, 6).is_empty());
        // Columnas con reserva de 54 lógicos para el índice y tope 6.
        assert_eq!(grid_cols(1025, 1.25), 6);
        assert_eq!(grid_cols(563, 1.0), 4);
        assert_eq!(grid_cols(3000, 1.0), 6);
    }
}
