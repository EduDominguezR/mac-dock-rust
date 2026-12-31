//! Ventana del Finder (Ola D): barra lateral de favoritos, vistas de
//! iconos y lista, filtro rápido, búsqueda recursiva y ordenación.
//! Interacción real por mensajes (ratón/teclado) sobre una ventana en
//! capa; el arrastre OLE y los menús contextuales por archivo quedan
//! pendientes (ver REPORT.md).

use macdock_finder::model::*;
use macdock_native::fileops::{FO_COPY, FO_DELETE, FO_MOVE};
use macdock_native::gdiplus::{BitmapImage, RectF};
#[cfg(feature = "test-harness")]
use macdock_native::window::pump_for;
use macdock_native::window::{
    activate_window, message_key_down as key_down, take_drop_files, track_mouse_leave,
    LayeredWindow, WM_DROPFILES,
};
use macdock_render::canvas::{Canvas, FontKind};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

mod favorites;
mod images;
mod scroll;
mod toolbar;
use favorites::{add_favorite_list, can_add_favorite_in, move_favorite_list, remove_favorite_list};
use images::{
    cache_put_icon, finder_icon_image, finder_thumbnail, media_thumbnail_eligible, preview_blocked,
    GalleryImage, GalleryMsg, IconMsg, PixelImage,
};
use scroll::{scroll_from_thumb, scroll_thumb};

const WM_CLOSE: u32 = 0x0010;
const WM_ACTIVATE: u32 = 0x0006;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_LBUTTONDBLCLK: u32 = 0x0203;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_MOUSEHWHEEL: u32 = 0x020E;
const WM_KEYDOWN: u32 = 0x0100;
const WM_CHAR: u32 = 0x0102;
const VK_BACK: usize = 0x08;
const VK_ESCAPE: usize = 0x1B;
const VK_RETURN: usize = 0x0D;
const VK_SPACE: usize = 0x20;
const VK_PRIOR: usize = 0x21;
const VK_NEXT: usize = 0x22;
const VK_END: usize = 0x23;
const VK_HOME: usize = 0x24;
const VK_LEFT: usize = 0x25;
const VK_UP: usize = 0x26;
const VK_RIGHT: usize = 0x27;
const VK_DOWN: usize = 0x28;
const VK_DELETE: usize = 0x2E;
const VK_F2: usize = 0x71;
const VK_F5: usize = 0x74;
const VK_CONTROL: i32 = 0x11;
const VK_SHIFT: i32 = 0x10;
const VK_MENU: i32 = 0x12;
// SHFileOperation (FileOps.Run del juez).
const FOF_RENAMEONCOLLISION: u16 = 0x0008;
const FOF_NOCONFIRMATION: u16 = 0x0010;
const FOF_ALLOWUNDO: u16 = 0x0040;
const FOF_NOCONFIRMMKDIR: u16 = 0x0200;

// Geometría del Finder del juez: barra superior 50·s, barra lateral
// 196·s (+1 de separador), barra de ruta/estado inferior 28·s.
const TOP_H: f32 = 50.0;
const SIDE_W: f32 = 196.0;
const PATH_H: f32 = 28.0;
const FILTER_H: f32 = 36.0;
const LIST_COL_W: [f32; 5] = [340.0, 160.0, 140.0, 90.0, 132.0];

fn list_column_widths(content_width: f32, scale: f32) -> [f32; 5] {
    let available = (content_width / scale).max(0.0);
    let mut widths = [136.0, 82.0, 62.0, 50.0, 42.0];
    let minimum = widths.iter().sum::<f32>();
    let mut remaining = (available - minimum).max(0.0);
    for (width, preferred) in widths.iter_mut().zip(LIST_COL_W) {
        let grow = remaining.min(preferred - *width);
        *width += grow;
        remaining -= grow;
    }
    widths.map(|width| width * scale)
}

fn list_scroll_limit(columns: [f32; 5], content_width: f32) -> f32 {
    (columns.iter().sum::<f32>() - content_width).max(0.0)
}

fn list_header_at(columns: [f32; 5], rel: f32) -> Option<usize> {
    let mut edge = 0.0;
    for (col, width) in columns.into_iter().take(4).enumerate() {
        edge += width;
        if rel >= 0.0 && rel < edge {
            return Some(col);
        }
    }
    None
}

fn finder_bitmap<'a>(
    bitmaps: &'a mut HashMap<String, BitmapImage>,
    key: &str,
    create: impl FnOnce() -> Option<BitmapImage>,
) -> Option<&'a BitmapImage> {
    use std::collections::hash_map::Entry;

    match bitmaps.entry(key.to_owned()) {
        Entry::Occupied(bitmap) => Some(bitmap.into_mut()),
        Entry::Vacant(slot) => Some(slot.insert(create()?)),
    }
}

fn same_gallery_path(left: &str, right: &str) -> bool {
    left == right
}

/// Origen vertical del contenido y de la barra lateral: bajo la barra
/// superior y, si está visible, bajo la barra de filtros (36·s).
fn content_top(filters_shown: bool, scale: f32) -> f32 {
    TOP_H * scale + if filters_shown { FILTER_H * scale } else { 0.0 }
}

/// Tamaño de ventana del juez: `min(max(1, wa-80), 1060·s × 660·s)`.
fn finder_window_metrics(wa_w: i32, wa_h: i32, scale: f32) -> (i32, i32) {
    (
        (wa_w - 80).max(1).min((1060.0 * scale) as i32),
        (wa_h - 80).max(1).min((660.0 * scale) as i32),
    )
}

/// Mezcla un color (alfa 0..1) sobre un fondo opaco (equivalente a
/// `Color.FromArgb(alfa, r, g, b)` pintado por GDI+).
fn blend(fg: u32, alpha: f32, bg: u32) -> u32 {
    let a = alpha.clamp(0.0, 1.0);
    let ch = |shift: u32| -> u32 {
        let f = ((fg >> shift) & 0xFF) as f32;
        let b = ((bg >> shift) & 0xFF) as f32;
        (f * a + b * (1.0 - a)).round() as u32
    };
    argb(255, ch(16) as u8, ch(8) as u8, ch(0) as u8)
}

fn in_rect(px: f32, py: f32, x: f32, y: f32, w: f32, h: f32) -> bool {
    px >= x && px < x + w && py >= y && py < y + h
}

#[allow(clippy::too_many_arguments)]
fn draw_chevron(
    canvas: &Canvas,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    left: bool,
    enabled: bool,
    fg: u32,
    disabled: u32,
    scale: f32,
) {
    let color = if enabled { fg } else { disabled };
    let cx = x + w / 2.0;
    let cy = y + h / 2.0;
    let d = 5.0 * scale;
    let pen = 2.0 * scale;
    if left {
        canvas.draw_line(
            color,
            pen,
            (cx + d / 2.0) as i32,
            (cy - d) as i32,
            (cx - d / 2.0) as i32,
            cy as i32,
        );
        canvas.draw_line(
            color,
            pen,
            (cx - d / 2.0) as i32,
            cy as i32,
            (cx + d / 2.0) as i32,
            (cy + d) as i32,
        );
    } else {
        canvas.draw_line(
            color,
            pen,
            (cx - d / 2.0) as i32,
            (cy - d) as i32,
            (cx + d / 2.0) as i32,
            cy as i32,
        );
        canvas.draw_line(
            color,
            pen,
            (cx + d / 2.0) as i32,
            cy as i32,
            (cx - d / 2.0) as i32,
            (cy + d) as i32,
        );
    }
}

/// Partes de la ruta de la raíz a la carpeta actual (migas de la
/// barra inferior). Formato juez: `C:\`, `C:\Users`, ...
fn path_parts(current: &str) -> Vec<String> {
    let trimmed = current.trim_end_matches('\\');
    if trimmed.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    if let Some(rest) = trimmed.strip_prefix(r"\\") {
        let comps: Vec<&str> = rest.split('\\').collect();
        if comps.len() >= 2 {
            let mut p = format!(r"\\{}\{}", comps[0], comps[1]);
            out.push(p.clone());
            for c in &comps[2..] {
                p.push('\\');
                p.push_str(c);
                out.push(p.clone());
            }
            return out;
        }
    }
    let mut p = String::new();
    for (i, c) in trimmed.split('\\').enumerate() {
        if i == 0 {
            p.push_str(c);
            if c.ends_with(':') {
                p.push('\\');
            }
            out.push(p.clone());
        } else {
            if !p.ends_with('\\') {
                p.push('\\');
            }
            p.push_str(c);
            out.push(p.clone());
        }
    }
    out
}

fn crumb_label(path: &str) -> String {
    folder_title(path, "", "", "")
        .trim_end_matches('\\')
        .to_string()
}

/// Acciones externas que el bucle ejecuta fuera del handler (con la
/// guarda del estado suelta: OLE/SHFileOperation bombean mensajes
/// reentrantes y no deben ejecutarse con el RefCell prestado).
#[derive(Debug)]
enum FinderAction {
    Open(String),
    DragOut(Vec<String>),
    Recycle(Vec<String>),
    Paste,
    QuickLook(String),
    Navigate(String),
    RecycleBin,
    Drop(Vec<String>, String, bool, bool),
}

fn open_side(st: &mut FinderState, index: usize) {
    st.search_focus = false;
    let Some(item) = st.sidebar.get(index).cloned() else {
        return;
    };
    if item.path.is_empty() || item.missing {
        return;
    }
    if item.path == "shell:RecycleBinFolder" {
        st.pending.push(FinderAction::RecycleBin);
    } else {
        st.pending.push(FinderAction::Navigate(item.path.clone()));
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum FinderView {
    Icons,
    List,
    Columns,
    Gallery,
}

/// `Dock.cs`: 0 Iconos, 1 Lista, 2 Columnas, 3 Galería.
fn view_from_default(v: i32) -> FinderView {
    match v {
        1 => FinderView::List,
        2 => FinderView::Columns,
        3 => FinderView::Gallery,
        _ => FinderView::Icons,
    }
}

#[derive(Clone, Copy)]
enum CtxTarget {
    List(usize),
    Column(usize, usize),
}

struct ColumnView {
    listing_issue: Option<String>,
    scroll: usize,
    path: String,
    entries: Vec<EntryInfo>,
    selected: Option<usize>,
    pending: Option<ColumnLoad>,
}

type DirectoryReply<T> = (std::sync::mpsc::Receiver<T>, Arc<DirectoryPermit>);

struct ColumnLoad {
    generation: u64,
    selected_path: Option<String>,
    _lease: Arc<()>,
    reply: DirectoryReply<ListMsg>,
    entries: Vec<EntryInfo>,
}

/// Columnas visibles y desplazamiento horizontal (la última queda
/// siempre a la vista, como ScrollControlIntoView).
fn column_layout(count: usize, active: usize, content_w: f32, scale: f32) -> (usize, f32) {
    let step = 221.0 * scale;
    let visible = (content_w / step).floor().max(1.0) as usize;
    // La columna activa queda siempre completa a la vista; las primeras
    // columnas vuelven al desplazarse a la izquierda.
    let first = active.min(count.saturating_sub(visible));
    (first, first as f32 * step)
}

fn gallery_width(width: i32, scale: f32, side_width: f32) -> f32 {
    (130.0 * scale).max((width as f32 - side_width) / 2.0)
}

type Rect4 = (f32, f32, f32, f32);

#[derive(Clone, Copy, Default)]
struct FilterPills {
    type_rect: Option<Rect4>,
    date_rect: Option<Rect4>,
    scope_rect: Option<Rect4>,
    run_rect: Option<Rect4>,
    cancel_rect: Option<Rect4>,
}

enum SearchMsg {
    Rows(Vec<EntryInfo>),
    Progress,
    Done { issue: Option<String>, empty: bool },
}

struct FinderState {
    listing_issue: Option<String>,
    content_scroll: usize,
    list_scroll_x: f32,
    scroll_drag: Option<ScrollDrag>,
    load_gen: u64,
    load_rx: Option<DirectoryReply<ListMsg>>,
    load_cancel: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    loading: bool,
    load_selected: Option<String>,
    current: String,
    entries: Vec<EntryInfo>,
    visible: Vec<usize>,
    selected: usize,
    multi: Vec<bool>,
    back: Vec<String>,
    fwd: Vec<String>,
    rename_buf: Option<String>,
    rename_issue: Option<String>,
    sidebar: Vec<SideItem>,
    sidebar_scroll: usize,
    side_press: Option<(usize, i32, i32)>,
    drag_favorite: Option<usize>,
    next_drag_scroll_ms: i64,
    pending_side: Option<(usize, i32, i32)>,
    pending: Vec<FinderAction>,
    drag_src: Option<(i32, i32)>,
    search_focus: bool,
    hover_side: Option<usize>,
    hover_hit: Hit,
    lights_hover: bool,
    window_active: bool,
    filters_shown: bool,
    type_index: i32,
    date_index: i32,
    scope_index: i32,
    searching: bool,
    search_rx: Option<DirectoryReply<SearchMsg>>,
    search_cancel: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    filter_pills: FilterPills,
    pending_filter: Option<(usize, i32, i32)>,
    view: FinderView,
    columns: Vec<ColumnView>,
    active_col: usize,
    gallery_loaded: Option<String>,
    gallery_thumb: Option<(String, GalleryImage)>,
    gallery_tx: std::sync::mpsc::Sender<GalleryMsg>,
    gallery_rx: std::sync::mpsc::Receiver<GalleryMsg>,
    gallery_gen: u64,
    gallery_cancel: Arc<AtomicBool>,
    pending_ctx: Option<(Option<CtxTarget>, i32, i32)>,
    pending_sort: Option<(i32, i32)>,
    crumb_hits: Vec<(f32, f32, String)>,
    status_cache: String,
    tags: std::collections::HashMap<String, i32>,
    tag_filter: Option<usize>,
    dir_stamp: Option<std::time::SystemTime>,
    query: String,
    search_mode: bool,
    sort: SortState,
    show_hidden: bool,
    light: bool,
    icons: HashMap<String, Option<PixelImage>>,
    icon_order: VecDeque<String>,
    icon_pending: HashSet<String>,
    icons_deferred: bool,
    icon_tx: std::sync::mpsc::Sender<IconMsg>,
    icon_rx: std::sync::mpsc::Receiver<IconMsg>,
    icon_gen: u64,
    icon_cancel: Arc<AtomicBool>,
    side_width: f32,
    closed: bool,
    dirty: bool,
}

/// Barra lateral del juez (`ReadSidebar`): favoritos guardados en
/// `<datos>/favoritos.txt` o las carpetas conocidas, más unidades
/// y Papelera. Síncrono (el juez carga en segundo plano con texto
/// «Cargando favoritos.»; aquí no hay parpadeo que disimular).
pub fn build_sidebar(data_dir: &str) -> Vec<SideItem> {
    let mut items = sidebar_favorites(data_dir, macdock_native::KnownFolder::path);
    items.push(SideItem {
        title: "Ubicaciones".into(),
        path: String::new(),
        glyph: String::new(),
        favorite: false,
        missing: false,
    });
    if let Some(path) = macdock_native::onedrive_folder() {
        items.push(SideItem {
            title: "OneDrive".into(),
            path: path.to_string_lossy().into_owned(),
            glyph: GLYPH_FOLDER.to_string(),
            favorite: false,
            missing: false,
        });
    }
    for root in macdock_native::win32::logical_drives() {
        items.push(SideItem {
            title: format!("Disco local ({})", root.trim_end_matches('\\')),
            path: root,
            glyph: GLYPH_DRIVE.to_string(),
            favorite: false,
            missing: false,
        });
    }
    items.push(SideItem {
        title: "Papelera".into(),
        path: "shell:RecycleBinFolder".into(),
        glyph: GLYPH_RECYCLE.to_string(),
        favorite: false,
        missing: false,
    });
    items
}

fn sidebar_favorites(
    data_dir: &str,
    resolve: impl Fn(macdock_native::KnownFolder) -> Option<std::path::PathBuf>,
) -> Vec<SideItem> {
    use macdock_native::KnownFolder::*;

    let user = std::env::var("USERNAME").unwrap_or_default();
    let folders = [
        (Profile, format!("Inicio ({user})")),
        (Desktop, "Escritorio".into()),
        (Downloads, "Descargas".into()),
        (Documents, "Documentos".into()),
        (Pictures, "Imágenes".into()),
        (Videos, "Videos".into()),
        (Music, "Música".into()),
    ];
    let profile = resolve(Profile);
    let known: Vec<_> = folders
        .into_iter()
        .enumerate()
        .filter_map(|(i, (folder, title))| {
            let path = if folder == Profile {
                profile.clone()
            } else {
                resolve(folder)
            }?;
            let legacy = profile.clone().map(|p| folder.under_profile(p));
            Some((title, path.to_string_lossy().into_owned(), i, legacy))
        })
        .collect();
    let fav_file = Path::new(data_dir).join("favoritos.txt");
    let saved: Vec<String> = match std::fs::read_to_string(&fav_file) {
        Ok(text) => {
            let mut v: Vec<String> = Vec::new();
            for p in parse_favorites(&text) {
                let path = known
                    .iter()
                    .find_map(|(_, path, _, legacy)| {
                        legacy
                            .as_ref()
                            .filter(|old| old.to_string_lossy().eq_ignore_ascii_case(&p))
                            .map(|_| path)
                    })
                    .cloned()
                    .unwrap_or(p);
                if !v.iter().any(|x| x.eq_ignore_ascii_case(&path)) {
                    v.push(path);
                }
                if v.len() >= FAVORITE_LIMIT {
                    break;
                }
            }
            v
        }
        Err(_) => known.iter().map(|(_, path, _, _)| path.clone()).collect(),
    };
    let mut items = vec![SideItem {
        title: "Favoritos".into(),
        path: String::new(),
        glyph: String::new(),
        favorite: false,
        missing: false,
    }];
    for p in &saved {
        let known_folder = known
            .iter()
            .find(|(_, kp, _, _)| kp.eq_ignore_ascii_case(p));
        let missing = !Path::new(p).is_dir();
        let mut title = match known_folder {
            Some((title, _, _, _)) => title.clone(),
            None => folder_title(p, "", "", ""),
        };
        if missing {
            title = format!("{title} (no disponible)");
        }
        items.push(SideItem {
            title,
            path: p.clone(),
            glyph: known_folder
                .and_then(|(_, _, i, _)| SIDEBAR_GLYPHS.get(*i))
                .copied()
                .unwrap_or(GLYPH_FOLDER)
                .to_string(),
            favorite: true,
            missing,
        });
    }
    items
}

fn can_add_favorite(st: &FinderState, path: &str) -> bool {
    can_add_favorite_in(&st.sidebar, path)
}

fn add_favorite(data_dir: &str, st: &mut FinderState, path: &str) -> bool {
    let ok = add_favorite_list(&mut st.sidebar, path, data_dir);
    if ok {
        st.dirty = true;
    }
    ok
}

fn remove_favorite(data_dir: &str, st: &mut FinderState, index: usize) -> bool {
    let ok = remove_favorite_list(&mut st.sidebar, index, data_dir);
    if ok {
        st.dirty = true;
    }
    ok
}

fn move_favorite(data_dir: &str, st: &mut FinderState, from: usize, to: usize) -> bool {
    let ok = move_favorite_list(&mut st.sidebar, from, to, data_dir);
    if ok {
        st.dirty = true;
    }
    ok
}

/// Etiquetas del juez (`TagNames`): 5 colores con máscara en
/// `tags.txt` ("mascara\tpath" por línea, rutas normalizadas).
pub const TAG_NAMES: [&str; 5] = ["Roja", "Naranja", "Verde", "Azul", "Violeta"];
/// Colores por tema (TagLight/TagDark del juez).
pub const TAG_LIGHT: [u32; 5] = [0xFF800000, 0xFF8B4513, 0xFF006400, 0xFF000080, 0xFF800080];
pub const TAG_DARK: [u32; 5] = [0xFFF08080, 0xFFFFDAB9, 0xFF90EE90, 0xFF87CEFA, 0xFFDDA0DD];

fn tag_drive_root(path: &str) -> Option<&str> {
    match path.as_bytes() {
        [drive, b':', b'\\' | b'/', ..] if drive.is_ascii_alphabetic() => path.get(..3),
        _ => None,
    }
}

fn tag_path_exists(path: &str) -> bool {
    match std::fs::metadata(path) {
        Ok(_) => true,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            // Drive root ausente = unidad sin conexión, no borrado.
            tag_drive_root(path).is_none_or(|root| !Path::new(root).exists())
        }
        Err(_) => true,
    }
}

/// `ReadTags`: fusiona máscaras por ruta (normalizada) y
/// reescribe el archivo sin las rutas desaparecidas.
pub fn read_tags(data_dir: &str) -> std::collections::HashMap<String, i32> {
    let file = Path::new(data_dir).join("tags.txt");
    let mut out: std::collections::HashMap<String, i32> = Default::default();
    let Ok(text) = std::fs::read_to_string(&file) else {
        return out;
    };
    let mut removed = false;
    for line in text.lines() {
        let Some(tab) = line.find('\t') else { continue };
        let Ok(mask) = line[..tab].parse::<i32>() else {
            continue;
        };
        if mask <= 0 || mask >= (1 << TAG_NAMES.len()) {
            continue;
        }
        let Some(path) = favorite_path(&line[tab + 1..]) else {
            continue;
        };
        if !tag_path_exists(&path) {
            removed = true;
            continue;
        }
        let key = path.to_lowercase();
        *out.entry(key).or_insert(0) |= mask;
    }
    if removed {
        write_tags(data_dir, &out);
    }
    out
}

fn write_tags(data_dir: &str, values: &std::collections::HashMap<String, i32>) {
    let file = Path::new(data_dir).join("tags.txt");
    let _ = std::fs::create_dir_all(data_dir);
    let mut lines: Vec<String> = values.iter().map(|(p, m)| format!("{m}\t{p}")).collect();
    lines.sort();
    let tmp = file.with_extension("txt.tmp");
    if std::fs::write(&tmp, lines.join("\n")).is_ok() {
        let _ = std::fs::remove_file(&file);
        let _ = std::fs::rename(&tmp, &file);
    }
}

fn stat_entry(path: &str) -> Option<EntryInfo> {
    let p = Path::new(path);
    let meta = std::fs::metadata(p).ok()?;
    let name = p.file_name()?.to_string_lossy().into_owned();
    let modified = meta
        .modified()
        .ok()
        .and_then(|tt| tt.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_millis() as i64);
    Some(EntryInfo {
        type_name: if meta.is_dir() {
            "Carpeta".into()
        } else {
            let ext = extension_of(&name).to_uppercase();
            if ext.is_empty() {
                "Archivo".into()
            } else {
                ext.trim_start_matches('.').to_string()
            }
        },
        name,
        path: path.to_string(),
        is_dir: meta.is_dir(),
        modified_ms: modified,
        size: if meta.is_dir() { -1 } else { meta.len() as i64 },
    })
}

fn sidebar_row_h(scale: f32) -> f32 {
    32.0 * scale
}

/// Filas de la barra lateral que caben entre las barras superior/filtros
/// y la barra de ruta.
fn sidebar_visible_rows(height: i32, scale: f32, filters_shown: bool) -> usize {
    let top = content_top(filters_shown, scale);
    let bottom = height as f32 - PATH_H * scale;
    (((bottom - top) / sidebar_row_h(scale)).floor().max(1.0)) as usize
}

/// Índice superior visible acotado al contenido de la barra lateral
/// (equivale al `TopIndex` del ListBox del juez).
fn sidebar_top_clamped(
    len: usize,
    scroll: usize,
    height: i32,
    scale: f32,
    filters_shown: bool,
) -> usize {
    let rows = sidebar_visible_rows(height, scale, filters_shown);
    scroll.min(len.saturating_sub(rows))
}

/// Filas que caben en el área de contenido (Lista: 26·s bajo la cabecera
/// de 22·s; Iconos: 112·s por fila de celdas).
fn content_visible_rows(view: FinderView, height: i32, scale: f32, filters: bool) -> usize {
    let top = content_top(filters, scale);
    let bottom = height as f32 - PATH_H * scale;
    let extra = if matches!(view, FinderView::List | FinderView::Gallery) {
        22.0 * scale
    } else {
        0.0
    };
    let row_h = if view == FinderView::Icons {
        112.0 * scale
    } else {
        26.0 * scale
    };
    (((bottom - top - extra) / row_h).floor().max(1.0)) as usize
}

fn icon_columns(content_w: f32, scale: f32) -> usize {
    ((content_w - 24.0 * scale) / (92.0 * scale))
        .floor()
        .max(1.0) as usize
}

fn icon_item_at(x: f32, y: f32, cols: usize, scroll: usize, scale: f32) -> Option<usize> {
    let x = x - 12.0 * scale;
    if x < 0.0 || y < 0.0 {
        return None;
    }
    let col = (x / (92.0 * scale)) as usize;
    let row = (y / (112.0 * scale)) as usize + scroll;
    (col < cols).then_some(row * cols + col)
}

/// Pista y totales del desplazamiento del contenido (Iconos y Lista).
fn content_scroll_geometry(
    st: &FinderState,
    height: i32,
    scale: f32,
    content_w: f32,
) -> (f32, f32, usize, usize) {
    let top = content_top(st.filters_shown, scale);
    let track_y = if matches!(st.view, FinderView::List | FinderView::Gallery) {
        top + 22.0 * scale
    } else {
        top
    };
    let track_h = (height as f32 - PATH_H * scale - track_y).max(0.0);
    let rows = content_visible_rows(st.view, height, scale, st.filters_shown);
    let total = if st.view == FinderView::Icons {
        st.visible.len().div_ceil(icon_columns(content_w, scale))
    } else {
        st.visible.len()
    };
    (track_y, track_h, total, rows)
}

/// Zona pulsada en la ventana (espejo del layout de `draw_finder`).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hit {
    None,
    Close,
    Back,
    Fwd,
    SortBtn,
    View(FinderView),
    SearchBox,
    Crumb(usize),
    Filter(u8),
    Side(usize),
    Item(usize),
    SortCol(usize),
    ColumnItem(usize, usize),
    Scrollbar,
    ColumnScrollbar(usize),
}

use toolbar::{top_controls, FINDER_VIEWS};

/// Arrastre de la barra de posición: `grab` es la distancia entre el
/// puntero y el borde superior del pulgar.
#[derive(Clone, Copy, Debug)]
struct ScrollDrag {
    target: ScrollTarget,
    grab: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum ScrollTarget {
    Content,
    Column(usize),
}

fn finder_hit(px: f32, py: f32, width: i32, height: i32, scale: f32, st: &FinderState) -> Hit {
    let side_width = st.side_width;
    let top_h = TOP_H * scale;
    let cy = top_h / 2.0;
    let d = 12.5 * scale;
    let step = 20.0 * scale;
    let lx = 18.0 * scale;
    let ly = cy - d / 2.0;
    let hit_r = d / 2.0 + 3.0 * scale;
    for i in 0..3 {
        let cx = lx + d / 2.0 + i as f32 * step;
        let cyc = ly + d / 2.0;
        let (dx, dy) = (px - cx, py - cyc);
        if dx * dx + dy * dy <= hit_r * hit_r {
            return if i == 0 { Hit::Close } else { Hit::None };
        }
    }
    if py < top_h {
        let x0 = side_width + 14.0 * scale;
        if in_rect(px, py, x0, cy - 14.0 * scale, 28.0 * scale, 28.0 * scale) {
            return Hit::Back;
        }
        if in_rect(
            px,
            py,
            x0 + 30.0 * scale,
            cy - 14.0 * scale,
            28.0 * scale,
            28.0 * scale,
        ) {
            return Hit::Fwd;
        }
        let (sort, views, search) = top_controls(width, side_width, scale);
        let contains = |(x, y, w, h)| in_rect(px, py, x, y, w, h);
        if contains(sort) {
            return Hit::SortBtn;
        }
        for ((view, _), rect) in FINDER_VIEWS.into_iter().zip(views) {
            if contains(rect) {
                return Hit::View(view);
            }
        }
        if contains(search) {
            return Hit::SearchBox;
        }
        return Hit::None;
    }
    if st.filters_shown && py < top_h + FILTER_H * scale {
        let p = &st.filter_pills;
        let checks: [(u8, Option<Rect4>); 5] = [
            (0, p.type_rect),
            (1, p.date_rect),
            (2, p.scope_rect),
            (3, p.run_rect),
            (4, p.cancel_rect),
        ];
        for (id, r) in checks {
            if let Some((rx, ry, rw, rh)) = r {
                if in_rect(px, py, rx, ry, rw, rh) {
                    return Hit::Filter(id);
                }
            }
        }
        return Hit::None;
    }
    let bottom = height as f32 - PATH_H * scale;
    if py >= bottom {
        for (i, (cx, cw, _)) in st.crumb_hits.iter().enumerate() {
            if px >= *cx && px < cx + cw {
                return Hit::Crumb(i);
            }
        }
        return Hit::None;
    }
    let start = sidebar_top_clamped(
        st.sidebar.len(),
        st.sidebar_scroll,
        height,
        scale,
        st.filters_shown,
    );
    let top = content_top(st.filters_shown, scale);
    if px < side_width {
        if py >= top {
            let idx = start + ((py - top) / sidebar_row_h(scale)) as usize;
            if idx < st.sidebar.len() {
                return Hit::Side(idx);
            }
        }
        return Hit::None;
    }
    let content_x = side_width + 1.0 * scale;
    let gallery_w = if st.view == FinderView::Gallery {
        gallery_width(width, scale, side_width)
    } else {
        0.0
    };
    let content_w = (width as f32 - content_x - gallery_w).max(0.0);
    if px < content_x || px >= content_x + content_w {
        return Hit::None;
    }
    let top = content_top(st.filters_shown, scale);
    let visible_len = st.visible.len();
    if st.view != FinderView::Columns {
        let (track_y, track_h, total, rows) = content_scroll_geometry(st, height, scale, content_w);
        let sx = content_x + content_w - 8.0 * scale;
        if px >= sx && px < content_x + content_w {
            if let Some((ty, th)) = scroll_thumb(
                track_y,
                track_h,
                total,
                rows,
                st.content_scroll,
                24.0 * scale,
            ) {
                if py >= ty - 2.0 * scale && py <= ty + th + 2.0 * scale {
                    return Hit::Scrollbar;
                }
            }
        }
    }
    if st.view == FinderView::Columns {
        let col_w = 220.0 * scale;
        let col_step = 221.0 * scale;
        let (_first, offset) = column_layout(st.columns.len(), st.active_col, content_w, scale);
        if py < top || px < content_x || px >= content_x + content_w {
            return Hit::None;
        }
        let rel_x = px - content_x + offset;
        let ci = (rel_x / col_step).floor() as i64;
        if ci < 0 || rel_x - ci as f32 * col_step >= col_w {
            return Hit::None;
        }
        let Some(col) = st.columns.get(ci as usize) else {
            return Hit::None;
        };
        let panel_h = (height as f32 - top - PATH_H * scale).max(0.0);
        let rows = ((panel_h / (26.0 * scale)).floor().max(1.0)) as usize;
        let x = content_x + ci as f32 * col_step - offset;
        if px >= x + col_w - 7.0 * scale && px < x + col_w {
            if let Some((ty, th)) = scroll_thumb(
                top,
                panel_h,
                col.entries.len(),
                rows,
                col.scroll,
                24.0 * scale,
            ) {
                if py >= ty - 2.0 * scale && py <= ty + th + 2.0 * scale {
                    return Hit::ColumnScrollbar(ci as usize);
                }
            }
        }
        let vi = ((py - top) / (26.0 * scale)).floor() as i64;
        if vi < 0 {
            return Hit::None;
        }
        let vi = vi as usize + col.scroll;
        if vi < col.entries.len() {
            return Hit::ColumnItem(ci as usize, vi);
        }
        return Hit::None;
    }
    if st.view == FinderView::Icons {
        return icon_item_at(
            px - content_x,
            py - top,
            icon_columns(content_w, scale),
            st.content_scroll,
            scale,
        )
        .filter(|&vi| vi < visible_len)
        .map_or(Hit::None, Hit::Item);
    }
    if py >= top && py < top + 22.0 * scale {
        let columns = list_column_widths(content_w, scale);
        let offset = st.list_scroll_x.min(list_scroll_limit(columns, content_w));
        return list_header_at(columns, px - content_x + offset).map_or(Hit::None, Hit::SortCol);
    }
    let ry0 = top + 22.0 * scale;
    if py >= ry0 && px >= content_x {
        let vi = ((py - ry0) / (26.0 * scale)) as usize + st.content_scroll;
        if vi < visible_len {
            return Hit::Item(vi);
        }
    }
    Hit::None
}

/// Estado de resalte bajo el puntero: fila de la barra lateral, control de
/// la barra superior y grupo de semáforos (como `sideHover`/`lightsHover`
/// del juez).
#[derive(Clone, Copy, Debug, PartialEq)]
struct HoverState {
    side: Option<usize>,
    hit: Hit,
    lights: bool,
}

fn lights_group_rect(scale: f32) -> (f32, f32, f32, f32) {
    let d = 12.5 * scale;
    let cy = TOP_H * scale / 2.0;
    (
        18.0 * scale - 4.0 * scale,
        cy - d / 2.0 - 4.0 * scale,
        20.0 * scale * 2.0 + d + 8.0 * scale,
        d + 8.0 * scale,
    )
}

#[allow(clippy::too_many_arguments)]
fn sidebar_hover_row(
    px: f32,
    py: f32,
    height: i32,
    scale: f32,
    side_width: f32,
    filters_shown: bool,
    len: usize,
    scroll: usize,
    is_header: impl Fn(usize) -> bool,
) -> Option<usize> {
    if px >= side_width {
        return None;
    }
    let top = content_top(filters_shown, scale);
    let bottom = height as f32 - PATH_H * scale;
    if py < top || py >= bottom {
        return None;
    }
    let rh = sidebar_row_h(scale);
    let start = sidebar_top_clamped(len, scroll, height, scale, filters_shown);
    let off = ((py - top) / rh).floor() as usize;
    let idx = start + off;
    if idx >= len || is_header(idx) || top + (off + 1) as f32 * rh > bottom + 0.5 * scale {
        return None;
    }
    Some(idx)
}

fn sidebar_hover_index(
    px: f32,
    py: f32,
    height: i32,
    scale: f32,
    st: &FinderState,
) -> Option<usize> {
    sidebar_hover_row(
        px,
        py,
        height,
        scale,
        st.side_width,
        st.filters_shown,
        st.sidebar.len(),
        st.sidebar_scroll,
        |i| st.sidebar[i].path.is_empty(),
    )
}

fn hover_at(px: f32, py: f32, width: i32, height: i32, scale: f32, st: &FinderState) -> HoverState {
    let mut out = HoverState {
        side: None,
        hit: Hit::None,
        lights: false,
    };
    if st.drag_favorite.is_some() || st.side_press.is_some() {
        out.side = sidebar_hover_index(px, py, height, scale, st);
        return out;
    }
    if py < TOP_H * scale {
        let (gx, gy, gw, gh) = lights_group_rect(scale);
        if in_rect(px, py, gx, gy, gw, gh) {
            out.lights = true;
            return out;
        }
        out.hit = match finder_hit(px, py, width, height, scale, st) {
            Hit::Back if !st.back.is_empty() => Hit::Back,
            Hit::Fwd if !st.fwd.is_empty() => Hit::Fwd,
            h @ (Hit::SortBtn | Hit::View(_) | Hit::SearchBox) => h,
            _ => Hit::None,
        };
        return out;
    }
    out.side = sidebar_hover_index(px, py, height, scale, st);
    out
}

fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

fn show_file_outcome(action: &str, outcome: macdock_native::fileops::FileOutcome) {
    use macdock_native::fileops::FileOutcome;
    let message = match outcome {
        FileOutcome::Complete => return,
        FileOutcome::Cancelled => format!("Se canceló la operación de {action}."),
        FileOutcome::Incomplete => format!("No se completó la operación de {action}."),
        FileOutcome::Failed => format!("Windows informó de un error al {action}."),
    };
    macdock_native::win32::message_box_warning(
        &format!("{message} Algunos cambios pueden haberse aplicado."),
        "Finder",
    );
}

fn listing_error(error: &std::io::Error) -> String {
    let label = match error.raw_os_error() {
        Some(5) => "Acceso denegado",
        Some(15 | 21 | 1167) => "Unidad no disponible",
        Some(51 | 53 | 64 | 67 | 1201 | 1231 | 2250) => "Ubicación de red no disponible",
        Some(2 | 3) => "Ruta no encontrada",
        _ => "Error al enumerar la carpeta",
    };
    error.raw_os_error().map_or_else(
        || format!("{label} ({error})"),
        |code| format!("{label} (Windows {code})"),
    )
}

/// Resultado de la enumeración por lotes del trabajador compartido.
enum ListMsg {
    Batch { gen: u64, entries: Vec<EntryInfo> },
    Done { gen: u64, issue: Option<String> },
}

const DIRECTORY_WORK_LIMIT: usize = 8;
const PENDING_LIST_BATCHES: usize = 8;
const DIRECTORY_BUSY: &str = "Finder está ocupado; vuelve a intentarlo";
static DIRECTORY_WORK: AtomicUsize = AtomicUsize::new(0);

struct DirectoryPermit;

impl DirectoryPermit {
    fn acquire() -> Option<Self> {
        DIRECTORY_WORK
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |count| {
                (count < DIRECTORY_WORK_LIMIT).then_some(count + 1)
            })
            .ok()
            .map(|_| Self)
    }
}

impl Drop for DirectoryPermit {
    fn drop(&mut self) {
        DIRECTORY_WORK.fetch_sub(1, Ordering::Relaxed);
    }
}

const LOAD_BATCH: usize = 128;

fn read_entry(
    entry: std::io::Result<std::fs::DirEntry>,
    show_hidden: bool,
    first_error: &mut Option<String>,
) -> Option<(EntryInfo, Option<u32>)> {
    let entry = match entry {
        Ok(entry) => entry,
        Err(error) => {
            first_error.get_or_insert_with(|| listing_error(&error));
            return None;
        }
    };
    let path = entry.path();
    let name = entry.file_name().to_string_lossy().into_owned();
    let meta = match entry.metadata() {
        Ok(m) => Some(m),
        Err(error) => {
            first_error.get_or_insert_with(|| {
                if matches!(error.raw_os_error(), Some(2 | 3)) {
                    "Una entrada desapareció durante el listado".into()
                } else {
                    listing_error(&error)
                }
            });
            None
        }
    };
    use std::os::windows::fs::{FileTypeExt, MetadataExt};
    let attrs = meta
        .as_ref()
        .map(MetadataExt::file_attributes)
        .or_else(|| macdock_native::win32::file_attributes(&path.to_string_lossy()));
    let kind = match entry.file_type() {
        Ok(ty) => Some(ty.is_dir() || ty.is_symlink_dir()),
        Err(error) => {
            first_error.get_or_insert_with(|| listing_error(&error));
            attrs.map(|attr| attr & 0x10 != 0)
        }
    };
    let is_dir = kind == Some(true);
    if !folder_entry_visible(&name, is_dir, attrs.unwrap_or(0), show_hidden) {
        return None;
    }
    let modified = meta
        .as_ref()
        .and_then(|meta| meta.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_millis() as i64);
    Some((
        EntryInfo {
            type_name: if kind.is_none() {
                "Tipo desconocido".into()
            } else if is_dir {
                "Carpeta".into()
            } else {
                let ext = extension_of(&name).to_uppercase();
                if ext.is_empty() {
                    "Archivo".into()
                } else {
                    ext.trim_start_matches('.').to_string()
                }
            },
            name,
            path: path.to_string_lossy().into_owned(),
            is_dir,
            modified_ms: modified,
            size: if is_dir {
                -1
            } else {
                meta.map_or(0, |m| m.len() as i64)
            },
        },
        attrs,
    ))
}

fn load_entries(folder: &str, show_hidden: bool) -> (Vec<EntryInfo>, Option<String>) {
    load_entries_until(folder, show_hidden, || false)
}

fn load_entries_until(
    folder: &str,
    show_hidden: bool,
    cancelled: impl Fn() -> bool,
) -> (Vec<EntryInfo>, Option<String>) {
    let mut out = Vec::new();
    if cancelled() {
        return (out, None);
    }
    let rd = match std::fs::read_dir(folder) {
        Ok(rd) => rd,
        Err(error) => return (out, Some(listing_error(&error))),
    };
    let mut first_error = None;
    for entry in rd {
        if cancelled() {
            return (Vec::new(), None);
        }
        if let Some((e, _)) = read_entry(entry, show_hidden, &mut first_error) {
            out.push(e);
        }
    }
    (out, first_error.map(|e| format!("Listado parcial: {e}")))
}

/// Enumeración en lotes para el trabajador compartido: la UI nunca espera;
/// entre lotes comprueba la cancelación.
fn enumerate_batches(
    gen: u64,
    folder: String,
    show_hidden: bool,
    cancelled: impl Fn() -> bool,
    tx: std::sync::mpsc::SyncSender<ListMsg>,
) {
    if cancelled() {
        return;
    }
    let mut out = Vec::new();
    let rd = match std::fs::read_dir(&folder) {
        Ok(rd) => rd,
        Err(error) => {
            let _ = tx.send(ListMsg::Done {
                gen,
                issue: Some(listing_error(&error)),
            });
            return;
        }
    };
    let mut first_error = None;
    for entry in rd {
        if cancelled() {
            return;
        }
        if let Some((e, _)) = read_entry(entry, show_hidden, &mut first_error) {
            out.push(e);
        }
        if out.len() >= LOAD_BATCH
            && tx
                .send(ListMsg::Batch {
                    gen,
                    entries: std::mem::take(&mut out),
                })
                .is_err()
        {
            return;
        }
    }
    if cancelled() {
        return;
    }
    if !out.is_empty() && tx.send(ListMsg::Batch { gen, entries: out }).is_err() {
        return;
    }
    let _ = tx.send(ListMsg::Done {
        gen,
        issue: first_error.map(|e| format!("Listado parcial: {e}")),
    });
}

fn system_now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map_or(0, |d| d.as_millis() as i64)
}

/// Días desde 1970-01-01 para una fecha civil (algoritmo civil_from_days).
fn civil_days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn local_epoch_ms(y: i64, mo: i64, d: i64, hh: i64, mm: i64, ss: i64) -> i64 {
    civil_days(y, mo, d) * 86_400_000 + (hh * 3600 + mm * 60 + ss) * 1000
}

/// Umbral de `SearchMatch` para el índice de fecha (1..4) en hora local.
fn date_from_now(date_index: i32) -> Option<i64> {
    if date_index == 0 {
        return None;
    }
    let now_ms = system_now_ms();
    if date_index == 4 {
        let (y, mo, d, _, hh, mm, ss) = macdock_native::win32::local_time();
        let local_now = local_epoch_ms(
            y as i64, mo as i64, d as i64, hh as i64, mm as i64, ss as i64,
        );
        let offset = local_now - (now_ms / 1000) * 1000;
        Some(local_epoch_ms(y as i64, 1, 1, 0, 0, 0) - offset)
    } else {
        date_threshold_ms(date_index, now_ms, 0)
    }
}

#[allow(clippy::too_many_arguments)]
fn walk_search(
    root: String,
    query: String,
    ty: i32,
    from_ms: Option<i64>,
    scoped: bool,
    show_hidden: bool,
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    tx: std::sync::mpsc::SyncSender<SearchMsg>,
) {
    use std::sync::atomic::Ordering;
    let mut pending: Vec<EntryInfo> = Vec::new();
    let mut stack = vec![root];
    let mut issue = None;
    let mut empty = true;
    let mut folders = 0usize;
    while let Some(dir) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        let rd = match std::fs::read_dir(&dir) {
            Ok(rd) => rd,
            Err(error) if folders == 0 => {
                let _ = tx.send(SearchMsg::Done {
                    issue: Some(listing_error(&error)),
                    empty: false,
                });
                return;
            }
            Err(error) => {
                issue.get_or_insert_with(|| listing_error(&error));
                continue;
            }
        };
        folders += 1;
        for entry in rd {
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            let Some((entry, attrs)) = read_entry(entry, show_hidden, &mut issue) else {
                continue;
            };
            empty = false;
            if entry.is_dir
                && !scoped
                && entry.name != "node_modules"
                && attrs.is_some_and(|a| a & (0x0400 | 0x1000 | 0x0004_0000 | 0x0040_0000) == 0)
            {
                stack.push(entry.path.clone());
            }
            if search_match(
                &entry.name,
                entry.is_dir,
                entry.modified_ms,
                &query,
                ty,
                from_ms,
            ) {
                pending.push(entry);
                if pending.len() >= 64
                    && tx
                        .send(SearchMsg::Rows(std::mem::take(&mut pending)))
                        .is_err()
                {
                    return;
                }
            }
        }
        if folders.is_multiple_of(32) && tx.send(SearchMsg::Progress).is_err() {
            return;
        }
    }
    if cancel.load(Ordering::Relaxed)
        || (!pending.is_empty() && tx.send(SearchMsg::Rows(pending)).is_err())
    {
        return;
    }
    let _ = tx.send(SearchMsg::Done {
        issue: issue.map(|e| format!("Búsqueda parcial: {e}")),
        empty,
    });
}

impl FinderState {
    fn cancel_pending_images(&mut self) {
        self.icon_gen += 1;
        self.icon_cancel.store(true, Ordering::Relaxed);
        self.icon_cancel = Arc::new(AtomicBool::new(false));
        self.icon_pending.clear();
        self.icons_deferred = false;
        self.cancel_gallery();
    }
    fn cancel_gallery(&mut self) {
        self.gallery_gen += 1;
        self.gallery_cancel.store(true, Ordering::Relaxed);
        self.gallery_cancel = Arc::new(AtomicBool::new(false));
        self.gallery_loaded = None;
        self.gallery_thumb = None;
    }
    fn reload_blocking(&mut self) {
        if self.searching {
            self.cancel_search();
        }
        if self.view == FinderView::Columns {
            self.reload_columns();
            return;
        }
        self.dir_stamp = std::fs::metadata(&self.current)
            .and_then(|m| m.modified())
            .ok();
        let (entries, issue) = load_entries(&self.current, self.show_hidden);
        self.entries = ordered(&entries, self.sort);
        self.listing_issue = issue;
        self.multi = vec![false; self.entries.len()];
        self.rename_buf = None;
        self.apply_filter();
        self.cancel_pending_images();
    }
    /// Carga asíncrona: la ventana aparece al instante con «Cargando…» y
    /// el trabajador compartido enumera por lotes. Una generación nueva
    /// cancela la anterior y descarta sus resultados.
    fn reload_async(&mut self, keep_selection: bool) {
        if self.searching {
            self.cancel_search();
        }
        if self.view == FinderView::Columns {
            self.reload_columns();
            return;
        }
        self.load_gen += 1;
        let gen = self.load_gen;
        if let Some(c) = self.load_cancel.take() {
            c.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.load_rx = None;
        self.loading = true;
        self.listing_issue = None;
        if keep_selection {
            if self.load_selected.is_none() {
                self.load_selected = self
                    .visible
                    .get(self.selected)
                    .and_then(|&ei| self.entries.get(ei))
                    .map(|e| e.path.clone());
            }
        } else {
            self.load_selected = None;
            self.selected = 0;
            self.content_scroll = 0;
        }
        self.entries.clear();
        self.visible.clear();
        self.multi.clear();
        self.rename_buf = None;
        self.cancel_pending_images();
        self.dir_stamp = std::fs::metadata(&self.current)
            .and_then(|m| m.modified())
            .ok();
        self.dirty = true;
        let Some(permit) = DirectoryPermit::acquire() else {
            self.loading = false;
            self.load_selected = None;
            self.listing_issue = Some(DIRECTORY_BUSY.into());
            return;
        };
        let (tx, rx) = std::sync::mpsc::sync_channel(PENDING_LIST_BATCHES);
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let permit = Arc::new(permit);
        self.load_rx = Some((rx, permit.clone()));
        self.load_cancel = Some(cancel.clone());
        let folder = self.current.clone();
        let show_hidden = self.show_hidden;
        crate::ui_worker::submit(move || {
            let _permit = permit;
            enumerate_batches(
                gen,
                folder,
                show_hidden,
                || cancel.load(Ordering::Relaxed),
                tx,
            );
        });
    }
    /// Drena los lotes del trabajador; devuelve si hubo cambios.
    fn poll_load(&mut self) -> bool {
        let Some((rx, permit)) = self.load_rx.take() else {
            return false;
        };
        let gen = self.load_gen;
        let mut changed = false;
        let mut keep = true;
        loop {
            match rx.try_recv() {
                Ok(ListMsg::Batch { gen: g, entries }) if g == gen => {
                    if entries.is_empty() {
                        continue;
                    }
                    self.entries.extend(entries);
                    self.entries = ordered(&self.entries, self.sort);
                    self.multi.resize(self.entries.len(), false);
                    self.apply_filter();
                    if let Some(p) = self.load_selected.as_deref() {
                        if let Some(vi) = self
                            .visible
                            .iter()
                            .position(|&ei| self.entries[ei].path.eq_ignore_ascii_case(p))
                        {
                            self.selected = vi;
                        }
                    }
                    changed = true;
                }
                Ok(ListMsg::Done { gen: g, issue }) if g == gen => {
                    self.loading = false;
                    self.loading_done();
                    self.listing_issue = issue;
                    keep = false;
                    changed = true;
                    break;
                }
                Ok(_) => {
                    // Generación vieja: se descarta.
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.loading = false;
                    self.loading_done();
                    keep = false;
                    changed = true;
                    break;
                }
            }
        }
        if keep {
            self.load_rx = Some((rx, permit));
        }
        if changed {
            self.dirty = true;
        }
        changed
    }
    fn loading_done(&mut self) {
        self.load_selected = None;
        self.load_cancel = None;
        if self.selected >= self.visible.len() {
            self.selected = self.visible.len().saturating_sub(1);
        }
    }
    fn column_new(path: &str) -> ColumnView {
        ColumnView {
            listing_issue: None,
            scroll: 0,
            path: path.to_string(),
            entries: Vec::new(),
            selected: None,
            pending: None,
        }
    }
    fn request_column(&mut self, index: usize) {
        self.load_gen += 1;
        let generation = self.load_gen;
        let column = &mut self.columns[index];
        let selected_path = column
            .selected
            .take()
            .and_then(|i| column.entries.get(i).map(|e| e.path.clone()))
            .or_else(|| {
                column
                    .pending
                    .as_mut()
                    .and_then(|old| old.selected_path.take())
            });
        column.entries.clear();
        column.listing_issue = None;
        column.pending = None;
        let Some(permit) = DirectoryPermit::acquire() else {
            column.listing_issue = Some(DIRECTORY_BUSY.into());
            self.dirty = true;
            return;
        };
        let path = column.path.clone();
        let show_hidden = self.show_hidden;
        let lease = Arc::new(());
        let cancel = Arc::downgrade(&lease);
        let (tx, rx) = std::sync::mpsc::sync_channel(PENDING_LIST_BATCHES);
        let permit = Arc::new(permit);
        let worker_permit = permit.clone();
        crate::ui_worker::submit(move || {
            let _permit = worker_permit;
            enumerate_batches(
                generation,
                path,
                show_hidden,
                || cancel.strong_count() == 0,
                tx,
            );
        });
        column.pending = Some(ColumnLoad {
            generation,
            selected_path,
            _lease: lease,
            reply: (rx, permit),
            entries: Vec::new(),
        });
        self.dirty = true;
    }

    fn poll_columns(&mut self) {
        for column in &mut self.columns {
            let Some(load) = &mut column.pending else {
                continue;
            };
            loop {
                match load.reply.0.try_recv() {
                    Ok(ListMsg::Batch { gen, entries }) if gen == load.generation => {
                        load.entries.extend(entries);
                        continue;
                    }
                    Ok(ListMsg::Done { gen, issue }) if gen == load.generation => {
                        column.entries = ordered(&load.entries, self.sort);
                        column.selected = load.selected_path.as_ref().and_then(|path| {
                            column
                                .entries
                                .iter()
                                .position(|entry| entry.path.eq_ignore_ascii_case(path))
                        });
                        column.scroll = column.scroll.min(column.entries.len().saturating_sub(1));
                        column.listing_issue = issue;
                    }
                    Ok(_) | Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        column.listing_issue = Some("No se pudo completar el listado".into());
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                }
                column.pending = None;
                self.dirty = true;
                break;
            }
        }
    }
    fn reload_columns(&mut self) {
        self.dir_stamp = std::fs::metadata(&self.current)
            .and_then(|m| m.modified())
            .ok();
        for i in 0..self.columns.len() {
            self.request_column(i);
        }
        if let Some(last) = self.columns.last() {
            self.current = last.path.clone();
        }
    }
    fn start_columns(&mut self) {
        if let Some(cancel) = self.load_cancel.take() {
            cancel.store(true, Ordering::Relaxed);
        }
        self.load_rx = None;
        self.load_selected = None;
        self.loading = false;
        if self.searching {
            self.cancel_search();
        }
        self.columns.clear();
        self.columns.push(Self::column_new(&self.current));
        self.request_column(0);
        self.active_col = 0;
        self.dir_stamp = std::fs::metadata(&self.current)
            .and_then(|m| m.modified())
            .ok();
    }
    /// `SetView` del juez. Entrar/salir de columnas recarga la carpeta
    /// actual; galería limpia la miniatura previa.
    fn set_view(&mut self, view: FinderView) {
        if self.view == view {
            return;
        }
        let was_columns = self.view == FinderView::Columns;
        self.view = view;
        self.content_scroll = 0;
        self.scroll_drag = None;
        self.rename_buf = None;
        self.search_focus = false;
        self.cancel_gallery();
        if view == FinderView::Columns {
            self.tag_filter = None;
            self.search_mode = false;
            self.query.clear();
            self.multi.iter_mut().for_each(|m| *m = false);
            self.start_columns();
        } else if was_columns {
            self.columns.clear();
            self.reload_async(true);
        }
        if view == FinderView::Gallery && self.visible.is_empty() {
            self.selected = 0;
        }
        self.dirty = true;
    }
    /// Selecciona una fila en una columna: si es carpeta abre/reemplaza
    /// la columna hija; si es archivo recorta las columnas hijas.
    fn column_select(&mut self, ci: usize, vi: usize) {
        let Some(col) = self.columns.get_mut(ci) else {
            return;
        };
        if col.entries.is_empty() {
            return;
        }
        let vi = vi.min(col.entries.len() - 1);
        col.selected = Some(vi);
        let entry = col.entries[vi].clone();
        let col_path = col.path.clone();
        self.active_col = ci;
        let target = if entry.is_dir {
            entry.path.clone()
        } else {
            col_path
        };
        let keep_child = entry.is_dir
            && self
                .columns
                .get(ci + 1)
                .is_some_and(|child| child.path == entry.path);
        if !keep_child {
            self.columns.truncate(ci + 1);
        }
        if !target.eq_ignore_ascii_case(&self.current) {
            self.back.push(self.current.clone());
            self.fwd.clear();
            self.current = target;
        }
        if entry.is_dir && !keep_child {
            self.columns.push(Self::column_new(&entry.path));
            self.request_column(ci + 1);
        }
        self.dir_stamp = std::fs::metadata(&self.current)
            .and_then(|m| m.modified())
            .ok();
    }
    fn active_column_entry(&self) -> Option<&EntryInfo> {
        let col = self.columns.get(self.active_col)?;
        let vi = col.selected?;
        col.entries.get(vi)
    }
    fn open_active_column(&mut self) {
        let Some(entry) = self.active_column_entry().cloned() else {
            return;
        };
        if entry.is_dir {
            if let Some(col) = self.columns.get(self.active_col) {
                if let Some(vi) = col.selected {
                    self.column_select(self.active_col, vi);
                }
            }
        } else {
            self.pending.push(FinderAction::Open(entry.path));
        }
    }
    fn gallery_single_entry(&self) -> Option<&EntryInfo> {
        if self.multi.iter().filter(|m| **m).count() > 1 {
            return None;
        }
        self.selected_entry()
    }
    fn update_gallery(&mut self, width: i32, scale: f32) -> bool {
        if self.view != FinderView::Gallery {
            return false;
        }
        let path = self.gallery_single_entry().map(|e| e.path.clone());
        let same = match (self.gallery_loaded.as_deref(), path.as_deref()) {
            (Some(a), Some(b)) => same_gallery_path(a, b),
            (None, None) => true,
            _ => false,
        };
        if same {
            return false;
        }
        let discarded = self.gallery_loaded.is_some() || self.gallery_thumb.is_some();
        if discarded {
            self.cancel_gallery();
            self.dirty = true;
        }
        let Some(p) = path else {
            return discarded;
        };
        let Some(permit) = images::ImagePermit::acquire() else {
            return discarded;
        };
        self.gallery_loaded = Some(p.clone());
        let gen = self.gallery_gen;
        let cancel = self.gallery_cancel.clone();
        let tx = self.gallery_tx.clone();
        let gw = gallery_width(width, scale, self.side_width);
        let size = ((gw - 24.0 * scale).round() as i32).clamp(128, 384);
        let job = crate::ui_worker::submit(move || {
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            let image = if let Some(reason) = preview_blocked(&p) {
                GalleryImage::Blocked(reason)
            } else if media_thumbnail_eligible(&p) {
                match finder_thumbnail(&p, size) {
                    Some(t) => GalleryImage::Thumb(t),
                    None => match finder_icon_image(&p, size.min(128)) {
                        Some(i) => GalleryImage::Icon(i),
                        None => GalleryImage::Unavailable,
                    },
                }
            } else {
                match finder_icon_image(&p, size.min(128)) {
                    Some(i) => GalleryImage::Icon(i),
                    None => GalleryImage::Unavailable,
                }
            };
            if !cancel.load(Ordering::Relaxed) {
                let _ = tx.send(GalleryMsg {
                    gen,
                    path: p,
                    image,
                    _permit: permit,
                });
            }
        });
        if let Err(std::sync::mpsc::TryRecvError::Disconnected) = job.try_recv() {
            self.gallery_thumb = self
                .gallery_loaded
                .clone()
                .map(|path| (path, GalleryImage::Unavailable));
        }
        self.dirty = true;
        true
    }
    /// Pide por el trabajador compartido solo los iconos de las rutas que
    /// se están pintando; los ya pedidos o en caché no se repiten.
    fn ensure_icons(&mut self, paths: &[String]) {
        let gen = self.icon_gen;
        self.icons_deferred = false;
        for p in paths {
            if self.icons.contains_key(p) || self.icon_pending.contains(p) {
                continue;
            }
            let Some(permit) = images::ImagePermit::acquire() else {
                self.icons_deferred = true;
                break;
            };
            self.icon_pending.insert(p.clone());
            let p = p.clone();
            let cancel = self.icon_cancel.clone();
            let tx = self.icon_tx.clone();
            crate::ui_worker::submit(move || {
                if cancel.load(Ordering::Relaxed) {
                    return;
                }
                let image = finder_icon_image(&p, 64);
                let _ = tx.send(IconMsg::Done {
                    gen,
                    path: p,
                    image,
                    _permit: permit,
                });
            });
        }
    }
    /// Drena resultados de iconos y vista previa sin bloquear.
    fn poll_images(&mut self) -> bool {
        let mut changed = false;
        while let Ok(IconMsg::Done {
            gen, path, image, ..
        }) = self.icon_rx.try_recv()
        {
            if gen != self.icon_gen {
                continue;
            }
            self.icon_pending.remove(&path);
            cache_put_icon(&mut self.icons, &mut self.icon_order, path, image);
            changed = true;
        }
        while let Ok(GalleryMsg {
            gen, path, image, ..
        }) = self.gallery_rx.try_recv()
        {
            if gen != self.gallery_gen {
                continue;
            }
            self.gallery_thumb = Some((path, image));
            changed = true;
        }
        if changed {
            self.dirty = true;
        }
        changed
    }
    /// Rutas de la selección (múltiple si hay, si no la entrada actual).
    fn selection_paths(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .visible
            .iter()
            .filter(|&&ei| self.multi.get(ei).copied().unwrap_or(false))
            .map(|&ei| self.entries[ei].path.clone())
            .collect();
        if out.is_empty() {
            if let Some(&ei) = self.visible.get(self.selected) {
                out.push(self.entries[ei].path.clone());
            }
        }
        out
    }
    fn selected_entry(&self) -> Option<&EntryInfo> {
        self.visible.get(self.selected).map(|&ei| &self.entries[ei])
    }
    /// Navega empujando historial.
    fn navigate(&mut self, path: &str) {
        self.tag_filter = None;
        if path.eq_ignore_ascii_case(&self.current) {
            return;
        }
        if self.searching {
            self.cancel_search();
        }
        self.back.push(self.current.clone());
        self.fwd.clear();
        self.current = path.to_string();
        self.content_scroll = 0;
        self.search_mode = false;
        self.query.clear();
        self.selected = 0;
        self.search_focus = false;
        if self.view == FinderView::Columns {
            self.start_columns();
        } else {
            self.reload_async(false);
        }
    }
    fn go_back(&mut self) {
        if let Some(prev) = self.back.pop() {
            if self.searching {
                self.cancel_search();
            }
            self.fwd.push(self.current.clone());
            self.current = prev;
            self.content_scroll = 0;
            self.search_mode = false;
            self.query.clear();
            self.selected = 0;
            if self.view == FinderView::Columns {
                self.start_columns();
            } else {
                self.reload_async(false);
            }
        }
    }
    fn go_fwd(&mut self) {
        if let Some(next) = self.fwd.pop() {
            if self.searching {
                self.cancel_search();
            }
            self.back.push(self.current.clone());
            self.current = next;
            self.content_scroll = 0;
            self.search_mode = false;
            self.query.clear();
            self.selected = 0;
            if self.view == FinderView::Columns {
                self.start_columns();
            } else {
                self.reload_async(false);
            }
        }
    }
    /// Renombra la entrada seleccionada (F2 / carpeta nueva):
    /// el buffer se dibuja sobre el nombre; Enter confirma.
    fn commit_rename(&mut self) {
        let Some(name) = self.rename_buf.as_deref() else {
            return;
        };
        let stem = name
            .split('.')
            .next()
            .unwrap_or_default()
            .trim_end()
            .to_ascii_uppercase();
        if name.trim().is_empty()
            || name.ends_with(['.', ' '])
            || matches!(
                stem.as_str(),
                "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
            )
            || ["COM", "LPT"].iter().any(|p| {
                stem.strip_prefix(p).is_some_and(|suffix| {
                    matches!(
                        suffix,
                        "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                    )
                })
            })
            || name.chars().any(|c| {
                c.is_control() || matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
            })
        {
            self.rename_issue = Some("El nombre no es válido".into());
            return;
        }
        let old = if self.view == FinderView::Columns {
            self.active_column_entry().map(|e| e.path.clone())
        } else {
            self.selected_entry().map(|e| e.path.clone())
        };
        let Some(old) = old else {
            self.rename_issue = Some("La entrada ya no está disponible".into());
            return;
        };
        let Some(parent) = Path::new(&old).parent().map(|p| p.to_path_buf()) else {
            self.rename_issue = Some("No se puede cambiar el nombre de esta ruta".into());
            return;
        };
        let dest = parent.join(name);
        if dest.as_os_str() == Path::new(&old).as_os_str() {
            self.rename_buf = None;
            self.rename_issue = None;
            return;
        }
        match macdock_native::rename_without_replacing(Path::new(&old), &dest) {
            Ok(()) => {
                self.rename_buf = None;
                self.rename_issue = None;
                let selected = dest.to_string_lossy().into_owned();
                if self.view == FinderView::Columns {
                    self.columns.truncate(self.active_col + 1);
                    self.reload_columns();
                    if let Some(load) = self.columns[self.active_col].pending.as_mut() {
                        load.selected_path = Some(selected);
                    }
                } else if self.search_mode {
                    self.start_search();
                    self.load_selected = self.searching.then_some(selected);
                } else {
                    self.load_selected = Some(selected);
                    self.reload_async(true);
                }
            }
            Err(error) => {
                self.rename_issue = Some(match error.raw_os_error() {
                    Some(80 | 183) => "Ya existe un elemento con ese nombre".into(),
                    Some(123 | 161 | 206) => "El nombre no es válido".into(),
                    _ => format!("No se pudo cambiar el nombre: {}", listing_error(&error)),
                });
            }
        }
    }
    /// `ToggleTag` del juez: quita el bit a todas las rutas si la
    /// primera ya lo tenía; si no, lo añade. Persiste el archivo.
    fn toggle_tag(&mut self, data_dir: &str, paths: &[String], index: usize) {
        let bit = 1i32 << index;
        let first_mask = paths
            .first()
            .and_then(|p| self.tags.get(&p.to_lowercase()))
            .copied()
            .unwrap_or(0);
        let remove = first_mask & bit != 0;
        for raw in paths {
            let Some(path) = favorite_path(raw) else {
                continue;
            };
            let key = path.to_lowercase();
            let old = self.tags.get(&key).copied().unwrap_or(0);
            let value = if remove { old & !bit } else { old | bit };
            if value == 0 {
                self.tags.remove(&key);
            } else {
                self.tags.insert(key, value);
            }
        }
        write_tags(data_dir, &self.tags);
        if let Some(i) = self.tag_filter {
            self.show_tag(i);
        }
        self.dirty = true;
    }
    /// Vista filtrada por etiqueta (ShowTag): entradas de las
    /// rutas con el bit, ordenadas como la carpeta.
    fn show_tag(&mut self, index: usize) {
        self.tag_filter = Some(index);
        self.search_mode = true;
        let bit = 1i32 << index;
        let mut paths: Vec<String> = self
            .tags
            .iter()
            .filter(|(_, m)| **m & bit != 0)
            .map(|(p, _)| p.clone())
            .collect();
        paths.retain(|p| tag_path_exists(p));
        let entries: Vec<EntryInfo> = paths.iter().filter_map(|p| stat_entry(p)).collect();
        self.entries = ordered(&entries, self.sort);
        self.multi = vec![false; self.entries.len()];
        self.rename_buf = None;
        self.selected = 0;
        self.content_scroll = 0;
        self.apply_filter();
        self.dirty = true;
    }
    fn new_folder(&mut self) {
        for i in 0..100 {
            let name = if i == 0 {
                "Nueva carpeta".to_string()
            } else {
                format!("Nueva carpeta ({i})")
            };
            let path = Path::new(&self.current).join(&name);
            if std::fs::create_dir(&path).is_ok() {
                let ps = path.to_string_lossy().into_owned();
                self.load_selected = Some(ps);
                self.reload_async(true);
                self.rename_buf = Some(name);
                self.dirty = true;
                return;
            }
        }
    }
    fn apply_filter(&mut self) {
        if self.search_mode {
            self.visible = (0..self.entries.len()).collect();
        } else {
            let q = self.query.trim().to_lowercase();
            self.visible = self
                .entries
                .iter()
                .enumerate()
                .filter(|(_, e)| q.is_empty() || e.name.to_lowercase().contains(&q))
                .map(|(i, _)| i)
                .collect();
        }
        if self.selected >= self.visible.len() {
            self.selected = self.visible.len().saturating_sub(1);
        }
    }
    /// Ancho útil del contenido (a la derecha de la barra lateral).
    fn content_width(&self, width: i32, scale: f32) -> f32 {
        let content_x = self.side_width + 1.0 * scale;
        let gallery_w = if self.view == FinderView::Gallery {
            gallery_width(width, scale, self.side_width)
        } else {
            0.0
        };
        (width as f32 - content_x - gallery_w).max(0.0)
    }

    /// Mantiene visible la selección en la vista activa (equivale al
    /// `ScrollControlIntoView` de Win32).
    fn ensure_visible(&mut self, width: i32, height: i32, scale: f32) {
        let content_w = self.content_width(width, scale);
        match self.view {
            FinderView::Columns => {
                let top = content_top(self.filters_shown, scale);
                let panel_h = (height as f32 - top - PATH_H * scale).max(0.0);
                let rows = ((panel_h / (26.0 * scale)).floor().max(1.0)) as usize;
                if let Some(c) = self.columns.get_mut(self.active_col) {
                    let max = c.entries.len().saturating_sub(rows);
                    if let Some(sel) = c.selected {
                        if sel < c.scroll {
                            c.scroll = sel;
                        } else if sel >= c.scroll + rows {
                            c.scroll = sel + 1 - rows;
                        }
                    }
                    c.scroll = c.scroll.min(max);
                }
            }
            FinderView::Icons => {
                let cols = icon_columns(content_w, scale);
                let rows = content_visible_rows(self.view, height, scale, self.filters_shown);
                let total = self.visible.len().div_ceil(cols);
                let sel_row = self.selected / cols;
                if sel_row < self.content_scroll {
                    self.content_scroll = sel_row;
                } else if sel_row >= self.content_scroll + rows {
                    self.content_scroll = sel_row + 1 - rows;
                }
                self.content_scroll = self.content_scroll.min(total.saturating_sub(rows));
            }
            FinderView::List | FinderView::Gallery => {
                let rows = content_visible_rows(self.view, height, scale, self.filters_shown);
                if self.selected < self.content_scroll {
                    self.content_scroll = self.selected;
                } else if self.selected >= self.content_scroll + rows {
                    self.content_scroll = self.selected + 1 - rows;
                }
                self.content_scroll = self
                    .content_scroll
                    .min(self.visible.len().saturating_sub(rows));
            }
        }
    }

    /// Rueda del ratón sobre el contenido. `dir > 0` baja.
    fn scroll_by(&mut self, dir: i32, width: i32, height: i32, scale: f32, col: Option<usize>) {
        let content_w = self.content_width(width, scale);
        match self.view {
            FinderView::Columns => {
                let top = content_top(self.filters_shown, scale);
                let panel_h = (height as f32 - top - PATH_H * scale).max(0.0);
                let rows = ((panel_h / (26.0 * scale)).floor().max(1.0)) as usize;
                let ci = col.unwrap_or(self.active_col);
                if let Some(c) = self.columns.get_mut(ci) {
                    let max = c.entries.len().saturating_sub(rows);
                    c.scroll = if dir > 0 {
                        (c.scroll + 3).min(max)
                    } else {
                        c.scroll.saturating_sub(3)
                    };
                }
                self.dirty = true;
            }
            FinderView::Icons | FinderView::List | FinderView::Gallery => {
                let rows = content_visible_rows(self.view, height, scale, self.filters_shown);
                let total = if self.view == FinderView::Icons {
                    self.visible.len().div_ceil(icon_columns(content_w, scale))
                } else {
                    self.visible.len()
                };
                let max = total.saturating_sub(rows);
                let next = if dir > 0 {
                    (self.content_scroll + 3).min(max)
                } else {
                    self.content_scroll.saturating_sub(3).min(max)
                };
                if next != self.content_scroll {
                    self.content_scroll = next;
                    self.dirty = true;
                }
            }
        }
    }

    /// Columna bajo el puntero en la vista Columnas.
    fn column_at(&self, px: f32, width: i32, scale: f32) -> Option<usize> {
        let content_x = self.side_width + 1.0 * scale;
        let content_w = self.content_width(width, scale);
        let col_w = 220.0 * scale;
        let col_step = 221.0 * scale;
        let (_first, offset) = column_layout(self.columns.len(), self.active_col, content_w, scale);
        let rel = px - content_x + offset;
        let ci = (rel / col_step).floor();
        if ci < 0.0 || rel - ci * col_step >= col_w {
            return None;
        }
        let ci = ci as usize;
        (ci < self.columns.len()).then_some(ci)
    }

    fn apply_scroll_drag(&mut self, width: i32, height: i32, scale: f32, py: f32) {
        let Some(drag) = self.scroll_drag else {
            return;
        };
        match drag.target {
            ScrollTarget::Content => {
                let content_w = self.content_width(width, scale);
                let (ty, th, total, rows) = content_scroll_geometry(self, height, scale, content_w);
                if let Some((_, thumb_h)) =
                    scroll_thumb(ty, th, total, rows, self.content_scroll, 24.0 * scale)
                {
                    self.content_scroll =
                        scroll_from_thumb(ty, th, thumb_h, total, rows, py - drag.grab);
                    self.dirty = true;
                }
            }
            ScrollTarget::Column(ci) => {
                let top = content_top(self.filters_shown, scale);
                let panel_h = (height as f32 - top - PATH_H * scale).max(0.0);
                let rows = ((panel_h / (26.0 * scale)).floor().max(1.0)) as usize;
                if let Some(c) = self.columns.get_mut(ci) {
                    let total = c.entries.len();
                    if let Some((_, thumb_h)) =
                        scroll_thumb(top, panel_h, total, rows, c.scroll, 24.0 * scale)
                    {
                        c.scroll =
                            scroll_from_thumb(top, panel_h, thumb_h, total, rows, py - drag.grab);
                    }
                }
                self.dirty = true;
            }
        }
    }

    fn start_search(&mut self) {
        if self.current.is_empty() {
            return;
        }
        let q = self.query.trim().to_string();
        if q.is_empty() && self.type_index == 0 && self.date_index == 0 {
            return;
        }
        if let Some(cancel) = self.load_cancel.take() {
            cancel.store(true, Ordering::Relaxed);
        }
        self.load_rx = None;
        self.load_selected = None;
        self.loading = false;
        if self.view == FinderView::Columns {
            self.columns.clear();
            self.view = FinderView::List;
        }
        if let Some(c) = self.search_cancel.take() {
            c.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.search_rx = None;
        self.load_selected = None;
        self.tag_filter = None;
        self.search_mode = true;
        self.searching = true;
        self.listing_issue = None;
        self.content_scroll = 0;
        self.entries.clear();
        self.visible.clear();
        self.multi.clear();
        self.selected = 0;
        self.rename_buf = None;
        self.cancel_gallery();
        self.status_cache = "Buscando.".to_string();
        self.dirty = true;
        let Some(permit) = DirectoryPermit::acquire() else {
            self.status_cache = DIRECTORY_BUSY.into();
            self.searching = false;
            return;
        };
        let (tx, rx) = std::sync::mpsc::sync_channel(PENDING_LIST_BATCHES);
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let c2 = cancel.clone();
        let root = self.current.clone();
        let from_ms = date_from_now(self.date_index);
        let scoped = self.scope_index == 1;
        let show_hidden = self.show_hidden;
        let ty = self.type_index;
        let permit = Arc::new(permit);
        self.search_rx = Some((rx, permit.clone()));
        std::thread::spawn(move || {
            macdock_native::win32::describe_current_worker("macdock-finder-search");
            let _permit = permit;
            walk_search(root, q, ty, from_ms, scoped, show_hidden, c2, tx);
        });
        self.search_cancel = Some(cancel);
    }
    /// Drena los mensajes del hilo de búsqueda (equivalente a
    /// PostRows/PostProgress/PostDone del juez).
    fn poll_search(&mut self) -> bool {
        let Some((rx, permit)) = self.search_rx.take() else {
            return false;
        };
        let mut changed = false;
        let mut restore = true;
        loop {
            match rx.try_recv() {
                Ok(SearchMsg::Rows(rows)) => {
                    self.entries.extend(rows);
                    self.visible = (0..self.entries.len()).collect();
                    self.status_cache =
                        format!("{} \u{2014} buscando.", results_text(self.entries.len()));
                    changed = true;
                }
                Ok(SearchMsg::Progress) => {
                    self.status_cache =
                        format!("{} \u{2014} buscando.", results_text(self.entries.len()));
                    changed = true;
                }
                Ok(SearchMsg::Done { issue, empty }) => {
                    self.searching = false;
                    self.search_cancel = None;
                    let selected = self
                        .load_selected
                        .take()
                        .or_else(|| self.selected_entry().map(|entry| entry.path.clone()));
                    let marked: HashSet<_> = self
                        .visible
                        .iter()
                        .zip(&self.multi)
                        .filter(|(_, marked)| **marked)
                        .map(|(&index, _)| self.entries[index].path.clone())
                        .collect();
                    self.entries.sort_by(|a, b| a.path.cmp(&b.path));
                    self.entries = ordered(&self.entries, self.sort);
                    self.visible = (0..self.entries.len()).collect();
                    self.selected = selected
                        .and_then(|path| self.entries.iter().position(|entry| entry.path == path))
                        .unwrap_or(0);
                    self.multi = self
                        .entries
                        .iter()
                        .map(|entry| marked.contains(&entry.path))
                        .collect();
                    let scope = if self.scope_index == 0 {
                        " y subcarpetas"
                    } else {
                        ""
                    };
                    let result = if empty && issue.is_none() {
                        "Carpeta vacía".into()
                    } else {
                        results_text(self.entries.len())
                    };
                    self.status_cache = if let Some(issue) = issue {
                        format!("{issue} · {result}")
                    } else {
                        format!(
                            "{result} en {}{scope}",
                            folder_title(&self.current, "", "", "")
                        )
                    };
                    changed = true;
                    restore = false;
                    break;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    if self.searching {
                        self.searching = false;
                        self.search_cancel = None;
                        changed = true;
                    }
                    restore = false;
                    break;
                }
            }
        }
        if restore {
            self.search_rx = Some((rx, permit));
        }
        if changed {
            self.dirty = true;
        }
        changed
    }
    fn cancel_search(&mut self) {
        if let Some(c) = self.search_cancel.take() {
            c.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.search_rx = None;
        if !self.searching {
            return;
        }
        self.searching = false;
        self.status_cache = format!(
            "{} (b\u{00fa}squeda cancelada)",
            results_text(self.entries.len())
        );
        self.dirty = true;
    }
    fn apply_filters(&mut self) {
        if self.search_mode || self.searching {
            self.start_search();
        }
        self.dirty = true;
    }
    fn toggle_filters(&mut self) {
        self.filters_shown = !self.filters_shown;
        if !self.filters_shown {
            self.cancel_search();
        } else {
            self.search_focus = true;
        }
        self.dirty = true;
    }
    fn icon_pixels(&mut self, path: &str) -> Option<PixelImage> {
        if let Some(hit) = self.icons.get(path) {
            return hit.clone();
        }
        let got = finder_icon_image(path, 64);
        cache_put_icon(
            &mut self.icons,
            &mut self.icon_order,
            path.to_string(),
            got.clone(),
        );
        got
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum SortAct {
    Col(usize, bool),
    Dir(bool),
    ToggleColumns,
    ToggleGallery,
    ToggleFilters,
}

/// `SortMenu` del juez: columnas, dirección y vistas especiales.
fn build_sort_items(st: &FinderState) -> (Vec<crate::context_menu::CtxItem>, Vec<SortAct>) {
    use crate::context_menu::CtxItem as CI;
    let names = ["Nombre", "Fecha de modificación", "Tipo", "Tamaño"];
    let mut items = Vec::new();
    let mut acts = Vec::new();
    for (i, name) in names.iter().enumerate() {
        items.push(CI::check(name, st.sort.col == i));
        acts.push(SortAct::Col(i, i == 1 || i == 3));
    }
    items.push(CI::sep());
    acts.push(SortAct::Dir(false));
    items.push(CI::check("Ascendente", !st.sort.desc));
    acts.push(SortAct::Dir(true));
    items.push(CI::check("Descendente", st.sort.desc));
    items.push(CI::sep());
    acts.push(SortAct::ToggleColumns);
    items.push(CI::check(
        "Vista de columnas",
        st.view == FinderView::Columns,
    ));
    acts.push(SortAct::ToggleGallery);
    items.push(CI::check("Vista Galería", st.view == FinderView::Gallery));
    acts.push(SortAct::ToggleFilters);
    items.push(CI::check("Búsqueda avanzada", st.filters_shown));
    (items, acts)
}

fn paint_chip(
    canvas: &Canvas,
    text: &str,
    r: Rect4,
    active: bool,
    light: bool,
    fg: u32,
    scale: f32,
) {
    let bg = if active {
        if light {
            argb(255, 210, 224, 246)
        } else {
            argb(255, 58, 74, 104)
        }
    } else if light {
        argb(255, 232, 232, 236)
    } else {
        argb(255, 48, 48, 54)
    };
    canvas.fill_rounded_rect(
        bg,
        RectF {
            x: r.0,
            y: r.1,
            width: r.2,
            height: r.3,
        },
        6.0 * scale,
    );
    canvas.draw_text_named_point(
        text,
        "Inter",
        11.67 * scale,
        r.0 + 9.0 * scale,
        r.1 + 4.0 * scale,
        fg,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_scrollbar(
    canvas: &Canvas,
    x: f32,
    track_y: f32,
    track_h: f32,
    total: usize,
    visible: usize,
    scroll: usize,
    scale: f32,
    color: u32,
) {
    if let Some((ty, th)) = scroll_thumb(track_y, track_h, total, visible, scroll, 24.0 * scale) {
        canvas.fill_rounded_rect(
            color,
            RectF {
                x,
                y: ty,
                width: 4.0 * scale,
                height: th,
            },
            2.0 * scale,
        );
    }
}

fn draw_finder(
    canvas: &Canvas,
    state: &mut FinderState,
    width: i32,
    height: i32,
    scale: f32,
    bitmaps: &mut HashMap<String, BitmapImage>,
) {
    let light = state.light;
    let bg = if light {
        argb(255, 255, 255, 255)
    } else {
        argb(255, 30, 30, 34)
    };
    let side_bg = if light {
        argb(255, 240, 240, 244)
    } else {
        argb(255, 38, 38, 43)
    };
    let line = if light {
        argb(255, 222, 222, 226)
    } else {
        argb(255, 52, 52, 58)
    };
    let fg = if light {
        argb(255, 28, 28, 30)
    } else {
        argb(255, 236, 236, 240)
    };
    let sub = if light {
        argb(255, 120, 120, 128)
    } else {
        argb(255, 150, 150, 160)
    };
    let accent = argb(255, 10, 132, 255);
    let sw = state.side_width;
    let top_h = TOP_H * scale;
    let bottom = height as f32 - PATH_H * scale;
    let cy = top_h / 2.0;
    canvas.clear(0, width, height);
    canvas.fill_rounded_rect(
        side_bg,
        RectF {
            x: 0.0,
            y: 0.0,
            width: width as f32,
            height: height as f32,
        },
        12.0 * scale,
    );
    let content_x = sw + 1.0 * scale;
    let gallery_w = if state.view == FinderView::Gallery {
        gallery_width(width, scale, sw)
    } else {
        0.0
    };
    let content_w = (width as f32 - content_x - gallery_w).max(0.0);
    let top = content_top(state.filters_shown, scale);
    canvas.fill_rect(
        bg,
        content_x as i32,
        top as i32,
        content_w as i32,
        (bottom - top).max(0.0) as i32,
    );
    // Barra superior (50·s): semáforos, historial, título, orden,
    // selector de vista y búsqueda (el fondo ya es `side_bg`).
    let d = 12.5 * scale;
    let step = 20.0 * scale;
    let lx = 18.0 * scale;
    let ly = cy - d / 2.0;
    let light_fill = [
        argb(255, 255, 95, 87),
        argb(255, 254, 188, 46),
        argb(255, 40, 200, 64),
    ];
    let light_edge = [
        argb(255, 224, 68, 62),
        argb(255, 222, 161, 35),
        argb(255, 26, 171, 41),
    ];
    let lights_on = state.window_active || state.lights_hover;
    let lights_off = if light {
        argb(255, 206, 206, 210)
    } else {
        argb(255, 78, 78, 84)
    };
    let sym_colors = [
        argb(255, 120, 10, 6),
        argb(255, 150, 87, 0),
        argb(255, 0, 100, 0),
    ];
    for i in 0..3 {
        let x = lx + i as f32 * step;
        canvas.fill_ellipse_f(
            if lights_on { light_fill[i] } else { lights_off },
            x,
            ly,
            d,
            d,
        );
        canvas.stroke_ellipse(
            if lights_on {
                light_edge[i]
            } else {
                argb(40, 0, 0, 0)
            },
            (0.6 * scale).max(0.8),
            x as i32,
            ly as i32,
            d.ceil() as i32,
            d.ceil() as i32,
        );
        if state.lights_hover {
            let cx = x + d / 2.0;
            let cyc = ly + d / 2.0;
            let k = d * 0.24;
            let sym = sym_colors[i];
            let pen_w = (1.25 * scale).max(1.1);
            if i == 0 {
                canvas.draw_line(
                    sym,
                    pen_w,
                    (cx - k) as i32,
                    (cyc - k) as i32,
                    (cx + k) as i32,
                    (cyc + k) as i32,
                );
                canvas.draw_line(
                    sym,
                    pen_w,
                    (cx - k) as i32,
                    (cyc + k) as i32,
                    (cx + k) as i32,
                    (cyc - k) as i32,
                );
            } else if i == 1 {
                canvas.draw_line(
                    sym,
                    pen_w,
                    (cx - k * 1.25) as i32,
                    cyc as i32,
                    (cx + k * 1.25) as i32,
                    cyc as i32,
                );
            } else if let Some(path) = macdock_native::gdiplus::Path::new() {
                let q = k * 1.15;
                path.add_polygon_f(&[
                    macdock_native::gdiplus::PointF {
                        x: cx - q,
                        y: cyc - q,
                    },
                    macdock_native::gdiplus::PointF {
                        x: cx + q * 0.35,
                        y: cyc - q,
                    },
                    macdock_native::gdiplus::PointF {
                        x: cx - q,
                        y: cyc + q * 0.35,
                    },
                ]);
                path.add_polygon_f(&[
                    macdock_native::gdiplus::PointF {
                        x: cx + q,
                        y: cyc + q,
                    },
                    macdock_native::gdiplus::PointF {
                        x: cx - q * 0.35,
                        y: cyc + q,
                    },
                    macdock_native::gdiplus::PointF {
                        x: cx + q,
                        y: cyc - q * 0.35,
                    },
                ]);
                canvas.fill_path(&path, sym);
            }
        }
    }
    let x0 = sw + 14.0 * scale;
    let disabled = blend(sub, 90.0 / 255.0, side_bg);
    let hover_bg = macdock_core::tokens::hover(light).to_u32_argb();
    let hover_rect = |r: (f32, f32, f32, f32)| {
        canvas.fill_rounded_rect(
            hover_bg,
            RectF {
                x: r.0,
                y: r.1,
                width: r.2,
                height: r.3,
            },
            6.0 * scale,
        );
    };
    if state.hover_hit == Hit::Back && !state.back.is_empty() {
        hover_rect((x0, cy - 14.0 * scale, 28.0 * scale, 28.0 * scale));
    }
    if state.hover_hit == Hit::Fwd && !state.fwd.is_empty() {
        hover_rect((
            x0 + 30.0 * scale,
            cy - 14.0 * scale,
            28.0 * scale,
            28.0 * scale,
        ));
    }
    draw_chevron(
        canvas,
        x0,
        cy - 14.0 * scale,
        28.0 * scale,
        28.0 * scale,
        true,
        !state.back.is_empty(),
        fg,
        disabled,
        scale,
    );
    draw_chevron(
        canvas,
        x0 + 30.0 * scale,
        cy - 14.0 * scale,
        28.0 * scale,
        28.0 * scale,
        false,
        !state.fwd.is_empty(),
        fg,
        disabled,
        scale,
    );
    let (r_sort, views, sr) = top_controls(width, sw, scale);
    let search_left = sr.0 + 28.0 * scale;
    let title_x = x0 + 70.0 * scale;
    let title_w = r_sort.0 - title_x - 8.0 * scale;
    if title_w > 0.0 {
        let title = if state.search_mode {
            "Resultados".to_string()
        } else {
            crumb_label(&state.current)
        };
        canvas.draw_text(
            &title,
            FontKind::SemiBold,
            14.67 * scale,
            RectF {
                x: title_x,
                y: cy - 10.0 * scale,
                width: title_w,
                height: 22.0 * scale,
            },
            fg,
            false,
        );
    }
    let btn_bg = if light {
        argb(255, 226, 226, 232)
    } else {
        argb(255, 52, 52, 58)
    };
    canvas.fill_rounded_rect(
        btn_bg,
        RectF {
            x: r_sort.0,
            y: r_sort.1,
            width: r_sort.2,
            height: r_sort.3,
        },
        7.0 * scale,
    );
    if state.hover_hit == Hit::SortBtn {
        hover_rect(r_sort);
    }
    canvas.draw_text_named_styled(
        "\u{E8CB}",
        "Segoe MDL2 Assets",
        11.0 * scale,
        0,
        RectF {
            x: r_sort.0,
            y: r_sort.1,
            width: r_sort.2,
            height: r_sort.3,
        },
        fg,
        true,
        true,
    );
    canvas.fill_rounded_rect(
        btn_bg,
        RectF {
            x: views[0].0 - 2.0 * scale,
            y: cy - 15.0 * scale,
            width: 119.0 * scale,
            height: 30.0 * scale,
        },
        7.0 * scale,
    );
    for ((view, glyph), on) in FINDER_VIEWS.into_iter().zip(views) {
        let rect = RectF {
            x: on.0,
            y: on.1,
            width: on.2,
            height: on.3,
        };
        if state.view == view {
            canvas.fill_rounded_rect(
                if light {
                    argb(255, 255, 255, 255)
                } else {
                    argb(255, 84, 84, 92)
                },
                rect,
                6.0 * scale,
            );
        } else if state.hover_hit == Hit::View(view) {
            hover_rect(on);
        }
        canvas.draw_text_named_styled(
            glyph,
            "Segoe MDL2 Assets",
            12.0 * scale,
            0,
            rect,
            fg,
            true,
            true,
        );
    }
    let search_focused = state.window_active && state.search_focus;
    canvas.fill_rounded_rect(
        if light {
            argb(255, 226, 226, 232)
        } else {
            argb(255, 56, 56, 62)
        },
        RectF {
            x: sr.0,
            y: sr.1,
            width: sr.2,
            height: sr.3,
        },
        7.0 * scale,
    );
    if state.hover_hit == Hit::SearchBox && !search_focused {
        hover_rect(sr);
    }
    let mx = sr.0 + 14.0 * scale;
    let my = cy - 1.0 * scale;
    let mr = 5.0 * scale;
    canvas.stroke_ellipse(
        sub,
        1.6 * scale,
        (mx - mr) as i32,
        (my - mr) as i32,
        (mr * 2.0) as i32,
        (mr * 2.0) as i32,
    );
    canvas.draw_line(
        sub,
        1.6 * scale,
        (mx + mr * 0.7) as i32,
        (my + mr * 0.7) as i32,
        (mx + mr * 1.5) as i32,
        (my + mr * 1.5) as i32,
    );
    let search_text = if state.query.is_empty() {
        let hint = "Buscar  (Enter: en subcarpetas)";
        if canvas.measure_text_named(hint, "Inter", 13.0 * scale).0 <= sr.2 - 36.0 * scale {
            hint
        } else {
            "Buscar"
        }
    } else {
        &state.query
    };
    canvas.draw_text(
        search_text,
        FontKind::Regular,
        13.0 * scale,
        RectF {
            x: search_left,
            y: (top_h - 17.0 * scale) / 2.0,
            width: sr.2 - 36.0 * scale,
            height: 18.0 * scale,
        },
        if state.query.is_empty() { sub } else { fg },
        false,
    );
    if search_focused {
        canvas.stroke_rounded_rect(
            macdock_core::tokens::focus(light).to_u32_argb(),
            (1.5 * scale).max(1.0),
            RectF {
                x: sr.0 + 0.75 * scale,
                y: sr.1 + 0.75 * scale,
                width: (sr.2 - 1.5 * scale).max(1.0),
                height: (sr.3 - 1.5 * scale).max(1.0),
            },
            7.0 * scale,
        );
        let (tw, _) = canvas.measure_text_named(search_text, "Inter", 13.0 * scale);
        let caret_x = (search_left + tw + 2.0 * scale).min(sr.0 + sr.2 - 6.0 * scale);
        canvas.fill_rect(
            fg,
            caret_x as i32,
            (cy - 8.0 * scale) as i32,
            (1.0 * scale).max(1.0).round() as i32,
            (16.0 * scale) as i32,
        );
    }
    canvas.fill_rect(line, 0, top_h as i32 - 1, width, 1);
    // Barra de filtros (36·s, Ctrl+Mayús+F): chips de tipo/fecha/alcance
    // y botones Buscar/Cancelar, con línea inferior como el juez.
    if state.filters_shown {
        let fh = FILTER_H * scale;
        let fcy = top_h + fh / 2.0;
        let small = 11.67 * scale;
        let chip_w = |t: &str| canvas.measure_text_named(t, "Inter", small).0 + 18.0 * scale;
        let right0 = width as f32 - 14.0 * scale;
        let reserved = chip_w("Buscar")
            + if state.searching {
                chip_w("Cancelar") + 8.0 * scale
            } else {
                0.0
            }
            + 6.0 * scale;
        let limit = right0 - reserved;
        let mut fx = sw + 14.0 * scale;
        let mut pills = FilterPills::default();
        let chip_left = |text: &str, active: bool, fx: &mut f32| -> Option<Rect4> {
            let w = chip_w(text);
            if *fx + w > limit {
                return None;
            }
            let (_, th) = canvas.measure_text_named(text, "Inter", small);
            let r = (*fx, fcy - th / 2.0 - 4.0 * scale, w, th + 8.0 * scale);
            paint_chip(canvas, text, r, active, light, fg, scale);
            *fx = r.0 + r.2 + 8.0 * scale;
            Some(r)
        };
        let ti = state.type_index.clamp(0, TYPE_LABELS.len() as i32 - 1) as usize;
        let di = state.date_index.clamp(0, DATE_LABELS.len() as i32 - 1) as usize;
        let si = state.scope_index.clamp(0, SCOPE_LABELS.len() as i32 - 1) as usize;
        pills.type_rect = chip_left(TYPE_LABELS[ti], state.type_index > 0, &mut fx);
        pills.date_rect = chip_left(DATE_LABELS[di], state.date_index > 0, &mut fx);
        pills.scope_rect = chip_left(SCOPE_LABELS[si], state.scope_index == 1, &mut fx);
        let mut right = right0;
        if state.searching {
            let text = "Cancelar";
            let w = chip_w(text);
            let (_, th) = canvas.measure_text_named(text, "Inter", small);
            let r = (right - w, fcy - th / 2.0 - 4.0 * scale, w, th + 8.0 * scale);
            paint_chip(canvas, text, r, true, light, fg, scale);
            right = r.0 - 8.0 * scale;
            pills.cancel_rect = Some(r);
        }
        {
            let text = "Buscar";
            let w = chip_w(text);
            let (_, th) = canvas.measure_text_named(text, "Inter", small);
            let r = (right - w, fcy - th / 2.0 - 4.0 * scale, w, th + 8.0 * scale);
            paint_chip(canvas, text, r, false, light, fg, scale);
            pills.run_rect = Some(r);
        }
        canvas.fill_rect(line, 0, (top_h + fh) as i32 - 1, width, 1);
        state.filter_pills = pills;
    } else {
        state.filter_pills = FilterPills::default();
    }
    // Barra lateral (196·s): encabezados y favoritos/ubicaciones.
    {
        let mut sy = top;
        let rh = sidebar_row_h(scale);
        let header_col = if light { argb(255, 96, 96, 104) } else { sub };
        let start = sidebar_top_clamped(
            state.sidebar.len(),
            state.sidebar_scroll,
            height,
            scale,
            state.filters_shown,
        );
        let side_hover = macdock_core::tokens::hover(light).to_u32_argb();
        for (i, item) in state.sidebar.iter().enumerate().skip(start) {
            if sy + rh > bottom + 0.5 * scale {
                break;
            }
            if item.path.is_empty() {
                canvas.draw_text(
                    &item.title,
                    FontKind::SemiBold,
                    11.33 * scale,
                    RectF {
                        x: 16.0 * scale,
                        y: sy + 8.0 * scale,
                        width: sw - 24.0 * scale,
                        height: 16.0 * scale,
                    },
                    header_col,
                    false,
                );
            } else {
                let on = !state.search_mode
                    && !item.missing
                    && (item.path.eq_ignore_ascii_case(&state.current)
                        || (state.current.len() == item.path.len() + 1
                            && state.current.ends_with('\\')
                            && state.current[..item.path.len()].eq_ignore_ascii_case(&item.path)));
                if on || state.hover_side == Some(i) {
                    canvas.fill_rounded_rect(
                        if on { accent } else { side_hover },
                        RectF {
                            x: 8.0 * scale,
                            y: sy + 2.0 * scale,
                            width: (sw - 16.0 * scale).max(12.0 * scale),
                            height: 28.0 * scale,
                        },
                        6.0 * scale,
                    );
                }
                let row_fg = if on {
                    argb(255, 0, 0, 0)
                } else if item.missing {
                    sub
                } else {
                    fg
                };
                canvas.draw_text_named_point(
                    &item.glyph,
                    "Segoe MDL2 Assets",
                    13.0 * scale,
                    18.0 * scale,
                    sy + 8.0 * scale,
                    row_fg,
                );
                canvas.draw_text(
                    &item.title,
                    FontKind::Regular,
                    13.0 * scale,
                    RectF {
                        x: 42.0 * scale,
                        y: sy + 7.0 * scale,
                        width: (sw - 50.0 * scale).max(0.0),
                        height: 18.0 * scale,
                    },
                    row_fg,
                    false,
                );
            }
            sy += rh;
        }
    }
    if state.loading && state.entries.is_empty() && state.view != FinderView::Columns {
        canvas.draw_text(
            "Cargando…",
            FontKind::Regular,
            13.0 * scale,
            RectF {
                x: content_x + 16.0 * scale,
                y: top + 14.0 * scale,
                width: (content_w - 32.0 * scale).max(1.0),
                height: 20.0 * scale,
            },
            sub,
            false,
        );
    }
    if state.view == FinderView::Icons {
        let clip = canvas.save();
        canvas.graphics().set_clip_rect(
            content_x.ceil() as i32,
            top.ceil() as i32,
            content_w.floor() as i32,
            (bottom.floor() - top.ceil()).max(0.0) as i32,
            true,
        );
        let cell_w = 92.0 * scale;
        let cell_h = 112.0 * scale;
        let cols = icon_columns(content_w, scale);
        let scroll = state.content_scroll;
        let mut visible_paths = Vec::new();
        for (vi, &ei) in state.visible.iter().enumerate().skip(scroll * cols) {
            let row = vi / cols - scroll;
            let cy = top + row as f32 * cell_h;
            if cy >= bottom {
                break;
            }
            visible_paths.push(state.entries[ei].path.clone());
        }
        state.ensure_icons(&visible_paths);
        for (vi, &ei) in state.visible.iter().enumerate().skip(scroll * cols) {
            let e = &state.entries[ei];
            let col = vi % cols;
            let row = vi / cols - scroll;
            let cx = content_x + 12.0 * scale + col as f32 * cell_w;
            let cy = top + row as f32 * cell_h;
            if cy >= bottom {
                break;
            }
            let is_sel = vi == state.selected || state.multi.get(ei).copied().unwrap_or(false);
            if is_sel {
                canvas.fill_rounded_rect(
                    accent,
                    RectF {
                        x: cx + 4.0 * scale,
                        y: cy + 2.0 * scale,
                        width: cell_w - 8.0 * scale,
                        height: cell_h - 6.0 * scale,
                    },
                    8.0 * scale,
                );
            }
            let icon_size = (64.0 * scale) as i32;
            let icon_rect = RectF {
                x: cx + (cell_w - icon_size as f32) / 2.0,
                y: cy + 6.0 * scale,
                width: icon_size as f32,
                height: icon_size as f32,
            };
            let bitmap = state.icons.get(&e.path).and_then(|entry| {
                let (iw, ih, pixels) = entry.as_ref()?;
                finder_bitmap(bitmaps, &e.path, || {
                    BitmapImage::from_argb_pixels(*iw, *ih, pixels)
                })
            });
            if let Some(bmp) = bitmap {
                canvas.graphics().draw_image_full(
                    bmp,
                    (icon_rect.x as i32, icon_rect.y as i32, icon_size, icon_size),
                );
            } else {
                canvas.fill_rounded_rect(
                    if e.is_dir {
                        argb(255, 120, 180, 255)
                    } else {
                        argb(255, 180, 180, 188)
                    },
                    icon_rect,
                    8.0 * scale,
                );
            }
            let name_shown = if vi == state.selected {
                match &state.rename_buf {
                    Some(b) => b.clone(),
                    None => e.name.clone(),
                }
            } else {
                e.name.clone()
            };
            canvas.draw_text(
                &name_shown,
                FontKind::Regular,
                13.0 * scale,
                RectF {
                    x: cx + 2.0 * scale,
                    y: cy + 74.0 * scale,
                    width: cell_w - 4.0 * scale,
                    height: 34.0 * scale,
                },
                if is_sel { argb(255, 255, 255, 255) } else { fg },
                true,
            );
        }
        canvas.restore(clip);
    } else if state.view == FinderView::Columns {
        draw_columns(
            canvas, state, height, scale, content_x, content_w, top, fg, sub, accent, bg, side_bg,
        );
    } else {
        let row_h = 26.0 * scale;
        let columns = list_column_widths(content_w, scale);
        let limit = list_scroll_limit(columns, content_w);
        let offset = state.list_scroll_x.min(limit);
        let clip = canvas.save();
        canvas.graphics().set_clip_rect(
            content_x as i32,
            top as i32,
            content_w as i32,
            (bottom - top).max(0.0) as i32,
            true,
        );
        let hx = |i: usize| -> f32 { content_x - offset + columns[..i].iter().sum::<f32>() };
        let font_px = 13.0 * scale;
        let size_right = hx(4) - 6.0 * scale;
        for (i, label) in [
            "Nombre",
            "Fecha de modificación",
            "Tipo",
            "Tamaño",
            "Etiquetas",
        ]
        .iter()
        .enumerate()
        {
            if columns[i] <= 0.0 {
                continue;
            }
            let sorted = i == state.sort.col;
            let arrow_width = if sorted { 15.0 * scale } else { 0.0 };
            let right = hx(i + 1) - arrow_width - 4.0 * scale;
            let x = hx(i) + if i == 0 { 12.0 * scale } else { 0.0 };
            canvas.draw_text_ellipsized(
                label,
                FontKind::SemiBold,
                12.0 * scale,
                RectF {
                    x,
                    y: top,
                    width: (right - x).max(1.0),
                    height: 18.0 * scale,
                },
                sub,
                i == 3,
            );
            if sorted {
                canvas.draw_text(
                    if state.sort.desc { "↓" } else { "↑" },
                    FontKind::SemiBold,
                    11.0 * scale,
                    RectF {
                        x: hx(i + 1) - arrow_width,
                        y: top,
                        width: arrow_width,
                        height: 18.0 * scale,
                    },
                    sub,
                    false,
                );
            }
        }
        let scroll = state.content_scroll;
        for (vi, &ei) in state.visible.iter().enumerate().skip(scroll) {
            let e = &state.entries[ei];
            let ry = top + 22.0 * scale + (vi - scroll) as f32 * row_h;
            if ry > bottom - row_h {
                break;
            }
            let is_sel = vi == state.selected || state.multi.get(ei).copied().unwrap_or(false);
            if is_sel {
                canvas.fill_rect(
                    accent,
                    content_x as i32,
                    ry as i32,
                    content_w as i32,
                    row_h as i32,
                );
            }
            let row_fg = if is_sel { argb(255, 255, 255, 255) } else { fg };
            let name_shown = if vi == state.selected {
                match &state.rename_buf {
                    Some(b) => b.clone(),
                    None => e.name.clone(),
                }
            } else {
                e.name.clone()
            };
            canvas.draw_text_ellipsized(
                &name_shown,
                FontKind::Regular,
                font_px,
                RectF {
                    x: hx(0) + 12.0 * scale,
                    y: ry + 4.0 * scale,
                    width: (columns[0] - 16.0 * scale).max(1.0),
                    height: 18.0 * scale,
                },
                row_fg,
                false,
            );
            for col in [1, 2] {
                if columns[col] <= 0.0 {
                    continue;
                }
                let formatted_date;
                let text = if col == 1 {
                    formatted_date = format_date(e.modified_ms);
                    &formatted_date
                } else {
                    &e.type_name
                };
                canvas.draw_text_ellipsized(
                    text,
                    FontKind::Regular,
                    font_px,
                    RectF {
                        x: hx(col),
                        y: ry + 4.0 * scale,
                        width: columns[col] - 4.0 * scale,
                        height: 18.0 * scale,
                    },
                    row_fg,
                    false,
                );
            }
            if columns[3] > 0.0 {
                let sz = if e.is_dir {
                    "--".into()
                } else {
                    macdock_finder::ops::human_size(e.size)
                };
                canvas.draw_text_ellipsized(
                    &sz,
                    FontKind::Regular,
                    font_px,
                    RectF {
                        x: hx(3),
                        y: ry + 4.0 * scale,
                        width: (size_right - hx(3)).max(1.0),
                        height: 18.0 * scale,
                    },
                    row_fg,
                    true,
                );
            }
            if let Some(&mask) = state
                .tags
                .get(&e.path.to_lowercase())
                .filter(|_| columns[4] > 0.0)
            {
                let mut first: Option<usize> = None;
                let mut names: Vec<&str> = Vec::new();
                for (i, tag_name) in TAG_NAMES.iter().enumerate() {
                    if mask & (1 << i) != 0 {
                        if first.is_none() {
                            first = Some(i);
                        }
                        names.push(*tag_name);
                    }
                }
                if let Some(f) = first {
                    let tag_col = if state.light {
                        TAG_LIGHT[f]
                    } else {
                        TAG_DARK[f]
                    };
                    canvas.draw_text_ellipsized(
                        &names.join(", "),
                        FontKind::Regular,
                        font_px,
                        RectF {
                            x: hx(4),
                            y: ry + 4.0 * scale,
                            width: columns[4],
                            height: 18.0 * scale,
                        },
                        tag_col,
                        false,
                    );
                }
            }
        }
        if limit > 0.0 {
            let total_width = content_w + limit;
            canvas.fill_rect(
                sub,
                (content_x + offset * content_w / total_width) as i32,
                (top + 19.0 * scale) as i32,
                (content_w * content_w / total_width).ceil() as i32,
                scale.ceil() as i32,
            );
        }
        canvas.restore(clip);
    }
    if state.view == FinderView::Gallery {
        draw_gallery(
            canvas, state, width, height, scale, top, bg, side_bg, fg, bitmaps,
        );
    }
    if state.view != FinderView::Columns {
        let (track_y, track_h, total, rows) =
            content_scroll_geometry(state, height, scale, content_w);
        draw_scrollbar(
            canvas,
            content_x + content_w - 6.0 * scale,
            track_y,
            track_h,
            total,
            rows,
            state.content_scroll,
            scale,
            if state.scroll_drag.is_some() {
                accent
            } else {
                sub
            },
        );
    }
    // Barra de ruta y estado inferior (28·s): línea superior, migas
    // clicables y estado a la derecha.
    let path_top = bottom;
    canvas.fill_rect(line, 0, path_top as i32, width, 1);
    let small_px = 11.67 * scale;
    let status = if let Some(issue) = state
        .rename_issue
        .as_ref()
        .filter(|_| state.rename_buf.is_some())
    {
        issue.clone()
    } else if state.view == FinderView::Columns {
        match state.columns.last() {
            Some(c) if c.listing_issue.is_some() => format!(
                "{} · F5 para reintentar",
                c.listing_issue.as_deref().unwrap_or_default()
            ),
            Some(c) if c.pending.is_some() => "Cargando…".to_string(),
            Some(c) if c.entries.is_empty() => "Carpeta vacía".to_string(),
            Some(c) => format!("{} elementos", c.entries.len()),
            None => String::new(),
        }
    } else if state.loading {
        if state.entries.is_empty() {
            "Cargando…".to_string()
        } else {
            format!("Cargando… {} elementos", state.entries.len())
        }
    } else if let Some(i) = state.tag_filter {
        format!(
            "{} elementos con etiqueta {}",
            state.visible.len(),
            TAG_NAMES[i].to_lowercase()
        )
    } else if state.search_mode {
        state.status_cache.clone()
    } else if let Some(issue) = &state.listing_issue {
        format!("{issue} · F5 para reintentar")
    } else if state.entries.is_empty() {
        "Carpeta vacía".into()
    } else {
        let n = state.visible.len();
        let marked = state.multi.iter().filter(|&&m| m).count();
        let k = if marked > 0 {
            marked
        } else if n > 0 {
            1
        } else {
            0
        };
        let free = if state.view == FinderView::Gallery {
            String::new()
        } else {
            macdock_native::win32::disk_free_space(&state.current)
                .map(|b| {
                    format!(
                        "   \u{2022}   {} disponibles",
                        macdock_finder::ops::human_size(b as i64)
                    )
                })
                .unwrap_or_default()
        };
        let text = format!(
            "{}{} elementos{}",
            if k > 0 {
                format!("{k} de ")
            } else {
                String::new()
            },
            n,
            free
        );
        text
    };
    // El juez conserva el último estado durante la búsqueda.
    let keep_cache =
        state.search_mode && state.view != FinderView::Columns && state.tag_filter.is_none();
    if !keep_cache {
        state.status_cache = status.clone();
    }
    let (status_w, status_h) = canvas.measure_text_named(&status, "Inter", small_px);
    let parts = path_parts(&state.current);
    let path_cy = path_top + PATH_H * scale / 2.0;
    let widths: Vec<f32> = parts
        .iter()
        .map(|p| {
            canvas
                .measure_text_named(&crumb_label(p), "Inter", small_px)
                .0
        })
        .collect();
    let total: f32 = widths
        .iter()
        .enumerate()
        .map(|(i, w)| w + if i > 0 { 12.0 * scale } else { 0.0 })
        .sum();
    let mut x = state.side_width + 12.0 * scale;
    let max_x = (width as f32 - status_w - 20.0 * scale).max(0.0);
    let mut crumb_hits: Vec<(f32, f32, String)> = Vec::new();
    let saved = canvas.save();
    canvas.graphics().set_clip_rect(
        0,
        path_top as i32,
        max_x as i32,
        (PATH_H * scale).ceil() as i32,
        true,
    );
    if x + total <= max_x {
        for i in 0..parts.len() {
            draw_crumb(
                canvas,
                &parts,
                i,
                &mut x,
                path_cy,
                fg,
                sub,
                small_px,
                scale,
                &mut crumb_hits,
            );
        }
    } else if !parts.is_empty() {
        draw_crumb(
            canvas,
            &parts,
            0,
            &mut x,
            path_cy,
            fg,
            sub,
            small_px,
            scale,
            &mut crumb_hits,
        );
        if parts.len() > 1 {
            let (ew, eh) = canvas.measure_text_named(".", "Inter", small_px);
            canvas.draw_text(
                ".",
                FontKind::Regular,
                small_px,
                RectF {
                    x,
                    y: path_cy - eh / 2.0,
                    width: ew.max(1.0),
                    height: eh.max(1.0),
                },
                sub,
                false,
            );
            x += ew + 6.0 * scale;
            draw_crumb(
                canvas,
                &parts,
                parts.len() - 1,
                &mut x,
                path_cy,
                fg,
                sub,
                small_px,
                scale,
                &mut crumb_hits,
            );
        }
    }
    canvas.restore(saved);
    state.crumb_hits = crumb_hits;
    if !status.is_empty() {
        canvas.draw_text(
            &status,
            FontKind::Regular,
            small_px,
            RectF {
                x: width as f32 - status_w - 14.0 * scale,
                y: path_cy - status_h / 2.0,
                width: status_w.max(1.0),
                height: status_h.max(1.0),
            },
            sub,
            false,
        );
    }
    let _ = bitmaps;
}

#[allow(clippy::too_many_arguments)]
fn draw_crumb(
    canvas: &Canvas,
    parts: &[String],
    i: usize,
    x: &mut f32,
    cy: f32,
    fg: u32,
    sub: u32,
    size: f32,
    scale: f32,
    hits: &mut Vec<(f32, f32, String)>,
) {
    let name = crumb_label(&parts[i]);
    let (w, h) = canvas.measure_text_named(&name, "Inter", size);
    let y = cy - h / 2.0;
    canvas.draw_text(
        &name,
        FontKind::Regular,
        size,
        RectF {
            x: *x,
            y,
            width: w.max(1.0),
            height: h.max(1.0),
        },
        if i + 1 == parts.len() { fg } else { sub },
        false,
    );
    hits.push((*x, w, parts[i].clone()));
    *x += w + 2.0 * scale;
    if i + 1 < parts.len() {
        let (_, gh) = canvas.measure_text_named(">", "Inter", size);
        canvas.draw_text(
            ">",
            FontKind::Regular,
            size,
            RectF {
                x: *x,
                y: cy - gh / 2.0,
                width: 12.0 * scale,
                height: gh.max(1.0),
            },
            sub,
            false,
        );
        *x += 12.0 * scale;
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_columns(
    canvas: &Canvas,
    state: &FinderState,
    height: i32,
    scale: f32,
    content_x: f32,
    content_w: f32,
    top: f32,
    fg: u32,
    _sub: u32,
    accent: u32,
    bg: u32,
    line: u32,
) {
    let col_w = 220.0 * scale;
    let col_step = 221.0 * scale;
    let row_h = 26.0 * scale;
    let panel_h = (height as f32 - top - PATH_H * scale).max(0.0);
    let (_first, offset) = column_layout(state.columns.len(), state.active_col, content_w, scale);
    for (ci, col) in state.columns.iter().enumerate() {
        let x = content_x + ci as f32 * col_step - offset;
        if x + col_w <= content_x || x >= content_x + content_w {
            continue;
        }
        canvas.fill_rect(
            bg,
            x as i32,
            top as i32,
            col_w.ceil() as i32,
            panel_h as i32,
        );
        canvas.fill_rect(
            line,
            (x + col_w) as i32,
            top as i32,
            scale.max(1.0) as i32,
            panel_h as i32,
        );
        let rows = ((panel_h / row_h).floor().max(1.0)) as usize;
        draw_scrollbar(
            canvas,
            x + col_w - 6.0 * scale,
            top,
            panel_h,
            col.entries.len(),
            rows,
            col.scroll,
            scale,
            if state.scroll_drag.is_some() {
                accent
            } else {
                _sub
            },
        );
        for (vi, e) in col.entries.iter().enumerate().skip(col.scroll) {
            let ry = top + (vi - col.scroll) as f32 * row_h;
            if ry + row_h > top + panel_h {
                break;
            }
            let is_sel = col.selected == Some(vi);
            if is_sel {
                canvas.fill_rect(accent, x as i32, ry as i32, col_w as i32, row_h as i32);
            }
            let row_fg = if is_sel { argb(255, 255, 255, 255) } else { fg };
            let name_shown = if is_sel && ci == state.active_col {
                match &state.rename_buf {
                    Some(b) => b.clone(),
                    None => e.name.clone(),
                }
            } else {
                e.name.clone()
            };
            canvas.draw_text(
                &name_shown,
                FontKind::Regular,
                12.0 * scale,
                RectF {
                    x: x + 8.0 * scale,
                    y: ry + 5.0 * scale,
                    width: col_w - 30.0 * scale,
                    height: 18.0 * scale,
                },
                row_fg,
                false,
            );
            if e.is_dir {
                canvas.draw_text(
                    "›",
                    FontKind::Regular,
                    12.0 * scale,
                    RectF {
                        x: x + col_w - 20.0 * scale,
                        y: ry + 5.0 * scale,
                        width: 16.0 * scale,
                        height: 18.0 * scale,
                    },
                    row_fg,
                    true,
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_gallery(
    canvas: &Canvas,
    state: &FinderState,
    width: i32,
    height: i32,
    scale: f32,
    top: f32,
    bg: u32,
    side_bg: u32,
    fg: u32,
    bitmaps: &mut HashMap<String, BitmapImage>,
) {
    let gw = gallery_width(width, scale, state.side_width);
    let gx = width as f32 - gw;
    let bottom = height as f32 - PATH_H * scale;
    let gh = (bottom - top).max(0.0);
    canvas.fill_rect(side_bg, gx as i32, top as i32, gw.ceil() as i32, gh as i32);
    let pad = 12.0 * scale;
    let info_h = 74.0 * scale;
    let inner_top = top + pad;
    let inner_bottom = bottom - pad;
    let label_top = inner_bottom - info_h;
    let img_x = gx + pad;
    let img_w = (gw - 2.0 * pad).max(1.0);
    let img_h = (label_top - inner_top).max(1.0);
    canvas.fill_rect(
        bg,
        img_x as i32,
        inner_top as i32,
        img_w as i32,
        img_h as i32,
    );
    let selected = state.gallery_single_entry();
    let info = if state.visible.is_empty() {
        "No hay elementos para previsualizar".to_string()
    } else if let Some(e) = selected {
        let sz = if e.is_dir {
            "--".to_string()
        } else {
            macdock_finder::ops::human_size(e.size)
        };
        let thumb = state
            .gallery_thumb
            .as_ref()
            .filter(|(tp, _)| same_gallery_path(tp, &e.path))
            .map(|(_, img)| img);
        let loading = state
            .gallery_loaded
            .as_deref()
            .is_some_and(|p| same_gallery_path(p, &e.path));
        let mut text = format!(
            "{}\n{} - {}\n{}",
            e.name,
            e.type_name,
            sz,
            format_date(e.modified_ms)
        );
        let pixels = match thumb {
            Some(GalleryImage::Thumb(p)) | Some(GalleryImage::Icon(p)) => Some(p),
            _ => None,
        };
        let thumbnail = pixels.and_then(|(iw, ih, pixels)| {
            if *iw <= 0 || *ih <= 0 {
                return None;
            }
            finder_bitmap(bitmaps, "gallery", || {
                BitmapImage::from_argb_pixels(*iw, *ih, pixels)
            })
            .map(|bitmap| (bitmap, *iw, *ih))
        });
        if let Some((bmp, iw, ih)) = thumbnail {
            let fit = (img_w / iw as f32).min(img_h / ih as f32);
            let dw = iw as f32 * fit;
            let dh = ih as f32 * fit;
            canvas.draw_image_rect_f(
                bmp,
                RectF {
                    x: img_x + (img_w - dw) / 2.0,
                    y: inner_top + (img_h - dh) / 2.0,
                    width: dw,
                    height: dh,
                },
            );
        } else if let Some(GalleryImage::Blocked(reason)) = thumb {
            text.push('\n');
            text.push_str(reason);
        } else if pixels.is_some() || matches!(thumb, Some(GalleryImage::Unavailable)) {
            text.push_str("\nVista previa no disponible");
        } else if loading {
            text.push_str("\nCargando vista previa.");
        }
        text
    } else {
        "Selecciona un elemento".to_string()
    };
    let lines: Vec<&str> = info.lines().collect();
    let lh = 17.0 * scale;
    let total = lines.len() as f32 * lh;
    let mut ly = label_top + ((info_h - total) / 2.0).max(0.0);
    for line in lines {
        canvas.draw_text(
            line,
            FontKind::Regular,
            12.0 * scale,
            RectF {
                x: img_x,
                y: ly,
                width: img_w,
                height: lh,
            },
            fg,
            true,
        );
        ly += lh;
    }
}

fn format_date(ms: i64) -> String {
    if ms <= 0 {
        return String::new();
    }
    // De ms unix a fecha UTC simple (sin librería de fechas).
    let days = ms.div_euclid(86_400_000);
    let secs = ms.rem_euclid(86_400_000) / 1000;
    let (hh, mm) = (secs / 3600, (secs % 3600) / 60);
    let (y, m, d) = civil_from_days(days);
    format!("{d} {m} {y}, {:02}:{:02}", hh, mm)
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    // Algoritmo de Howard Hinnant (días desde 1970-01-01).
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Texto desplazable de Quick Look (el juez usa RichTextBox con
/// barra propia). `visible` es el número de líneas que caben en la
/// caja.
struct QuickLookText {
    lines: Vec<String>,
    visible: usize,
    scroll: usize,
}

impl QuickLookText {
    fn new(lines: Vec<String>, visible: usize) -> Self {
        Self {
            lines,
            visible: visible.max(1),
            scroll: 0,
        }
    }

    fn max_scroll(&self) -> usize {
        self.lines.len().saturating_sub(self.visible)
    }

    fn set(&mut self, pos: usize) -> bool {
        let next = pos.min(self.max_scroll());
        let changed = next != self.scroll;
        self.scroll = next;
        changed
    }

    fn scroll_by(&mut self, delta: i32) -> bool {
        let next = if delta < 0 {
            self.scroll.saturating_sub(delta.unsigned_abs() as usize)
        } else {
            self.scroll.saturating_add(delta as usize)
        };
        self.set(next)
    }

    fn visible_lines(&self) -> impl Iterator<Item = &str> {
        self.lines
            .iter()
            .skip(self.scroll)
            .take(self.visible)
            .map(String::as_str)
    }
}

const QUICKLOOK_TEXT_BYTES: usize = 256 * 1024;

fn read_quicklook_text(path: &Path) -> Option<(String, bool)> {
    use std::io::Read;

    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take((QUICKLOOK_TEXT_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .ok()?;
    let truncated = bytes.len() > QUICKLOOK_TEXT_BYTES;
    bytes.truncate(QUICKLOOK_TEXT_BYTES);
    let text = match std::str::from_utf8(&bytes) {
        Ok(text) => text,
        Err(error) if truncated && error.error_len().is_none() => {
            std::str::from_utf8(&bytes[..error.valid_up_to()]).ok()?
        }
        Err(_) => return None,
    };
    if text.chars().take(4096).any(|c| c == '\0') {
        return None;
    }
    Some((text.to_owned(), truncated))
}

fn draw_quicklook_text(
    canvas: &Canvas,
    text: &QuickLookText,
    box_r: RectF,
    line_h: f32,
    scale: f32,
    fg: u32,
) {
    for (i, line) in text.visible_lines().enumerate() {
        canvas.draw_text(
            line,
            FontKind::Regular,
            14.0 * scale,
            RectF {
                x: box_r.x,
                y: box_r.y + i as f32 * line_h,
                width: box_r.width,
                height: 20.0 * scale,
            },
            fg,
            false,
        );
    }
}

/// Quick Look del Finder (Space): ventana modal con texto, imagen
/// o icono grande según el archivo. Cierra con Esc, Espacio o clic.
/// Los visores COM de documentos del juez llegan en la Ola F.
pub fn run_quicklook(path: &str, light: bool) -> i32 {
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let (wl, wt, ww, wh, scale) = crate::primary_work();
    let width = (560.0 * scale) as i32;
    let height = (380.0 * scale) as i32;
    let x = wl + (ww - width) / 2;
    let y = wt + (wh - height) / 2;
    let closed = Rc::new(RefCell::new(false));
    let ch = closed.clone();
    let open_requested = Rc::new(RefCell::new(false));
    let oh = open_requested.clone();
    let text_state: Rc<RefCell<Option<QuickLookText>>> = Rc::new(RefCell::new(None));
    let text_handler = text_state.clone();
    let redraw = Rc::new(RefCell::new(false));
    let redraw_handler = redraw.clone();
    // Botón «Abrir con …» (barra superior del juez): rectángulo
    // a la derecha, 220×30 lógicos con 10 de margen.
    let btn = (
        width as f32 - 230.0 * scale,
        7.0 * scale,
        220.0 * scale,
        30.0 * scale,
    );
    let Some(mut window) = LayeredWindow::create(
        "MacDockQuickLook",
        "Quick Look",
        x,
        y,
        width,
        height,
        Box::new(move |_hwnd, msg, w, l| {
            let px = (l & 0xFFFF) as i16 as i32 as f32;
            let py = ((l >> 16) & 0xFFFF) as i16 as i32 as f32;
            match msg {
                WM_CLOSE => {
                    *ch.try_borrow_mut().ok()? = true;
                    Some(0)
                }
                WM_MOUSEWHEEL => {
                    let d = ((w >> 16) & 0xFFFF) as i16 as i32;
                    if let Some(t) = text_handler.try_borrow_mut().ok()?.as_mut() {
                        let delta = if d > 0 { -3 } else { 3 };
                        if t.scroll_by(delta) {
                            *redraw_handler.try_borrow_mut().ok()? = true;
                        }
                    }
                    Some(0)
                }
                WM_KEYDOWN
                    if matches!(w, VK_UP | VK_DOWN | VK_PRIOR | VK_NEXT | VK_HOME | VK_END) =>
                {
                    let changed = if let Some(t) = text_handler.try_borrow_mut().ok()?.as_mut() {
                        let page = t.visible as i32;
                        match w {
                            VK_UP => t.scroll_by(-1),
                            VK_DOWN => t.scroll_by(1),
                            VK_PRIOR => t.scroll_by(-page),
                            VK_NEXT => t.scroll_by(page),
                            VK_HOME => t.set(0),
                            VK_END => t.set(usize::MAX),
                            _ => false,
                        }
                    } else {
                        false
                    };
                    if changed {
                        *redraw_handler.try_borrow_mut().ok()? = true;
                    }
                    Some(0)
                }
                WM_KEYDOWN if w == VK_ESCAPE || w == VK_SPACE => {
                    *ch.try_borrow_mut().ok()? = true;
                    Some(0)
                }
                WM_KEYDOWN if w == VK_RETURN => {
                    *oh.try_borrow_mut().ok()? = true;
                    *ch.try_borrow_mut().ok()? = true;
                    Some(0)
                }
                WM_LBUTTONDOWN => {
                    if px >= btn.0 && px < btn.0 + btn.2 && py >= btn.1 && py < btn.1 + btn.3 {
                        *oh.borrow_mut() = true;
                    }
                    *ch.borrow_mut() = true;
                    Some(0)
                }
                _ => None,
            }
        }),
    ) else {
        return 1;
    };
    let Some(dc) = window.dc() else {
        window.destroy();
        return 1;
    };
    let Some(canvas) = Canvas::from_hdc(dc) else {
        window.destroy();
        return 1;
    };
    window.show_no_activate();
    window.activate();
    let bg = if light {
        argb(255, 246, 246, 248)
    } else {
        argb(255, 40, 40, 44)
    };
    let fg = if light {
        argb(255, 28, 28, 30)
    } else {
        argb(255, 236, 236, 240)
    };
    canvas.clear(0, width, height);
    canvas.fill_rounded_rect(
        bg,
        RectF {
            x: 0.0,
            y: 0.0,
            width: width as f32,
            height: height as f32,
        },
        12.0 * scale,
    );
    let name = Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string());
    canvas.draw_text(
        &name,
        FontKind::SemiBold,
        15.0 * scale,
        RectF {
            x: 20.0 * scale,
            y: 14.0 * scale,
            width: width as f32 - 260.0 * scale,
            height: 24.0 * scale,
        },
        fg,
        true,
    );
    // Botón «Abrir con …»: app amigable asociada (o el Explorador
    // para carpetas), como `AppName` del juez.
    let open_label =
        if macdock_native::win32::file_attributes(path).is_some_and(|attr| attr & 0x10 != 0) {
            "el Explorador".to_string()
        } else {
            macdock_native::shell_com::assoc_friendly_app_name(path)
                .unwrap_or_else(|| "la app predeterminada".to_string())
        };
    canvas.fill_rounded_rect(
        argb(255, 10, 122, 255),
        RectF {
            x: btn.0,
            y: btn.1,
            width: btn.2,
            height: btn.3,
        },
        8.0 * scale,
    );
    canvas.draw_text(
        &format!("Abrir con {open_label}"),
        FontKind::SemiBold,
        12.5 * scale,
        RectF {
            x: btn.0,
            y: btn.1 + 6.0 * scale,
            width: btn.2,
            height: 18.0 * scale,
        },
        argb(255, 255, 255, 255),
        true,
    );
    let ext = extension_of(&name).to_lowercase();
    let box_r = RectF {
        x: 20.0 * scale,
        y: 52.0 * scale,
        width: width as f32 - 40.0 * scale,
        height: height as f32 - 72.0 * scale,
    };
    let blocked = preview_blocked(path);
    let mut drew = blocked.is_some();
    if let Some(reason) = blocked {
        canvas.draw_text(reason, FontKind::Regular, 15.0 * scale, box_r, fg, true);
    }
    let is_text_ext = [
        "txt", "md", "json", "js", "ts", "tsx", "jsx", "py", "ps1", "cs", "css", "scss", "html",
        "htm", "xml", "ini", "log", "csv",
    ]
    .contains(&ext.trim_start_matches('.'));
    let line_h = 22.0 * scale;
    let visible_lines = ((box_r.height / line_h).floor() as usize).max(1);
    let paint_text = |canvas: &Canvas| -> bool {
        if let Some((text, truncated)) = read_quicklook_text(Path::new(path)) {
            let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
            if truncated {
                lines.push("Vista previa limitada a 256 KiB.".into());
            }
            let tp = QuickLookText::new(lines, visible_lines);
            draw_quicklook_text(canvas, &tp, box_r, line_h, scale, fg);
            *text_state.borrow_mut() = Some(tp);
            return true;
        }
        false
    };
    if !drew
        && ["png", "jpg", "jpeg", "gif", "bmp", "webp", "ico"]
            .contains(&ext.trim_start_matches('.'))
    {
        if let Ok(bytes) = std::fs::read(path) {
            if let Some(img) = BitmapImage::from_image_bytes(&bytes) {
                let fit = (box_r.width / img.width.max(1) as f32)
                    .min(box_r.height / img.height.max(1) as f32);
                let dw = img.width as f32 * fit;
                let dh = img.height as f32 * fit;
                canvas.draw_image_rect_f(
                    &img,
                    RectF {
                        x: box_r.x + (box_r.width - dw) / 2.0,
                        y: box_r.y + (box_r.height - dh) / 2.0,
                        width: dw,
                        height: dh,
                    },
                );
                drew = true;
            }
        }
    }
    if !drew && is_text_ext {
        drew = paint_text(&canvas);
    }
    let mut preview = None;
    if !drew {
        preview = macdock_native::ole::try_preview_handler(
            window.hwnd(),
            path,
            box_r.x as i32,
            box_r.y as i32,
            box_r.width as i32,
            box_r.height as i32,
        );
        drew = preview.is_some();
    }
    if !drew {
        // LooksLikeText: contenido legible sin NUL inicial.
        drew = paint_text(&canvas);
    }
    if !drew {
        if let Some((iw, ih, pixels)) = macdock_native::shell_com::shell_icon(path, 256, 4) {
            if let Some(img) = BitmapImage::from_argb_pixels(iw, ih, &pixels) {
                let side = (256.0 * scale).min(box_r.width).min(box_r.height);
                canvas.graphics().draw_image_full(
                    &img,
                    (
                        (box_r.x + (box_r.width - side) / 2.0) as i32,
                        (box_r.y + (box_r.height - side) / 2.0) as i32,
                        side as i32,
                        side as i32,
                    ),
                );
            }
        }
    }
    window.present(x, y, 255);
    loop {
        if *closed.borrow() {
            break;
        }
        if *redraw.borrow() {
            *redraw.borrow_mut() = false;
            let ts = text_state.borrow();
            if let Some(t) = ts.as_ref() {
                canvas.fill_rounded_rect(
                    bg,
                    RectF {
                        x: box_r.x,
                        y: box_r.y,
                        width: box_r.width,
                        height: box_r.height,
                    },
                    8.0 * scale,
                );
                draw_quicklook_text(&canvas, t, box_r, line_h, scale, fg);
                window.present(x, y, 255);
            }
        }
        if !crate::modal_loop::pump(250) {
            break;
        }
    }
    if *open_requested.borrow() {
        macdock_native::shell_execute_open(Path::new(path));
    }
    if let Some(host) = preview.take() {
        host.unload();
    }
    window.destroy();
    0
}

#[cfg(feature = "test-harness")]
fn capture_column_branch(state: &mut FinderState, dir: &Path, demo: &Path) -> std::io::Result<()> {
    use macdock_native::capture::{bitmap_to_argb, encode_bmp_argb};
    use std::time::{Duration, Instant};

    let parent = demo.join("Subcarpeta de prueba");
    let child = parent.join("Rama de prueba");
    std::fs::create_dir_all(&child)?;
    for folder in [demo, parent.as_path()] {
        for i in 0..12 {
            std::fs::create_dir(folder.join(format!("Anterior {i:02}")))?;
        }
    }
    for i in 0..24 {
        std::fs::write(child.join(format!("Entrada {i:02}.txt")), b"prueba")?;
    }
    state.view = FinderView::Columns;
    state.start_columns();
    for (index, selected) in [parent, child.clone(), child.join("Entrada 12.txt")]
        .iter()
        .enumerate()
    {
        let limit = Instant::now() + Duration::from_secs(5);
        while state.columns[index].pending.is_some() && Instant::now() < limit {
            state.poll_columns();
            std::thread::sleep(Duration::from_millis(10));
        }
        let path = selected.to_string_lossy();
        let row = state.columns[index]
            .entries
            .iter()
            .position(|entry| entry.path == path)
            .ok_or_else(|| std::io::Error::other(format!("No se encontró {path}")))?;
        state.columns[index].scroll = row.saturating_sub(index + 1);
        state.column_select(index, row);
    }
    let snapshot = |state: &FinderState| {
        state
            .columns
            .iter()
            .map(|column| (column.path.clone(), column.scroll, column.selected))
            .collect::<Vec<_>>()
    };
    let before = snapshot(state);
    let (width, height) = (980, 480);
    let surface = macdock_native::LayeredSurface::create(0, width, height)
        .ok_or_else(|| std::io::Error::other("Superficie de Columnas"))?;
    let capture = |state: &mut FinderState, name: &str| {
        let canvas = Canvas::from_hdc(surface.dc())
            .ok_or_else(|| std::io::Error::other("Lienzo de Columnas"))?;
        draw_finder(&canvas, state, width, height, 1.0, &mut HashMap::new());
        drop(canvas);
        let (_, _, pixels) = bitmap_to_argb(surface.dib_handle())
            .ok_or_else(|| std::io::Error::other("Píxeles de Columnas"))?;
        std::fs::write(dir.join(name), encode_bmp_argb(width, height, &pixels))
    };
    state.side_width = SIDE_W;
    capture(state, "columnas-rama.bmp")?;
    let row = before[0]
        .2
        .ok_or_else(|| std::io::Error::other("Fila padre"))?;
    state.column_select(0, row);
    capture(state, "columnas-padre.bmp")?;
    let after = snapshot(state);
    if state.active_col != 0 || before != after {
        return Err(std::io::Error::other(
            "Se perdió la rama o su desplazamiento",
        ));
    }
    std::fs::write(
        dir.join("columnas-estado.txt"),
        format!("{before:#?}\n{after:#?}\n"),
    )
}

#[cfg(feature = "test-harness")]
fn capture_finder_matrix(state: &mut FinderState, dir: &Path, demo: &Path) -> std::io::Result<()> {
    use macdock_native::capture::{bitmap_to_argb, encode_bmp_argb};
    use std::os::windows::fs::MetadataExt;

    let output = dir.join("finder-matriz");
    std::fs::create_dir(&output)?;
    for i in 0..2048 {
        std::fs::write(demo.join(format!("Archivo de prueba {i:04}.txt")), b"")?;
    }
    let mut summary = String::new();
    state.sidebar.clear();
    for (name, source) in [
        ("grande", Some(demo.to_path_buf())),
        ("Documentos", macdock_native::KnownFolder::Documents.path()),
        ("OneDrive", macdock_native::onedrive_folder()),
    ] {
        let source =
            source.ok_or_else(|| std::io::Error::other(format!("{name} no disponible")))?;
        let mut counts = std::collections::BTreeMap::<u32, usize>::new();
        for item in std::fs::read_dir(source)? {
            let attributes = item?.metadata()?.file_attributes();
            *counts.entry(attributes).or_default() += 1;
        }
        let folder = demo.join(name);
        let mut entries = Vec::new();
        for (&attributes, &count) in &counts {
            let is_dir = attributes & 0x10 != 0;
            if !folder_entry_visible("", is_dir, attributes, false) {
                continue;
            }
            for _ in 0..count {
                let label = if is_dir { "Carpeta" } else { "Archivo" };
                let row_name = format!("{label} {:04}", entries.len() + 1);
                entries.push(EntryInfo {
                    path: folder.join(&row_name).to_string_lossy().into_owned(),
                    name: row_name,
                    is_dir,
                    modified_ms: 0,
                    size: if is_dir { -1 } else { 0 },
                    type_name: label.into(),
                });
            }
        }
        use std::fmt::Write;
        let _ = writeln!(summary, "{name}: atributos={counts:08x?}");
        state.current = folder.to_string_lossy().into_owned();
        state.entries = ordered(&entries, state.sort);
        state.multi = vec![false; state.entries.len()];
        state.apply_filter();
        // La matriz solo enumera las carpetas: no invoca proveedores de contenido.
        state.icons = state
            .entries
            .iter()
            .map(|entry| (entry.path.clone(), None))
            .collect();
        for (view, label) in [
            (FinderView::Icons, "iconos"),
            (FinderView::List, "lista"),
            (FinderView::Columns, "columnas"),
            (FinderView::Gallery, "galeria"),
        ] {
            state.view = view;
            state.columns.clear();
            if view == FinderView::Columns {
                let mut column = FinderState::column_new(&state.current);
                column.entries.clone_from(&state.entries);
                state.columns.push(column);
            }
            for (dpi, scale) in [(100, 1.0), (125, 1.25), (150, 1.5)] {
                let width = (650.0 * scale) as i32;
                let height = (500.0 * scale) as i32;
                let surface = macdock_native::LayeredSurface::create(0, width, height)
                    .ok_or_else(|| std::io::Error::other("Superficie de Finder"))?;
                for (theme, light) in [("claro", true), ("oscuro", false)] {
                    state.light = light;
                    state.side_width = SIDE_W * scale;
                    let canvas = Canvas::from_hdc(surface.dc())
                        .ok_or_else(|| std::io::Error::other("Lienzo de Finder"))?;
                    draw_finder(&canvas, state, width, height, scale, &mut HashMap::new());
                    drop(canvas);
                    let (_, _, pixels) = bitmap_to_argb(surface.dib_handle())
                        .ok_or_else(|| std::io::Error::other("Píxeles de Finder"))?;
                    let capture = format!("{name}-{label}-{dpi}-{theme}.bmp");
                    std::fs::write(
                        output.join(&capture),
                        encode_bmp_argb(width, height, &pixels),
                    )?;
                    let _ = writeln!(
                        summary,
                        "{capture} {width}x{height} filas={}",
                        entries.len()
                    );
                }
            }
        }
    }
    std::fs::write(output.join("matriz.txt"), summary)
}

#[cfg(feature = "test-harness")]
pub fn run_finder_operations_test(data_dir: &Path) -> std::io::Result<()> {
    let root = data_dir.join("finder-operaciones");
    std::fs::create_dir(&root)?;
    let src = root.join("origen");
    let dst = root.join("destino");
    std::fs::create_dir(&src)?;
    std::fs::create_dir(&dst)?;
    let original = src.join("prueba.txt");
    let copied = dst.join("prueba.txt");
    let moved = dst.join("para-mover.txt");
    let renamed = dst.join("renombrado.txt");
    let content = b"MacDock Finder";
    std::fs::write(&original, content)?;
    let check = |ok: bool, operation: &str| {
        if ok {
            Ok(())
        } else {
            Err(std::io::Error::other(operation.to_owned()))
        }
    };
    let shell = |operation, file: &Path, target: Option<&Path>| {
        let name = file.to_string_lossy().into_owned();
        let target = target.map(Path::to_string_lossy);
        macdock_native::fileops::run_file_operation(
            0,
            operation,
            &[name],
            target.as_deref(),
            FOF_NOCONFIRMATION | FOF_NOCONFIRMMKDIR,
        )
    };
    check(
        shell(FO_COPY, &original, Some(&dst))
            && std::fs::read(&original)? == content
            && std::fs::read(&copied)? == content,
        "copia",
    )?;
    let source_move = src.join("para-mover.txt");
    std::fs::write(&source_move, content)?;
    check(
        shell(FO_MOVE, &source_move, Some(&dst))
            && !source_move.exists()
            && std::fs::read(&moved)? == content,
        "movimiento",
    )?;
    std::fs::rename(&moved, &renamed)?;
    check(
        !moved.exists() && std::fs::read(&renamed)? == content,
        "renombrado",
    )?;
    check(
        shell(FO_DELETE, &renamed, None) && !renamed.exists() && copied.is_file(),
        "borrado",
    )
}

#[cfg(feature = "test-harness")]
fn verify_finder_file_fixtures(data_dir: &str) -> std::io::Result<()> {
    let dir = Path::new(data_dir);
    let tree = dir.join("arbol");
    let (entries, issue) = load_entries(&tree.to_string_lossy(), false);
    if let Some(issue) = issue {
        return Err(std::io::Error::other(issue));
    }
    let entry = |name: &str| {
        entries
            .iter()
            .find(|entry| entry.name == name)
            .ok_or_else(|| std::io::Error::other(format!("Falta {name}")))
    };
    let link = entry("roto.lnk")?;
    let (target, _, _) = macdock_native::shell_com::read_lnk(Path::new(&link.path))
        .ok_or_else(|| std::io::Error::other("No se pudo leer el acceso directo"))?;
    let expected_target = tree.join("no-existe.txt");
    if link.is_dir
        || !target.eq_ignore_ascii_case(&expected_target.to_string_lossy())
        || expected_target.exists()
    {
        return Err(std::io::Error::other("Destino incoherente del acceso roto"));
    }
    let junction = entry("union")?;
    if !junction.is_dir || preview_blocked(&junction.path).is_none() {
        return Err(std::io::Error::other("Tipo o vista previa de la unión"));
    }
    let (children, issue) = load_entries(&junction.path, false);
    if issue.is_some() || children.len() != 1 || children[0].name != "marcador.txt" {
        return Err(std::io::Error::other("No se pudo navegar la unión propia"));
    }
    let large = entry("grande.mp4")?;
    if large.size != 67_108_864 || large.is_dir || !media_thumbnail_eligible(&large.path) {
        return Err(std::io::Error::other("Metadatos del archivo grande"));
    }
    let pdf = entry("truncado.pdf")?;
    if pdf.is_dir || !media_thumbnail_eligible(&pdf.path) {
        return Err(std::io::Error::other("El PDF no llegó al proveedor"));
    }
    let thumbnail = finder_thumbnail(&pdf.path, 96).map(|(width, height, _)| (width, height));
    let favorites = sidebar_favorites(data_dir, |_| None);
    if favorites.len() != FAVORITE_LIMIT + 1
        || favorites[1..].iter().enumerate().any(|(index, favorite)| {
            !favorite.favorite
                || !favorite.missing
                || !favorite
                    .path
                    .ends_with(&format!("\\favorito-{:03}", index + 1))
        })
    {
        return Err(std::io::Error::other("Orden, límite o estado de favoritos"));
    }
    std::fs::write(
        dir.join("archivos-estado.txt"),
        format!(
            "Acceso roto: destino propio ausente\nUnión: listado y vista previa bloqueada\n\
             MP4: {} bytes\nPDF: miniatura {thumbnail:?}\nFavoritos: {} de 220, en orden\n",
            large.size, FAVORITE_LIMIT,
        ),
    )
}

#[cfg(feature = "test-harness")]
pub fn run_finder_test(data_dir: &str) -> i32 {
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    if std::env::var_os("MACDOCK_TEST_FINDER_FILES").is_some() {
        return match verify_finder_file_fixtures(data_dir) {
            Ok(()) => 0,
            Err(err) => {
                crate::out(&format!("FINDER_ARCHIVOS_FAIL: {err}"));
                1
            }
        };
    }
    let dir = Path::new(data_dir);
    let _ = std::fs::create_dir_all(dir);
    // Árbol de demostración dentro de la carpeta de datos aislada.
    let demo = dir.join("finder-demo");
    let sub = demo.join("Subcarpeta de prueba");
    let _ = std::fs::create_dir_all(&sub);

    for (name, content) in [
        ("prueba-uno.txt", "Uno"),
        ("prueba-dos.txt", "Dos con más texto"),
        ("foto-playa.png", "PNGFALSO"),
        ("notas.md", "# Notas"),
    ] {
        let _ = std::fs::write(demo.join(name), content);
    }
    let _ = std::fs::write(sub.join("interno.txt"), "interno");
    let cfg = crate::load_or_create_config(data_dir);
    let (wl, wt, ww, wh, scale) = crate::primary_work();
    let (width, height) = finder_window_metrics(ww, wh, scale);
    let x = wl + (ww - width) / 2;
    let y = wt + (wh - height) / 2;
    let (icon_tx, icon_rx) = std::sync::mpsc::channel::<IconMsg>();
    let (gallery_tx, gallery_rx) = std::sync::mpsc::channel::<GalleryMsg>();
    let state = Rc::new(RefCell::new(FinderState {
        listing_issue: None,
        content_scroll: 0,
        list_scroll_x: 0.0,
        scroll_drag: None,
        load_gen: 0,
        load_rx: None,
        load_cancel: None,
        loading: false,
        load_selected: None,
        current: demo.to_string_lossy().into_owned(),
        entries: Vec::new(),
        visible: Vec::new(),
        selected: 0,
        multi: Vec::new(),
        back: Vec::new(),
        fwd: Vec::new(),
        rename_buf: None,
        rename_issue: None,
        sidebar: Vec::new(),
        sidebar_scroll: 0,
        side_press: None,
        drag_favorite: None,
        next_drag_scroll_ms: 0,
        pending_side: None,
        pending: Vec::new(),
        drag_src: None,
        search_focus: false,
        hover_side: None,
        hover_hit: Hit::None,
        lights_hover: false,
        window_active: true,
        filters_shown: false,
        type_index: 0,
        date_index: 0,
        scope_index: 0,
        searching: false,
        search_rx: None,
        search_cancel: None,
        filter_pills: FilterPills::default(),
        pending_filter: None,
        view: view_from_default(cfg.finder_default_view),
        columns: Vec::new(),
        active_col: 0,
        gallery_loaded: None,
        gallery_thumb: None,
        gallery_tx,
        gallery_rx,
        gallery_gen: 0,
        gallery_cancel: Arc::new(AtomicBool::new(false)),
        pending_ctx: None,
        pending_sort: None,
        crumb_hits: Vec::new(),
        status_cache: String::new(),
        tags: read_tags(data_dir),
        tag_filter: None,
        dir_stamp: None,
        query: String::new(),
        search_mode: false,
        sort: SortState::default(),
        show_hidden: cfg.finder_hidden,
        light: false,
        icons: HashMap::new(),
        icon_order: VecDeque::new(),
        icon_pending: HashSet::new(),
        icons_deferred: false,
        icon_tx,
        icon_rx,
        icon_gen: 0,
        icon_cancel: Arc::new(AtomicBool::new(false)),
        side_width: SIDE_W * scale,
        closed: false,
        dirty: true,
    }));
    if std::env::var_os("MACDOCK_TEST_FINDER_COLUMNS").is_some() {
        return match capture_column_branch(&mut state.borrow_mut(), dir, &demo) {
            Ok(()) => 0,
            Err(err) => {
                crate::out(&format!("FINDER_COLUMNAS_FAIL: {err}"));
                1
            }
        };
    }
    if std::env::var_os("MACDOCK_TEST_FINDER_MATRIZ").is_some() {
        return match capture_finder_matrix(&mut state.borrow_mut(), dir, &demo) {
            Ok(()) => 0,
            Err(err) => {
                crate::out(&format!("FINDER_MATRIZ_FAIL: {err}"));
                1
            }
        };
    }
    state.borrow_mut().reload_blocking();
    state.borrow_mut().sidebar = build_sidebar(data_dir);
    let state_handler = state.clone();
    let Some(mut window) = LayeredWindow::create(
        "MacDockFinderTest",
        "Finder",
        x,
        y,
        width,
        height,
        Box::new(move |hwnd, msg, w, l| {
            let mut st = state_handler.try_borrow_mut().ok()?;
            match msg {
                WM_CLOSE => {
                    st.closed = true;
                    Some(0)
                }
                WM_KEYDOWN => {
                    st.dirty = true;
                    match w {
                        VK_ESCAPE => {
                            if st.search_mode {
                                st.query.clear();
                                st.search_mode = false;
                                st.reload_blocking();
                            } else {
                                st.closed = true;
                            }
                        }
                        VK_BACK => {
                            st.query.pop();
                            st.content_scroll = 0;
                            if !st.search_mode {
                                st.apply_filter();
                            }
                        }
                        VK_RETURN => {
                            if !st.search_mode {
                                st.start_search();
                            }
                        }
                        VK_DOWN if st.selected + 1 < st.visible.len() => st.selected += 1,
                        VK_UP if st.selected > 0 => st.selected -= 1,
                        VK_RIGHT if st.selected + 1 < st.visible.len() => st.selected += 1,
                        VK_LEFT if st.selected > 0 => st.selected -= 1,
                        _ => {}
                    }
                    let _ = hwnd;
                    Some(0)
                }
                WM_CHAR => {
                    st.dirty = true;
                    let c = char::from_u32(w as u32).unwrap_or('\0');
                    if !c.is_control() {
                        st.query.push(c);
                        st.content_scroll = 0;
                        if !st.search_mode {
                            st.apply_filter();
                        }
                    }
                    Some(0)
                }
                WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                    let _ = l;
                    st.dirty = true;
                    Some(0)
                }
                _ => None,
            }
        }),
    ) else {
        crate::out("FINDER_FAIL crear ventana");
        return 1;
    };
    let Some(dc) = window.dc() else {
        crate::out("FINDER_FAIL sin DC");
        return 1;
    };
    let Some(canvas) = Canvas::from_hdc(dc) else {
        crate::out("FINDER_FAIL sin canvas");
        return 1;
    };
    window.show_no_activate();
    let mut stats = macdock_render::FrameStats::default();
    let mut bitmaps: HashMap<String, BitmapImage> = HashMap::new();
    let mut draw_once =
        |state: &mut FinderState, canvas: &Canvas, bitmaps: &mut HashMap<String, BitmapImage>| {
            let started = std::time::Instant::now();
            draw_finder(canvas, state, width, height, scale, bitmaps);
            stats.push(started.elapsed().as_secs_f64() * 1000.0);
        };
    // Iconos reales en segundo plano (síncrono aquí: pocos archivos).
    {
        let mut st = state.borrow_mut();
        let paths: Vec<String> = st.entries.iter().map(|e| e.path.clone()).collect();
        for p in &paths {
            let _ = st.icon_pixels(p);
        }
    }
    draw_once(&mut state.borrow_mut(), &canvas, &mut bitmaps);
    window.present(x, y, 255);
    pump_for(300, &mut || {});
    let mut captures = Vec::new();
    captures.push(save_named(&window, dir, "finder-iconos.bmp"));
    // Filtro rápido.
    {
        let mut st = state.borrow_mut();
        st.query = "prueba".into();
        st.apply_filter();
    }
    draw_once(&mut state.borrow_mut(), &canvas, &mut bitmaps);
    window.present(x, y, 255);
    pump_for(200, &mut || {});
    captures.push(save_named(&window, dir, "finder-filtro.bmp"));
    // Búsqueda recursiva + vista lista ordenada por tamaño.
    {
        let mut st = state.borrow_mut();
        st.query = "interno".into();
        st.start_search();
        st.sort = SortState { col: 3, desc: true };
    }
    loop {
        let done = {
            let mut st = state.borrow_mut();
            st.poll_search();
            !st.searching
        };
        if done {
            break;
        }
        pump_for(10, &mut || {});
    }
    draw_once(&mut state.borrow_mut(), &canvas, &mut bitmaps);
    window.present(x, y, 255);
    pump_for(200, &mut || {});
    captures.push(save_named(&window, dir, "finder-lista.bmp"));
    let dpi = (scale * 96.0).round() as u32;
    let summary = stats.summary_line(scale as f64, dpi);
    crate::out(&format!("Fotogramas (prueba): {summary}"));
    let _ = std::fs::write(
        dir.join("finder-frames.txt"),
        format!(
            "{summary}\nframes={}\ncapturas={}\n",
            stats.len(),
            captures.join(",")
        ),
    );
    window.destroy();
    let ok = captures.iter().all(|p| Path::new(p).exists()) && !stats.is_empty();
    if ok {
        crate::out("FINDER_WINDOW_OK");
        0
    } else {
        crate::out("FINDER_WINDOW_FAIL");
        1
    }
}

/// Finder persistente del runtime (Ola 0/E): carpeta real del usuario,
/// bucle hasta WM_CLOSE o Esc sin búsqueda. Se crea al abrir y se destruye
/// al cerrar (sin recursos retenidos).
/// Acción elegida en el menú contextual del Finder.
enum CtxAct {
    None,
    Do(FinderAction),
    OpenWith(String),
    PropertiesPath(String),
    ShowInExplorer(String),
    CopyText(String),
    CopyFiles(Vec<String>, bool),
    Rename(String),
    NewFolder,
    AddFavorite(String),
    SortCol(usize, bool),
    SortDir(bool),
    SetView(FinderView),
    ToggleTag(Vec<String>, usize),
    TagFilter(Option<usize>),
    Reload,
    OpenExplorerDir(String),
    OpenCmd(String),
}

/// Acción del menú de la barra lateral (`SideMenu`).
enum SideAct {
    OpenExplorer(String),
    AddFavorite(String),
    RemoveFavorite(usize),
    MoveFavorite(usize, usize),
}

fn build_side_items(
    st: &FinderState,
    index: usize,
) -> (Vec<crate::context_menu::CtxItem>, Vec<SideAct>) {
    use crate::context_menu::CtxItem as CI;
    let mut items: Vec<CI> = Vec::new();
    let mut acts: Vec<SideAct> = Vec::new();
    let Some(it) = st.sidebar.get(index) else {
        return (items, acts);
    };
    macro_rules! push {
        ($it:expr, $a:expr) => {{
            items.push($it);
            acts.push($a);
        }};
    }
    if !it.missing {
        push!(
            CI::new("Abrir en el Explorador"),
            SideAct::OpenExplorer(it.path.clone())
        );
        if can_add_favorite(st, &it.path) {
            push!(
                CI::new("Añadir a Favoritos"),
                SideAct::AddFavorite(it.path.clone())
            );
        }
    }
    if it.favorite {
        push!(
            CI::new("Quitar de Favoritos"),
            SideAct::RemoveFavorite(index)
        );
        if index > 1 {
            push!(
                CI::new("Mover arriba"),
                SideAct::MoveFavorite(index, index - 1)
            );
        }
        if index + 1 < st.sidebar.len() && st.sidebar[index + 1].favorite {
            push!(
                CI::new("Mover abajo"),
                SideAct::MoveFavorite(index, index + 1)
            );
        }
    }
    (items, acts)
}

/// Items del menú contextual (ShowContext del juez: sobre ítem o
/// sobre el fondo). Sin submenú de etiquetas en esta pasada.
fn build_ctx_items(
    st: &FinderState,
    entry: Option<&EntryInfo>,
    sel: &[String],
    has_clip: bool,
) -> (Vec<crate::context_menu::CtxItem>, Vec<CtxAct>) {
    use crate::context_menu::CtxItem as CI;
    let mut items: Vec<CI> = Vec::new();
    let mut acts: Vec<CtxAct> = Vec::new();
    macro_rules! push {
        ($it:expr, $a:expr) => {{
            items.push($it);
            acts.push($a);
        }};
    }
    if let Some(entry) = entry {
        let first = entry.path.clone();
        push!(
            CI::new("Abrir"),
            CtxAct::Do(FinderAction::Open(first.clone()))
        );
        if !entry.is_dir {
            push!(CI::new("Abrir con..."), CtxAct::OpenWith(first.clone()));
        }
        push!(
            CI::new("Vista rápida (Espacio)"),
            CtxAct::Do(FinderAction::QuickLook(first.clone()))
        );
        push!(CI::sep(), CtxAct::None);
        let first_mask = st.tags.get(&first.to_lowercase()).copied().unwrap_or(0);
        for i in 0..TAG_NAMES.len() {
            let color = if st.light { TAG_LIGHT[i] } else { TAG_DARK[i] };
            push!(
                CI::check(TAG_NAMES[i], first_mask & (1 << i) != 0).with_dot(color),
                CtxAct::ToggleTag(sel.to_vec(), i)
            );
        }
        push!(CI::sep(), CtxAct::None);
        push!(CI::new("Copiar"), CtxAct::CopyFiles(sel.to_vec(), false));
        push!(CI::new("Cortar"), CtxAct::CopyFiles(sel.to_vec(), true));
        push!(CI::new("Copiar ruta"), CtxAct::CopyText(sel.join("\r\n")));
        push!(CI::new("Renombrar"), CtxAct::Rename(entry.name.clone()));
        push!(CI::sep(), CtxAct::None);
        push!(
            CI::new("Mover a la papelera"),
            CtxAct::Do(FinderAction::Recycle(sel.to_vec()))
        );
        push!(CI::sep(), CtxAct::None);
        push!(
            CI::new("Mostrar en el Explorador"),
            CtxAct::ShowInExplorer(first.clone())
        );
        push!(CI::new("Propiedades"), CtxAct::PropertiesPath(first));
        push!(CI::sep(), CtxAct::None);
        let mut sin = CI::check("Sin filtro", st.tag_filter.is_none());
        sin.enabled = st.tag_filter.is_some();
        push!(sin, CtxAct::TagFilter(None));
        for i in 0..TAG_NAMES.len() {
            let color = if st.light { TAG_LIGHT[i] } else { TAG_DARK[i] };
            push!(
                CI::check(TAG_NAMES[i], st.tag_filter == Some(i)).with_dot(color),
                CtxAct::TagFilter(Some(i))
            );
        }
    } else {
        push!(CI::new("Nueva carpeta"), CtxAct::NewFolder);
        if can_add_favorite(st, &st.current) {
            push!(
                CI::new("Añadir esta carpeta a Favoritos"),
                CtxAct::AddFavorite(st.current.clone())
            );
        }
        push!(CI::sep(), CtxAct::None);
        for (col, name) in SORT_NAMES.iter().enumerate() {
            push!(
                CI::check(name, st.sort.col == col),
                CtxAct::SortCol(col, col == 1 || col == 3)
            );
        }
        push!(
            CI::check("Ascendente", !st.sort.desc),
            CtxAct::SortDir(false)
        );
        push!(
            CI::check("Descendente", st.sort.desc),
            CtxAct::SortDir(true)
        );
        push!(CI::sep(), CtxAct::None);
        if has_clip {
            push!(CI::new("Pegar"), CtxAct::Do(FinderAction::Paste));
        }
        push!(CI::sep(), CtxAct::None);
        let (label, target) = if st.view == FinderView::Icons {
            ("Ver como lista", FinderView::List)
        } else {
            ("Ver como iconos", FinderView::Icons)
        };
        push!(CI::new(label), CtxAct::SetView(target));
        let (label, target) = if st.view == FinderView::Columns {
            ("Salir de columnas", FinderView::List)
        } else {
            ("Ver como columnas", FinderView::Columns)
        };
        push!(CI::new(label), CtxAct::SetView(target));
        let (label, target) = if st.view == FinderView::Gallery {
            ("Salir de galería", FinderView::List)
        } else {
            ("Ver como galería", FinderView::Gallery)
        };
        push!(CI::new(label), CtxAct::SetView(target));
        push!(CI::new("Actualizar"), CtxAct::Reload);
        push!(
            CI::new("Abrir esta carpeta en el Explorador"),
            CtxAct::OpenExplorerDir(st.current.clone())
        );
        push!(
            CI::new("Abrir símbolo del sistema aquí"),
            CtxAct::OpenCmd(st.current.clone())
        );
        push!(
            CI::new("Propiedades de la carpeta"),
            CtxAct::PropertiesPath(st.current.clone())
        );
        push!(CI::sep(), CtxAct::None);
        let mut sin = CI::check("Sin filtro", st.tag_filter.is_none());
        sin.enabled = st.tag_filter.is_some();
        push!(sin, CtxAct::TagFilter(None));
        for i in 0..TAG_NAMES.len() {
            let color = if st.light { TAG_LIGHT[i] } else { TAG_DARK[i] };
            push!(
                CI::check(TAG_NAMES[i], st.tag_filter == Some(i)).with_dot(color),
                CtxAct::TagFilter(Some(i))
            );
        }
    }
    (items, acts)
}

#[cfg(feature = "test-harness")]
pub fn run_finder_window(data_dir: &str) -> i32 {
    run_finder_window_at(data_dir, "")
}

/// Como `run_finder_window` pero abriendo en `start` si es carpeta
/// (menú del escritorio: Abrir el escritorio en Finder).
pub fn run_finder_window_at(data_dir: &str, start: &str) -> i32 {
    run_finder_window_with_reopen(data_dir, start, &|| false)
}

pub(crate) fn run_finder_window_with_reopen(
    data_dir: &str,
    start: &str,
    take_reopen: &dyn Fn() -> bool,
) -> i32 {
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let dir = Path::new(data_dir);
    let _ = std::fs::create_dir_all(dir);
    let cfg = crate::load_or_create_config(data_dir);
    let (wl, wt, ww, wh, scale) = crate::primary_work();
    let (width, height) = finder_window_metrics(ww, wh, scale);
    let x = wl + (ww - width) / 2;
    let y = wt + (wh - height) / 2;
    #[cfg(feature = "test-harness")]
    let scroll_test = std::env::var_os("MACDOCK_TEST_FINDER_SCROLL").is_some();
    let start_dir = if !start.is_empty() {
        start.to_string()
    } else {
        macdock_native::KnownFolder::Profile
            .path()
            .filter(|p| p.is_dir())
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| data_dir.to_string())
    };
    let (icon_tx, icon_rx) = std::sync::mpsc::channel::<IconMsg>();
    let (gallery_tx, gallery_rx) = std::sync::mpsc::channel::<GalleryMsg>();
    let state = Rc::new(RefCell::new(FinderState {
        listing_issue: None,
        content_scroll: 0,
        list_scroll_x: 0.0,
        scroll_drag: None,
        load_gen: 0,
        load_rx: None,
        load_cancel: None,
        loading: false,
        load_selected: None,
        current: start_dir,
        entries: Vec::new(),
        visible: Vec::new(),
        selected: 0,
        multi: Vec::new(),
        back: Vec::new(),
        fwd: Vec::new(),
        rename_buf: None,
        rename_issue: None,
        sidebar: Vec::new(),
        sidebar_scroll: 0,
        side_press: None,
        drag_favorite: None,
        next_drag_scroll_ms: 0,
        pending_side: None,
        pending: Vec::new(),
        drag_src: None,
        search_focus: false,
        hover_side: None,
        hover_hit: Hit::None,
        lights_hover: false,
        window_active: true,
        filters_shown: false,
        type_index: 0,
        date_index: 0,
        scope_index: 0,
        searching: false,
        search_rx: None,
        search_cancel: None,
        filter_pills: FilterPills::default(),
        pending_filter: None,
        view: view_from_default(cfg.finder_default_view),
        columns: Vec::new(),
        active_col: 0,
        gallery_loaded: None,
        gallery_thumb: None,
        gallery_tx,
        gallery_rx,
        gallery_gen: 0,
        gallery_cancel: Arc::new(AtomicBool::new(false)),
        pending_ctx: None,
        pending_sort: None,
        crumb_hits: Vec::new(),
        status_cache: String::new(),
        tags: read_tags(data_dir),
        tag_filter: None,
        dir_stamp: None,
        query: String::new(),
        search_mode: false,
        sort: SortState::default(),
        show_hidden: cfg.finder_hidden,
        light: macdock_native::registry::system_uses_light_theme(),
        icons: HashMap::new(),
        icon_order: VecDeque::new(),
        icon_pending: HashSet::new(),
        icons_deferred: false,
        icon_tx,
        icon_rx,
        icon_gen: 0,
        icon_cancel: Arc::new(AtomicBool::new(false)),
        side_width: SIDE_W * scale,
        closed: false,
        dirty: true,
    }));
    {
        let mut st = state.borrow_mut();
        if st.view == FinderView::Columns {
            st.start_columns();
        } else {
            st.reload_async(false);
        }
        st.sidebar = build_sidebar(data_dir);
    }
    let data_dir_owned = data_dir.to_string();
    let state_handler = state.clone();
    let Some(mut window) = LayeredWindow::create(
        "MacDockFinder",
        "Finder de EDRIONYX",
        x,
        y,
        width,
        height,
        Box::new(move |hwnd, msg, w, l| {
            let data_dir = data_dir_owned.as_str();
            let mut st = state_handler.try_borrow_mut().ok()?;
            let px = (l & 0xFFFF) as i16 as i32 as f32;
            let py = ((l >> 16) & 0xFFFF) as i16 as i32 as f32;
            let hit = |st: &FinderState| finder_hit(px, py, width, height, scale, st);
            match msg {
                WM_CLOSE => {
                    st.closed = true;
                    Some(0)
                }
                0x0205 => {
                    // WM_RBUTTONUP: menú contextual (ShowContext/SideMenu).
                    st.dirty = true;
                    activate_window(hwnd);
                    let hit_now = hit(&st);
                    if let Hit::Side(i) = hit_now {
                        if st.sidebar.get(i).is_some_and(|it| !it.path.is_empty()) {
                            st.pending_side = Some((i, x + px as i32, y + py as i32));
                        }
                    } else {
                        let top = content_top(st.filters_shown, scale);
                        let bottom = height as f32 - PATH_H * scale;
                        let over_side = px < st.side_width && py >= top && py < bottom;
                        let over_filter = st.filters_shown
                            && py >= TOP_H * scale
                            && py < content_top(true, scale);
                        if !over_side && !over_filter {
                            let hit_idx = match hit_now {
                                Hit::Item(vi) => Some(CtxTarget::List(vi)),
                                Hit::ColumnItem(ci, vi) => {
                                    st.column_select(ci, vi);
                                    Some(CtxTarget::Column(ci, vi))
                                }
                                _ => None,
                            };
                            st.pending_ctx = Some((hit_idx, x + px as i32, y + py as i32));
                        }
                    }
                    Some(0)
                }
                WM_LBUTTONDOWN => {
                    st.dirty = true;
                    activate_window(hwnd);
                    match hit(&st) {
                        Hit::Close => st.closed = true,
                        Hit::Back => {
                            st.search_focus = false;
                            st.go_back();
                        }
                        Hit::Fwd => {
                            st.search_focus = false;
                            st.go_fwd();
                        }
                        Hit::SortBtn => {
                            let top_h = TOP_H * scale;
                            let cy = top_h / 2.0;
                            let (sort, _, _) = top_controls(width, st.side_width, scale);
                            let sort_left = sort.0;
                            st.pending_sort =
                                Some((x + sort_left as i32, y + (cy + 17.0 * scale) as i32));
                        }
                        Hit::View(view) => st.set_view(view),
                        Hit::Crumb(i) => {
                            st.search_focus = false;
                            if let Some(p) = st.crumb_hits.get(i).map(|c| c.2.clone()) {
                                st.navigate(&p);
                            }
                        }
                        Hit::Filter(id) => match id {
                            0..=2 => {
                                st.pending_filter =
                                    Some((id as usize, x + px as i32, y + py as i32));
                            }
                            3 => st.start_search(),
                            _ => st.cancel_search(),
                        },
                        Hit::SearchBox => st.search_focus = true,
                        Hit::Side(i) => {
                            st.search_focus = false;
                            let favorite = st
                                .sidebar
                                .get(i)
                                .is_some_and(|it| it.favorite && !it.path.is_empty());
                            if favorite {
                                st.side_press = Some((i, px as i32, py as i32));
                                st.drag_favorite = None;
                            } else {
                                open_side(&mut st, i);
                            }
                        }
                        Hit::SortCol(c) => {
                            st.sort.click_column(c);
                            st.reload_async(true);
                        }
                        Hit::Item(vi) => {
                            st.search_focus = false;
                            if let Some(&ei) = st.visible.get(vi) {
                                if key_down(VK_CONTROL) {
                                    if ei < st.multi.len() {
                                        st.multi[ei] = !st.multi[ei];
                                    }
                                } else {
                                    st.multi.iter_mut().for_each(|m| *m = false);
                                }
                                st.selected = vi;
                                st.drag_src = Some((px as i32, py as i32));
                            }
                        }
                        Hit::ColumnItem(ci, vi) => {
                            st.search_focus = false;
                            st.column_select(ci, vi);
                        }
                        Hit::Scrollbar => {
                            st.search_focus = false;
                            let content_w = st.content_width(width, scale);
                            let (track_y, track_h, total, rows) =
                                content_scroll_geometry(&st, height, scale, content_w);
                            if let Some((ty, _)) = scroll_thumb(
                                track_y,
                                track_h,
                                total,
                                rows,
                                st.content_scroll,
                                24.0 * scale,
                            ) {
                                st.scroll_drag = Some(ScrollDrag {
                                    target: ScrollTarget::Content,
                                    grab: py - ty,
                                });
                            }
                        }
                        Hit::ColumnScrollbar(ci) => {
                            st.search_focus = false;
                            let top = content_top(st.filters_shown, scale);
                            let panel_h = (height as f32 - top - PATH_H * scale).max(0.0);
                            let rows = ((panel_h / (26.0 * scale)).floor().max(1.0)) as usize;
                            if let Some(col) = st.columns.get(ci) {
                                if let Some((ty, _)) = scroll_thumb(
                                    top,
                                    panel_h,
                                    col.entries.len(),
                                    rows,
                                    col.scroll,
                                    24.0 * scale,
                                ) {
                                    st.scroll_drag = Some(ScrollDrag {
                                        target: ScrollTarget::Column(ci),
                                        grab: py - ty,
                                    });
                                }
                            }
                        }
                        Hit::None => st.search_focus = false,
                    }
                    Some(0)
                }
                WM_MOUSELEAVE => {
                    if st.hover_side.is_some() || st.hover_hit != Hit::None || st.lights_hover {
                        st.hover_side = None;
                        st.hover_hit = Hit::None;
                        st.lights_hover = false;
                        st.dirty = true;
                    }
                    Some(0)
                }
                WM_ACTIVATE => {
                    let active = (w & 0xFFFF) != 0;
                    if st.window_active != active {
                        st.window_active = active;
                        st.dirty = true;
                    }
                    None
                }
                WM_MOUSEMOVE => {
                    track_mouse_leave(hwnd);
                    let hv = hover_at(px, py, width, height, scale, &st);
                    if hv.side != st.hover_side
                        || hv.hit != st.hover_hit
                        || hv.lights != st.lights_hover
                    {
                        st.hover_side = hv.side;
                        st.hover_hit = hv.hit;
                        st.lights_hover = hv.lights;
                        st.dirty = true;
                    }
                    if st.scroll_drag.is_some() {
                        st.apply_scroll_drag(width, height, scale, py);
                    }
                    if let Some((src, x0, y0)) = st.side_press {
                        let dx = px - x0 as f32;
                        let dy = py - y0 as f32;
                        let thr = 6.0 * scale;
                        if dx * dx + dy * dy > thr * thr {
                            st.side_press = None;
                            st.drag_favorite = Some(src);
                            st.next_drag_scroll_ms = 0;
                        }
                    }
                    if st.drag_favorite.is_some() {
                        let top = content_top(st.filters_shown, scale);
                        let bottom = height as f32 - PATH_H * scale;
                        let edge = sidebar_row_h(scale) / 2.0;
                        if px < st.side_width && py >= top && py < bottom {
                            let dir = if py < top + edge {
                                -1
                            } else if py >= bottom - edge {
                                1
                            } else {
                                0
                            };
                            if dir != 0 {
                                let now = system_now_ms();
                                if now >= st.next_drag_scroll_ms {
                                    let rows =
                                        sidebar_visible_rows(height, scale, st.filters_shown);
                                    let max_top = st.sidebar.len().saturating_sub(rows);
                                    let cur = sidebar_top_clamped(
                                        st.sidebar.len(),
                                        st.sidebar_scroll,
                                        height,
                                        scale,
                                        st.filters_shown,
                                    );
                                    let next = if dir < 0 {
                                        cur.saturating_sub(1)
                                    } else {
                                        (cur + 1).min(max_top)
                                    };
                                    if next != cur {
                                        st.sidebar_scroll = next;
                                        st.dirty = true;
                                    }
                                    st.next_drag_scroll_ms = now + 125;
                                }
                            }
                        }
                    }
                    if let Some((x0, y0)) = st.drag_src {
                        let dx = px - x0 as f32;
                        let dy = py - y0 as f32;
                        let thr = 6.0 * scale;
                        if dx * dx + dy * dy > thr * thr {
                            st.drag_src = None;
                            let paths = st.selection_paths();
                            if !paths.is_empty() {
                                st.pending.push(FinderAction::DragOut(paths));
                            }
                        }
                    }
                    Some(0)
                }
                WM_LBUTTONUP => {
                    st.scroll_drag = None;
                    let drag_fav = st.drag_favorite.take();
                    let press = st.side_press.take();
                    st.drag_src = None;
                    if let Some(src) = drag_fav {
                        if let Hit::Side(dst) = hit(&st) {
                            if dst != src && st.sidebar.get(dst).is_some_and(|it| it.favorite) {
                                move_favorite(data_dir, &mut st, src, dst);
                            }
                        }
                    } else if let Some((idx, _, _)) = press {
                        open_side(&mut st, idx);
                    }
                    st.dirty = true;
                    Some(0)
                }
                WM_LBUTTONDBLCLK => {
                    st.dirty = true;
                    match hit(&st) {
                        Hit::Item(vi) => {
                            if let Some(&ei) = st.visible.get(vi) {
                                let p = st.entries[ei].path.clone();
                                st.pending.push(FinderAction::Open(p));
                            }
                        }
                        Hit::ColumnItem(ci, vi) => {
                            let entry = st.columns.get(ci).and_then(|c| c.entries.get(vi)).cloned();
                            if let Some(e) = entry {
                                if e.is_dir {
                                    st.column_select(ci, vi);
                                } else {
                                    st.pending.push(FinderAction::Open(e.path));
                                }
                            }
                        }
                        _ => {}
                    }
                    Some(0)
                }
                WM_DROPFILES => {
                    let files = take_drop_files(w);
                    let target = match hit(&st) {
                        Hit::Side(i) => st
                            .sidebar
                            .get(i)
                            .filter(|it| {
                                !it.path.is_empty() && !it.path.starts_with("shell:") && !it.missing
                            })
                            .map(|it| it.path.clone())
                            .unwrap_or_else(|| st.current.clone()),
                        Hit::Item(vi) => st
                            .visible
                            .get(vi)
                            .filter(|&&ei| st.entries[ei].is_dir)
                            .map(|&ei| st.entries[ei].path.clone())
                            .unwrap_or_else(|| st.current.clone()),
                        _ => st.current.clone(),
                    };
                    if !files.is_empty() {
                        st.pending.push(FinderAction::Drop(
                            files,
                            target,
                            key_down(VK_CONTROL),
                            key_down(VK_SHIFT),
                        ));
                    }
                    st.dirty = true;
                    Some(0)
                }
                WM_KEYDOWN => {
                    st.dirty = true;
                    let ctrl = key_down(VK_CONTROL);
                    let alt = key_down(VK_MENU);
                    let shift = key_down(VK_SHIFT);
                    if st.rename_buf.is_some() {
                        match w {
                            VK_ESCAPE => st.rename_buf = None,
                            VK_RETURN => st.commit_rename(),
                            VK_BACK => {
                                if let Some(b) = &mut st.rename_buf {
                                    b.pop();
                                }
                            }
                            _ => {}
                        }
                    } else if ctrl && shift && w == 0x46 {
                        st.toggle_filters();
                    } else if st.view == FinderView::Columns {
                        let col_count = st.columns.len();
                        match w {
                            0x31 if ctrl => st.set_view(FinderView::Icons),
                            0x32 if ctrl => st.set_view(FinderView::List),
                            0x34 if ctrl => st.set_view(FinderView::Gallery),
                            VK_ESCAPE => st.closed = true,
                            VK_UP if alt => {
                                if let Some(parent) = Path::new(&st.current)
                                    .parent()
                                    .map(|p| p.to_string_lossy().into_owned())
                                {
                                    if !parent.is_empty() {
                                        st.pending.push(FinderAction::Navigate(parent));
                                    }
                                }
                            }
                            VK_UP => {
                                let active = st.active_col;
                                let next = st.columns.get(active).and_then(|col| {
                                    if col.entries.is_empty() {
                                        None
                                    } else {
                                        Some(match col.selected {
                                            Some(i) => i.saturating_sub(1),
                                            None => col.entries.len() - 1,
                                        })
                                    }
                                });
                                if let Some(next) = next {
                                    st.column_select(active, next);
                                }
                            }
                            VK_DOWN => {
                                let active = st.active_col;
                                let next = st.columns.get(active).and_then(|col| {
                                    if col.entries.is_empty() {
                                        None
                                    } else {
                                        Some(match col.selected {
                                            Some(i) => (i + 1).min(col.entries.len() - 1),
                                            None => 0,
                                        })
                                    }
                                });
                                if let Some(next) = next {
                                    st.column_select(active, next);
                                }
                            }
                            VK_LEFT => st.active_col = st.active_col.saturating_sub(1),
                            VK_RIGHT => {
                                if st.active_col + 1 < col_count {
                                    st.active_col += 1;
                                }
                            }
                            VK_RETURN => st.open_active_column(),
                            VK_SPACE if !ctrl && !alt => {
                                if let Some(p) = st.active_column_entry().map(|e| e.path.clone()) {
                                    st.pending.push(FinderAction::QuickLook(p));
                                }
                            }
                            VK_DELETE => {
                                if let Some(p) = st.active_column_entry().map(|e| e.path.clone()) {
                                    st.pending.push(FinderAction::Recycle(vec![p]));
                                }
                            }
                            VK_BACK if alt => st.go_back(),
                            VK_BACK => {
                                if st.columns.len() > 1 {
                                    st.columns.pop();
                                    if let Some(last) = st.columns.last() {
                                        st.current = last.path.clone();
                                        st.dir_stamp = std::fs::metadata(&st.current)
                                            .and_then(|m| m.modified())
                                            .ok();
                                    }
                                    st.active_col =
                                        st.active_col.min(st.columns.len().saturating_sub(1));
                                } else {
                                    st.go_back();
                                }
                            }
                            VK_F2 => {
                                if let Some(e) = st.active_column_entry() {
                                    st.rename_buf = Some(e.name.clone());
                                }
                            }
                            VK_F5 => st.reload_async(true),
                            _ => {}
                        }
                    } else {
                        let cols = (((width as f32 - st.side_width - 24.0 * scale)
                            / (92.0 * scale))
                            .floor()
                            .max(1.0)) as usize;
                        let page_step = if st.view == FinderView::Icons {
                            cols * 2
                        } else {
                            10
                        };
                        match w {
                            0x31 if ctrl => st.set_view(FinderView::Icons),
                            0x32 if ctrl => st.set_view(FinderView::List),
                            0x33 if ctrl => st.set_view(FinderView::Columns),
                            0x34 if ctrl => st.set_view(FinderView::Gallery),
                            VK_ESCAPE => {
                                if st.searching {
                                    st.cancel_search();
                                } else if st.search_mode || !st.query.is_empty() {
                                    st.query.clear();
                                    st.search_mode = false;
                                    st.search_focus = false;
                                    st.tag_filter = None;
                                    st.reload_async(false);
                                } else if st.search_focus {
                                    st.search_focus = false;
                                } else {
                                    st.closed = true;
                                }
                            }
                            VK_SPACE if !st.search_focus && !ctrl && !alt => {
                                if let Some(p) = st.selected_entry().map(|e| e.path.clone()) {
                                    st.pending.push(FinderAction::QuickLook(p));
                                }
                            }
                            VK_BACK if alt => st.go_back(),
                            VK_BACK => {
                                if !st.query.is_empty() {
                                    st.query.pop();
                                    st.content_scroll = 0;
                                    if !st.search_mode {
                                        st.apply_filter();
                                    }
                                } else {
                                    st.go_back();
                                }
                            }
                            VK_RETURN => {
                                if st.search_focus {
                                    st.start_search();
                                    st.search_focus = false;
                                } else if let Some(p) = st.selected_entry().map(|e| e.path.clone())
                                {
                                    st.pending.push(FinderAction::Open(p));
                                }
                            }
                            VK_DELETE => {
                                let paths = st.selection_paths();
                                if !paths.is_empty() {
                                    st.pending.push(FinderAction::Recycle(paths));
                                }
                            }
                            VK_F2 => {
                                let single = st.multi.iter().filter(|m| **m).count() <= 1;
                                if single {
                                    if let Some(e) = st.selected_entry() {
                                        st.rename_buf = Some(e.name.clone());
                                    }
                                }
                            }
                            VK_F5 => st.reload_async(true),
                            VK_HOME => {
                                st.selected = 0;
                                st.search_focus = false;
                            }
                            VK_END => {
                                if !st.visible.is_empty() {
                                    st.selected = st.visible.len() - 1;
                                }
                                st.search_focus = false;
                            }
                            VK_PRIOR => {
                                st.selected = st.selected.saturating_sub(page_step);
                                st.search_focus = false;
                            }
                            VK_NEXT => {
                                if !st.visible.is_empty() {
                                    st.selected =
                                        (st.selected + page_step).min(st.visible.len() - 1);
                                }
                                st.search_focus = false;
                            }
                            VK_LEFT if alt => st.go_back(),
                            VK_RIGHT if alt => st.go_fwd(),
                            VK_UP if alt => {
                                if let Some(parent) = Path::new(&st.current)
                                    .parent()
                                    .map(|p| p.to_string_lossy().into_owned())
                                {
                                    if !parent.is_empty() {
                                        st.pending.push(FinderAction::Navigate(parent));
                                    }
                                }
                            }
                            VK_DOWN if st.search_focus => st.search_focus = false,
                            VK_DOWN => {
                                let step = if st.view == FinderView::Icons {
                                    cols
                                } else {
                                    1
                                };
                                if !st.visible.is_empty() {
                                    st.selected = (st.selected + step).min(st.visible.len() - 1);
                                }
                                st.search_focus = false;
                            }
                            VK_UP => {
                                let step = if st.view == FinderView::Icons {
                                    cols
                                } else {
                                    1
                                };
                                st.selected = st.selected.saturating_sub(step);
                                st.search_focus = false;
                            }
                            VK_RIGHT => {
                                if st.selected + 1 < st.visible.len() {
                                    st.selected += 1;
                                }
                                st.search_focus = false;
                            }
                            VK_LEFT => {
                                st.selected = st.selected.saturating_sub(1);
                                st.search_focus = false;
                            }
                            0x41 if ctrl => {
                                let vis = st.visible.clone();
                                for ei in vis {
                                    if ei < st.multi.len() {
                                        st.multi[ei] = true;
                                    }
                                }
                            }
                            0x43 if ctrl => {
                                let paths = st.selection_paths();
                                macdock_native::ole::clipboard_set_files(&paths, false);
                            }
                            0x58 if ctrl => {
                                let paths = st.selection_paths();
                                macdock_native::ole::clipboard_set_files(&paths, true);
                            }
                            0x56 if ctrl => st.pending.push(FinderAction::Paste),
                            0x46 if ctrl => st.search_focus = true,
                            0x4E if ctrl && shift => st.new_folder(),
                            _ => {}
                        }
                    }
                    st.ensure_visible(width, height, scale);
                    Some(0)
                }
                WM_CHAR => {
                    st.dirty = true;
                    let c = char::from_u32(w as u32).unwrap_or('\0');
                    if st.rename_buf.is_some() {
                        if !c.is_control() {
                            if let Some(b) = &mut st.rename_buf {
                                b.push(c);
                            }
                        }
                    } else if st.view != FinderView::Columns
                        && !c.is_control()
                        && (c != ' ' || st.search_focus)
                    {
                        st.query.push(c);
                        st.content_scroll = 0;
                        if !st.search_mode {
                            st.apply_filter();
                        }
                    }
                    Some(0)
                }
                WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
                    let delta = ((w >> 16) & 0xFFFF) as i16 as i32;
                    let spx = (l & 0xFFFF) as i16 as i32;
                    let spy = ((l >> 16) & 0xFFFF) as i16 as i32;
                    let mcx = (spx - x) as f32;
                    let mcy = (spy - y) as f32;
                    let top = content_top(st.filters_shown, scale);
                    let bottom = height as f32 - PATH_H * scale;
                    let horizontal = msg == WM_MOUSEHWHEEL || w & 0x0004 != 0;
                    if horizontal && matches!(st.view, FinderView::List | FinderView::Gallery) {
                        let content_w = st.content_width(width, scale);
                        let content_x = st.side_width + scale;
                        if mcx >= content_x
                            && mcx < content_x + content_w
                            && mcy >= top
                            && mcy < bottom
                        {
                            let columns = list_column_widths(content_w, scale);
                            let limit = list_scroll_limit(columns, content_w);
                            if limit > 0.0 {
                                let movement = if msg == WM_MOUSEHWHEEL { delta } else { -delta };
                                st.list_scroll_x = (st.list_scroll_x.min(limit)
                                    + movement as f32 * scale / 2.0)
                                    .clamp(0.0, limit);
                                st.dirty = true;
                                return Some(0);
                            }
                        }
                    }
                    if msg == WM_MOUSEHWHEEL {
                        return Some(0);
                    }
                    if delta != 0 && mcx >= 0.0 && mcx < st.side_width && mcy >= top && mcy < bottom
                    {
                        let rows = sidebar_visible_rows(height, scale, st.filters_shown);
                        let max_top = st.sidebar.len().saturating_sub(rows);
                        let cur = sidebar_top_clamped(
                            st.sidebar.len(),
                            st.sidebar_scroll,
                            height,
                            scale,
                            st.filters_shown,
                        );
                        let next = if delta > 0 {
                            cur.saturating_sub(3)
                        } else {
                            (cur + 3).min(max_top)
                        };
                        if next != cur {
                            st.sidebar_scroll = next;
                            st.dirty = true;
                        }
                    } else if delta != 0 && mcx >= st.side_width && mcy >= top && mcy < bottom {
                        let dir = if delta > 0 { -1 } else { 1 };
                        let col = if st.view == FinderView::Columns {
                            st.column_at(mcx, width, scale)
                        } else {
                            None
                        };
                        st.scroll_by(dir, width, height, scale, col);
                    }
                    Some(0)
                }
                _ => None,
            }
        }),
    ) else {
        return 1;
    };
    let Some(dc) = window.dc() else {
        window.destroy();
        return 1;
    };
    let Some(canvas) = Canvas::from_hdc(dc) else {
        window.destroy();
        return 1;
    };
    let mut bitmaps: HashMap<String, BitmapImage> = HashMap::new();
    let mut stats = cfg
        .diagnostico
        .then(Box::<macdock_render::FrameStats>::default);
    let started = stats.as_ref().map(|_| std::time::Instant::now());
    let _ = state.borrow_mut().update_gallery(width, scale);
    draw_finder(
        &canvas,
        &mut state.borrow_mut(),
        width,
        height,
        scale,
        &mut bitmaps,
    );
    state.borrow_mut().dirty = false;
    let animate = crate::panel_motion::allowed(&cfg);
    let mut motion = crate::panel_motion::PanelMotion::opening(animate, 8.0 * scale);
    let mut frame = motion.frame();
    let present = |frame: crate::panel_motion::Frame| {
        window.present(x, y + frame.dy, frame.alpha);
    };
    present(frame);
    window.show_no_activate();
    window.activate();
    macdock_native::window::accept_dropped_files(window.hwnd(), true);
    if let (Some(stats), Some(started)) = (&mut stats, started) {
        stats.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    loop {
        motion.advance(&cfg, &mut frame, present);
        let closed = state.borrow().closed;
        if closed {
            if !animate
                || !motion.close_or_reopen(
                    || crate::panel_motion::allowed(&cfg),
                    take_reopen,
                    present,
                )
            {
                break;
            }
            state.borrow_mut().closed = false;
            window.activate();
        } else if take_reopen() {
            window.activate();
        }
        {
            let mut st = state.borrow_mut();
            let was_searching = st.searching;
            if st.poll_search() && was_searching && !st.searching {
                st.ensure_visible(width, height, scale);
            }
        }
        state.borrow_mut().poll_load();
        state.borrow_mut().poll_columns();
        #[cfg(feature = "test-harness")]
        if scroll_test && !state.borrow().loading {
            return test_runtime_scroll(&state, window.hwnd(), x, y, width, height, scale);
        }
        if state.borrow_mut().poll_images() {
            let st = state.borrow();
            bitmaps.retain(|k, _| k == "gallery" || st.icons.contains_key(k));
        }
        // Menú de orden (SortMenu): se construye y ejecuta con la
        // guarda suelta, igual que el menú contextual.
        let pending_sort = state.borrow_mut().pending_sort.take();
        if let Some((sx, sy)) = pending_sort {
            let (items, acts) = {
                let st = state.borrow();
                build_sort_items(&st)
            };
            let light_m = state.borrow().light;
            if let Some(sel) = crate::context_menu::run_context_menu(sx, sy, &items, light_m) {
                if let Some(act) = acts.get(sel) {
                    let mut st = state.borrow_mut();
                    match act {
                        SortAct::Col(col, desc) => {
                            st.sort.set(*col, *desc);
                            st.reload_async(true);
                        }
                        SortAct::Dir(desc) => {
                            let col = st.sort.col;
                            st.sort.set(col, *desc);
                            st.reload_async(true);
                        }
                        SortAct::ToggleColumns => {
                            let v = if st.view == FinderView::Columns {
                                FinderView::List
                            } else {
                                FinderView::Columns
                            };
                            st.set_view(v);
                        }
                        SortAct::ToggleGallery => {
                            let v = if st.view == FinderView::Gallery {
                                FinderView::List
                            } else {
                                FinderView::Gallery
                            };
                            st.set_view(v);
                        }
                        SortAct::ToggleFilters => {
                            st.toggle_filters();
                        }
                    }
                    st.dirty = true;
                }
            }
            continue;
        }
        // Menú de los chips de filtro (tipo, fecha, alcance).
        let pending_filter = state.borrow_mut().pending_filter.take();
        if let Some((which, sx, sy)) = pending_filter {
            let items = {
                let st = state.borrow();
                let labels: &[&str] = match which {
                    0 => &TYPE_LABELS,
                    1 => &DATE_LABELS,
                    _ => &SCOPE_LABELS,
                };
                let cur = match which {
                    0 => st.type_index,
                    1 => st.date_index,
                    _ => st.scope_index,
                };
                labels
                    .iter()
                    .enumerate()
                    .map(|(i, l)| crate::context_menu::CtxItem::check(l, i as i32 == cur))
                    .collect::<Vec<_>>()
            };
            let light_m = state.borrow().light;
            if let Some(sel) = crate::context_menu::run_context_menu(sx, sy, &items, light_m) {
                let mut st = state.borrow_mut();
                match which {
                    0 => st.type_index = sel as i32,
                    1 => st.date_index = sel as i32,
                    _ => st.scope_index = sel as i32,
                }
                st.apply_filters();
            }
            continue;
        }
        // Menú de la barra lateral (SideMenu).
        let pending_side = state.borrow_mut().pending_side.take();
        if let Some((idx, sx, sy)) = pending_side {
            let (items, acts) = {
                let st = state.borrow();
                build_side_items(&st, idx)
            };
            if !items.is_empty() {
                let light_m = state.borrow().light;
                if let Some(sel) = crate::context_menu::run_context_menu(sx, sy, &items, light_m) {
                    if let Some(act) = acts.get(sel) {
                        match act {
                            SideAct::OpenExplorer(p) => {
                                macdock_native::shell_execute_open_args(
                                    Path::new("explorer.exe"),
                                    &format!("\"{p}\""),
                                );
                            }
                            SideAct::AddFavorite(p) => {
                                let mut st = state.borrow_mut();
                                add_favorite(data_dir, &mut st, p);
                            }
                            SideAct::RemoveFavorite(i) => {
                                let mut st = state.borrow_mut();
                                remove_favorite(data_dir, &mut st, *i);
                            }
                            SideAct::MoveFavorite(from, to) => {
                                let mut st = state.borrow_mut();
                                move_favorite(data_dir, &mut st, *from, *to);
                            }
                        }
                    }
                }
            }
            continue;
        }
        // Menú contextual (ShowContext): se construye y ejecuta
        // aquí, con la guarda suelta.
        let pending_ctx = state.borrow_mut().pending_ctx.take();
        if let Some((hit_target, sx, sy)) = pending_ctx {
            let mut entry_opt: Option<EntryInfo> = None;
            let mut sel: Vec<String> = Vec::new();
            match hit_target {
                Some(CtxTarget::List(vi)) => {
                    let mut st = state.borrow_mut();
                    if let Some(&ei) = st.visible.get(vi) {
                        let in_sel =
                            st.selected == vi || st.multi.get(ei).copied().unwrap_or(false);
                        if !in_sel {
                            st.multi.iter_mut().for_each(|m| *m = false);
                            if ei < st.multi.len() {
                                st.multi[ei] = true;
                            }
                            st.selected = vi;
                        }
                        entry_opt = Some(st.entries[ei].clone());
                    }
                    sel = st.selection_paths();
                }
                Some(CtxTarget::Column(ci, vi)) => {
                    let st = state.borrow();
                    if let Some(e) = st.columns.get(ci).and_then(|c| c.entries.get(vi)) {
                        entry_opt = Some(e.clone());
                        sel = vec![e.path.clone()];
                    }
                }
                None => {}
            }
            if matches!(hit_target, Some(CtxTarget::Column(_, _))) && entry_opt.is_none() {
                continue;
            }
            let has_clip = macdock_native::ole::clipboard_get_files().is_some();
            let (items, acts) = {
                let st = state.borrow();
                build_ctx_items(&st, entry_opt.as_ref(), &sel, has_clip)
            };
            let light_m = state.borrow().light;
            if let Some(sel) = crate::context_menu::run_context_menu(sx, sy, &items, light_m) {
                if let Some(act) = acts.get(sel) {
                    match act {
                        CtxAct::None => {}
                        CtxAct::Do(fa) => {
                            let mapped = match fa {
                                FinderAction::Open(p) => Some(FinderAction::Open(p.clone())),
                                FinderAction::QuickLook(p) => {
                                    Some(FinderAction::QuickLook(p.clone()))
                                }
                                FinderAction::Recycle(ps) => {
                                    Some(FinderAction::Recycle(ps.clone()))
                                }
                                FinderAction::Paste => Some(FinderAction::Paste),
                                _ => None,
                            };
                            if let Some(m) = mapped {
                                state.borrow_mut().pending.push(m);
                            }
                        }
                        CtxAct::OpenWith(p) => macdock_native::fileops::open_with_dialog(p),
                        CtxAct::PropertiesPath(p) => {
                            macdock_native::fileops::show_properties(p);
                        }
                        CtxAct::ShowInExplorer(p) => {
                            macdock_native::fileops::show_in_explorer(p);
                        }
                        CtxAct::CopyText(txt) => {
                            macdock_native::ole::clipboard_set_text(txt);
                        }
                        CtxAct::CopyFiles(paths, cut) => {
                            macdock_native::ole::clipboard_set_files(paths, *cut);
                        }
                        CtxAct::Rename(name) => {
                            let mut st = state.borrow_mut();
                            st.rename_buf = Some(name.clone());
                            st.dirty = true;
                        }
                        CtxAct::NewFolder => state.borrow_mut().new_folder(),
                        CtxAct::AddFavorite(path) => {
                            let mut st = state.borrow_mut();
                            add_favorite(data_dir, &mut st, path);
                        }
                        CtxAct::SortCol(col, desc) => {
                            let mut st = state.borrow_mut();
                            st.sort.set(*col, *desc);
                            st.reload_async(true);
                        }
                        CtxAct::SortDir(desc) => {
                            let mut st = state.borrow_mut();
                            let c = st.sort.col;
                            st.sort.set(c, *desc);
                            st.reload_async(true);
                        }
                        CtxAct::ToggleTag(paths, i) => {
                            state.borrow_mut().toggle_tag(data_dir, paths, *i);
                        }
                        CtxAct::TagFilter(f) => {
                            let mut st = state.borrow_mut();
                            match f {
                                Some(i) => st.show_tag(*i),
                                None => {
                                    st.tag_filter = None;
                                    st.search_mode = false;
                                    st.reload_async(true);
                                }
                            }
                        }
                        CtxAct::SetView(v) => state.borrow_mut().set_view(*v),
                        CtxAct::Reload => state.borrow_mut().reload_async(true),
                        CtxAct::OpenExplorerDir(p) => {
                            macdock_native::shell_execute_open_args(
                                Path::new("explorer.exe"),
                                &format!("\"{p}\""),
                            );
                        }
                        CtxAct::OpenCmd(p) => {
                            let cmd = std::env::var("SystemRoot")
                                .unwrap_or_else(|_| "C:\\Windows".into())
                                + r"\System32\cmd.exe";
                            let _ = std::process::Command::new(cmd)
                                .arg("/d")
                                .current_dir(p)
                                .spawn();
                        }
                    }
                }
            }
            continue;
        }
        // Acciones externas fuera del handler (OLE/operaciones de
        // archivo bombean mensajes reentrantes: sin guarda prestada).
        let actions: Vec<FinderAction> = {
            let mut st = state.borrow_mut();
            std::mem::take(&mut st.pending)
        };
        for action in actions {
            match action {
                FinderAction::Open(p) => {
                    if Path::new(&p).is_dir() {
                        if state.borrow().view != FinderView::Columns {
                            state.borrow_mut().navigate(&p);
                        }
                    } else {
                        macdock_native::shell_execute_open(Path::new(&p));
                    }
                }
                FinderAction::Navigate(p) => state.borrow_mut().navigate(&p),
                FinderAction::RecycleBin => {
                    macdock_native::shell_execute_open(Path::new("shell:RecycleBinFolder"));
                }
                FinderAction::DragOut(paths) => {
                    macdock_native::ole::do_drag_drop_files(&paths);
                }
                FinderAction::Recycle(paths) => {
                    let outcome = macdock_native::fileops::file_operation_outcome(
                        window.hwnd(),
                        FO_DELETE,
                        &paths,
                        None,
                        FOF_ALLOWUNDO | FOF_NOCONFIRMATION,
                    );
                    state.borrow_mut().reload_async(true);
                    show_file_outcome("enviar los elementos a la Papelera", outcome);
                }
                FinderAction::Paste => {
                    if let Some((files, cut)) = macdock_native::ole::clipboard_get_files() {
                        let current = state.borrow().current.clone();
                        let mut flags = FOF_ALLOWUNDO | FOF_NOCONFIRMMKDIR;
                        if !cut
                            && files.iter().any(|f| {
                                Path::new(f)
                                    .parent()
                                    .map(|p| p.to_string_lossy().eq_ignore_ascii_case(&current))
                                    .unwrap_or(false)
                            })
                        {
                            flags |= FOF_RENAMEONCOLLISION;
                        }
                        let outcome = macdock_native::fileops::file_operation_outcome(
                            window.hwnd(),
                            if cut { FO_MOVE } else { FO_COPY },
                            &files,
                            Some(&current),
                            flags,
                        );
                        if outcome == macdock_native::fileops::FileOutcome::Complete && cut {
                            macdock_native::ole::clipboard_set_files(&[], true);
                        }
                        state.borrow_mut().reload_async(true);
                        show_file_outcome(
                            if cut {
                                "mover los elementos"
                            } else {
                                "copiar los elementos"
                            },
                            outcome,
                        );
                    }
                }
                FinderAction::QuickLook(p) => {
                    let light = state.borrow().light;
                    run_quicklook(&p, light);
                }
                FinderAction::Drop(files, target, ctrl, shift) => {
                    let Some((copy, files)) =
                        macdock_finder::ops::plan_drop(&files, &target, ctrl, shift)
                    else {
                        continue;
                    };
                    let at_current = state.borrow().current.eq_ignore_ascii_case(&target);
                    let outcome = macdock_native::fileops::file_operation_outcome(
                        window.hwnd(),
                        if copy { FO_COPY } else { FO_MOVE },
                        &files,
                        Some(&target),
                        FOF_ALLOWUNDO | FOF_NOCONFIRMMKDIR,
                    );
                    if at_current {
                        state.borrow_mut().reload_async(true);
                    }
                    show_file_outcome(
                        if copy {
                            "copiar los elementos"
                        } else {
                            "mover los elementos"
                        },
                        outcome,
                    );
                }
            }
        }
        {
            // Watcher simplificado: si la carpeta cambió por fuera
            // (mtime), recargar conservando la selección por índice.
            let stamp = std::fs::metadata(state.borrow().current.clone())
                .and_then(|m| m.modified())
                .ok();
            let stale = {
                let st = state.borrow();
                !st.search_mode && st.rename_buf.is_none() && stamp != st.dir_stamp
            };
            if stale {
                state.borrow_mut().reload_async(true);
            }
        }
        {
            {
                let mut st = state.borrow_mut();
                if st.update_gallery(width, scale)
                    || st.view != FinderView::Gallery
                    || st.gallery_loaded.is_none()
                {
                    bitmaps.remove("gallery");
                }
                if st.icons_deferred && images::ImagePermit::available() {
                    st.icons_deferred = false;
                    st.dirty = true;
                }
            }
            let st = state.borrow();
            if st.closed {
                continue;
            }
            if st.dirty {
                drop(st);
                let started = stats.as_ref().map(|_| std::time::Instant::now());
                draw_finder(
                    &canvas,
                    &mut state.borrow_mut(),
                    width,
                    height,
                    scale,
                    &mut bitmaps,
                );
                present(frame);
                if let (Some(stats), Some(started)) = (&mut stats, started) {
                    stats.push(started.elapsed().as_secs_f64() * 1000.0);
                }
                state.borrow_mut().dirty = false;
                continue;
            }
        }
        let busy = {
            let st = state.borrow();
            st.searching
                || st.loading
                || st.columns.iter().any(|column| column.pending.is_some())
                || !st.icon_pending.is_empty()
                || st.gallery_thumb.is_none() && st.gallery_loaded.is_some()
        };
        let timeout = motion.wake().unwrap_or(if busy { 40 } else { 250 });
        if !crate::modal_loop::pump(timeout) {
            if take_reopen() {
                window.activate();
                continue;
            }
            break;
        }
    }
    if let Some(stats) = stats {
        let summary = stats.summary_line(
            f64::from(scale),
            macdock_native::dpi_for_window(window.hwnd()),
        );
        crate::log_error(data_dir, &format!("Finder fotogramas {summary}"));
    }
    state.borrow().gallery_cancel.store(true, Ordering::Relaxed);
    window.destroy();
    0
}

#[cfg(feature = "test-harness")]
fn test_runtime_scroll(
    state: &RefCell<FinderState>,
    hwnd: macdock_native::Hwnd,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    scale: f32,
) -> i32 {
    let point = |x, y| isize::from(x as i16) & 0xffff | ((isize::from(y as i16) & 0xffff) << 16);
    let post = |msg, w, l| macdock_native::post_message(hwnd, msg, w, l);
    if state.borrow().view != FinderView::List || state.borrow().visible.len() < 2048 {
        return 1;
    }
    let top = content_top(false, scale).ceil() as i32;
    post(
        WM_MOUSEWHEEL,
        usize::from((-120i16) as u16) << 16,
        point(x + width / 2, y + top + 1),
    );
    pump_for(30, &mut || {});
    let wheel = state.borrow().content_scroll;
    let selection = state.borrow().selected;
    post(WM_KEYDOWN, VK_NEXT, 0);
    pump_for(30, &mut || {});
    let (key, track_y, track_h, thumb_mid, max) = {
        let st = state.borrow();
        let (track_y, track_h, total, rows) =
            content_scroll_geometry(&st, height, scale, width as f32 - st.side_width);
        let Some((ty, th)) = scroll_thumb(
            track_y,
            track_h,
            total,
            rows,
            st.content_scroll,
            24.0 * scale,
        ) else {
            return 1;
        };
        (st.selected, track_y, track_h, ty + th / 2.0, total - rows)
    };
    let sx = width - (4.0 * scale).round() as i32;
    let end = point(sx, (track_y + track_h).ceil() as i32);
    post(WM_LBUTTONDOWN, 1, point(sx, thumb_mid.round() as i32));
    post(WM_MOUSEMOVE, 1, end);
    post(WM_LBUTTONUP, 0, end);
    pump_for(30, &mut || {});
    let dragged = state.borrow().content_scroll;
    state.borrow_mut().side_width = width as f32 - 121.0 * scale;
    let narrow_point = point(x + width - (60.0 * scale) as i32, y + top + 1);
    post(WM_MOUSEHWHEEL, 120 << 16, narrow_point);
    pump_for(30, &mut || {});
    let horizontal = state.borrow().list_scroll_x;
    post(
        WM_MOUSEHWHEEL,
        usize::from((-120i16) as u16) << 16,
        narrow_point,
    );
    pump_for(30, &mut || {});
    let horizontal_reset = state.borrow().list_scroll_x;
    crate::out(&format!(
        "FINDER_SCROLL rueda={wheel} teclado={selection}->{key} barra={dragged}/{max} \
         horizontal={horizontal}->{horizontal_reset}"
    ));
    i32::from(
        wheel == 0
            || key <= selection
            || dragged != max
            || horizontal <= 0.0
            || horizontal_reset != 0.0,
    )
}

fn save_named(window: &LayeredWindow, dir: &Path, name: &str) -> String {
    let path = dir.join(name);
    let _ = crate::save_capture(window.hwnd(), &path);
    path.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    #[test]
    fn damaged_finder_metadata_preserves_unreadable_files() {
        let dir =
            std::env::temp_dir().join(format!("macdock-finder-damaged-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let data = dir.to_str().unwrap();
        let favorites = dir.join("favoritos.txt");
        let tags = dir.join("tags.txt");
        std::fs::write(&favorites, b"C:\\\xff").unwrap();
        std::fs::write(&tags, b"1\tC:\\\xff").unwrap();
        assert_eq!(super::sidebar_favorites(data, |_| None).len(), 1);
        assert!(super::read_tags(data).is_empty());
        assert_eq!(std::fs::read(&favorites).unwrap(), b"C:\\\xff");
        assert_eq!(std::fs::read(&tags).unwrap(), b"1\tC:\\\xff");
        let file = dir.join("archivo á.txt");
        std::fs::write(&file, b"prueba").unwrap();
        let mixed = format!(
            "bad\t{}\n1\t{}\n2\t{}\n",
            file.display(),
            file.display(),
            file.display()
        );
        std::fs::write(&tags, &mixed).unwrap();
        assert_eq!(
            super::read_tags(data).get(&file.to_str().unwrap().to_lowercase()),
            Some(&3)
        );
        assert_eq!(std::fs::read_to_string(&tags).unwrap(), mixed);
    }

    #[test]
    fn sidebar_uses_redirected_and_missing_known_folders_without_rewriting_favorites() {
        use macdock_native::KnownFolder::*;
        let root =
            std::env::temp_dir().join(format!("finder-known-folders-{}", std::process::id()));
        let profile = root.join("profile");
        let redirected = root.join("redirected");
        let data = root.join("data");
        std::fs::create_dir_all(&data).unwrap();
        let resolve = |folder: macdock_native::KnownFolder| {
            Some(if folder == Profile {
                profile.clone()
            } else {
                folder.under_profile(redirected.clone())
            })
        };
        for folder in [Profile, Desktop, Downloads, Documents, Videos, Music] {
            std::fs::create_dir_all(resolve(folder).unwrap()).unwrap();
        }
        let defaults = super::sidebar_favorites(data.to_str().unwrap(), resolve);
        for (item, folder) in defaults.iter().skip(1).zip([
            Profile, Desktop, Downloads, Documents, Pictures, Videos, Music,
        ]) {
            assert_eq!(std::path::Path::new(&item.path), resolve(folder).unwrap());
            assert_eq!(item.missing, folder == Pictures);
        }
        assert_eq!(defaults.len(), 8);
        let saved = data.join("favoritos.txt");
        let content = format!(
            "{}\n{}\n",
            profile.join("Documents").display(),
            profile.join("Desktop").display()
        );
        std::fs::write(&saved, &content).unwrap();
        let favorites = super::sidebar_favorites(data.to_str().unwrap(), resolve);
        assert_eq!(favorites.len(), 3);
        assert_eq!(favorites[1].title, "Documentos");
        assert_eq!(
            std::path::Path::new(&favorites[1].path),
            redirected.join("Documents")
        );
        assert_eq!(favorites[2].title, "Escritorio");
        assert_eq!(std::fs::read_to_string(saved).unwrap(), content);
        std::fs::remove_dir_all(root).unwrap();
    }

    use super::{
        add_favorite_list, can_add_favorite_in, civil_days, column_layout, content_top,
        crumb_label, date_from_now, finder_window_metrics, gallery_width, load_entries,
        local_epoch_ms, move_favorite_list, path_parts, remove_favorite_list, sidebar_top_clamped,
        sidebar_visible_rows, view_from_default, FinderView, QuickLookText, FILTER_H, LIST_COL_W,
        PATH_H, SIDE_W, TOP_H,
    };
    use macdock_finder::model::{SideItem, FAVORITE_LIMIT};

    #[test]
    fn finder_column_worker_lists_large_folder_and_honors_cancellation() {
        use super::{enumerate_batches, ListMsg, LOAD_BATCH, PENDING_LIST_BATCHES};
        use std::time::Duration;

        let root = std::env::temp_dir().join(format!("macdock-column-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        for i in 0..2048 {
            std::fs::write(root.join(format!("{i}.txt")), b"").unwrap();
        }
        let path = root.to_string_lossy().into_owned();
        let (tx, rx) = std::sync::mpsc::sync_channel(PENDING_LIST_BATCHES);
        crate::ui_worker::submit(move || enumerate_batches(1, path, false, || false, tx));
        let mut total = 0;
        loop {
            match rx.recv_timeout(Duration::from_secs(10)).unwrap() {
                ListMsg::Batch { gen: 1, entries } => {
                    assert!(entries.len() <= LOAD_BATCH);
                    total += entries.len();
                }
                ListMsg::Done {
                    gen: 1,
                    issue: None,
                } => break,
                _ => panic!("Listado de columna inesperado"),
            }
        }
        let checks = std::cell::Cell::new(0);
        let (tx, rx) = std::sync::mpsc::sync_channel(PENDING_LIST_BATCHES);
        enumerate_batches(
            2,
            root.to_string_lossy().into_owned(),
            false,
            || {
                checks.set(checks.get() + 1);
                checks.get() > 16
            },
            tx,
        );
        std::fs::remove_dir_all(root).unwrap();
        assert_eq!(total, 2048);
        assert!(matches!(
            rx.try_recv(),
            Err(std::sync::mpsc::TryRecvError::Disconnected)
        ));
    }

    #[test]
    fn finder_icon_hit_does_not_wrap_the_right_gutter() {
        for s in [1.0, 1.25, 1.5] {
            let at = |x, y| super::icon_item_at(x * s, y * s, 4, 2, s);
            assert_eq!(at(11.0, 0.0), None);
            assert_eq!(at(13.0, 1.0), Some(8));
            assert_eq!(at(379.0, 111.0), Some(11));
            assert_eq!(at(381.0, 1.0), None);
            assert_eq!(at(13.0, 113.0), Some(12));
        }
    }

    #[test]
    fn finder_toolbar_keeps_four_distinct_view_targets() {
        for scale in [1.0, 1.25, 1.5] {
            for width in [620.0, 1060.0] {
                let side = SIDE_W * scale;
                let (sort, views, search) =
                    super::top_controls((width * scale) as i32, side, scale);
                assert!(sort.0 >= side + 72.0 * scale);
                assert!(sort.0 + sort.2 <= views[0].0);
                for pair in views.windows(2) {
                    assert!(pair[0].0 + pair[0].2 <= pair[1].0);
                }
                assert!(views[3].0 + views[3].2 <= search.0);
            }
        }
    }

    #[test]
    fn narrow_list_preserves_minimums_and_scrolls_later_columns_into_view() {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            for available in [90.0, 225.0, 450.0] {
                let widths = super::list_column_widths(available * scale, scale);
                assert!(widths[0] >= 136.0 * scale);
                assert!(widths[1] >= 82.0 * scale);
                assert!(widths[0] > widths[1] && widths[1] > widths[2]);
                let limit = super::list_scroll_limit(widths, available * scale);
                if available < 372.0 {
                    assert!((limit - (372.0 - available) * scale).abs() < 0.01);
                    assert_eq!(
                        super::list_header_at(widths, limit + (available - 50.0) * scale),
                        Some(3)
                    );
                    assert_eq!(
                        super::list_header_at(widths, limit + (available - 10.0) * scale),
                        None
                    );
                } else {
                    assert_eq!(limit, 0.0);
                }
            }
            assert_eq!(
                super::list_column_widths(900.0 * scale, scale),
                LIST_COL_W.map(|width| width * scale)
            );
        }
    }

    #[test]
    fn gallery_paths_that_only_differ_in_case_can_be_distinct_files() {
        let selected = r"C:\prueba\Foto.png";
        assert!(super::same_gallery_path(selected, selected));
        assert!(!super::same_gallery_path(selected, r"C:\prueba\foto.png"));
    }

    #[test]
    fn unavailable_finder_bitmap_leaves_no_cache_entry() {
        let mut bitmaps = std::collections::HashMap::new();
        assert!(super::finder_bitmap(&mut bitmaps, "gallery", || None).is_none());
        assert!(bitmaps.is_empty());
    }

    #[test]
    fn tag_drive_root_only_accepts_absolute_drive_paths() {
        assert_eq!(super::tag_drive_root(r"C:\álbum\imagen.png"), Some(r"C:\"));
        assert_eq!(super::tag_drive_root("d:/álbum/imagen.png"), Some("d:/"));
        assert_eq!(super::tag_drive_root("C:álbum.png"), None);
        assert_eq!(super::tag_drive_root(r"\\equipo\archivo.png"), None);
    }

    #[test]
    fn finder_window_metrics_and_crumbs() {
        assert_eq!(finder_window_metrics(1920, 1080, 1.0), (1060, 660));
        assert_eq!(finder_window_metrics(900, 600, 1.0), (820, 520));
        assert_eq!(finder_window_metrics(100, 80, 1.0), (20, 1));
        assert_eq!(finder_window_metrics(1920, 1080, 1.25), (1325, 825));
        assert_eq!((TOP_H, SIDE_W, PATH_H), (50.0, 196.0, 28.0));
        assert_eq!(LIST_COL_W.iter().sum::<f32>(), 862.0);
        assert_eq!(
            path_parts(r"C:\Users\x"),
            vec![r"C:\", r"C:\Users", r"C:\Users\x"]
        );
        assert_eq!(path_parts(r"C:\"), vec![r"C:\"]);
        assert_eq!(crumb_label(r"C:\"), "C:");
        assert_eq!(crumb_label(r"C:\Users\x"), "x");
        assert_eq!(content_top(false, 1.0), 50.0);
        assert_eq!(content_top(true, 1.0), 86.0);
        assert_eq!((FILTER_H, content_top(true, 1.5)), (36.0, 129.0));
        assert_eq!(civil_days(1970, 1, 1), 0);
        assert_eq!(civil_days(2026, 1, 1), 20454);
        assert_eq!(local_epoch_ms(1970, 1, 1, 0, 0, 0), 0);
        assert_eq!(date_from_now(0), None);
        assert_eq!(sidebar_visible_rows(660, 1.0, false), 18);
        assert_eq!(sidebar_visible_rows(660, 1.0, true), 17);
        assert_eq!(sidebar_top_clamped(40, 99, 660, 1.0, false), 22);
        assert_eq!(sidebar_top_clamped(4, 99, 660, 1.0, false), 0);
    }

    #[test]
    fn favorites_sidebar_menu_and_reorder() {
        let mk = |title: &str, path: &str, favorite: bool| SideItem {
            title: title.into(),
            path: path.into(),
            glyph: String::new(),
            favorite,
            missing: false,
        };
        let dir = std::env::temp_dir().join(format!("macdock-fav-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let data_dir = dir.to_string_lossy().into_owned();
        let mut list = vec![
            mk("Favoritos", "", false),
            mk("a", r"C:\a", true),
            mk("b", r"C:\b", true),
            mk("Ubicaciones", "", false),
        ];
        assert!(!can_add_favorite_in(&list, r"C:\a"));
        assert!(!can_add_favorite_in(&list, r"c:\A"));
        assert!(!can_add_favorite_in(&list, "relativa\\x"));
        assert!(add_favorite_list(&mut list, "C:/c", &data_dir));
        assert_eq!(list.len(), 5);
        assert_eq!(list[3].title, "c");
        assert_eq!(list[3].path, r"C:\c");
        assert!(list[3].favorite);
        assert_eq!(
            std::fs::read_to_string(dir.join("favoritos.txt")).unwrap(),
            "C:\\a\r\nC:\\b\r\nC:\\c\r\n"
        );
        assert!(!add_favorite_list(&mut list, r"C:\c", &data_dir));
        assert!(!can_add_favorite_in(&list, r"C:\c"));
        assert!(move_favorite_list(&mut list, 1, 3, &data_dir));
        let favs: Vec<&str> = list
            .iter()
            .filter(|i| i.favorite)
            .map(|i| i.path.as_str())
            .collect();
        assert_eq!(favs, vec![r"C:\b", r"C:\c", r"C:\a"]);
        assert_eq!(
            std::fs::read_to_string(dir.join("favoritos.txt")).unwrap(),
            "C:\\b\r\nC:\\c\r\nC:\\a\r\n"
        );
        assert!(!move_favorite_list(&mut list, 1, 4, &data_dir));
        assert!(!move_favorite_list(&mut list, 1, 1, &data_dir));
        assert!(!move_favorite_list(&mut list, 0, 1, &data_dir));
        assert!(remove_favorite_list(&mut list, 2, &data_dir));
        let favs: Vec<&str> = list
            .iter()
            .filter(|i| i.favorite)
            .map(|i| i.path.as_str())
            .collect();
        assert_eq!(favs, vec![r"C:\b", r"C:\a"]);
        assert!(!remove_favorite_list(&mut list, 0, &data_dir));
        let mut full = vec![mk("Favoritos", "", false)];
        for i in 0..FAVORITE_LIMIT {
            full.push(mk(&format!("f{i}"), &format!("C:\\f{i}"), true));
        }
        full.push(mk("Ubicaciones", "", false));
        assert!(!can_add_favorite_in(&full, r"C:\otra"));
        assert!(!add_favorite_list(&mut full, r"C:\otra", &data_dir));
        assert!(remove_favorite_list(&mut full, 1, &data_dir));
        assert!(can_add_favorite_in(&full, r"C:\otra"));
        assert!(add_favorite_list(&mut full, r"C:\otra", &data_dir));
        assert!(std::fs::read_dir(&dir).unwrap().all(|e| !e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .ends_with(".tmp")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn search_worker_filters_type_and_scope() {
        use super::{walk_search, SearchMsg};
        let root = std::env::temp_dir().join(format!("macdock-search-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let sub = root.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(root.join("a.txt"), "a").unwrap();
        std::fs::write(root.join("b.png"), "b").unwrap();
        std::fs::write(sub.join("c.txt"), "c").unwrap();
        let run = |ty: i32, scoped: bool| -> Vec<String> {
            let (tx, rx) = std::sync::mpsc::sync_channel(super::PENDING_LIST_BATCHES);
            let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            walk_search(
                root.to_string_lossy().into_owned(),
                String::new(),
                ty,
                None,
                scoped,
                false,
                cancel,
                tx,
            );
            let mut names = Vec::new();
            while let Ok(msg) = rx.recv_timeout(std::time::Duration::from_secs(5)) {
                match msg {
                    SearchMsg::Rows(rows) => {
                        names.extend(rows.into_iter().map(|e| e.name));
                    }
                    SearchMsg::Progress => {}
                    SearchMsg::Done { .. } => break,
                }
            }
            names.sort();
            names
        };
        assert_eq!(run(2, false), vec!["b.png"]);
        assert_eq!(run(3, false), vec!["a.txt", "c.txt"]);
        assert_eq!(run(3, true), vec!["a.txt"]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    #[ignore = "prueba explícita de Finder con 20 000 archivos"]
    fn search_streams_twenty_thousand_entries() {
        use super::{walk_search, SearchMsg};
        use std::time::{Duration, Instant};

        let root =
            std::env::temp_dir().join(format!("macdock-search-20000-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let result = (|| {
            let sub = root.join("sub");
            std::fs::create_dir(&sub)?;
            for index in 0..20_000 {
                let parent = if index % 2 == 0 { &root } else { &sub };
                std::fs::write(parent.join(format!("{index:05}.txt")), b"")?;
            }
            let (tx, rx) = std::sync::mpsc::sync_channel(super::PENDING_LIST_BATCHES);
            let search_root = root.to_string_lossy().into_owned();
            let started = Instant::now();
            let worker = std::thread::spawn(move || {
                walk_search(
                    search_root,
                    ".txt".into(),
                    0,
                    None,
                    false,
                    false,
                    Default::default(),
                    tx,
                );
            });
            let mut total = 0;
            let mut first = None;
            let mut complete = false;
            let mut bounded = true;
            while let Ok(message) = rx.recv_timeout(Duration::from_secs(15)) {
                match message {
                    SearchMsg::Rows(rows) => {
                        first.get_or_insert_with(|| started.elapsed());
                        bounded &= !rows.is_empty() && rows.len() <= 64;
                        total += rows.len();
                    }
                    SearchMsg::Progress => {}
                    SearchMsg::Done { issue, empty } => {
                        complete = issue.is_none() && !empty;
                        break;
                    }
                }
            }
            drop(rx);
            worker
                .join()
                .map_err(|_| std::io::Error::other("hilo de búsqueda"))?;
            println!(
                "FINDER_BUSQUEDA filas={total} primer_lote_ms={} total_ms={}",
                first.unwrap_or_default().as_millis(),
                started.elapsed().as_millis()
            );
            Ok::<_, std::io::Error>((complete && bounded, total))
        })();
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(result.unwrap(), (true, 20_000));
    }

    #[test]
    fn search_distinguishes_missing_empty_and_cancelled() {
        use super::{walk_search, SearchMsg};
        let root =
            std::env::temp_dir().join(format!("macdock-busqueda-estado-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let run = |path: &std::path::Path, cancelled| {
            let (tx, rx) = std::sync::mpsc::sync_channel(4);
            walk_search(
                path.to_string_lossy().into_owned(),
                "sin coincidencia".into(),
                0,
                None,
                false,
                false,
                std::sync::Arc::new(std::sync::atomic::AtomicBool::new(cancelled)),
                tx,
            );
            rx.try_recv().ok()
        };
        assert!(matches!(
            run(&root, false),
            Some(SearchMsg::Done {
                issue: None,
                empty: true
            })
        ));
        let missing = run(&root.join("no existe"), false);
        assert!(
            matches!(missing, Some(SearchMsg::Done { issue: Some(ref text), empty: false }) if text.contains("Ruta no encontrada"))
        );
        std::fs::write(root.join("áé.txt"), b"").unwrap();
        assert!(matches!(
            run(&root, false),
            Some(SearchMsg::Done {
                issue: None,
                empty: false
            })
        ));
        assert!(run(&root, true).is_none());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rename_cannot_replace_existing_destination() {
        let root = std::env::temp_dir().join(format!("macdock-rename-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let from = root.join("origen.txt");
        let occupied = root.join("ocupado.txt");
        let free = root.join("éxito.txt");
        std::fs::write(&from, b"origen").unwrap();
        std::fs::write(&occupied, b"destino").unwrap();
        assert!(macdock_native::rename_without_replacing(&from, &occupied).is_err());
        assert_eq!(std::fs::read(&from).unwrap(), b"origen");
        assert_eq!(std::fs::read(&occupied).unwrap(), b"destino");
        macdock_native::rename_without_replacing(&from, &free).unwrap();
        assert!(!from.exists());
        assert_eq!(std::fs::read(&free).unwrap(), b"origen");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rename_in_deep_unicode_folder_respects_a_locked_source() {
        use std::os::windows::fs::OpenOptionsExt;

        let root = std::env::temp_dir().join(format!("macdock-ruta-larga-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let result = (|| {
            let mut nested = root.clone();
            for _ in 0..40 {
                nested.push("nivel");
            }
            std::fs::create_dir_all(&nested)?;
            let source = nested.join("📁 e\u{0301} عربي.txt");
            let target = nested.join("Álbum final.txt");
            std::fs::write(&source, b"fixture")?;
            let lock = std::fs::OpenOptions::new()
                .read(true)
                .share_mode(0)
                .open(&source)?;
            let refusal = macdock_native::rename_without_replacing(&source, &target).is_err()
                && !target.exists();
            drop(lock);
            macdock_native::rename_without_replacing(&source, &target)?;
            Ok::<_, std::io::Error>((
                source.to_string_lossy().encode_utf16().count(),
                refusal,
                !source.exists() && std::fs::read(&target)? == b"fixture",
            ))
        })();
        std::fs::remove_dir_all(root).unwrap();
        let (path_len, refused, intact) = result.unwrap();
        assert!(path_len > 260 && refused && intact);
        println!("Finder: 40 niveles, ruta de {path_len} unidades UTF-16");
    }

    #[test]
    fn quicklook_reads_a_bounded_utf8_prefix() {
        use super::{read_quicklook_text, QUICKLOOK_TEXT_BYTES};

        let root =
            std::env::temp_dir().join(format!("macdock-vista-grande-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let path = root.join("vista.txt");
        let mut bytes = vec![b'a'; QUICKLOOK_TEXT_BYTES - 1];
        bytes.extend_from_slice("á\n".as_bytes());
        bytes.resize(1024 * 1024, b'a');
        std::fs::write(&path, &bytes).unwrap();
        let before = std::fs::read_to_string(&path).unwrap().len();
        let preview = read_quicklook_text(&path);
        std::fs::write(&path, [0xC3]).unwrap();
        let malformed = read_quicklook_text(&path);
        std::fs::write(&path, []).unwrap();
        let empty = read_quicklook_text(&path);
        std::fs::remove_dir_all(root).unwrap();

        let (text, truncated) = preview.unwrap();
        assert!(truncated && text.len() == QUICKLOOK_TEXT_BYTES - 1);
        assert!(malformed.is_none());
        assert_eq!(empty, Some((String::new(), false)));
        println!(
            "Quick Look bytes: lectura completa {before}, vista previa {}",
            text.len()
        );
    }

    #[test]
    fn finder_view_mapping_layout_and_gallery_width() {
        assert_eq!(view_from_default(0), FinderView::Icons);
        assert_eq!(view_from_default(1), FinderView::List);
        assert_eq!(view_from_default(2), FinderView::Columns);
        assert_eq!(view_from_default(3), FinderView::Gallery);
        assert_eq!(view_from_default(-1), FinderView::Icons);
        assert_eq!(view_from_default(9), FinderView::Icons);
        // La columna activa queda siempre visible: con 5 columnas y 3
        // huecos, activar la primera muestra las 3 primeras y activar la
        // última muestra las 3 últimas.
        assert_eq!(column_layout(5, 4, 663.0, 1.0), (2, 442.0));
        assert_eq!(column_layout(5, 0, 663.0, 1.0), (0, 0.0));
        assert_eq!(column_layout(5, 1, 663.0, 1.0), (1, 221.0));
        assert_eq!(column_layout(2, 1, 663.0, 1.0), (0, 0.0));
        assert_eq!(column_layout(3, 0, 50.0, 1.0), (0, 0.0));
        assert_eq!(column_layout(3, 2, 50.0, 1.0), (2, 442.0));
        assert_eq!(gallery_width(1000, 1.0, 200.0), 400.0);
        assert_eq!(gallery_width(700, 1.0, 200.0), 250.0);
        assert_eq!(gallery_width(300, 2.0, 200.0), 260.0);
    }

    #[test]
    fn quicklook_text_scroll_clamps() {
        let lines: Vec<String> = (0..10).map(|i| i.to_string()).collect();
        let mut t = QuickLookText::new(lines, 4);
        assert_eq!(t.max_scroll(), 6);
        assert!(!t.scroll_by(-1));
        assert!(t.scroll_by(3));
        assert_eq!(t.scroll, 3);
        assert_eq!(
            t.visible_lines().collect::<Vec<_>>(),
            vec!["3", "4", "5", "6"]
        );
        assert!(t.scroll_by(99));
        assert_eq!(t.scroll, 6);
        assert!(!t.scroll_by(1));
        assert!(t.set(0));
        assert_eq!(t.visible_lines().count(), 4);
        assert!(!t.scroll_by(0));
        let mut short = QuickLookText::new(vec!["a".into()], 4);
        assert!(!short.scroll_by(2));
        assert_eq!(short.scroll, 0);
    }

    #[test]
    fn finder_scroll_thumb_and_drag_share_one_model() {
        use super::{
            content_visible_rows, icon_columns, scroll_from_thumb, scroll_thumb, FinderView,
        };
        // 100 filas, 10 visibles: el pulgar ocupa la décima parte de la pista.
        assert_eq!(
            scroll_thumb(0.0, 200.0, 100, 10, 0, 24.0),
            Some((0.0, 24.0))
        );
        let (ty, th) = scroll_thumb(0.0, 200.0, 100, 10, 90, 24.0).unwrap();
        assert!((ty - 176.0).abs() < 1e-4);
        assert_eq!(th, 24.0);
        // Arrastrar al principio/final/medio coincide con la posición dibujada.
        assert_eq!(scroll_from_thumb(0.0, 200.0, 24.0, 100, 10, 0.0), 0);
        assert_eq!(scroll_from_thumb(0.0, 200.0, 24.0, 100, 10, 300.0), 90);
        assert_eq!(scroll_from_thumb(0.0, 200.0, 24.0, 100, 10, 100.0), 51);
        // Si todo cabe no hay pulgar.
        assert_eq!(scroll_thumb(0.0, 200.0, 8, 10, 0, 24.0), None);
        // Geometría del contenido: Lista e Iconos difieren a propósito.
        assert_eq!(icon_columns(1000.0, 1.0), 10);
        assert_eq!(content_visible_rows(FinderView::List, 660, 1.0, false), 21);
        assert_eq!(content_visible_rows(FinderView::Icons, 660, 1.0, false), 5);
        // El mismo modelo en DPI 150 %.
        assert_eq!(icon_columns(1500.0, 1.5), 10);
    }

    #[test]
    fn finder_hover_rows_and_lights() {
        use super::{in_rect, lights_group_rect, sidebar_hover_row};
        let (gx, gy, gw, gh) = lights_group_rect(1.0);
        let cy = 50.0 / 2.0;
        assert!(in_rect(18.0, cy, gx, gy, gw, gh));
        assert!(in_rect(58.0, cy, gx, gy, gw, gh));
        assert!(!in_rect(5.0, 5.0, gx, gy, gw, gh));
        let header = |i: usize| i == 0;
        // Fila de encabezado no tiene resalte; la siguiente sí.
        assert_eq!(
            sidebar_hover_row(20.0, 60.0, 660, 1.0, 196.0, false, 5, 0, header),
            None
        );
        assert_eq!(
            sidebar_hover_row(20.0, 87.0, 660, 1.0, 196.0, false, 5, 0, header),
            Some(1)
        );
        // Fuera de la barra, fuera del área o fila inexistente.
        assert_eq!(
            sidebar_hover_row(250.0, 87.0, 660, 1.0, 196.0, false, 5, 0, header),
            None
        );
        assert_eq!(
            sidebar_hover_row(20.0, 640.0, 660, 1.0, 196.0, false, 5, 0, header),
            None
        );
        // Desplazamiento: la primera fila visible es la 5.
        assert_eq!(
            sidebar_hover_row(20.0, 52.0, 660, 1.0, 196.0, false, 30, 5, |_| false),
            Some(5)
        );
        // Barra de filtros: el origen baja 36 px.
        assert_eq!(
            sidebar_hover_row(20.0, 90.0, 660, 1.0, 196.0, true, 5, 0, header),
            None
        );
        assert_eq!(
            sidebar_hover_row(20.0, 123.0, 660, 1.0, 196.0, true, 5, 0, header),
            Some(1)
        );
    }

    #[test]
    fn finder_icon_cache_evicts_oldest_without_duplicates() {
        use super::images::{cache_put_icon, ICON_CACHE_MAX};
        use std::collections::{HashMap, VecDeque};
        let mut map: HashMap<String, Option<(i32, i32, Vec<u32>)>> = HashMap::new();
        let mut order = VecDeque::new();
        for i in 0..ICON_CACHE_MAX {
            assert!(!cache_put_icon(
                &mut map,
                &mut order,
                format!("p{i}"),
                Some((1, 1, vec![0xFF000000]))
            ));
        }
        assert_eq!(map.len(), ICON_CACHE_MAX);
        // Repetir una existente la actualiza sin duplicar su plaza.
        assert!(!cache_put_icon(
            &mut map,
            &mut order,
            "p0".to_string(),
            None
        ));
        assert_eq!(order.len(), ICON_CACHE_MAX);
        assert!(map.get("p0").unwrap().is_none());
        // Una nueva desaloja la más antigua (p0, primera del FIFO).
        assert!(cache_put_icon(
            &mut map,
            &mut order,
            "nueva".to_string(),
            Some((2, 2, vec![0xFFFFFFFF]))
        ));
        assert_eq!(map.len(), ICON_CACHE_MAX);
        assert!(!map.contains_key("p0"));
        assert!(map["nueva"].is_some());
    }

    #[test]
    fn finder_gallery_only_requests_thumbnails_for_media() {
        use super::images::media_thumbnail_eligible;
        assert!(media_thumbnail_eligible(r"C:\x\foto.JPG"));
        assert!(media_thumbnail_eligible(r"C:\x\video.mp4"));
        assert!(media_thumbnail_eligible(r"C:\x\doc.pdf"));
        assert!(!media_thumbnail_eligible(r"C:\x\notas.txt"));
        assert!(!media_thumbnail_eligible(r"C:\x\app.exe"));
    }

    #[test]
    fn finder_async_enumeration_batches_and_cancel() {
        use super::{enumerate_batches, ListMsg, LOAD_BATCH};
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;
        let root = std::env::temp_dir().join(format!("macdock-async-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let total = LOAD_BATCH + 37;
        for i in 0..total {
            std::fs::write(root.join(format!("f-{i:04}.txt")), b"x").unwrap();
        }
        let run = |folder: String, cancel: Arc<AtomicBool>| {
            let (tx, rx) = std::sync::mpsc::sync_channel(super::PENDING_LIST_BATCHES);
            enumerate_batches(7, folder, false, || cancel.load(Ordering::Relaxed), tx);
            let mut entries = Vec::new();
            let mut batches = Vec::new();
            let mut issue = None;
            while let Ok(msg) = rx.recv_timeout(std::time::Duration::from_secs(5)) {
                match msg {
                    ListMsg::Batch {
                        gen,
                        entries: batch,
                    } => {
                        assert_eq!(gen, 7);
                        batches.push(batch.len());
                        entries.extend(batch);
                    }
                    ListMsg::Done { gen, issue: i } => {
                        assert_eq!(gen, 7);
                        issue = i;
                        break;
                    }
                }
            }
            (entries, batches, issue)
        };

        let (entries, batches, issue) = run(
            root.to_string_lossy().into_owned(),
            Arc::new(AtomicBool::new(false)),
        );
        assert_eq!(entries.len(), total);
        assert_eq!(batches, vec![LOAD_BATCH, 37]);
        assert_eq!(issue, None);

        // Cancelado antes de empezar: ni lotes ni Done (el receptor nuevo manda).
        let (entries, batches, _) = run(
            root.to_string_lossy().into_owned(),
            Arc::new(AtomicBool::new(true)),
        );
        assert!(entries.is_empty());
        assert!(batches.is_empty());

        // Carpeta inexistente: Done con aviso, no vacío silencioso.
        let (entries, _, issue) = run(
            root.join("no-existe").to_string_lossy().into_owned(),
            Arc::new(AtomicBool::new(false)),
        );
        assert!(entries.is_empty());
        assert!(issue.unwrap_or_default().contains("Ruta no encontrada"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn directory_queue_limits_work_across_views() {
        let mut active: Vec<_> = (0..super::DIRECTORY_WORK_LIMIT)
            .map(|_| super::DirectoryPermit::acquire().unwrap())
            .collect();
        assert!(super::DirectoryPermit::acquire().is_none());
        active.pop();
        assert!(super::DirectoryPermit::acquire().is_some());
    }

    #[test]
    fn finder_listing_sees_real_folders_and_reports_errors() {
        let root = std::env::temp_dir().join(format!("macdock-listing-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("Carpeta")).unwrap();
        std::fs::write(root.join("archivo.txt"), b"x").unwrap();
        std::fs::write(root.join(".oculto"), b"x").unwrap();
        let mut deep = root.clone();
        for i in 0..12 {
            deep = deep.join(format!("carpeta-larga-{i:02}"));
        }
        std::fs::create_dir_all(&deep).unwrap();
        std::fs::write(deep.join("dentro.txt"), b"x").unwrap();
        // Los puntos de unión (reparse) deben verse como carpeta, no como
        // archivo: `DirEntry::metadata` no sigue el enlace.
        let link = root.join("enlace");
        let linked = std::os::windows::fs::symlink_dir(root.join("Carpeta"), &link).is_ok();

        let (entries, issue) = load_entries(&root.to_string_lossy(), false);
        assert_eq!(issue, None);
        let find = |name: &str| entries.iter().find(|e| e.name == name);
        assert!(find("Carpeta").is_some_and(|e| e.is_dir));
        assert!(find("archivo.txt").is_some_and(|e| !e.is_dir));
        assert!(find(".oculto").is_none());
        if linked {
            assert!(
                find("enlace").is_some_and(|e| e.is_dir),
                "un punto de unión debe listarse como carpeta"
            );
        }

        let (entries, _) = load_entries(&root.to_string_lossy(), true);
        assert!(entries.iter().any(|e| e.name == ".oculto"));

        let (entries, issue) = load_entries(&deep.parent().unwrap().to_string_lossy(), false);
        assert_eq!(issue, None, "ruta de más de MAX_PATH");
        assert!(entries
            .iter()
            .any(|e| e.name == deep.file_name().unwrap().to_string_lossy()));

        let (entries, issue) = load_entries(&root.join("inexistente").to_string_lossy(), false);
        assert!(entries.is_empty());
        assert!(issue.unwrap_or_default().contains("Ruta no encontrada"));

        let (entries, issue) = load_entries(&root.join("archivo.txt").to_string_lossy(), false);
        assert!(entries.is_empty());
        assert!(issue.is_some(), "un archivo no es una carpeta enumerable");

        std::fs::create_dir_all(root.join("Vacia")).unwrap();
        let (entries, issue) = load_entries(&root.join("Vacia").to_string_lossy(), false);
        assert!(entries.is_empty());
        assert_eq!(issue, None, "vacía y error son estados distintos");

        let _ = std::fs::remove_dir_all(&root);
    }
}
