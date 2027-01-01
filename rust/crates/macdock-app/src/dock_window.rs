//! Ventana del Dock (Ola E): lupa con `DoLayout`, fondo de cristal,
//! indicadores, tooltip al pasar el ratón, arrastre para reordenar con
//! persistencia en `order.txt`, pilas de Descargas/Escritorio y vista
//! previa con miniaturas DWM. Bucle sin trabajo en reposo: espera de
//! mensajes bloqueante cuando nada se mueve (como el timer `fast` del
//! original al apagarse tras quedarse quieto).

use crate::volume_popup::AppVolumeTarget;
use macdock_battery::PeripheralEntry;
use macdock_core::Config;
use macdock_dock::layout::{
    do_layout, dock_metrics, dock_window_size, hit_index, slot_width, DockItemKind, PlacedItem,
};
use macdock_native::gdiplus::{BitmapImage, Brush, Pen, RectF};
use macdock_native::window::WM_DROPFILES;
use macdock_native::window::{pump_for, wait_for_message, LayeredWindow, WM_CLOSE};
use macdock_native::{capture, dwm, sys, win32, Hwnd, Rect};
use macdock_render::canvas::{Canvas, FontKind};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_HOTKEY: u32 = 0x0312;
const SPOTLIGHT_HOTKEY: i32 = 7;
const LAUNCHER_HOTKEY: i32 = 8;
const GAME_CENTER_HOTKEY: i32 = 9;
const WM_EXPLORER_QUICKLOOK: u32 = 0x8056;

fn launcher_hotkey(value: i32) -> Option<(u32, u32)> {
    match value {
        1 => Some((0x4006, 0x7B)),
        2 => Some((0x4006, 0x7A)),
        3 => Some((0x4003, 0x20)),
        _ => None,
    }
}

fn spotlight_binding(cfg: &Config, game: bool) -> Option<(u32, u32)> {
    if cfg.spotlight_key {
        Some((0x4001, 0x20))
    } else {
        game.then_some((0x4006, 0x79))
    }
}

fn launcher_binding(cfg: &Config, game: bool) -> Option<(u32, u32)> {
    launcher_hotkey(cfg.lanzador_atajo).or_else(|| game.then_some((0x4006, 0x7B)))
}

fn sync_hotkey(hwnd: Hwnd, id: i32, binding: Option<(u32, u32)>, data_dir: &str) {
    win32::unregister_hot_key(hwnd, id);
    if let Some((modifiers, key)) = binding {
        if !win32::register_hot_key(hwnd, id, modifiers, key) {
            crate::log_error(data_dir, &format!("No se pudo registrar el atajo {id}"));
        }
    }
}

fn queue_app_volume(st: &mut DockState, target: AppVolumeTarget, delta: i32) {
    if delta == 0 {
        return;
    }
    let cfg = st.cfg.clone();
    st.volume_rx = Some(crate::ui_worker::submit(move || {
        let rows = target.rows(&cfg, macdock_native::audio_service::query_sessions());
        let row = rows.into_iter().next()?;
        let level = macdock_media::volume::wheel_step(row.volume, delta, cfg.volumen_app_paso);
        let muted = level == 0.0 && row.muted;
        target.apply(&row, level, muted);
        Some((row.name, level, muted))
    }));
}

fn keyboard_hook_needed(cfg: &Config) -> bool {
    cfg.quick_look_explorer || cfg.lanzador_tecla_win
}

fn keyboard_hook_options(cfg: &Config) -> u8 {
    u8::from(cfg.quick_look_explorer) | (u8::from(cfg.lanzador_tecla_win) << 1)
}

const WIN_TAP_BLOCKED: u8 = 4;

fn refresh_keyboard_options(hook: &std::sync::atomic::AtomicU8, mut options: u8) {
    if options & 2 != 0 && (win32::session_locked() || sys::get_dnd().unwrap_or(false)) {
        options |= WIN_TAP_BLOCKED;
    }
    hook.store(options, std::sync::atomic::Ordering::Relaxed);
}

/// Gancho de teclado: la tecla Windows sola abre el Lanzador; una
/// combinación Win+X se deja pasar a Windows (Dock.cs:1012-1031).
struct WinTapGate {
    tap: macdock_core::WinTapState,
    enabled: bool,
}

impl WinTapGate {
    fn new(enabled: bool) -> Self {
        Self {
            tap: macdock_core::WinTapState::new(),
            enabled,
        }
    }

    #[allow(clippy::too_many_arguments)] // espejo de HandleWinTap
    fn input(
        &mut self,
        key: i32,
        down: bool,
        time: u32,
        injected: bool,
        full_app: bool,
        dnd: bool,
        session_locked: bool,
        modifiers: bool,
    ) -> macdock_core::WinTapResult {
        let win = matches!(key, 0x5B | 0x5C);
        if !self.enabled || (injected && win && !self.tap.pending()) {
            return macdock_core::WinTapResult::None;
        }
        if !win && !self.tap.pending() {
            return macdock_core::WinTapResult::None;
        }
        let eligible =
            win && !injected && (!down || !modifiers) && !full_app && !dnd && !session_locked;
        self.tap
            .input(if injected { 0 } else { key }, down, time, eligible)
    }
}

type KeyboardHook = (
    win32::KeyboardHook,
    std::sync::Arc<std::sync::atomic::AtomicU8>,
);

fn install_keyboard_hook(
    hwnd: Hwnd,
    cfg: &Config,
    full_app: std::sync::Arc<std::sync::atomic::AtomicBool>,
) -> Option<KeyboardHook> {
    if !keyboard_hook_needed(cfg) || crate::game_mode::effects().remove_hooks {
        return None;
    }
    use std::sync::atomic::Ordering::Relaxed;
    let options = std::sync::Arc::new(std::sync::atomic::AtomicU8::new(0));
    refresh_keyboard_options(&options, keyboard_hook_options(cfg));
    let current = options.clone();
    let win_tap = macdock_native::register_window_message("MacDockWinTap");
    let mut gate = WinTapGate::new(false);
    let hook = win32::KeyboardHook::install(move |key, msg, time, injected| {
        let options = current.load(Relaxed);
        let win_launcher = options & 2 != 0;
        if win_launcher != gate.enabled {
            gate = WinTapGate::new(win_launcher);
        }
        let down = matches!(msg, 0x0100 | 0x0104);
        let modifiers = || {
            [0x10, 0x11, 0x12, 0x5B, 0x5C]
                .into_iter()
                .any(win32::key_down)
        };
        if win_launcher && (matches!(key, 0x5B | 0x5C) || gate.tap.pending()) {
            let result = gate.input(
                key,
                down,
                time,
                injected,
                full_app.load(std::sync::atomic::Ordering::Relaxed),
                options & WIN_TAP_BLOCKED != 0,
                false,
                if down { modifiers() } else { false },
            );
            if result == macdock_core::WinTapResult::Tap
                && win_tap != 0
                && win32::mask_windows_tap()
            {
                macdock_native::post_message(hwnd, win_tap, 1, 0);
            }
        }
        if options & 1 != 0 && !injected && key == 0x20 && msg == 0x0100 && !modifiers() {
            let explorer = win32::foreground_window();
            if explorer != 0 && win32::class_name(explorer) == "CabinetWClass" {
                if let Some(focus) = win32::foreground_focus_without_caret() {
                    if matches!(
                        win32::class_name(focus).as_str(),
                        "DirectUIHWND" | "SysListView32"
                    ) {
                        return macdock_native::post_message(
                            hwnd,
                            WM_EXPLORER_QUICKLOOK,
                            0,
                            explorer,
                        );
                    }
                }
            }
        }
        false
    })?;
    Some((hook, options))
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ItemKind {
    App,
    Start,
    SystemMenu,
    Launcher,
    Separator,
    Downloads,
    Trash,
    Stack,
    Clock,
    Peripheral,
    HiddenIcons,
    KeyboardLanguage,
}

fn layout_kind(kind: &ItemKind) -> DockItemKind {
    match kind {
        ItemKind::Separator => DockItemKind::Separator,
        ItemKind::Peripheral => DockItemKind::Peripheral,
        _ => DockItemKind::Normal,
    }
}

#[derive(Clone)]
struct DockEntry {
    name: String,
    target: String,
    args: String,
    lnk_name: Option<String>,
    lnk_path: Option<String>,
    kind: ItemKind,
    icon: Option<(i32, i32, Vec<u32>)>,
    running: bool,
    windows: Vec<isize>,
    badge: usize,
    launch_at_ms: i64,
    aumid: String,
}

fn app_volume_target(item: &DockEntry) -> Option<AppVolumeTarget> {
    if item.kind != ItemKind::App {
        return None;
    }
    let target = item.target.trim();
    let id = item.aumid.trim();
    let prefix = macdock_native::shell_com::PACKAGED_PREFIX;
    if !id.is_empty() {
        Some(AppVolumeTarget::Aumid(id.to_owned()))
    } else if target
        .get(..prefix.len())
        .is_some_and(|p| p.eq_ignore_ascii_case(prefix))
    {
        Some(AppVolumeTarget::Aumid(target[prefix.len()..].to_owned()))
    } else if target
        .get(target.len().saturating_sub(4)..)
        .is_some_and(|ext| ext.eq_ignore_ascii_case(".exe"))
    {
        Some(AppVolumeTarget::Path(target.to_owned()))
    } else {
        None
    }
}

#[derive(Debug, PartialEq)]
enum DockDrop {
    Pin(Vec<String>, usize),
    Recycle(Vec<String>),
    Folder(Vec<String>, String, bool),
    Finder(String),
    Launch(Vec<String>, String, String),
}

fn pin_extension(path: &Path) -> Option<String> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    matches!(ext.as_str(), "lnk" | "exe" | "url" | "appref-ms").then_some(ext)
}

/// `DockItem.IsExplorer` (Dock.cs:3138): ruta de explorer, nombre sin
/// destino que lo menciona o AUMID del Explorador.
fn entry_is_explorer(item: &DockEntry) -> bool {
    if item
        .args
        .to_ascii_lowercase()
        .contains("shell:appsfolder\\")
    {
        return false;
    }
    let target = item.target.to_lowercase();
    if target.ends_with("\\explorer.exe") {
        return true;
    }
    if item
        .aumid
        .eq_ignore_ascii_case("Microsoft.Windows.Explorer")
    {
        return true;
    }
    if item.target.is_empty() {
        let n = item.name.to_lowercase();
        return n.contains("explorer") || n.contains("explorador");
    }
    false
}

struct BgColumnCache {
    top: u32,
    bottom: u32,
    light: bool,
    scale: u32,
    column: Vec<u32>,
}

/// Caché de iconos preescalados con LRU acotada por bytes.
/// Sin tope, cada paso de lupa visitado retenía un bitmap por icono.
struct IconCache {
    entries: HashMap<String, IconCacheEntry>,
    total_bytes: usize,
    tick: u64,
    cap: usize,
}

struct IconCacheEntry {
    bmp: BitmapImage,
    bytes: usize,
    last_use: u64,
}

const ICON_CACHE_CAP_BYTES: usize = 1024 * 1024;
const ICON_CACHE_HOVER_CAP_BYTES: usize = 3 * ICON_CACHE_CAP_BYTES;

impl IconCache {
    fn new() -> Self {
        IconCache {
            entries: HashMap::new(),
            total_bytes: 0,
            tick: 0,
            cap: ICON_CACHE_CAP_BYTES,
        }
    }
    fn contains(&self, key: &str) -> bool {
        self.entries.contains_key(key)
    }
    fn get(&mut self, key: &str) -> Option<&BitmapImage> {
        self.tick += 1;
        let tick = self.tick;
        match self.entries.get_mut(key) {
            Some(e) => {
                e.last_use = tick;
                Some(&e.bmp)
            }
            None => None,
        }
    }
    fn insert(&mut self, key: String, bmp: BitmapImage, bytes: usize) {
        if let Some(old) = self.entries.remove(&key) {
            self.total_bytes = self.total_bytes.saturating_sub(old.bytes);
        }
        self.tick += 1;
        let tick = self.tick;
        self.entries.insert(
            key,
            IconCacheEntry {
                bmp,
                bytes,
                last_use: tick,
            },
        );
        self.total_bytes += bytes;
        self.evict_down_to(self.cap);
    }
    fn evict_down_to(&mut self, cap: usize) {
        while self.total_bytes > cap && self.entries.len() > 1 {
            let oldest = self
                .entries
                .iter()
                .min_by_key(|(_, e)| e.last_use)
                .map(|(k, _)| k.clone());
            match oldest {
                Some(k) => {
                    if let Some(ev) = self.entries.remove(&k) {
                        self.total_bytes = self.total_bytes.saturating_sub(ev.bytes);
                    }
                }
                None => break,
            }
        }
    }
    fn clear(&mut self) {
        self.entries.clear();
        self.total_bytes = 0;
    }
    fn len(&self) -> usize {
        self.entries.len()
    }
    fn bytes(&self) -> usize {
        self.total_bytes
    }
}

struct DockState {
    cfg: Config,
    scale: f32,
    items: Vec<DockEntry>,
    running_refresh_pending: bool,
    placed: Vec<PlacedItem>,
    mouse_x: f32,
    mag: f32,
    mag_x: f32,
    motion_allowed: bool,
    external_animations: bool,
    window_animations: Option<Box<crate::anim_engine::AnimEngine>>,
    pointer_inside: bool,
    motion_active: bool,
    icons_in_motion: bool,
    glass_frozen: bool,
    hover: Option<usize>,
    pressed: Option<usize>,
    drag_from: Option<usize>,
    press_at: (f32, f32),
    dragging: bool,
    last_cursor: (i32, i32),
    peripherals: Vec<PeripheralEntry>,
    pstate: macdock_battery::PeripheralState,
    last_pnp_scan: Option<std::time::Instant>,
    battery_reconnect_at: Option<std::time::Instant>,
    icon_bitmaps: IconCache,
    icon_key: String,
    bg_column: Option<BgColumnCache>,
    glass: Option<Box<crate::glass_engine::Layer>>,
    reflow: Option<Rc<DockRender>>,
    closed: bool,
    open_finder: bool,
    finder_at: Option<String>,
    open_desktop_menu: Option<(i32, i32)>,
    desktop_hook: Option<win32::MouseHook>,
    open_spotlight: bool,
    open_launcher: bool,
    launcher_running: bool,
    launcher_win_toggle: bool,
    open_settings: bool,
    open_system_menu: Option<(i32, i32)>,
    menubar_menu: Option<crate::menubar_window::MenuRequest>,
    open_battery: bool,
    open_centro: bool,
    centro_anchor: Option<(i32, i32)>,
    preview: Option<PreviewWin>,
    hover_since: Option<(usize, std::time::Instant)>,
    open_stack: Option<usize>,
    stack: Option<StackWin>,
    menu: Option<MenuWin>,
    open_menu: Option<(Option<usize>, i32, i32)>,
    open_layouts: Option<(i32, i32)>,
    layout_menu_targets: Option<Vec<isize>>,
    layout_menu_window: isize,
    utilities: std::rc::Rc<dyn crate::dock_utilities::DockUtilitiesBackend>,
    island: Option<crate::island_window::IslandRuntime>,
    menubar: Option<crate::menubar_window::MenuBarWin>,
    caps_scratch: Option<BitmapImage>,
    frame_scratch: Vec<u32>,
    frame_release_at: Option<std::time::Instant>,
    last_icon_insert: Option<std::time::Instant>,
    slide: f32,
    slide_target: f32,
    hidden_full: bool,
    full_app: bool,
    full_app_gate: std::sync::Arc<std::sync::atomic::AtomicBool>,
    game: Option<crate::game_mode::Runtime>,
    game_signal: bool,
    game_visibility_dirty: bool,
    #[cfg(feature = "test-harness")]
    settings_probe_exit: i32,
    last_fg: isize,
    peeking: bool,
    leave_since: Option<std::time::Instant>,
    corners: macdock_dock::corners::HotCorners,
    edge_last: Option<std::time::Instant>,
    last_edge_cursor: (i32, i32),
    startup_compacted: bool,
    nap: sys::AppNap,
    last_nap: Option<std::time::Instant>,
    refresh_due: bool,
    refresh_lowered: bool,
    next_theme_check: Option<std::time::Instant>,
    downloads_seen: std::collections::HashSet<String>,
    downloads_scan: Option<std::time::Instant>,
    downloads_initialized: bool,
    taskbar_pins_seen: std::collections::HashSet<String>,
    taskbar_pins_scan: Option<std::time::Instant>,
    taskbar_pins_initialized: bool,
    pending_drops: Vec<DockDrop>,
    ole_drop: Option<macdock_native::ole::DropTargetHandle>,
    keyboard_hook: Option<KeyboardHook>,
    quicklook_rx: Option<std::sync::mpsc::Receiver<Option<String>>>,
    system_hud: Option<crate::volume_hud::Hud>,
    light: bool,
    window_w: i32,
    window_h: i32,
    taskbar: crate::taskbar::TaskbarRuntime,
    taskbar_created: bool,
    last_taskbar_poll: Option<std::time::Instant>,
    volume_osd: Option<VolumeOsd>,
    volume_rx: Option<std::sync::mpsc::Receiver<Option<(String, f32, bool)>>>,
    open_volume: Option<(AppVolumeTarget, String, Rect)>,
    volume_popup: Option<Box<crate::volume_popup::VolumePopup>>,
    osd_painted: bool,
}

struct DockRender {
    canvas: Canvas,
    surface: macdock_native::LayeredSurface,
    bounds: (i32, i32, i32, i32),
}

struct VolumeOsd {
    name: String,
    volume: f32,
    muted: bool,
    shown: std::time::Instant,
    duration: std::time::Duration,
}

impl Drop for DockState {
    fn drop(&mut self) {
        // Al salir no dejar procesos frenados por AppNap.
        self.nap.wake_all();
    }
}

fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

fn exe_file_name(target: &str) -> String {
    target.rsplit('\\').next().unwrap_or(target).to_string()
}

fn load_items(
    cfg: &Config,
    data_dir: &str,
    scale: f32,
    peripherals: &[PeripheralEntry],
    utilities: &dyn crate::dock_utilities::DockUtilitiesBackend,
) -> Vec<DockEntry> {
    let mut items = Vec::new();
    if cfg.barra_minima {
        items.push(DockEntry {
            name: "Menú del sistema".into(),
            target: String::new(),
            args: String::new(),
            lnk_name: None,
            lnk_path: None,
            kind: ItemKind::SystemMenu,
            icon: None,
            running: false,
            windows: Vec::new(),
            badge: 0,
            launch_at_ms: 0,
            aumid: String::new(),
        });
    }
    if cfg.inicio_en_dock {
        items.push(DockEntry {
            name: "Inicio".into(),
            target: String::new(),
            args: String::new(),
            lnk_name: None,
            lnk_path: None,
            kind: ItemKind::Start,
            icon: None,
            running: false,
            windows: Vec::new(),
            badge: 0,
            launch_at_ms: 0,
            aumid: String::new(),
        });
    }
    if cfg.lanzador_en_dock {
        items.push(DockEntry {
            name: "Lanzador".into(),
            target: String::new(),
            args: String::new(),
            lnk_name: None,
            lnk_path: None,
            kind: ItemKind::Launcher,
            icon: None,
            running: false,
            windows: Vec::new(),
            badge: 0,
            launch_at_ms: 0,
            aumid: String::new(),
        });
    }
    // Apps ancladas desde <datos>\Apps\*.lnk con orden de order.txt.
    let apps_dir = Path::new(data_dir).join("Apps");
    let mut lnk_names: Vec<String> = Vec::new();
    if let Ok(order_text) = std::fs::read_to_string(Path::new(data_dir).join("order.txt")) {
        for line in order_text.lines() {
            let name = line.trim();
            if !name.is_empty() {
                lnk_names.push(name.to_string());
            }
        }
    }
    let mut by_name: HashMap<String, String> = HashMap::new();
    if let Ok(rd) = std::fs::read_dir(&apps_dir) {
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if pin_extension(Path::new(&name)).is_some_and(|ext| ext != "exe") {
                by_name.insert(
                    name.to_lowercase(),
                    entry.path().to_string_lossy().into_owned(),
                );
            }
        }
    }
    let mut ordered: Vec<String> = Vec::new();
    for name in &lnk_names {
        if let Some(path) = by_name.remove(&name.to_lowercase()) {
            ordered.push(path);
        }
    }
    let mut rest: Vec<String> = by_name.into_values().collect();
    rest.sort();
    ordered.extend(rest);
    for lnk in ordered {
        let lnk_name = Path::new(&lnk)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned());
        let (target, args) = if lnk.to_ascii_lowercase().ends_with(".lnk") {
            macdock_native::shell_com::read_lnk(Path::new(&lnk))
                .map(|(t, a, _)| (t, a))
                .unwrap_or_default()
        } else {
            (lnk.clone(), String::new())
        };
        let lnk_stem = Path::new(&lnk)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "App".into());
        let lnk_lower = lnk_stem.to_lowercase();
        let args_lower = args.to_ascii_lowercase();
        let bundled_at = args_lower.find("shell:appsfolder\\");
        let mut aumid = macdock_native::shell_com::path_aumid(Path::new(&lnk)).unwrap_or_default();
        if aumid.is_empty() {
            if let Some(at) = bundled_at {
                aumid = args[at + "shell:appsfolder\\".len()..].trim().to_string();
            }
        }
        let bundled = bundled_at.is_some();
        let explorer_lnk = !bundled
            && (target.to_lowercase().ends_with("\\explorer.exe")
                || (target.is_empty()
                    && (lnk_lower.contains("explorer") || lnk_lower.contains("explorador")))
                || aumid.eq_ignore_ascii_case("Microsoft.Windows.Explorer"));
        let stem = if explorer_lnk {
            "Explorador de archivos".to_string()
        } else {
            lnk_stem
        };
        // IconFor(f) usa la ruta del .lnk anclado (Dock.cs:3143), no el exe.
        let icon = macdock_native::shell_com::shell_icon(&lnk, 128, 4)
            .or_else(|| macdock_native::shell_com::shell_icon(&target, 128, 4));
        // Running lo marca collect_transients por ventanas (como RefreshRunning).
        let running = false;
        items.push(DockEntry {
            name: stem,
            target,
            args,
            lnk_name,
            lnk_path: Some(lnk),
            kind: ItemKind::App,
            icon,
            running,
            windows: Vec::new(),
            badge: 0,
            launch_at_ms: 0,
            aumid,
        });
    }
    // Transitorias tras las ancladas (Compose: pinned + transient).
    refresh_running(&mut items, cfg.mostrar_aplicaciones_abiertas);
    items.push(DockEntry {
        name: String::new(),
        target: String::new(),
        args: String::new(),
        lnk_name: None,
        lnk_path: None,
        kind: ItemKind::Separator,
        icon: None,
        running: false,
        windows: Vec::new(),
        badge: 0,
        launch_at_ms: 0,
        aumid: String::new(),
    });
    // Utilidades con la barra superior apagada (B1): solo tras el
    // separador existente y antes del reloj; con MenuBar activa no
    // cambia ni un elemento del Dock.
    if !cfg.menu_bar {
        if crate::dock_utilities::overflow_item_visible(cfg.mostrar_iconos_ocultos, false) {
            items.push(DockEntry {
                name: "Mostrar iconos ocultos".into(),
                target: String::new(),
                args: String::new(),
                lnk_name: None,
                lnk_path: None,
                kind: ItemKind::HiddenIcons,
                icon: None,
                running: false,
                windows: Vec::new(),
                badge: 0,
                launch_at_ms: 0,
                aumid: String::new(),
            });
        }
        let layouts = utilities.installed_layouts();
        if crate::dock_utilities::language_item_visible(cfg.idioma_teclado, false, layouts.len()) {
            let (abbrev, name) = crate::dock_utilities::current_label(utilities)
                .unwrap_or_else(|| (layouts[0].abbrev.clone(), "Idioma del teclado".into()));
            items.push(DockEntry {
                name,
                target: abbrev,
                args: String::new(),
                lnk_name: None,
                lnk_path: None,
                kind: ItemKind::KeyboardLanguage,
                icon: None,
                running: false,
                windows: Vec::new(),
                badge: 0,
                launch_at_ms: 0,
                aumid: String::new(),
            });
        }
    }
    // Reloj / Centro de control.
    items.push(DockEntry {
        name: "Centro de control".into(),
        target: String::new(),
        args: String::new(),
        lnk_name: None,
        lnk_path: None,
        kind: ItemKind::Clock,
        icon: None,
        running: false,
        windows: Vec::new(),
        badge: 0,
        launch_at_ms: 0,
        aumid: String::new(),
    });
    let downloads = downloads_folder_for_test();
    let desktop = macdock_native::desktop_folder()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    items.push(DockEntry {
        name: "Escritorio".into(),
        icon: macdock_native::shell_com::shell_icon(&desktop, 128, 4),
        target: desktop,
        args: String::new(),
        lnk_name: None,
        lnk_path: None,
        kind: ItemKind::Stack,
        running: false,
        windows: Vec::new(),
        badge: 0,
        launch_at_ms: 0,
        aumid: String::new(),
    });
    items.push(DockEntry {
        name: "Descargas".into(),
        icon: macdock_native::shell_com::shell_icon(&downloads, 128, 4),
        target: downloads,
        args: String::new(),
        lnk_name: None,
        lnk_path: None,
        kind: ItemKind::Downloads,
        running: false,
        windows: Vec::new(),
        badge: 0,
        launch_at_ms: 0,
        aumid: String::new(),
    });
    items.push(DockEntry {
        name: "Papelera".into(),
        icon: macdock_native::shell_com::shell_icon(
            "::{645FF040-5081-101B-9F08-00AA002F954E}",
            128,
            4,
        ),
        target: "shell:RecycleBinFolder".into(),
        args: String::new(),
        lnk_name: None,
        lnk_path: None,
        kind: ItemKind::Trash,
        running: false,
        windows: Vec::new(),
        badge: 0,
        launch_at_ms: 0,
        aumid: String::new(),
    });
    if cfg.battery_hub && cfg.perifericos_dock && !peripherals.is_empty() {
        let entry = DockEntry {
            name: "Periféricos".into(),
            target: String::new(),
            args: String::new(),
            lnk_name: None,
            lnk_path: None,
            kind: ItemKind::Peripheral,
            icon: None,
            running: false,
            windows: Vec::new(),
            badge: 0,
            launch_at_ms: 0,
            aumid: String::new(),
        };
        if cfg.perifericos_lado == 0 {
            items.insert(0, entry);
        } else {
            items.push(entry);
        }
    }
    let _ = scale;
    items
}

/// Aplica una configuración nueva mientras Ajustes sigue abierto:
/// actualiza las superficies afectadas y recompone el Dock si cambió su tamaño.
fn apply_settings(
    state: &RefCell<DockState>,
    window: &LayeredWindow,
    data_dir: &str,
    mut cfg: Config,
) -> Option<Config> {
    let (old, scale, full_app, full_app_gate, peripherals) = {
        let Ok(mut st) = state.try_borrow_mut() else {
            return Some(cfg);
        };
        cfg.isla_ultimo_panel = if cfg.isla_recordar_panel {
            st.cfg.isla_ultimo_panel
        } else {
            0
        };
        let old = std::mem::replace(&mut st.cfg, cfg.clone());
        st.refresh_due |= old.auto_refresh != cfg.auto_refresh;
        st.peripherals = visible_peripherals(&st.pstate.entries, &cfg);
        (
            old,
            st.scale,
            st.full_app,
            st.full_app_gate.clone(),
            st.peripherals.clone(),
        )
    };
    // Los HWND y los ganchos pueden despachar mensajes antes de devolver el control.
    let (mut taskbar, mut island, mut menubar, mut desktop_hook, mut glass) = {
        let mut st = state.borrow_mut();
        (
            std::mem::replace(
                &mut st.taskbar,
                crate::taskbar::TaskbarRuntime::new(data_dir, false),
            ),
            st.island.take(),
            st.menubar.take(),
            st.desktop_hook.take(),
            st.glass.take(),
        )
    };
    let system_integration = taskbar.is_active();
    if system_integration {
        if old.volume_hud != cfg.volume_hud
            || (cfg.volume_hud && state.borrow().system_hud.is_none())
        {
            let old_hud = state.borrow_mut().system_hud.take();
            drop(old_hud);
            let hud = cfg
                .volume_hud
                .then(|| crate::volume_hud::Hud::register(window.hwnd()))
                .flatten();
            state.borrow_mut().system_hud = hud;
        }
        let hook_needed = keyboard_hook_needed(&cfg);
        let mut hook = state.borrow_mut().keyboard_hook.take();
        if !hook_needed {
            hook = None;
        } else if let Some((_, options)) = &hook {
            refresh_keyboard_options(options, keyboard_hook_options(&cfg));
        } else if keyboard_hook_options(&old) != keyboard_hook_options(&cfg) {
            hook = install_keyboard_hook(window.hwnd(), &cfg, full_app_gate);
        }
        state.borrow_mut().keyboard_hook = hook;
        if old.spotlight_key != cfg.spotlight_key {
            sync_hotkey(
                window.hwnd(),
                SPOTLIGHT_HOTKEY,
                spotlight_binding(&cfg, crate::game_mode::effects().active),
                data_dir,
            );
        }
        if old.lanzador_atajo != cfg.lanzador_atajo {
            sync_hotkey(
                window.hwnd(),
                LAUNCHER_HOTKEY,
                launcher_binding(&cfg, crate::game_mode::effects().active),
                data_dir,
            );
        }
    }
    let light = macdock_native::registry::system_uses_light_theme();
    let options: crate::player_window::Surfaces = (&cfg).into();
    if !cfg.isla || cfg.isla_escala != old.isla_escala {
        if let Some(mut isl) = island.take() {
            isl.destroy();
        }
    }
    let island_peripherals = if cfg.perifericos_isla {
        peripherals.clone()
    } else {
        Vec::new()
    };
    if let Some(isl) = island.as_mut() {
        isl.apply_config(&cfg, light);
        isl.set_peripherals(island_peripherals);
    } else if cfg.isla {
        let (wl, wt, ww, wh) = crate::primary_bounds();
        island = crate::island_window::create_runtime(
            &cfg,
            scale,
            light,
            (wl, wt, ww, wh),
            island_peripherals,
            system_integration,
            false,
            if cfg.menu_bar {
                crate::menubar_window::bar_height(scale)
            } else {
                0
            },
            data_dir,
        );
    }
    if let Some(isl) = island.as_mut() {
        isl.apply_music(options);
    }
    if !cfg.menu_bar {
        if let Some(mut mb) = menubar.take() {
            mb.destroy();
        }
    } else if let Some(mb) = menubar.as_mut() {
        mb.apply_config(&cfg);
    } else {
        let (bx, by, bw, _bh) = crate::primary_bounds();
        menubar = crate::menubar_window::MenuBarWin::create(&cfg, scale, light, (bx, by, bw));
    }
    if system_integration
        && cfg.desktop_menu
        && desktop_hook.is_none()
        && !crate::game_mode::effects().remove_hooks
    {
        let msg = macdock_native::register_window_message("MacDockDesktopMenu");
        desktop_hook = install_desktop_hook(window.hwnd(), msg);
    } else if !cfg.desktop_menu {
        desktop_hook = None;
    }
    crate::widgets::apply(&cfg, data_dir, &peripherals);
    crate::player_window::apply(options, data_dir, full_app);
    taskbar.apply_config(
        cfg.hide_taskbar,
        old.hide_taskbar,
        cfg.diagnostico,
        full_app,
    );
    crate::glass_engine::Layer::apply(
        &mut glass,
        &cfg,
        macdock_core::glass::Surface::Dock,
        window.hwnd(),
    );
    let utilities = state.borrow().utilities.clone();
    let items = load_items(&cfg, data_dir, scale, &peripherals, utilities.as_ref());
    let motion_allowed = crate::anim_engine::motion_allowed(&cfg);
    let mut st = state.borrow_mut();
    st.taskbar = taskbar;
    st.island = island;
    st.menubar = menubar;
    st.desktop_hook = desktop_hook;
    st.glass = glass;
    st.items = items;
    st.motion_allowed = motion_allowed;
    st.next_theme_check = None;
    st.last_nap = None;
    st.last_cursor = (i32::MIN, i32::MIN);
    st.light = light;
    st.icon_bitmaps.clear();
    st.bg_column = None;
    st.hover = None;
    st.mag = 0.0;
    st.mag_x = -1000.0;
    resize_dock(&mut st, window);
    drop(st);
    if old.game_mode != cfg.game_mode {
        update_game_mode(state, window, data_dir);
    }
    None
}

fn resize_dock(st: &mut DockState, window: &LayeredWindow) -> Option<Rc<DockRender>> {
    let (wl, wt, ww, wh, _) = crate::primary_work();
    let metrics = dock_metrics(st.cfg.icon_size as f32, st.scale);
    let peripheral_count = if st.cfg.perifericos_dock {
        st.peripherals.len().min(4)
    } else {
        0
    };
    let peripheral_more = if st.peripherals.len() > 4 {
        metrics.peripheral_ring * 0.55 + metrics.peripheral_gap
    } else {
        0.0
    };
    let rest: f32 = st
        .items
        .iter()
        .map(|it| {
            slot_width(
                layout_kind(&it.kind),
                &metrics,
                peripheral_count,
                peripheral_more,
            )
        })
        .sum();
    let max_mag = if st.cfg.magnify {
        st.cfg.magnification
    } else {
        1.0
    };
    let (width, height) = dock_window_size(rest, &metrics, st.scale, max_mag, ww);
    let x = wl + (ww - width) / 2;
    let y = wt + wh - height;
    let surface = macdock_native::LayeredSurface::create(window.hwnd(), width, height)?;
    let canvas = Canvas::from_hdc(surface.dc())?;
    let view = Rc::new(DockRender {
        canvas,
        surface,
        bounds: (x, y, width, height),
    });
    st.window_w = width;
    st.window_h = height;
    st.reflow = Some(view.clone());
    win32::set_window_pos(window.hwnd(), 0, x, y, width, height, 0x0004 | 0x0010);
    Some(view)
}

fn update_game_mode(state: &RefCell<DockState>, window: &LayeredWindow, data_dir: &str) {
    let (mut runtime, cfg, system) = {
        let mut st = state.borrow_mut();
        let Some(runtime) = st.game.take() else {
            return;
        };
        (runtime, st.cfg.clone(), st.taskbar.is_active())
    };
    let previous = crate::game_mode::effects();
    let changed = runtime.update(&cfg.game_mode, system);
    state.borrow_mut().game = Some(runtime);
    if !changed {
        return;
    }
    let current = crate::game_mode::effects();
    let hwnd = window.hwnd();
    if previous.active != current.active {
        window.set_game_no_activate(current.active);
        let st = state.borrow();
        if let Some(island) = &st.island {
            island.set_game_no_activate(current.active);
        }
        if let Some(bar) = &st.menubar {
            bar.set_game_no_activate(current.active);
        }
        drop(st);
        if system {
            sync_hotkey(
                hwnd,
                SPOTLIGHT_HOTKEY,
                spotlight_binding(&cfg, current.active),
                data_dir,
            );
            sync_hotkey(
                hwnd,
                LAUNCHER_HOTKEY,
                launcher_binding(&cfg, current.active),
                data_dir,
            );
            sync_hotkey(
                hwnd,
                GAME_CENTER_HOTKEY,
                current.active.then_some((0x4006, 0x78)),
                data_dir,
            );
        }
    }
    if system && previous.remove_hooks != current.remove_hooks {
        let (keyboard, mouse, gate) = {
            let mut st = state.borrow_mut();
            (
                st.keyboard_hook.take(),
                st.desktop_hook.take(),
                st.full_app_gate.clone(),
            )
        };
        drop((keyboard, mouse));
        if !current.remove_hooks {
            let keyboard = install_keyboard_hook(hwnd, &cfg, gate);
            let mouse = if cfg.desktop_menu {
                let msg = macdock_native::register_window_message("MacDockDesktopMenu");
                install_desktop_hook(hwnd, msg)
            } else {
                None
            };
            let mut st = state.borrow_mut();
            st.keyboard_hook = keyboard;
            st.desktop_hook = mouse;
        }
    }
    if previous.static_glass != current.static_glass {
        let mut layer = state.borrow_mut().glass.take();
        crate::glass_engine::Layer::apply(
            &mut layer,
            &cfg,
            macdock_core::glass::Surface::Dock,
            hwnd,
        );
        let mut st = state.borrow_mut();
        st.glass = layer;
        st.glass_frozen = false;
    }
    let mut st = state.borrow_mut();
    st.game_visibility_dirty |=
        previous.active != current.active || previous.hide_fullscreen != current.hide_fullscreen;
    if current.active {
        st.preview = None;
        st.window_animations = None;
    }
    if previous.pause_updates && !current.pause_updates {
        st.last_pnp_scan = None;
    }
    st.last_cursor = (i32::MIN, i32::MIN);
    st.last_fg = -1;
    st.edge_last = None;
    drop(st);
    if previous.pause_updates != current.pause_updates
        || previous.static_glass != current.static_glass
    {
        crate::widgets::update_game_mode();
    }
    if previous.pause_updates != current.pause_updates {
        crate::player_window::set_game_pause(current.pause_updates);
    }
    macdock_native::post_message(hwnd, 0, 0, 0);
}

fn relayout(state: &mut DockState) {
    let metrics = dock_metrics(state.cfg.icon_size as f32, state.scale);
    let peripheral_count = if state.cfg.perifericos_dock {
        state.peripherals.len().min(4)
    } else {
        0
    };
    let peripheral_more = if state.peripherals.len() > 4 {
        metrics.peripheral_ring * 0.55 + metrics.peripheral_gap
    } else {
        0.0
    };
    let slots: Vec<f32> = state
        .items
        .iter()
        .map(|it| {
            slot_width(
                layout_kind(&it.kind),
                &metrics,
                peripheral_count,
                peripheral_more,
            )
        })
        .collect();
    let kinds: Vec<DockItemKind> = state.items.iter().map(|it| layout_kind(&it.kind)).collect();
    let max_mag = if state.cfg.magnify {
        state.cfg.magnification
    } else {
        1.0
    };
    state.placed = do_layout(
        &slots,
        &kinds,
        state.window_w as f32,
        metrics.ic,
        state.mag_x,
        state.mag,
        max_mag,
    );
}

fn draw_badge(canvas: &Canvas, icon: RectF, n: usize, s: f32) {
    let n = n.min(100);
    let text = if n > 99 {
        "99+".to_string()
    } else {
        n.to_string()
    };
    let font_size = (icon.width * 0.2).max(9.0);
    let (mw, mh) = canvas.draw_text(
        &text,
        FontKind::SemiBold,
        font_size,
        RectF {
            x: icon.x,
            y: icon.y,
            width: icon.width,
            height: icon.height,
        },
        0,
        true,
    );
    let h = mh * 1.05;
    let w = h.max(mw + h * 0.5);
    let r = RectF {
        x: icon.x + icon.width - w * 0.75,
        y: icon.y - h * 0.2,
        width: w,
        height: h,
    };
    canvas.fill_rounded_rect(argb(255, 255, 59, 48), r, h / 2.0);
    let _ = s;
    canvas.draw_text(
        &text,
        FontKind::SemiBold,
        font_size,
        RectF { y: r.y + 0.5, ..r },
        argb(255, 255, 255, 255),
        true,
    );
}

/// `DrawDockBackground` (Dock.cs:4178) exacto: dos sombras, relleno,
/// luz cenital y sombra inferior recortadas, borde y línea superior.
#[allow(clippy::too_many_arguments)] // espejo de DrawDockBackground
fn draw_background_g(
    g: &macdock_native::gdiplus::Graphics,
    canvas: &Canvas,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    light: bool,
    s: f32,
    ic: f32,
) {
    let w = right - left;
    let h = bottom - top;
    if w <= 2.0 || h <= 2.0 {
        return;
    }
    let radius = (ic * 0.34).min(h / 2.0);
    let shadow = |rect: RectF, rad: f32, color: u32| {
        if let (Some(path), Some(brush)) =
            (canvas.rounded_rect_path(rect, rad), Brush::solid(color))
        {
            g.fill_path(&brush, &path);
        }
    };
    shadow(
        RectF {
            x: left + 1.0 * s,
            y: top + 3.0 * s,
            width: w - 2.0 * s,
            height: h + 1.0 * s,
        },
        radius + 1.0 * s,
        argb(if light { 24 } else { 34 }, 0, 0, 0),
    );
    shadow(
        RectF {
            x: left - 2.0 * s,
            y: top + 7.0 * s,
            width: w + 4.0 * s,
            height: h,
        },
        radius + 3.0 * s,
        argb(if light { 12 } else { 18 }, 0, 0, 0),
    );
    let bar = RectF {
        x: left,
        y: top,
        width: w,
        height: h,
    };
    let Some(bar_path) = canvas.rounded_rect_path(bar, radius) else {
        return;
    };
    if let Some(brush) = Brush::solid(if light {
        argb(194, 248, 248, 250)
    } else {
        argb(182, 30, 30, 36)
    }) {
        g.fill_path(&brush, &bar_path);
    }
    let saved = g.save();
    g.set_clip_path(&bar_path, true);
    if let Some(brush) = Brush::solid(argb(if light { 30 } else { 24 }, 255, 255, 255)) {
        g.fill_rectangle_f(&brush, left, top, w, h * 0.42);
    }
    if let Some(brush) = Brush::solid(argb(if light { 12 } else { 30 }, 0, 0, 0)) {
        g.fill_rectangle_f(&brush, left, bottom - h * 0.30, w, h * 0.30);
    }
    g.restore(saved);
    if let Some(pen) = Pen::new(
        if light {
            argb(40, 0, 0, 0)
        } else {
            argb(54, 255, 255, 255)
        },
        (s * 0.8).max(1.0),
    ) {
        g.draw_path(&pen, &bar_path);
    }
    if let Some(pen) = Pen::new(
        if light {
            argb(70, 255, 255, 255)
        } else {
            argb(34, 255, 255, 255)
        },
        (s * 0.7).max(1.0),
    ) {
        let y = top + (1.0f32).max(s * 0.8);
        g.draw_line_f(&pen, left + radius, y, right - radius, y);
    }
}

/// Firma comparable de las entradas (para detectar cambios tras un
/// escaneo PnP sin depender de campos volátiles como last_seen).
fn peripheral_signature(
    entries: &[PeripheralEntry],
) -> Vec<(String, Option<i32>, Option<bool>, bool)> {
    entries
        .iter()
        .map(|e| (e.id.clone(), e.percent, e.charging, e.connected))
        .collect()
}

pub(crate) fn visible_peripherals(
    entries: &[PeripheralEntry],
    cfg: &Config,
) -> Vec<PeripheralEntry> {
    if !cfg.battery_hub {
        return Vec::new();
    }
    entries
        .iter()
        .filter_map(|entry| match cfg.battery_name(&entry.id) {
            Some("") => None,
            Some(name) => Some(PeripheralEntry {
                name: name.to_owned(),
                ..entry.clone()
            }),
            None => Some(entry.clone()),
        })
        .collect()
}

/// Intervalo del temporizador de BatteryHub del juez: 5 min
/// (Dock.cs:2047).
const BATTERY_REFRESH_MS: u128 = 300_000;

/// `SyncBatteryRefresh` (Dock.cs:2083): la batería de periféricos solo
/// se relee si algo la muestra (Dock, Isla, Centro o batería en Isla).
fn battery_wanted(cfg: &Config) -> bool {
    cfg.battery_hub
        && (cfg.perifericos_dock
            || cfg.perifericos_isla
            || cfg.perifericos_centro
            || cfg.isla_bateria)
}

/// Toca reescanear si han pasado 5 min desde el último escaneo.
fn pnp_due(last: Option<std::time::Instant>, now: std::time::Instant) -> bool {
    match last {
        None => true,
        Some(t) => now.duration_since(t).as_millis() >= BATTERY_REFRESH_MS,
    }
}

/// Debounce de reconexión de BatteryHub: 1,5 s desde el último
/// WM_DEVICECHANGE (QueueBatteryReconnect, Dock.cs:2148).
const BATTERY_RECONNECT_MS: u128 = 1500;

fn reconnect_due(at: Option<std::time::Instant>, now: std::time::Instant) -> bool {
    match at {
        None => false,
        Some(t) => now.duration_since(t).as_millis() >= BATTERY_RECONNECT_MS,
    }
}

/// Adquiere el buffer de frame (reutiliza la asignación si el tamaño
/// coincide, limpiándola; si no, la ajusta). Lo devuelto se guarda de
/// nuevo en el scratch tras componer (ver draw_background_layered).
fn acquire_frame(scratch: &mut Vec<u32>, width: i32, height: i32) -> Vec<u32> {
    let mut frame = std::mem::take(scratch);
    let need = (width.max(0) as usize) * (height.max(0) as usize);
    if frame.len() != need {
        frame.clear();
        frame.resize(need, 0);
    } else {
        frame.fill(0);
    }
    frame
}

/// Libera el buffer de frame en reposo: devuelve las páginas al SO
/// (shrink sobre una asignación grande por VirtualAlloc).
fn release_frame_idle(scratch: &mut Vec<u32>) {
    scratch.clear();
    scratch.shrink_to_fit();
}

#[cfg(feature = "test-harness")]
thread_local! {
    static GLASS_BENCH_PAINT: RefCell<Option<[macdock_render::FrameStats; 9]>> =
        const { RefCell::new(None) };
    static GLASS_BENCH_COUNTS: std::cell::Cell<[usize; 6]> =
        const { std::cell::Cell::new([0; 6]) };
}

#[cfg(feature = "test-harness")]
fn record_glass_bench_count(index: usize, amount: usize) {
    GLASS_BENCH_COUNTS.with(|counts| {
        let mut values = counts.get();
        values[index] += amount;
        counts.set(values);
    });
}

#[cfg(feature = "test-harness")]
fn record_glass_bench_paint(index: usize, elapsed: std::time::Duration) {
    GLASS_BENCH_PAINT.with_borrow_mut(|stats| {
        if let Some(stats) = stats {
            stats[index].push(elapsed.as_secs_f64() * 1000.0);
        }
    });
}

/// Fondo en capas del original (DrawDockBackgroundLayered): el cuerpo se
/// pinta en un bitmap PArgb y se copia por columnas (bytes), las tapas se
/// redibujan directas sobre la superficie recortadas a sus regiones.
#[allow(clippy::too_many_arguments)] // espejo de DrawDockBackgroundLayered
fn draw_background_layered(
    canvas: &Canvas,
    surface: Option<&macdock_native::LayeredSurface>,
    cache: &mut Option<BgColumnCache>,
    scratch: &mut Option<BitmapImage>,
    frame_scratch: &mut Vec<u32>,
    used_at: &mut Option<std::time::Instant>,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    light: bool,
    s: f32,
    ic: f32,
    width: i32,
    height: i32,
) {
    let g = canvas.graphics();
    let radius = (ic * 0.34).min((bottom - top) / 2.0);
    let cap = (radius + 8.0 * s).ceil() as i32;
    let x0 = left.floor() as i32 + cap;
    let x1 = right.ceil() as i32 - cap;
    if x1 - x0 >= 2 {
        // Columna cacheada por (top, bottom, light, scale), como BgColumn.
        let key = (top.to_bits(), bottom.to_bits(), light, s.to_bits());
        if !cache.as_ref().is_some_and(|c| {
            (c.top, c.bottom, c.light, c.scale) == key && c.column.len() == height as usize
        }) {
            *cache = (|| {
                let bg = BitmapImage::new_pargb_allocated(width, height)?;
                let bg_g = macdock_native::gdiplus::Graphics::from_image(&bg)?;
                bg_g.set_smoothing_antialias();
                bg_g.set_pixel_offset_high_quality();
                bg_g.set_compositing_high_quality();
                draw_background_g(&bg_g, canvas, 0.0, top, width as f32, bottom, light, s, ic);
                drop(bg_g);
                Some(BgColumnCache {
                    top: key.0,
                    bottom: key.1,
                    light: key.2,
                    scale: key.3,
                    column: bg.read_pargb_column((width / 2).max(0))?,
                })
            })();
        }
        if let Some(BgColumnCache { column, .. }) = cache.as_ref() {
            if let Some(surface) = surface {
                let caps_left = (left - 3.0 * s).floor() as i32 - 2;
                let caps_right = (right + 3.0 * s).ceil() as i32 + 2;
                let band_left = caps_left.clamp(0, width);
                let band_right = caps_right.clamp(band_left, width);
                let band_top = ((top - 2.0 * s).floor() as i32 - 2).clamp(0, height);
                let band_width = band_right - band_left;
                if band_width == 0 || band_top == height {
                    return;
                }
                let mut frame = acquire_frame(frame_scratch, band_width, height - band_top);
                let stride = band_width as usize;
                let body_start = (x0.clamp(band_left, band_right) - band_left) as usize;
                let body_end = (x1.clamp(band_left, band_right) - band_left) as usize;
                for (row, &px) in frame
                    .chunks_exact_mut(stride)
                    .zip(&column[band_top as usize..])
                {
                    row[body_start..body_end].fill(px);
                }
                let mut caps_done = false;
                #[cfg(feature = "test-harness")]
                let allocation_started = std::time::Instant::now();
                let caps_opt = scratch
                    .take()
                    .filter(|b| b.width == width && b.height == height)
                    .or_else(|| BitmapImage::new_pargb_allocated(width, height));
                #[cfg(feature = "test-harness")]
                record_glass_bench_paint(2, allocation_started.elapsed());
                if let Some(caps) = caps_opt.as_ref() {
                    if let (Some(cg), Some(brush)) = (
                        macdock_native::gdiplus::Graphics::from_image(caps),
                        Brush::solid(0),
                    ) {
                        cg.set_smoothing_antialias();
                        cg.set_pixel_offset_high_quality();
                        cg.set_compositing_high_quality();
                        for (rx, rw) in [(caps_left, x0 - caps_left), (x1, caps_right - x1)] {
                            if rw <= 0 {
                                continue;
                            }
                            cg.set_compositing_mode(1);
                            cg.fill_rectangle(&brush, rx, band_top, rw, height - band_top);
                            cg.set_compositing_mode(0);
                            let saved = cg.save();
                            cg.set_clip_rect(rx, 0, rw, height, false);
                            draw_background_g(&cg, canvas, left, top, right, bottom, light, s, ic);
                            cg.restore(saved);
                        }
                        drop(cg);
                        caps_done = [(0, body_start), (body_end, stride)].into_iter().all(
                            |(start, end)| {
                                start == end
                                    || caps.copy_pargb_region(
                                        macdock_native::Rect {
                                            left: band_left + start as i32,
                                            top: band_top,
                                            right: band_left + end as i32,
                                            bottom: height,
                                        },
                                        &mut frame[start..],
                                        stride,
                                    )
                            },
                        );
                        if !caps_done {
                            for row in frame.chunks_exact_mut(stride) {
                                row[..body_start].fill(0);
                                row[body_end..].fill(0);
                            }
                        }
                    }
                }
                *scratch = caps_opt;
                #[cfg(feature = "test-harness")]
                let copy_started = std::time::Instant::now();
                surface.write_argb_region(
                    macdock_native::Rect {
                        left: band_left,
                        top: band_top,
                        right: band_right,
                        bottom: height,
                    },
                    &frame,
                );
                #[cfg(feature = "test-harness")]
                {
                    record_glass_bench_paint(3, copy_started.elapsed());
                    record_glass_bench_count(3, 1);
                    record_glass_bench_count(4, frame.len() * size_of::<u32>());
                }
                *frame_scratch = frame;
                *used_at = Some(std::time::Instant::now());
                if caps_done {
                    return;
                }
                // Respaldo: tapas directas sobre la superficie.
                for (rx, rw) in [(caps_left, x0 - caps_left), (x1, caps_right - x1)] {
                    if rw > 0 {
                        let saved = g.save();
                        g.set_clip_rect(rx, 0, rw, height, false);
                        draw_background_g(g, canvas, left, top, right, bottom, light, s, ic);
                        g.restore(saved);
                    }
                }
                return;
            }
        }
    }
    draw_background_g(g, canvas, left, top, right, bottom, light, s, ic);
}

fn gradient_glyph_back(canvas: &Canvas, r: RectF, c1: u32, c2: u32) {
    let Some(path) = canvas.rounded_rect_path(r, r.width * 0.225) else {
        return;
    };
    let saved = canvas.save();
    canvas.clip_path_intersect(&path);
    // startFill/systemFill (Dock.cs:720, angulo 90): degradado horizontal c1->c2.
    if let Some(grad) = Brush::linear_gradient(
        macdock_native::gdiplus::PointF { x: r.x, y: r.y },
        macdock_native::gdiplus::PointF {
            x: r.x + r.width,
            y: r.y,
        },
        c1,
        c2,
    ) {
        canvas
            .graphics()
            .fill_rectangle_f(&grad, r.x, r.y, r.width, r.height);
    }
    canvas.restore(saved);
}

fn scale_icon(width: i32, height: i32, pixels: &[u32], step: i32) -> Option<BitmapImage> {
    let src = BitmapImage::from_pargb_pixels(width, height, pixels)?;
    let dest = BitmapImage::new_argb_allocated(step, step)?;
    let graphics = macdock_native::gdiplus::Graphics::from_image(&dest)?;
    graphics.set_interpolation_high_quality_bicubic();
    graphics.set_pixel_offset_high_quality();
    graphics.set_smoothing_antialias();
    graphics.set_compositing_high_quality();
    graphics.draw_image_full(&src, (0, 0, step, step));
    drop(graphics);
    Some(dest)
}

fn draw_scaled_icon(canvas: &Canvas, bitmap: &BitmapImage, rect: RectF) {
    canvas.set_interpolation_bilinear();
    canvas.set_pixel_offset_half();
    canvas.graphics().set_compositing_default();
    canvas.draw_image_rect_f(bitmap, rect);
    canvas.set_interpolation_high_quality_bilinear();
    canvas.set_pixel_offset_high_quality();
    canvas.graphics().set_compositing_high_quality();
}

fn draw_direct_icon(canvas: &Canvas, bitmap: &BitmapImage, rect: RectF) {
    canvas.graphics().set_interpolation_high_quality_bicubic();
    canvas.draw_image_rect_f(bitmap, rect);
    canvas.set_interpolation_high_quality_bilinear();
}

fn draw_dock(
    canvas: &Canvas,
    window: &LayeredWindow,
    state: &mut DockState,
    stats: &mut macdock_render::FrameStats,
) {
    #[cfg(feature = "cpu-diagnostics")]
    let _cpu = macdock_native::cpu_diagnostics::Span::enter(
        macdock_native::cpu_diagnostics::Zone::DockPaint,
    );
    #[cfg(feature = "test-harness")]
    crate::glass_engine::trace::count(crate::glass_engine::trace::Event::DockPaint);
    state.icon_bitmaps.cap = if state.scale >= 2.0 && state.mag > 0.0 {
        ICON_CACHE_HOVER_CAP_BYTES
    } else {
        ICON_CACHE_CAP_BYTES
    };
    let started = std::time::Instant::now();
    let metrics = dock_metrics(state.cfg.icon_size as f32, state.scale);
    let s = state.scale;
    let light = state.light;
    let w = state.window_w;
    let h = state.window_h;
    canvas.clear(0, w, h);
    // Modos del lienzo principal en reposo (Dock.cs:3899-3908).
    canvas.graphics().set_pixel_offset_high_quality();
    canvas.graphics().set_compositing_high_quality();
    relayout(state);
    #[cfg(feature = "test-harness")]
    record_glass_bench_paint(4, started.elapsed());
    let top = h as f32 - metrics.bottom_m - metrics.bar_h;
    let bottom = h as f32 - metrics.bottom_m;
    if state.placed.is_empty() {
        return;
    }
    let left = state.placed.first().unwrap().x - metrics.pad_x;
    let right = state.placed.last().unwrap().x + state.placed.last().unwrap().w + metrics.pad_x;

    #[cfg(feature = "test-harness")]
    let background_started = std::time::Instant::now();
    draw_background_layered(
        canvas,
        state
            .reflow
            .as_ref()
            .map(|view| &view.surface)
            .or(window.surface.as_ref()),
        &mut state.bg_column,
        &mut state.caps_scratch,
        &mut state.frame_scratch,
        &mut state.frame_release_at,
        left,
        top,
        right,
        bottom,
        light,
        s,
        metrics.ic,
        w,
        h,
    );
    #[cfg(feature = "test-harness")]
    record_glass_bench_paint(0, background_started.elapsed());
    if let Some(glass) = &mut state.glass {
        #[cfg(feature = "test-harness")]
        let glass_started = std::time::Instant::now();
        let tint = if light { 0xFFF4F4F6 } else { 0xFF232326 };
        let rect = RectF {
            x: left,
            y: top,
            width: right - left,
            height: bottom - top,
        };
        let radius = 18.0 * s;
        let surface = state
            .reflow
            .as_ref()
            .map(|view| &view.surface)
            .or(window.surface.as_ref());
        let copied = state.glass_frozen
            && surface.is_some_and(|target| glass.draw_frozen_dock(target, rect, radius, tint));
        if !copied {
            glass.draw(canvas, rect, radius, tint);
        }
        #[cfg(feature = "test-harness")]
        record_glass_bench_paint(1, glass_started.elapsed());
    }

    let hover_idx = state.hover;
    let now = crate::anim_engine::now_ms();
    let mut hover_top = 0.0f32;
    #[cfg(feature = "test-harness")]
    let icons_started = std::time::Instant::now();
    #[cfg(feature = "test-harness")]
    let mut icon_rescale = std::time::Duration::ZERO;
    for i in 0..state.items.len() {
        let placed = state.placed[i];
        let kind = state.items[i].kind.clone();
        if kind == ItemKind::Separator {
            let sx = placed.x + placed.w / 2.0;
            let unit = state.cfg.icon_size as f32 / 48.0;
            let y0 = top + metrics.pad_y + 7.0 * s * unit;
            let y1 = bottom - metrics.pad_y - 7.0 * s * unit;
            canvas.draw_line(
                if light {
                    argb(46, 0, 0, 0)
                } else {
                    argb(58, 255, 255, 255)
                },
                (s * 0.8).max(1.0),
                sx as i32,
                y0 as i32,
                sx as i32,
                y1 as i32,
            );
            canvas.draw_line(
                if light {
                    argb(60, 255, 255, 255)
                } else {
                    argb(24, 255, 255, 255)
                },
                (s * 0.7).max(1.0),
                (sx + (1.0f32).max(s)) as i32,
                y0 as i32,
                (sx + (1.0f32).max(s)) as i32,
                y1 as i32,
            );
            continue;
        }
        if kind == ItemKind::Peripheral {
            let ring = metrics.peripheral_ring;
            let gap = metrics.peripheral_gap;
            let text_h = if state.cfg.perifericos_porcentaje {
                11.0 * s * (state.cfg.icon_size as f32 / 48.0)
            } else {
                0.0
            };
            let text_gap = if text_h > 0.0 { 2.0 * s } else { 0.0 };
            let total_h = ring + text_gap + text_h;
            let yy = top + (metrics.bar_h - total_h) / 2.0;
            let mut xx = placed.x + gap;
            for entry in state.peripherals.iter().take(3) {
                macdock_battery::ring::draw_ring(
                    canvas,
                    xx,
                    yy,
                    ring,
                    entry,
                    now,
                    light,
                    state.cfg.perifericos_forma,
                    state.cfg.perifericos_color,
                    entry.stale(now),
                );
                if state.cfg.perifericos_porcentaje {
                    let pct_text = entry
                        .display_percent(now)
                        .map(|p| format!("{p}%"))
                        .unwrap_or_else(|| "\u{2014}".to_string());
                    let color = if entry.stale(now) {
                        if light {
                            argb(150, 90, 90, 96)
                        } else {
                            argb(150, 180, 180, 190)
                        }
                    } else if light {
                        argb(255, 40, 40, 44)
                    } else {
                        argb(255, 240, 240, 244)
                    };
                    canvas.draw_text(
                        &pct_text,
                        FontKind::SemiBold,
                        (ring * 0.29).max(7.0),
                        RectF {
                            x: xx,
                            y: yy + ring + text_gap,
                            width: ring,
                            height: text_h + 2.0,
                        },
                        color,
                        true,
                    );
                }
                xx += ring + gap;
            }
            let extra = state.peripherals.len().saturating_sub(3);
            if extra > 0 {
                let more_w = ring * 0.55 + gap;
                canvas.draw_text(
                    &format!("+{extra}"),
                    FontKind::SemiBold,
                    (ring * 0.30).max(7.0),
                    RectF {
                        x: xx,
                        y: yy,
                        width: more_w,
                        height: ring,
                    },
                    if light {
                        argb(150, 80, 80, 88)
                    } else {
                        argb(150, 200, 200, 210)
                    },
                    true,
                );
            }
            if Some(i) == hover_idx {
                hover_top = top + metrics.pad_y;
            }
            continue;
        }
        let size = metrics.ic * placed.scale;
        let ix = placed.x + (placed.w - size) / 2.0;
        // Rebote tras lanzar (BounceSeconds: descargas 0.9 s, resto 1.6 s).
        let bounce = {
            let it = &state.items[i];
            if it.launch_at_ms > 0
                && state.motion_allowed
                && (state.cfg.anim_launch_bounce || it.kind == ItemKind::Downloads)
            {
                let dur = bounce_duration_ms(it) as f64 / 1000.0;
                macdock_dock::layout::bounce_offset(
                    (now - it.launch_at_ms) as f64 / 1000.0,
                    dur,
                    metrics.ic,
                    it.kind == ItemKind::Downloads,
                )
            } else {
                0.0
            }
        };
        let iy = top + metrics.pad_y + metrics.ic - size - bounce;
        let rect = RectF {
            x: ix,
            y: iy,
            width: size,
            height: size,
        };
        match kind {
            ItemKind::Start => {
                gradient_glyph_back(
                    canvas,
                    rect,
                    argb(255, 77, 163, 255),
                    argb(255, 16, 92, 214),
                );
                let q = size * 0.19;
                let gap = size * 0.035;
                let ox = ix + (size - q * 2.0 - gap) / 2.0;
                let oy = iy + (size - q * 2.0 - gap) / 2.0;
                if let Some(w) = Brush::solid(argb(245, 255, 255, 255)) {
                    for (dx, dy) in [
                        (0.0, 0.0),
                        (q + gap, 0.0),
                        (0.0, q + gap),
                        (q + gap, q + gap),
                    ] {
                        canvas
                            .graphics()
                            .fill_rectangle_f(&w, ox + dx, oy + dy, q, q);
                    }
                }
            }
            ItemKind::SystemMenu => {
                gradient_glyph_back(canvas, rect, argb(255, 96, 96, 104), argb(255, 38, 38, 44));
                let q = size * 0.17;
                let gap = size * 0.045;
                let ox = ix + (size - q * 2.0 - gap) / 2.0;
                let oy = iy + (size - q * 2.0 - gap) / 2.0;
                if let Some(w) = Brush::solid(argb(245, 255, 255, 255)) {
                    for (dx, dy) in [
                        (0.0, 0.0),
                        (q + gap, 0.0),
                        (0.0, q + gap),
                        (q + gap, q + gap),
                    ] {
                        canvas
                            .graphics()
                            .fill_rectangle_f(&w, ox + dx, oy + dy, q, q);
                    }
                }
            }
            ItemKind::Launcher => {
                let step = size * 0.20;
                let dot = size * 0.13;
                let brush = if light {
                    argb(255, 28, 28, 32)
                } else {
                    argb(255, 245, 245, 245)
                };
                for ry in 0..3 {
                    for cx in 0..3 {
                        canvas.fill_ellipse_f(
                            brush,
                            ix + size / 2.0 - dot / 2.0 + (cx as f32 - 1.0) * step,
                            iy + size / 2.0 - dot / 2.0 + (ry as f32 - 1.0) * step,
                            dot,
                            dot,
                        );
                    }
                }
            }
            ItemKind::HiddenIcons => {
                let r = RectF {
                    x: ix + size * 0.06,
                    y: iy + size * 0.08,
                    width: size * 0.88,
                    height: size * 0.84,
                };
                let (fill, stroke, ink) = if light {
                    (
                        argb(255, 250, 250, 252),
                        argb(46, 0, 0, 0),
                        argb(255, 30, 30, 34),
                    )
                } else {
                    (
                        argb(255, 54, 54, 60),
                        argb(50, 255, 255, 255),
                        argb(255, 240, 240, 244),
                    )
                };
                canvas.fill_rounded_rect(fill, r, size * 0.22);
                canvas.stroke_rounded_rect(stroke, 1.0, r, size * 0.22);
                canvas.draw_text(
                    "^",
                    FontKind::SemiBold,
                    size * 0.5,
                    RectF {
                        x: ix,
                        y: iy - size * 0.02,
                        width: size,
                        height: size,
                    },
                    ink,
                    true,
                );
            }
            ItemKind::KeyboardLanguage => {
                let r = RectF {
                    x: ix + size * 0.06,
                    y: iy + size * 0.08,
                    width: size * 0.88,
                    height: size * 0.84,
                };
                let (fill, stroke, ink) = if light {
                    (
                        argb(255, 250, 250, 252),
                        argb(46, 0, 0, 0),
                        argb(255, 30, 30, 34),
                    )
                } else {
                    (
                        argb(255, 54, 54, 60),
                        argb(50, 255, 255, 255),
                        argb(255, 240, 240, 244),
                    )
                };
                canvas.fill_rounded_rect(fill, r, size * 0.22);
                canvas.stroke_rounded_rect(stroke, 1.0, r, size * 0.22);
                let short = state.items[i].target.as_str();
                let font = if short.chars().count() > 2 {
                    size * 0.24
                } else {
                    size * 0.32
                };
                canvas.draw_text(
                    if short.is_empty() { "?" } else { short },
                    FontKind::SemiBold,
                    font,
                    RectF {
                        x: ix,
                        y: iy,
                        width: size,
                        height: size,
                    },
                    ink,
                    true,
                );
            }
            ItemKind::Clock => {
                let Some(path) = canvas.rounded_rect_path(rect, size * 0.225) else {
                    continue;
                };
                canvas.fill_path(&path, argb(255, 252, 252, 252));
                canvas.stroke_path(&path, argb(40, 0, 0, 0), (s * 0.6).max(1.0));
                let (_, _, _, dow, hh, mm, _) = win32::local_time();
                let days = [
                    "DOM",
                    "LUN",
                    "MAR",
                    "MI\u{00c9}",
                    "JUE",
                    "VIE",
                    "S\u{00c1}B",
                ];
                let day_text = format!(
                    "{} {}{}",
                    days.get(dow as usize).copied().unwrap_or(""),
                    win32::local_time().2,
                    if state.cfg.clock12h {
                        if hh < 12 {
                            " AM"
                        } else {
                            " PM"
                        }
                    } else {
                        ""
                    }
                );
                let face = if state.cfg.clock12h {
                    let h12 = match hh % 12 {
                        0 => 12,
                        h => h,
                    };
                    format!("{h12}:{mm:02}")
                } else {
                    format!("{hh:02}:{mm:02}")
                };
                canvas.draw_text(
                    &day_text,
                    FontKind::SemiBold,
                    size * 0.155,
                    RectF {
                        x: ix,
                        y: iy + size * 0.08,
                        width: size,
                        height: size * 0.22,
                    },
                    argb(255, 255, 59, 48),
                    true,
                );
                canvas.draw_text(
                    &face,
                    FontKind::SemiBold,
                    size * 0.27,
                    RectF {
                        x: ix,
                        y: iy + size * 0.30,
                        width: size,
                        height: size * 0.36,
                    },
                    argb(255, 28, 28, 30),
                    true,
                );
                if let Some((pct, charging, present)) = macdock_native::sys::system_battery() {
                    if present && pct >= 0 {
                        let bw = size * 0.24;
                        let bh = size * 0.11;
                        let bx = ix + size * 0.2;
                        let by = iy + size * 0.73;
                        let bpath = canvas.rounded_rect_path(
                            RectF {
                                x: bx,
                                y: by,
                                width: bw,
                                height: bh,
                            },
                            bh * 0.25,
                        );
                        if let Some(bpath) = bpath {
                            canvas.stroke_path(&bpath, argb(140, 0, 0, 0), (size * 0.018).max(1.0));
                        }
                        let fill = if pct <= 20 {
                            argb(255, 255, 59, 48)
                        } else if charging {
                            argb(255, 52, 199, 89)
                        } else {
                            argb(255, 60, 60, 64)
                        };
                        canvas.fill_rect(
                            fill,
                            (bx + bw * 0.1) as i32,
                            (by + bh * 0.22) as i32,
                            (bw * 0.8 * pct as f32 / 100.0) as i32,
                            (bh * 0.56) as i32,
                        );
                        canvas.fill_rect(
                            argb(140, 0, 0, 0),
                            (bx + bw) as i32,
                            (by + bh * 0.3) as i32,
                            (bw * 0.07) as i32,
                            (bh * 0.4) as i32,
                        );
                        canvas.draw_text(
                            &format!("{pct}%"),
                            FontKind::Regular,
                            size * 0.13,
                            RectF {
                                x: bx + bw * 1.15,
                                y: by - size * 0.035,
                                width: size * 0.4,
                                height: size * 0.2,
                            },
                            argb(255, 90, 90, 96),
                            false,
                        );
                    }
                }
            }
            _ => {
                // Icono preescalado por pasos de 4 px (DrawIcon).
                if let Some((iw, ih, pixels)) = &state.items[i].icon {
                    if let Some(direct) = state
                        .icons_in_motion
                        .then(|| BitmapImage::from_pargb_pixels(*iw, *ih, pixels))
                        .flatten()
                    {
                        #[cfg(feature = "test-harness")]
                        record_glass_bench_count(5, 1);
                        draw_direct_icon(canvas, &direct, rect);
                    } else {
                        use std::fmt::Write as _;
                        let step = (((size / 4.0).round_ties_even()) as i32 * 4).max(4);
                        let key = &mut state.icon_key;
                        key.clear();
                        let _ = write!(key, "{}|{step}", state.items[i].target);
                        let cached = state.icon_bitmaps.contains(key);
                        #[cfg(feature = "test-harness")]
                        record_glass_bench_count(usize::from(!cached), 1);
                        if !cached {
                            #[cfg(feature = "test-harness")]
                            let scale_started = std::time::Instant::now();
                            if let Some(dest) = scale_icon(*iw, *ih, pixels, step) {
                                let bytes = step as usize * step as usize * size_of::<u32>();
                                #[cfg(feature = "test-harness")]
                                record_glass_bench_count(2, bytes);
                                state.last_icon_insert = Some(std::time::Instant::now());
                                state.icon_bitmaps.insert(key.clone(), dest, bytes);
                            }
                            #[cfg(feature = "test-harness")]
                            {
                                icon_rescale += scale_started.elapsed();
                            }
                        }

                        if let Some(bmp) = state.icon_bitmaps.get(key) {
                            draw_scaled_icon(canvas, bmp, rect);
                        } else if let Some(src) = BitmapImage::from_pargb_pixels(*iw, *ih, pixels) {
                            canvas.graphics().draw_image_full(
                                &src,
                                (ix as i32, iy as i32, size as i32, size as i32),
                            );
                        }
                    }
                } else {
                    // DrawPlaceholder: fondo gris y glifo inicial.
                    if let Some(path) = canvas.rounded_rect_path(rect, size * 0.225) {
                        canvas.fill_path(&path, argb(255, 120, 120, 128));
                    }
                    let name = state.items[i].name.clone();
                    let glyph = name.chars().next().unwrap_or('?').to_string();
                    canvas.draw_text(
                        &glyph,
                        FontKind::SemiBold,
                        size * 0.42,
                        rect,
                        argb(255, 255, 255, 255),
                        true,
                    );
                }
            }
        }
        if Some(i) == hover_idx {
            hover_top = iy;
        }
        let badge = state.items[i].badge;
        if badge > 0 {
            draw_badge(canvas, rect, badge, s);
        }
        if state.items[i].running {
            let unit = state.cfg.icon_size as f32 / 48.0;
            let dr = 2.2 * s * unit;
            let dcx = placed.x + placed.w / 2.0;
            canvas.fill_ellipse_f(
                if light {
                    argb(200, 30, 30, 30)
                } else {
                    argb(220, 255, 255, 255)
                },
                dcx - dr,
                bottom - metrics.pad_y / 2.0 - dr - 0.5 * s,
                dr * 2.0,
                dr * 2.0,
            );
        }
    }
    #[cfg(feature = "test-harness")]
    {
        record_glass_bench_paint(5, icons_started.elapsed());
        record_glass_bench_paint(6, icon_rescale);
    }
    // Tooltip exacto (Render:3989-3998).
    if let Some(hi) = hover_idx {
        if hi < state.items.len() && state.mag > 0.35 && !state.dragging {
            let label = if state.items[hi].kind == ItemKind::Peripheral {
                let step = metrics.peripheral_ring + metrics.peripheral_gap;
                let rel = state.mag_x - (state.placed[hi].x + metrics.peripheral_gap);
                let idx = if step > 0.0 && rel >= 0.0 {
                    (rel / step).floor() as usize
                } else {
                    usize::MAX
                };
                if idx < state.peripherals.len().min(3) {
                    let e = &state.peripherals[idx];
                    format!("{} \u{00b7} {}", e.name, e.status_text(now, true))
                } else {
                    format!("Perif\u{00e9}ricos ({})", state.peripherals.len())
                }
            } else if state.items[hi].kind == ItemKind::Clock {
                let (_, _, _, dow, hh, mm, _) = win32::local_time();
                let days_full = [
                    "domingo",
                    "lunes",
                    "martes",
                    "mi\u{00e9}rcoles",
                    "jueves",
                    "viernes",
                    "s\u{00e1}bado",
                ];
                let months = [
                    "enero",
                    "febrero",
                    "marzo",
                    "abril",
                    "mayo",
                    "junio",
                    "julio",
                    "agosto",
                    "septiembre",
                    "octubre",
                    "noviembre",
                    "diciembre",
                ];
                let (_, mo, d, _, _, _, _) = win32::local_time();
                let time_text = if state.cfg.clock12h {
                    let h12 = match hh % 12 {
                        0 => 12,
                        h => h,
                    };
                    format!("{h12}:{mm:02} {}", if hh < 12 { "a. m." } else { "p. m." })
                } else {
                    format!("{hh:02}:{mm:02}")
                };
                format!(
                    "{} {} de {}, {time_text}",
                    days_full.get(dow as usize).copied().unwrap_or(""),
                    d,
                    months
                        .get((mo as usize).saturating_sub(1))
                        .copied()
                        .unwrap_or("")
                )
            } else {
                state.items[hi].name.clone()
            };
            let font_size = 12.5 * s;
            let (mw, mh) = canvas.draw_text(
                &label,
                FontKind::Regular,
                font_size,
                RectF {
                    x: 0.0,
                    y: 0.0,
                    width: 2000.0,
                    height: 100.0,
                },
                0,
                false,
            );
            let lw = mw + 18.0 * s;
            let lh = mh + 8.0 * s;
            let mut lx = state.placed[hi].x + state.placed[hi].w / 2.0 - lw / 2.0;
            lx = lx.clamp(2.0, (w as f32 - lw - 2.0).max(2.0));
            let ly = (hover_top - lh - 9.0 * s).max(1.0);
            let a =
                ((255.0 * ((state.mag - 0.35) / 0.4).min(1.0)) as i32 / 8 * 8).clamp(0, 255) as u32;
            let ca = a * 235 / 255;
            let rect = RectF {
                x: lx,
                y: ly,
                width: lw,
                height: lh,
            };
            canvas.fill_rounded_rect(
                if light {
                    argb(ca as u8, 250, 250, 252)
                } else {
                    argb(ca as u8, 40, 40, 44)
                },
                rect,
                6.0 * s,
            );
            canvas.stroke_rounded_rect(
                if light {
                    argb((a / 5) as u8, 0, 0, 0)
                } else {
                    argb((a / 4) as u8, 255, 255, 255)
                },
                (s * 0.8).max(1.0),
                rect,
                6.0 * s,
            );
            canvas.draw_text(
                &label,
                FontKind::Regular,
                font_size,
                RectF {
                    x: lx + 9.0 * s,
                    y: ly + 4.0 * s,
                    width: lw,
                    height: lh,
                },
                if light {
                    argb(a as u8, 20, 20, 20)
                } else {
                    argb(a as u8, 240, 240, 242)
                },
                false,
            );
        }
    }
    if let Some(osd) = &state.volume_osd {
        let elapsed = osd.shown.elapsed().as_millis() as u64;
        let duration = osd.duration.as_millis() as u64;
        let alpha = macdock_media::volume::osd_alpha(elapsed, duration);
        if alpha > 0 {
            let pw = 210.0 * s;
            let ph = 34.0 * s;
            let px = (w as f32 - pw - 12.0 * s).max(4.0);
            let py = 5.0 * s;
            let rect = RectF {
                x: px,
                y: py,
                width: pw,
                height: ph,
            };
            canvas.fill_rounded_rect(
                argb((alpha as u32 * 220 / 255) as u8, 30, 30, 34),
                rect,
                10.0 * s,
            );
            let pct = (osd.volume * 100.0).round() as i32;
            let label = if osd.muted {
                format!("{}  Silenciado", osd.name)
            } else {
                format!("{}  {pct}%", osd.name)
            };
            canvas.draw_text(
                &label,
                FontKind::SemiBold,
                11.0 * s,
                RectF {
                    x: px + 10.0 * s,
                    y: py + 5.0 * s,
                    width: pw - 20.0 * s,
                    height: 14.0 * s,
                },
                argb(alpha, 245, 245, 248),
                false,
            );
            let track = RectF {
                x: px + 10.0 * s,
                y: py + 23.0 * s,
                width: pw - 20.0 * s,
                height: 4.0 * s,
            };
            canvas.fill_rounded_rect(
                argb((alpha as u32 * 80 / 255) as u8, 255, 255, 255),
                track,
                2.0 * s,
            );
            let fill = RectF {
                x: track.x,
                y: track.y,
                width: track.width * osd.volume.clamp(0.0, 1.0),
                height: track.height,
            };
            canvas.fill_rounded_rect(argb(alpha, 236, 236, 240), fill, 2.0 * s);
        }
    }
    if state.icons_in_motion {
        #[cfg(feature = "test-harness")]
        let alpha_started = std::time::Instant::now();
        let surface = state
            .reflow
            .as_ref()
            .map(|view| &view.surface)
            .or(window.surface.as_ref());
        if let Some(surface) = surface {
            canvas.graphics().flush();
            surface.clamp_premultiplied_alpha();
        }
        #[cfg(feature = "test-harness")]
        record_glass_bench_paint(8, alpha_started.elapsed());
    }
    stats.push(started.elapsed().as_secs_f64() * 1000.0);
}

fn save_order(state: &DockState, data_dir: &str) {
    let names: Vec<&str> = state
        .items
        .iter()
        .filter_map(|it| it.lnk_name.as_deref())
        .collect();
    let text = names.join("\r\n");
    let _ = std::fs::write(Path::new(data_dir).join("order.txt"), text);
}

fn download_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    !lower.starts_with('~')
        && !lower.starts_with('.')
        && !lower.ends_with(".crdownload")
        && !lower.ends_with(".part")
        && !lower.ends_with(".tmp")
        && !lower.ends_with(".download")
        && !lower.ends_with(".partial")
        && lower != "desktop.ini"
}

fn downloads_folder_for_test() -> String {
    #[cfg(feature = "test-harness")]
    if let Ok(path) = std::env::var("MACDOCK_TEST_DOWNLOADS") {
        return path;
    }
    macdock_native::downloads_folder()
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn taskbar_pins_folder() -> Option<std::path::PathBuf> {
    #[cfg(feature = "test-harness")]
    if let Ok(path) = std::env::var("MACDOCK_TEST_TASKBAR_PINS") {
        return Some(std::path::PathBuf::from(path));
    }
    std::env::var("APPDATA").ok().map(|appdata| {
        std::path::Path::new(&appdata)
            .join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar")
    })
}

fn new_taskbar_pins(
    folder: &std::path::Path,
    seen: &mut std::collections::HashSet<String>,
) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.metadata().map(|m| m.is_file()).unwrap_or(false))
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.to_lowercase().ends_with(".lnk") || !seen.insert(name.clone()) {
                return None;
            }
            Some(entry.path().to_string_lossy().into_owned())
        })
        .collect()
}

fn download_files(folder: &str) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.metadata().map(|m| m.is_file()).unwrap_or(false))
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            download_name(&name).then_some(name)
        })
        .collect()
}

fn move_pin(items: &mut Vec<DockEntry>, from: usize, to: usize) -> bool {
    if from == to
        || !items.get(from).is_some_and(|item| item.lnk_name.is_some())
        || !items.get(to).is_some_and(|item| item.lnk_name.is_some())
    {
        return false;
    }
    let item = items.remove(from);
    items.insert(to, item);
    true
}

fn plan_dock_drop(st: &DockState, x: f32, paths: Vec<String>, ctrl: bool) -> Option<DockDrop> {
    plan_drop_over(&st.items, &st.placed, x, paths, ctrl)
}

fn plan_drop_over(
    items: &[DockEntry],
    placed: &[macdock_dock::layout::PlacedItem],
    x: f32,
    paths: Vec<String>,
    ctrl: bool,
) -> Option<DockDrop> {
    let first = paths.first()?;
    if paths
        .iter()
        .all(|path| pin_extension(Path::new(path)).is_some())
    {
        let at = items
            .iter()
            .zip(placed)
            .filter(|(item, placed)| item.lnk_name.is_some() && x >= placed.x + placed.w / 2.0)
            .count();
        return Some(DockDrop::Pin(paths, at));
    }
    let kinds: Vec<_> = items.iter().map(|item| layout_kind(&item.kind)).collect();
    let item = items.get(hit_index(placed, &kinds, x) as usize)?;
    match item.kind {
        ItemKind::Trash => Some(DockDrop::Recycle(paths)),
        ItemKind::Stack | ItemKind::Downloads => {
            Some(DockDrop::Folder(paths, item.target.clone(), ctrl))
        }
        ItemKind::App if entry_is_explorer(item) => Some(DockDrop::Finder(first.clone())),
        ItemKind::App if !item.target.is_empty() => Some(DockDrop::Launch(
            paths,
            item.target.clone(),
            item.args.clone(),
        )),
        _ => None,
    }
}

fn pin_drop(state: &Rc<RefCell<DockState>>, data_dir: &str, paths: &[String], mut at: usize) {
    let (mut order, cfg, scale, peripherals) = {
        let st = state.borrow();
        (
            st.items
                .iter()
                .filter_map(|item| item.lnk_name.clone())
                .collect::<Vec<_>>(),
            st.cfg.clone(),
            st.scale,
            st.peripherals.clone(),
        )
    };
    let dir = Path::new(data_dir).join("Apps");
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    for path in paths {
        let path = Path::new(path);
        let (Some(ext), Some(stem)) = (pin_extension(path), path.file_stem()) else {
            continue;
        };
        if !path.is_file() {
            continue;
        }
        let suffix = if ext == "exe" { "lnk" } else { &ext };
        let name = format!("{}.{suffix}", stem.to_string_lossy());
        let dest = dir.join(&name);
        let ok = dest.is_file()
            || if ext == "exe" {
                macdock_native::shell_com::create_lnk(&dest, path, None)
            } else {
                std::fs::copy(path, &dest).is_ok()
            };
        if ok {
            order.retain(|existing| !existing.eq_ignore_ascii_case(&name));
            order.insert(at.min(order.len()), name);
            at += 1;
        }
    }
    let _ = std::fs::write(Path::new(data_dir).join("order.txt"), order.join("\r\n"));
    let utilities = state.borrow().utilities.clone();
    let items = load_items(&cfg, data_dir, scale, &peripherals, utilities.as_ref());
    let mut st = state.borrow_mut();
    st.items = items;
    st.last_cursor = (i32::MIN, i32::MIN);
    relayout(&mut st);
}

fn dock_item_anchor(
    state: &DockState,
    index: usize,
    win_x: i32,
    win_y: i32,
    dy: f32,
) -> (i32, i32) {
    let m = dock_metrics(state.cfg.icon_size as f32, state.scale);
    let top = state.window_h as f32 - m.bottom_m - m.bar_h;
    let slide = state.slide * (m.bottom_m + m.bar_h + 8.0 * state.scale);
    let cx = state
        .placed
        .get(index)
        .map(|p| p.x + p.w / 2.0)
        .unwrap_or(state.window_w as f32 / 2.0);
    (
        win_x + cx as i32,
        win_y + (slide + top - dy * state.scale) as i32,
    )
}

fn owns_window(windows: &[Hwnd], foreground: Hwnd, root_owner: impl Fn(Hwnd) -> Hwnd) -> bool {
    if foreground == 0 {
        return false;
    }
    let root = root_owner(foreground);
    windows
        .iter()
        .any(|&hwnd| hwnd == foreground || hwnd == root || root_owner(hwnd) == root)
}

fn root_owner(hwnd: Hwnd) -> Hwnd {
    let root = win32::get_ancestor(hwnd, 2);
    let root = if root == 0 { hwnd } else { root };
    let owner = win32::get_ancestor(root, 3);
    if owner == 0 {
        root
    } else {
        owner
    }
}

fn refresh_language_item(state: &mut DockState) -> bool {
    if crate::game_mode::effects().pause_updates {
        return false;
    }
    let Some((abbrev, name)) = crate::dock_utilities::current_label(state.utilities.as_ref())
    else {
        return false;
    };
    if let Some(item) = state
        .items
        .iter_mut()
        .find(|it| it.kind == ItemKind::KeyboardLanguage)
    {
        if item.target != abbrev || item.name != name {
            item.target = abbrev;
            item.name = name;
            return true;
        }
    }
    false
}

fn activate(state: &mut DockState, index: usize, win_x: i32, win_y: i32, data_dir: &str) {
    let Some(kind) = state.items.get(index).map(|it| it.kind.clone()) else {
        return;
    };
    match kind {
        ItemKind::Start => {
            win32::press_keys(&[0x5B]);
        }
        ItemKind::Launcher => {
            state.open_launcher = true;
        }
        ItemKind::SystemMenu => {
            if state.menubar.is_some() {
                state.open_system_menu = Some(dock_item_anchor(state, index, win_x, win_y, 8.0));
            }
        }
        ItemKind::Clock => {
            state.open_centro = true;
            state.centro_anchor = Some(dock_item_anchor(state, index, win_x, win_y, 6.0));
        }
        ItemKind::Downloads => {
            state.items[index].badge = 0;
            state.open_stack = Some(index);
        }
        ItemKind::Stack => {
            state.open_stack = Some(index);
        }
        ItemKind::Peripheral => {
            state.open_battery = true;
        }
        ItemKind::HiddenIcons => {
            if !crate::game_mode::effects().pause_updates {
                let anchor = dock_item_anchor(state, index, win_x, win_y, 6.0);
                state.taskbar.show_tray(
                    anchor,
                    state.cfg.hide_taskbar,
                    state.cfg.diagnostico,
                    state.full_app,
                );
                state.items[index].name = "Mostrar iconos ocultos".into();
            }
        }
        ItemKind::KeyboardLanguage => {
            if !crate::game_mode::effects().pause_updates {
                state.open_layouts = Some(dock_item_anchor(state, index, win_x, win_y, 6.0));
            }
        }
        ItemKind::Trash => {
            macdock_native::shell_execute_open_args(
                Path::new("explorer.exe"),
                "shell:RecycleBinFolder",
            );
        }
        ItemKind::Separator => {}
        ItemKind::App => {
            let trace = (state.cfg.diagnostico && entry_is_explorer(&state.items[index]))
                .then(|| crate::isolated_diagnostic_dir(data_dir))
                .flatten();
            let record = |text: &str| {
                if let Some(dir) = &trace {
                    crate::write_log_file(&dir.to_string_lossy(), "explorador-dock.txt", text);
                }
            };
            record("clic en Explorador");
            let action = {
                let item = &state.items[index];
                let hwnds = find_item_windows(&state.items, index);
                let fg_owns = !hwnds.is_empty()
                    && owns_window(&hwnds, win32::foreground_window(), root_owner);
                if trace.is_some() {
                    record(&format!(
                        "ventanas={} primer_plano={fg_owns} UseFinder={}",
                        hwnds.len(),
                        state.cfg.use_finder
                    ));
                }
                if item.lnk_path.is_none() && hwnds.is_empty() {
                    AppAction::None
                } else {
                    plan_app_action(item, &hwnds, state.cfg.use_finder, fg_owns)
                }
            };
            match action {
                AppAction::OpenFinder => {
                    record("decisión=Finder interno; solicitud en cola");
                    state.open_finder = true;
                    state.finder_at = None;
                }
                AppAction::LaunchLnk(ref file) | AppAction::LaunchExe { ref file, .. }
                    if trace.is_some() =>
                {
                    let args = match &action {
                        AppAction::LaunchExe { args, .. } => args,
                        _ => "",
                    };
                    record("decisión=lanzar; llamada=ShellExecuteW");
                    let code = macdock_native::shell_execute_open_code(Path::new(file), args);
                    record(&format!("ShellExecuteW retorno={code} éxito={}", code > 32));
                }
                other => {
                    let result = execute_app_action(&other, &mut RealAppBackend);
                    if result
                        && state.motion_allowed
                        && state.cfg.anim_launch_bounce
                        && !entry_is_explorer(&state.items[index])
                        && matches!(other, AppAction::LaunchLnk(_) | AppAction::LaunchExe { .. })
                    {
                        state.items[index].launch_at_ms = crate::anim_engine::now_ms();
                    }
                    if trace.is_some() {
                        record(&format!("decisión={other:?} éxito={result}"));
                    }
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum AppAction {
    OpenFinder,
    LaunchLnk(String),
    LaunchExe { file: String, args: String },
    Minimize(Vec<isize>),
    Focus(Vec<isize>),
    None,
}

fn plan_launch_action(item: &DockEntry) -> AppAction {
    if let Some(lnk) = item.lnk_path.as_ref().filter(|p| !p.is_empty()) {
        AppAction::LaunchLnk(lnk.clone())
    } else if packaged_target(&item.target) {
        AppAction::LaunchExe {
            file: "explorer.exe".into(),
            args: item.target.clone(),
        }
    } else if !item.target.is_empty() {
        AppAction::LaunchExe {
            file: item.target.clone(),
            args: item.args.clone(),
        }
    } else {
        AppAction::None
    }
}

fn packaged_target(target: &str) -> bool {
    target.starts_with(macdock_native::shell_com::PACKAGED_PREFIX)
}

/// Decisión de `Dock.cs:4737-4754 Activate` para una app anclada.
fn plan_app_action(
    item: &DockEntry,
    hwnds: &[isize],
    use_finder: bool,
    foreground_owned: bool,
) -> AppAction {
    if hwnds.is_empty() {
        if entry_is_explorer(item) && use_finder {
            return AppAction::OpenFinder;
        }
        return plan_launch_action(item);
    }
    if foreground_owned {
        AppAction::Minimize(hwnds.to_vec())
    } else {
        AppAction::Focus(hwnds.to_vec())
    }
}

trait AppActionBackend {
    fn open_shell(&mut self, file: &str, args: &str) -> bool;
    fn is_iconic(&self, hwnd: isize) -> bool;
    fn show_window(&mut self, hwnd: isize, cmd: i32);
    fn focus_window(&mut self, hwnd: isize) -> bool;
}

struct RealAppBackend;

impl AppActionBackend for RealAppBackend {
    fn open_shell(&mut self, file: &str, args: &str) -> bool {
        macdock_native::shell_execute_open_args(Path::new(file), args)
    }
    fn is_iconic(&self, hwnd: isize) -> bool {
        win32::is_iconic(hwnd)
    }
    fn show_window(&mut self, hwnd: isize, cmd: i32) {
        win32::show_window(hwnd, cmd);
    }
    fn focus_window(&mut self, hwnd: isize) -> bool {
        win32::focus_window(hwnd)
    }
}

fn execute_app_action(action: &AppAction, backend: &mut dyn AppActionBackend) -> bool {
    match action {
        AppAction::LaunchLnk(lnk) => backend.open_shell(lnk, ""),
        AppAction::LaunchExe { file, args } => backend.open_shell(file, args),
        AppAction::Minimize(hwnds) => {
            for &h in hwnds {
                if !backend.is_iconic(h) {
                    backend.show_window(h, 6);
                }
            }
            true
        }
        AppAction::Focus(hwnds) => {
            let Some(&first) = hwnds.first() else {
                return false;
            };
            let target = hwnds
                .iter()
                .copied()
                .find(|h| !backend.is_iconic(*h))
                .unwrap_or(first);
            if backend.is_iconic(target) {
                backend.show_window(target, 9);
            }
            backend.focus_window(target)
        }
        AppAction::OpenFinder | AppAction::None => false,
    }
}

/// Geometría física del Dock para la puerta visual (x,y,w,h,escala,centroExplorador,centroDescargas).
pub fn dock_geometry(data_dir: &str) -> (i32, i32, i32, i32, f32, i32, i32) {
    let cfg = crate::load_or_create_config(data_dir);
    let (wl, wt, ww, wh, scale) = crate::primary_work();
    let metrics = dock_metrics(cfg.icon_size as f32, scale);
    let utilities = crate::dock_utilities::new_backend();
    let items = load_items(&cfg, data_dir, scale, &[], utilities.as_ref());
    let rest: f32 = items
        .iter()
        .map(|it| slot_width(layout_kind(&it.kind), &metrics, 0, 0.0))
        .sum();
    let max_mag = if cfg.magnify { cfg.magnification } else { 1.0 };
    let (width, height) = dock_window_size(rest, &metrics, scale, max_mag, ww);
    let x = wl + (ww - width) / 2;
    let y = wt + wh - height;
    let slots: Vec<f32> = items
        .iter()
        .map(|it| slot_width(layout_kind(&it.kind), &metrics, 0, 0.0))
        .collect();
    let kinds: Vec<DockItemKind> = items.iter().map(|it| layout_kind(&it.kind)).collect();
    let placed = do_layout(
        &slots,
        &kinds,
        width as f32,
        metrics.ic,
        -1000.0,
        0.0,
        max_mag,
    );
    let center_of = |kind: &ItemKind| -> i32 {
        items
            .iter()
            .position(|it| &it.kind == kind)
            .and_then(|i| placed.get(i))
            .map_or(x + width / 2, |p| x + p.cx as i32)
    };
    let explorer_cx = items
        .iter()
        .position(|it| it.kind == ItemKind::App)
        .and_then(|i| placed.get(i))
        .map_or(x + width / 2, |p| x + p.cx as i32);
    (
        x,
        y,
        width,
        height,
        scale,
        explorer_cx,
        center_of(&ItemKind::Downloads),
    )
}

// ---------- Vista previa DWM (DockPreview.cs) ----------

struct PreviewEntry {
    hwnd: isize,
    title: String,
    tile: (i32, i32, i32, i32),
    minimized: bool,
    has_thumb: bool,
}

struct PreviewUi {
    closed: bool,
    hovered: i32,
    dirty: bool,
    activate: Option<isize>,
}

struct PreviewWin {
    window: LayeredWindow,
    canvas: Canvas,
    item_idx: usize,
    rect: (i32, i32, i32, i32),
    ui: Rc<RefCell<PreviewUi>>,
    thumbs: Vec<Option<dwm::Thumbnail>>,
    entries: Vec<PreviewEntry>,
    sources: usize,
    pad: i32,
    title_h: i32,
    image_h: i32,
    tile_w: i32,
    counter_w: i32,
    pw: i32,
    ph: i32,
}

/// Rect en pantalla del icono (PreviewIcon, Dock.cs:4369, con Rectangle.Round).
fn preview_icon_rect(state: &DockState, idx: usize, x: i32, y: i32) -> Option<(i32, i32, i32)> {
    let metrics = dock_metrics(state.cfg.icon_size as f32, state.scale);
    let placed = state.placed.get(idx)?;
    let size = metrics.ic * placed.scale;
    let top = state.window_h as f32 - metrics.bottom_m - metrics.bar_h;
    let ix = placed.x + (placed.w - size) / 2.0;
    let iy = top + metrics.pad_y + metrics.ic - size;
    Some((
        (x as f32 + ix).round_ties_even() as i32,
        (y as f32 + iy).round_ties_even() as i32,
        size.round_ties_even() as i32,
    ))
}

fn volume_icon_rect(state: &DockState, idx: usize, hwnd: Hwnd) -> Option<Rect> {
    let dock = win32::get_window_rect(hwnd)?;
    let (left, top, size) = preview_icon_rect(state, idx, dock.left, dock.top)?;
    Some(Rect {
        left,
        top,
        right: left + size,
        bottom: top + size,
    })
}

/// ¿Puede abrirse la vista previa para este item? (PreviewHit/PreviewBlocked
/// en su subconjunto con cursor real o guionizado.)
fn preview_target(
    state: &DockState,
    idx: usize,
    x: i32,
    y: i32,
    mx: f32,
    cursor_y: i32,
    real_cursor: bool,
) -> bool {
    if crate::game_mode::effects().active
        || !state.cfg.vista_previa
        || state.dragging
        || state.pressed.is_some()
        || state.stack.is_some()
        || state.menu.is_some()
    {
        return false;
    }
    let Some(item) = state.items.get(idx) else {
        return false;
    };
    if item.kind != ItemKind::App || !item.running {
        return false;
    }
    let Some((rx, ry, rs)) = preview_icon_rect(state, idx, x, y) else {
        return false;
    };
    let py = if real_cursor {
        cursor_y - y
    } else {
        ry - y + rs / 2
    };
    let px = mx;
    px >= (rx - x) as f32 && px < (rx - x + rs) as f32 && py >= ry - y && py < ry - y + rs
}

#[derive(Default)]
struct DockWindowFacts {
    visible: bool,
    owned: bool,
    tool: bool,
    titled: bool,
    icon: bool,
    cloaked: bool,
    sized: bool,
}

impl DockWindowFacts {
    fn accepts(&self) -> bool {
        self.visible
            && !self.owned
            && !self.tool
            && (self.titled || self.icon)
            && !self.cloaked
            && self.sized
    }
}

fn dock_window_eligible(hwnd: isize, own_finder: bool) -> bool {
    if !win32::is_window_visible(hwnd) {
        return false;
    }
    let ex = win32::get_window_long_ptr(hwnd, -20);
    let mut facts = DockWindowFacts {
        visible: true,
        owned: win32::window_owner(hwnd).is_some_and(win32::is_window_visible),
        tool: !own_finder && ex & 0x80 != 0 && ex & 0x40000 == 0,
        titled: !win32::window_text(hwnd).is_empty(),
        icon: false,
        cloaked: dwm::dwm_get_window_attribute_i32(hwnd, 14).unwrap_or(0) != 0,
        sized: win32::get_window_rect(hwnd).is_some_and(|r| r.right > r.left && r.bottom > r.top),
    };
    if !facts.titled && !facts.owned && !facts.tool && !facts.cloaked && facts.sized {
        facts.icon = win32::window_icon(hwnd).is_some();
    }
    facts.accepts()
}

fn explorer_window_class(class: &str) -> bool {
    matches!(class, "CabinetWClass" | "ExploreWClass")
}

fn finder_window_class(class: &str) -> bool {
    class.starts_with("MacDockFinder_")
}

fn assign_running_windows(item: &mut DockEntry, windows: Vec<isize>) -> bool {
    if item.windows == windows {
        return false;
    }
    item.running = !windows.is_empty();
    item.windows = windows;
    true
}

/// Ventanas actuales del item, sin depender de la instantánea de arranque.
fn find_item_windows(items: &[DockEntry], index: usize) -> Vec<isize> {
    let item = &items[index];
    running_windows()
        .into_iter()
        .filter(|window| match matching_pin(items, window) {
            Some(pin) => pin == index,
            None => item.lnk_path.is_none() && window.matches(item),
        })
        .map(|window| window.hwnd)
        .collect()
}

struct PreviewGeom {
    px: i32,
    py: i32,
    pw: i32,
    ph: i32,
    tiles: Vec<(i32, i32, i32, i32)>,
    pad: i32,
    title_h: i32,
    image_h: i32,
    tile_w: i32,
    counter_w: i32,
}

/// Geometría de la vista previa (DockPreview.cs:81-112), pura para probar.
fn preview_geometry(
    sources: usize,
    icon: (i32, i32, i32),
    work: (i32, i32, i32, i32),
    s: f32,
) -> PreviewGeom {
    let (wl, wt, ww, _wh) = work;
    let (ix, iy, isize_) = icon;
    let pad = (10.0 * s).round_ties_even() as i32;
    let gap = (8.0 * s).round_ties_even() as i32;
    let title_h = (27.0 * s).round_ties_even() as i32;
    let image_h = (88.0 * s).round_ties_even() as i32;
    let counter_w = if sources > sources.min(4) {
        (42.0 * s).round_ties_even() as i32
    } else {
        0
    };
    let n = sources.min(4) as i32;
    let spacing = 2 * pad + gap * (n - 1) + counter_w;
    let tile_w = ((152.0 * s).round_ties_even() as i32).min(((ww - spacing) / n).max(1));
    let pw = spacing + tile_w * n;
    let ph = 2 * pad + title_h + image_h;
    let px = wl.max((wl + ww - pw).min(ix + (isize_ - pw) / 2));
    let py = wt.max(iy + 2 - ph);
    let tiles: Vec<(i32, i32, i32, i32)> = (0..n)
        .map(|i| (pad + i * (tile_w + gap), pad, tile_w, title_h + image_h))
        .collect();
    PreviewGeom {
        px,
        py,
        pw,
        ph,
        tiles,
        pad,
        title_h,
        image_h,
        tile_w,
        counter_w,
    }
}

fn open_preview(state: &DockState, idx: usize, x: i32, y: i32) -> Option<PreviewWin> {
    let item = state.items.get(idx)?;
    let s = state.scale;
    let app_name = if item.name.is_empty() {
        Path::new(&item.target)
            .file_stem()
            .map(|v| v.to_string_lossy().into_owned())
            .unwrap_or_default()
    } else {
        item.name.clone()
    };
    let hwnds = if item.windows.is_empty() {
        find_item_windows(&state.items, idx)
    } else {
        item.windows.clone()
    };
    let mut seen: Vec<isize> = Vec::new();
    for h in &hwnds {
        if !seen.contains(h)
            && win32::is_window_visible(*h)
            && dwm::dwm_get_window_attribute_i32(*h, 14).unwrap_or(0) == 0
        {
            seen.push(*h);
        }
    }
    if seen.is_empty() {
        return None;
    }
    let sources = seen.len();
    let (wl, wt, ww, wh2, _scale) = crate::primary_work();
    let (ix, iy, isize_) = preview_icon_rect(state, idx, x, y)?;
    let geom = preview_geometry(sources, (ix, iy, isize_), (wl, wt, ww, wh2), s);
    let PreviewGeom {
        px,
        py,
        pw,
        ph,
        tiles,
        pad,
        title_h,
        image_h,
        tile_w,
        counter_w,
    } = geom;
    let entries: Vec<PreviewEntry> = seen
        .iter()
        .take(4)
        .zip(tiles.iter())
        .map(|(h, tile)| {
            let title = win32::window_text(*h as Hwnd);
            PreviewEntry {
                hwnd: *h,
                title: if title.is_empty() {
                    app_name.clone()
                } else {
                    title
                },
                tile: *tile,
                minimized: win32::is_iconic(*h),
                has_thumb: false,
            }
        })
        .collect();
    if entries.is_empty() {
        return None;
    }
    let ui = Rc::new(RefCell::new(PreviewUi {
        closed: false,
        hovered: -1,
        dirty: false,
        activate: None,
    }));
    let ui_handler = ui.clone();
    let tiles_handler = tiles.clone();
    let entries_handler: Vec<isize> = entries.iter().map(|e| e.hwnd).collect();
    let window = LayeredWindow::create(
        "MacDockPreview",
        &format!("Vista previa de {app_name}"),
        px,
        py,
        pw,
        ph,
        Box::new(move |_hwnd, msg, w, l| {
            let mut ui = ui_handler.try_borrow_mut().ok()?;
            let px = (l & 0xFFFF) as i16 as i32;
            let py = ((l >> 16) & 0xFFFF) as i16 as i32;
            match msg {
                WM_CLOSE => {
                    ui.closed = true;
                    Some(0)
                }
                WM_MOUSEMOVE => {
                    let hit = tiles_handler
                        .iter()
                        .position(|(tx, ty, tw, th)| {
                            px >= *tx && px < tx + tw && py >= *ty && py < ty + th
                        })
                        .map(|i| i as i32)
                        .unwrap_or(-1);
                    if hit != ui.hovered {
                        ui.hovered = hit;
                        ui.dirty = true;
                    }
                    Some(0)
                }
                WM_LBUTTONUP => {
                    if let Some(i) = tiles_handler.iter().position(|(tx, ty, tw, th)| {
                        px >= *tx && px < tx + tw && py >= *ty && py < ty + th
                    }) {
                        ui.activate = Some(entries_handler[i]);
                    }
                    let _ = w;
                    Some(0)
                }
                _ => None,
            }
        }),
    )?;
    let dc = window.dc()?;
    let canvas = Canvas::from_hdc(dc)?;
    window.show_no_activate();
    let mut pw_win = PreviewWin {
        window,
        canvas,
        item_idx: idx,
        rect: (px, py, pw, ph),
        ui,
        thumbs: entries.iter().map(|_| None).collect(),
        entries,
        sources,
        pad,
        title_h,
        image_h,
        tile_w,
        counter_w,
        pw,
        ph,
    };
    draw_preview(&pw_win, state);
    // Opacity 0,97 del formulario (DockPreview.cs:67): alfa constante 247.
    pw_win.window.present(px, py, 247);
    // Miniaturas DWM (RegisterThumbnail, DockPreview.cs:133).
    for i in 0..pw_win.entries.len() {
        if pw_win.entries[i].minimized {
            continue;
        }
        let src = pw_win.entries[i].hwnd;
        let Some(thumb) = dwm::Thumbnail::register(pw_win.window.hwnd(), src) else {
            continue;
        };
        let Some((sw, sh)) = thumb.source_size() else {
            continue;
        };
        if sw < 2 || sh < 2 {
            continue;
        }
        let factor = (((pw_win.tile_w - 8) as f64) / sw as f64)
            .min(((pw_win.image_h - 8) as f64) / sh as f64);
        let w = ((factor * sw as f64) as i32).max(1);
        let h = ((factor * sh as f64) as i32).max(1);
        let (tx, ty, tw, _th) = pw_win.entries[i].tile;
        let dx = tx + (tw - w) / 2;
        let dy = ty + (pw_win.image_h - h) / 2;
        thumb.update(&dwm::ThumbnailProps {
            dest: Rect {
                left: dx,
                top: dy,
                right: dx + w,
                bottom: dy + h,
            },
            source: Rect {
                left: 0,
                top: 0,
                right: sw,
                bottom: sh,
            },
            opacity: 255,
            visible: true,
            source_client_area_only: false,
        });
        pw_win.entries[i].has_thumb = true;
        pw_win.thumbs[i] = Some(thumb);
    }
    Some(pw_win)
}

fn draw_preview(p: &PreviewWin, state: &DockState) {
    let canvas = &p.canvas;
    let s = state.scale;
    canvas.clear(0, p.pw, p.ph);
    let radius = ((12.0 * s).round_ties_even() as i32).max(2) as f32;
    canvas.fill_rounded_rect(
        argb(255, 32, 32, 36),
        RectF {
            x: 0.0,
            y: 0.0,
            width: p.pw as f32,
            height: p.ph as f32,
        },
        radius,
    );
    let title_icon = ((14.0 * s).round_ties_even() as i32).max(12);
    let title_pad = ((6.0 * s).round_ties_even() as i32).max(4);
    let src_bmp = state.items[p.item_idx]
        .icon
        .as_ref()
        .and_then(|(iw, ih, px)| BitmapImage::from_pargb_pixels(*iw, *ih, px));
    let hovered = p.ui.borrow().hovered;
    canvas.set_interpolation_bilinear();
    for (i, entry) in p.entries.iter().enumerate() {
        let (tx, ty, tw, th) = entry.tile;
        canvas.fill_rect(argb(255, 18, 18, 21), tx + 1, ty + 1, tw - 2, p.image_h - 1);
        if hovered == i as i32 {
            canvas.stroke_rounded_rect(
                argb(255, 168, 168, 178),
                1.0,
                RectF {
                    x: tx as f32,
                    y: ty as f32,
                    width: tw as f32,
                    height: th as f32,
                },
                0.0,
            );
        }
        if !entry.has_thumb {
            if let Some(src) = &src_bmp {
                let size = title_icon * 2;
                let y = ty + (p.image_h - size - if entry.minimized { p.title_h } else { 0 }) / 2;
                canvas.draw_image_rect_f(
                    src,
                    RectF {
                        x: (tx + (tw - size) / 2) as f32,
                        y: y as f32,
                        width: size as f32,
                        height: size as f32,
                    },
                );
                if entry.minimized {
                    canvas.draw_text_named(
                        "Minimizada",
                        "Segoe UI",
                        12.0 * s,
                        RectF {
                            x: tx as f32,
                            y: (y + size) as f32,
                            width: tw as f32,
                            height: p.title_h as f32,
                        },
                        argb(255, 220, 220, 220),
                        true,
                        true,
                    );
                }
            }
        }
        let mut title_x = tx + title_pad;
        if let Some(src) = &src_bmp {
            canvas.draw_image_rect_f(
                src,
                RectF {
                    x: title_x as f32,
                    y: (ty + p.image_h + (p.title_h - title_icon) / 2) as f32,
                    width: title_icon as f32,
                    height: title_icon as f32,
                },
            );
        }
        title_x += title_icon + title_pad;
        canvas.draw_text_named(
            &entry.title,
            "Segoe UI",
            12.0 * s,
            RectF {
                x: title_x as f32,
                y: (ty + p.image_h) as f32,
                width: ((tx + tw) - title_x - title_pad).max(1) as f32,
                height: p.title_h as f32,
            },
            argb(255, 255, 255, 255),
            false,
            true,
        );
    }
    if p.counter_w != 0 {
        canvas.draw_text_named(
            &format!("+{}", p.sources - p.entries.len()),
            "Segoe UI",
            12.0 * s,
            RectF {
                x: (p.pw - p.pad - p.counter_w) as f32,
                y: p.pad as f32,
                width: p.counter_w as f32,
                height: p.image_h as f32,
            },
            argb(255, 255, 255, 255),
            true,
            true,
        );
    }
    canvas.set_interpolation_high_quality_bilinear();
}

// ---------- Pila (Stack.cs) ----------

struct StackEntry {
    path: String,
    name: String,
    dir: bool,
    group: String,
    rect: (f32, f32, f32, f32),
    time_secs: i64,
}

struct StackLevel {
    folders: Vec<String>,
    by_date: bool,
    title: String,
}

struct StackWin {
    window: LayeredWindow,
    item_idx: usize,
    ui: Rc<RefCell<StackState>>,
}

struct StackState {
    entries: Vec<StackEntry>,
    icons: HashMap<String, BitmapImage>,
    content_h: f32,
    scroll: f32,
    hover: i32,
    filter: String,
    title: String,
    folders: Vec<String>,
    by_date: bool,
    history: Vec<StackLevel>,
    closed: bool,
    dirty: bool,
    alt_down: bool,
    dragging_bar: bool,
    bar_start_y: f32,
    bar_start_scroll: f32,
    down_idx: i32,
    down_pt: (f32, f32),
    dragging_out: bool,
    s: f32,
    light: bool,
    width: i32,
    height: i32,
    group_counts: HashMap<String, usize>,
    open_btn: (f32, f32, f32, f32),
    back_btn: (f32, f32, f32, f32),
    quicklook: Option<String>,
    ctx_request: Option<(usize, i32, i32)>,
    ctx_open: bool,
}

const STACK_DATE_GROUPS: [&str; 5] = ["Hoy", "Ayer", "Esta semana", "Este mes", "Antes"];
const STACK_GROUPS: &[(&str, &[&str])] = &[
    ("Carpetas", &[]),
    ("Accesos directos", &[".lnk", ".url"]),
    (
        "Documentos",
        &[
            ".pdf", ".doc", ".docx", ".xls", ".xlsx", ".ppt", ".pptx", ".txt", ".csv", ".tsv",
            ".md", ".odt", ".rtf",
        ],
    ),
    (
        "Imagenes",
        &[
            ".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp", ".svg", ".heic", ".ico", ".psd",
            ".ai",
        ],
    ),
    (
        "Videos y audio",
        &[
            ".mp4", ".mov", ".mkv", ".avi", ".webm", ".mp3", ".wav", ".ogg", ".m4a", ".flac",
        ],
    ),
    (
        "Comprimidos e instaladores",
        &[".zip", ".rar", ".7z", ".exe", ".msi", ".apk", ".iso"],
    ),
    (
        "Codigo y scripts",
        &[
            ".ps1",
            ".cmd",
            ".bat",
            ".py",
            ".js",
            ".ts",
            ".sql",
            ".yml",
            ".yaml",
            ".json",
            ".code-workspace",
            ".html",
            ".css",
            ".sh",
            ".env",
            ".xml",
        ],
    ),
    ("Otros", &[]),
];

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn stack_utc_offset_secs() -> i64 {
    let (y, mo, d, _, hh, mm, ss) = win32::local_time();
    let (uy, umo, ud, _, uh, umi, us) = win32::system_time_utc();
    let local = days_from_civil(y as i64, mo as i64, d as i64) * 86400
        + hh as i64 * 3600
        + mm as i64 * 60
        + ss as i64;
    let utc = days_from_civil(uy as i64, umo as i64, ud as i64) * 86400
        + uh as i64 * 3600
        + umi as i64 * 60
        + us as i64;
    local - utc
}

fn stack_date_group(t_secs: i64, today_days: i64, offset: i64) -> String {
    let d = (t_secs + offset).div_euclid(86400);
    if d >= today_days {
        "Hoy".into()
    } else if d >= today_days - 1 {
        "Ayer".into()
    } else if d >= today_days - 7 {
        "Esta semana".into()
    } else if d >= today_days - 30 {
        "Este mes".into()
    } else {
        "Antes".into()
    }
}

fn stack_group_of(path: &str, dir: bool) -> String {
    if dir {
        return "Carpetas".into();
    }
    let ext = Path::new(path)
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy().to_lowercase()))
        .unwrap_or_default();
    for (name, exts) in STACK_GROUPS {
        if exts.contains(&ext.as_str()) {
            return (*name).into();
        }
    }
    "Otros".into()
}

fn stack_load_entries(folders: &[String], by_date: bool) -> Vec<StackEntry> {
    use std::collections::HashSet;
    use std::os::windows::fs::MetadataExt;
    let mut entries: Vec<StackEntry> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let offset = stack_utc_offset_secs();
    let (ty, tmo, td, _, _, _, _) = win32::local_time();
    let today_days = days_from_civil(ty as i64, tmo as i64, td as i64);
    for d in folders {
        if d.is_empty() || !Path::new(d).is_dir() {
            continue;
        }
        let Ok(rd) = std::fs::read_dir(d) else {
            continue;
        };
        for entry in rd.flatten() {
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            let attrs = meta.file_attributes();
            if attrs & (0x2 | 0x4) != 0 {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.eq_ignore_ascii_case("desktop.ini") {
                continue;
            }
            let dir = meta.is_dir();
            let lower = name.to_lowercase();
            if lower.ends_with(".crdownload") || lower.ends_with(".part") || lower.ends_with(".tmp")
            {
                continue;
            }
            let ext = Path::new(&name)
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            let shown = if dir {
                name.clone()
            } else if ext == "lnk" || ext == "url" {
                Path::new(&name)
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| name.clone())
            } else {
                name.clone()
            };
            if !seen.insert(format!("{shown}|{dir}")) {
                continue;
            }
            let to_secs = |t: std::io::Result<std::time::SystemTime>| -> i64 {
                t.ok()
                    .and_then(|v| v.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_secs() as i64)
            };
            let t_secs = if by_date {
                let c = to_secs(meta.created());
                let w = to_secs(meta.modified());
                c.max(w)
            } else {
                0
            };
            let group = if by_date {
                stack_date_group(t_secs, today_days, offset)
            } else {
                stack_group_of(&entry.path().to_string_lossy(), dir)
            };
            entries.push(StackEntry {
                path: entry.path().to_string_lossy().into_owned(),
                name: shown,
                dir,
                group,
                rect: (0.0, 0.0, 0.0, 0.0),
                time_secs: t_secs,
            });
        }
    }
    if by_date {
        entries.sort_by_key(|e| std::cmp::Reverse(e.time_secs));
        entries.truncate(300);
        entries.sort_by(|a, b| {
            let ga = STACK_DATE_GROUPS
                .iter()
                .position(|g| *g == a.group)
                .unwrap_or(5);
            let gb = STACK_DATE_GROUPS
                .iter()
                .position(|g| *g == b.group)
                .unwrap_or(5);
            ga.cmp(&gb).then(b.time_secs.cmp(&a.time_secs))
        });
    } else {
        entries.sort_by(|a, b| {
            let ga = STACK_GROUPS
                .iter()
                .position(|(n, _)| *n == a.group)
                .unwrap_or(usize::MAX);
            let gb = STACK_GROUPS
                .iter()
                .position(|(n, _)| *n == b.group)
                .unwrap_or(usize::MAX);
            ga.cmp(&gb)
                .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
    }
    entries
}

fn stack_load_icons(entries: &[StackEntry]) -> HashMap<String, BitmapImage> {
    let mut map: HashMap<String, BitmapImage> = HashMap::new();
    for e in entries {
        if map.contains_key(&e.path) {
            continue;
        }
        let ext = Path::new(&e.path)
            .extension()
            .map(|v| format!(".{}", v.to_string_lossy().to_lowercase()))
            .unwrap_or_default();
        let thumb = matches!(
            ext.as_str(),
            ".png" | ".jpg" | ".jpeg" | ".webp" | ".gif" | ".bmp" | ".mp4" | ".mov"
        );
        if let Some((iw, ih, px)) =
            macdock_native::shell_com::shell_icon(&e.path, 64, if thumb { 0 } else { 4 })
        {
            if let Some(bmp) = BitmapImage::from_pargb_pixels(iw, ih, &px) {
                map.insert(e.path.clone(), bmp);
            }
        }
    }
    map
}

impl StackState {
    fn pad(&self) -> f32 {
        14.0 * self.s
    }
    fn cell_w(&self) -> f32 {
        96.0 * self.s
    }
    fn cell_h(&self) -> f32 {
        100.0 * self.s
    }
    fn icon_sz(&self) -> f32 {
        50.0 * self.s
    }
    fn header_h(&self) -> f32 {
        50.0 * self.s
    }
    fn group_h(&self) -> f32 {
        28.0 * self.s
    }
    fn view_h(&self) -> f32 {
        self.height as f32 - self.header_h()
    }
    fn visible(&self) -> Vec<usize> {
        if self.filter.is_empty() {
            (0..self.entries.len()).collect()
        } else {
            let f = self.filter.to_lowercase();
            self.entries
                .iter()
                .enumerate()
                .filter(|(_, e)| e.name.to_lowercase().contains(&f))
                .map(|(i, _)| i)
                .collect()
        }
    }
    fn arrange(&mut self) {
        let cols = (((self.width as f32 - self.pad() * 2.0) / self.cell_w()) as i32).max(1);
        let mut y = 0.0f32;
        let mut group: Option<String> = None;
        let mut col = 0i32;
        self.group_counts.clear();
        for e in self.entries.iter_mut() {
            e.rect = (0.0, 0.0, 0.0, 0.0);
        }
        for idx in self.visible() {
            let gname = self.entries[idx].group.clone();
            if group.as_deref() != Some(gname.as_str()) {
                if group.is_some() {
                    y += self.cell_h();
                }
                group = Some(gname.clone());
                col = 0;
                y += self.group_h();
            } else if col == cols {
                col = 0;
                y += self.cell_h();
            }
            *self.group_counts.entry(gname).or_insert(0) += 1;
            let x = self.pad() + col as f32 * self.cell_w();
            self.entries[idx].rect = (x, y, self.cell_w(), self.cell_h());
            col += 1;
        }
        self.content_h = if group.is_none() {
            40.0 * self.s
        } else {
            y + self.cell_h()
        };
    }
    fn load_level(&mut self, folders: Vec<String>, by_date: bool, title: String) {
        self.folders = folders;
        self.by_date = by_date;
        self.title = title;
        self.filter.clear();
        self.scroll = 0.0;
        self.hover = -1;
        self.entries = stack_load_entries(&self.folders, by_date);
        self.icons = stack_load_icons(&self.entries);
        self.arrange();
        self.dirty = true;
    }
    fn enter_folder(&mut self, folder: String) {
        let level = StackLevel {
            folders: self.folders.clone(),
            by_date: self.by_date,
            title: self.title.clone(),
        };
        self.history.push(level);
        let title = Path::new(folder.trim_end_matches('\\'))
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.load_level(vec![folder], false, title);
    }
    fn go_back(&mut self) {
        if let Some(l) = self.history.pop() {
            self.load_level(l.folders, l.by_date, l.title);
        }
    }
    fn hit(&self, px: f32, py: f32) -> i32 {
        if py < self.header_h() {
            return -1;
        }
        let cy = py - self.header_h() + self.scroll;
        for (i, e) in self.entries.iter().enumerate() {
            if e.rect.2 > 0.0
                && px >= e.rect.0
                && px < e.rect.0 + e.rect.2
                && cy >= e.rect.1
                && cy < e.rect.1 + e.rect.3
            {
                return i as i32;
            }
        }
        -1
    }
    fn thumb_rect(&self) -> (f32, f32, f32, f32) {
        let view = self.view_h();
        if self.content_h <= view {
            return (0.0, 0.0, 0.0, 0.0);
        }
        let bar_h = (30.0 * self.s).max(view * view / self.content_h);
        let bar_y = self.header_h() + (view - bar_h) * (self.scroll / (self.content_h - view));
        (
            self.width as f32 - 12.0 * self.s,
            bar_y,
            12.0 * self.s,
            bar_h,
        )
    }
}

fn draw_stack(canvas: &Canvas, st: &StackState, pw: i32, ph: i32) {
    let s = st.s;
    let light = st.light;
    let fg = if light {
        argb(255, 28, 28, 30)
    } else {
        argb(255, 236, 236, 240)
    };
    let sub = if light {
        argb(255, 110, 110, 118)
    } else {
        argb(255, 150, 150, 160)
    };
    canvas.graphics().set_interpolation_high_quality_bicubic();
    // TextRenderingHint.ClearTypeGridFit = 5 (Stack.cs:580; el 4 es
    // AntiAlias): la pila se pinta sobre el DC real de su ventana,
    // donde ClearType sí rasteriza con franjas.
    canvas.graphics().set_text_rendering_hint(5);
    canvas.clear(0, pw, ph);
    canvas.fill_rounded_rect(
        if light {
            argb(255, 246, 246, 248)
        } else {
            argb(255, 32, 32, 36)
        },
        RectF {
            x: 0.0,
            y: 0.0,
            width: pw as f32,
            height: ph as f32,
        },
        (8.0 * s).max(2.0),
    );
    if !st.history.is_empty() {
        let bb = (st.pad() - 4.0 * s, 10.0 * s, 26.0 * s, 28.0 * s);
        if let Some(pen) = Pen::new(fg, 2.0 * s) {
            let cx = bb.0 + 12.0 * s;
            let cy = bb.1 + 14.0 * s;
            let d = 5.0 * s;
            canvas
                .graphics()
                .draw_line_f(&pen, cx + d / 2.0, cy - d, cx - d / 2.0, cy);
            canvas
                .graphics()
                .draw_line_f(&pen, cx - d / 2.0, cy, cx + d / 2.0, cy + d);
        }
    }

    let tx = st.pad() + if st.history.is_empty() { 0.0 } else { 24.0 * s };
    canvas.draw_text_named_default(
        &st.title,
        "Inter SemiBold",
        15.0 * s,
        RectF {
            x: tx,
            y: 13.0 * s,
            width: 150.0 * s,
            height: 24.0 * s,
        },
        fg,
        false,
        false,
        true,
    );
    let hint = if st.filter.is_empty() {
        "Escribe para buscar".to_string()
    } else {
        format!("Buscar: {}", st.filter)
    };
    // DrawString(x, y) de .NET: formato por defecto, sin rect.
    canvas.draw_text_named_point(
        &hint,
        "Inter",
        12.0 * s,
        st.pad() + (if st.history.is_empty() { 110.0 } else { 190.0 }) * s,
        16.0 * s,
        if st.filter.is_empty() { sub } else { fg },
    );
    let ob = st.open_btn;
    canvas.fill_rounded_rect(
        if light {
            argb(255, 225, 225, 230)
        } else {
            argb(255, 55, 55, 62)
        },
        RectF {
            x: ob.0,
            y: ob.1,
            width: ob.2,
            height: ob.3,
        },
        6.0 * s,
    );
    canvas.draw_text_named_point(
        "Abrir en el Explorador",
        "Inter",
        12.0 * s,
        ob.0 + 8.0 * s,
        ob.1 + 5.0 * s,
        fg,
    );
    if let Some(pen) = Pen::new(
        if light {
            argb(30, 0, 0, 0)
        } else {
            argb(40, 255, 255, 255)
        },
        1.0,
    ) {
        canvas.graphics().draw_line_f(
            &pen,
            st.pad(),
            st.header_h() - 2.0,
            pw as f32 - st.pad(),
            st.header_h() - 2.0,
        );
    }
    let saved = canvas.save();
    canvas.graphics().set_clip_rect(
        0,
        st.header_h() as i32,
        pw,
        ph - st.header_h() as i32,
        false,
    );
    let hov = if light {
        argb(28, 0, 0, 0)
    } else {
        argb(36, 255, 255, 255)
    };
    let mut group: Option<String> = None;
    let visible = st.visible();
    // nf.Height (fuente de nombres) x 2.1, como Stack.cs:644.
    let name_h = canvas.measure_line_height("Inter", 11.5 * s) * 2.1;
    for idx in visible {
        let e = &st.entries[idx];
        if e.rect.2 <= 0.0 {
            continue;
        }
        let dy = st.header_h() - st.scroll;
        if group.as_deref() != Some(e.group.as_str()) {
            group = Some(e.group.clone());
            let count = st.group_counts.get(&e.group).copied().unwrap_or(0);
            canvas.draw_text_named_point(
                &format!("{}  ({count})", e.group),
                "Inter SemiBold",
                12.0 * s,
                st.pad() + 4.0 * s,
                e.rect.1 - st.group_h() + 6.0 * s + dy,
                sub,
            );
        }
        if e.rect.1 + e.rect.3 < st.scroll || e.rect.1 > st.scroll + ph as f32 {
            continue;
        }
        if st.hover == idx as i32 {
            canvas.fill_rounded_rect(
                hov,
                RectF {
                    x: e.rect.0 + 3.0 * s,
                    y: e.rect.1 + 3.0 * s + dy,
                    width: e.rect.2 - 6.0 * s,
                    height: e.rect.3 - 6.0 * s,
                },
                8.0 * s,
            );
        }
        let ir = (
            e.rect.0 + (e.rect.2 - st.icon_sz()) / 2.0,
            e.rect.1 + 8.0 * s,
            st.icon_sz(),
            st.icon_sz(),
        );
        match st.icons.get(&e.path) {
            Some(ic) => {
                let k = (st.icon_sz() / ic.width as f32).min(st.icon_sz() / ic.height as f32);
                let w = ic.width as f32 * k;
                let h = ic.height as f32 * k;
                canvas.draw_image_rect_f(
                    ic,
                    RectF {
                        x: ir.0 + (st.icon_sz() - w) / 2.0,
                        y: ir.1 + (st.icon_sz() - h) + dy,
                        width: w,
                        height: h,
                    },
                );
            }
            None => {
                canvas.fill_rounded_rect(
                    hov,
                    RectF {
                        x: ir.0 + 6.0 * s,
                        y: ir.1 + 6.0 * s + dy,
                        width: ir.2 - 12.0 * s,
                        height: ir.3 - 12.0 * s,
                    },
                    6.0 * s,
                );
            }
        }
        canvas.draw_text_named_default(
            &e.name,
            "Inter",
            11.5 * s,
            RectF {
                x: e.rect.0 + 4.0 * s,
                y: ir.1 + ir.3 + 5.0 * s + dy,
                width: e.rect.2 - 8.0 * s,
                height: name_h,
            },
            fg,
            true,
            false,
            false,
        );
    }
    canvas.restore(saved);
    if !st.filter.is_empty() && st.group_counts.is_empty() {
        canvas.draw_text_named_point(
            &format!("Nada coincide con \"{}\"", st.filter),
            "Inter",
            13.0 * s,
            st.pad(),
            st.header_h() + 16.0 * s,
            sub,
        );
    }
    let view = ph as f32 - st.header_h();
    if st.content_h > view {
        let (bx, by, bw, bh) = st.thumb_rect();
        canvas.fill_rounded_rect(
            if light {
                argb(70, 0, 0, 0)
            } else {
                argb(80, 255, 255, 255)
            },
            RectF {
                x: bx,
                y: by + 3.0 * s,
                width: bw,
                height: (bh - 6.0 * s).max(1.0),
            },
            3.0 * s,
        );
    }
}

/// Acciones del menú contextual de una entrada de la pila
/// (OnMouseUp derecho, Stack.cs:527-537).
#[derive(Clone, Copy, Debug, PartialEq)]
enum StackCtxAction {
    Open,
    QuickLook,
    ExplorerDir,
    Reveal,
    CopyPath,
}

fn stack_ctx_items(is_dir: bool) -> Vec<(crate::context_menu::CtxItem, StackCtxAction)> {
    use crate::context_menu::CtxItem;
    let mut rows = vec![
        (CtxItem::new("Abrir"), StackCtxAction::Open),
        (
            CtxItem::new("Vista rápida (Espacio)"),
            StackCtxAction::QuickLook,
        ),
    ];
    if is_dir {
        rows.push((
            CtxItem::new("Abrir con el Explorador"),
            StackCtxAction::ExplorerDir,
        ));
    }
    rows.push((
        CtxItem::new("Mostrar en el Explorador"),
        StackCtxAction::Reveal,
    ));
    rows.push((CtxItem::new("Copiar ruta"), StackCtxAction::CopyPath));
    rows
}

fn open_stack_window(state: &DockState, idx: usize, x: i32, y: i32) -> Option<StackWin> {
    let item = state.items.get(idx)?;
    let s = state.scale;
    let light = state.light;
    let (folders, title): (Vec<String>, String) = if item.kind == ItemKind::Downloads {
        (vec![item.target.clone()], "Descargas".into())
    } else {
        let common = std::env::var("PUBLIC")
            .map(|v| format!("{v}\\Desktop"))
            .unwrap_or_default();
        (vec![item.target.clone(), common], item.name.clone())
    };
    let (wl, wt, ww, wh, _sc) = crate::primary_work();
    let pad = 14.0 * s;
    let cell_w = 96.0 * s;
    let pw = (pad * 2.0 + cell_w * 6.0) as i32;
    let mut st0 = StackState {
        entries: Vec::new(),
        icons: HashMap::new(),
        content_h: 0.0,
        scroll: 0.0,
        hover: -1,
        filter: String::new(),
        title: String::new(),
        folders: Vec::new(),
        by_date: true,
        history: Vec::new(),
        closed: false,
        dirty: true,
        alt_down: false,
        dragging_bar: false,
        bar_start_y: 0.0,
        bar_start_scroll: 0.0,
        down_idx: -1,
        down_pt: (0.0, 0.0),
        dragging_out: false,
        s,
        light,
        width: pw,
        height: 0,
        group_counts: HashMap::new(),
        open_btn: (0.0, 0.0, 0.0, 0.0),
        back_btn: (0.0, 0.0, 0.0, 0.0),
        quicklook: None,
        ctx_request: None,
        ctx_open: false,
    };
    st0.load_level(folders, true, title.clone());
    let header_h = st0.header_h();
    let ph = ((160.0 * s) as i32)
        .max(((wh as f32 * 0.72).min(header_h + st0.content_h + st0.pad())) as i32);
    st0.height = ph;
    let metrics = dock_metrics(state.cfg.icon_size as f32, s);
    let placed = state.placed.get(idx)?;
    let top = state.window_h as f32 - metrics.bottom_m - metrics.bar_h;
    let ax = x + (placed.x + placed.w / 2.0) as i32;
    let ay = y + (top - 8.0 * s) as i32;
    let px = (wl + 8).max((wl + ww - pw - 8).min(ax - pw / 2));
    let py = (wt + 8).max(ay - ph);
    let ui = Rc::new(RefCell::new(st0));
    let ui_handler = ui.clone();
    let (pw_cap, ph_cap) = (pw, ph);
    let (win_px, win_py) = (px, py);
    let window = LayeredWindow::create_opaque(
        "MacDockStack",
        &title,
        px,
        py,
        pw,
        ph,
        Box::new(move |hwnd, msg, w, l| {
            if msg == 0x000F {
                // WM_PAINT: dibujo directo sobre el DC de la ventana (el
                // ClearType de GDI+ solo rasteriza con franjas ahí).
                // BeginPaint re-entra con WM_ERASEBKGND: no pedir el
                // préstamo antes de este punto.
                let (dc, ps) = macdock_native::window::begin_paint(hwnd);
                if dc != 0 {
                    if let Some(c) = Canvas::from_hdc(dc) {
                        c.graphics().set_text_rendering_hint(4);
                        let st = ui_handler.borrow();
                        draw_stack(&c, &st, pw_cap, ph_cap);
                    }
                    macdock_native::window::end_paint(hwnd, &ps);
                }
                return Some(0);
            }
            if msg == 0x0014 {
                // WM_ERASEBKGND: el fondo ya lo pinta draw_stack.
                return Some(0);
            }
            let Ok(mut st) = ui_handler.try_borrow_mut() else {
                return Some(0);
            };
            let px = (l & 0xFFFF) as i16 as i32 as f32;
            let py = ((l >> 16) & 0xFFFF) as i16 as i32 as f32;
            match msg {
                0x0006 => {
                    // WM_ACTIVATE: al perder la activación se cierra
                    // (OnDeactivate del juez), salvo durante el menú
                    // contextual o el arrastre OLE hacia fuera.
                    if w == 0 && !st.dragging_out && !st.ctx_open {
                        st.closed = true;
                    }
                    Some(0)
                }
                WM_CLOSE => {
                    st.closed = true;
                    Some(0)
                }
                0x0104 => {
                    // WM_SYSKEYDOWN
                    if w == 0x12 {
                        st.alt_down = true;
                    }
                    if w == 0x25 && st.alt_down {
                        st.go_back();
                        st.dirty = true;
                    }
                    Some(0)
                }
                0x0105 => {
                    if w == 0x12 {
                        st.alt_down = false;
                    }
                    Some(0)
                }
                0x0100 => {
                    // WM_KEYDOWN
                    st.dirty = true;
                    match w {
                        0x1B => {
                            // VK_ESCAPE
                            if !st.filter.is_empty() {
                                st.filter.clear();
                                st.scroll = 0.0;
                                st.hover = -1;
                                st.arrange();
                            } else {
                                st.closed = true;
                            }
                        }
                        0x08 => {
                            // VK_BACK
                            if !st.filter.is_empty() {
                                st.filter.pop();
                                st.scroll = 0.0;
                                st.hover = -1;
                                st.arrange();
                            } else {
                                st.go_back();
                            }
                        }
                        0x0D => {
                            // VK_RETURN: abrir la primera visible
                            let first = st.visible().first().copied();
                            if let Some(i) = first {
                                let e = &st.entries[i];
                                if e.dir {
                                    let p = e.path.clone();
                                    st.enter_folder(p);
                                } else {
                                    let p = e.path.clone();
                                    macdock_native::shell_execute_open(Path::new(&p));
                                    st.closed = true;
                                }
                            }
                        }
                        0x20 => {
                            // VK_SPACE: vista rápida de la entrada
                            // bajo el cursor (sin filtro, como el juez).
                            if st.hover >= 0 && st.filter.is_empty() {
                                if let Some(e) = st.entries.get(st.hover as usize) {
                                    let p = e.path.clone();
                                    st.quicklook = Some(p);
                                    st.closed = true;
                                }
                            }
                        }
                        0x25 if st.alt_down => st.go_back(), // VK_LEFT con Alt
                        _ => {}
                    }
                    Some(0)
                }
                0x0102 => {
                    // WM_CHAR
                    let c = char::from_u32(w as u32).unwrap_or('\0');
                    if !c.is_control() && !(c == ' ' && st.filter.is_empty()) {
                        st.filter.push(c);
                        st.scroll = 0.0;
                        st.hover = -1;
                        st.arrange();
                        st.dirty = true;
                    }
                    Some(0)
                }
                0x020A => {
                    // WM_MOUSEWHEEL
                    let delta = ((w >> 16) as i16) as f32;
                    let max_scroll = (st.content_h
                        - (st.height as f32 - st.header_h() - st.pad() / 2.0))
                        .max(0.0);
                    st.scroll = (st.scroll - delta * 0.6 * st.s).clamp(0.0, max_scroll);
                    st.dirty = true;
                    Some(0)
                }
                WM_LBUTTONDOWN => {
                    if st.content_h > st.view_h()
                        && px >= st.width as f32 - 16.0 * st.s
                        && py > st.header_h()
                    {
                        let t = st.thumb_rect();
                        if !(px >= t.0 && px < t.0 + t.2 && py >= t.1 && py < t.1 + t.3) {
                            let view = st.view_h();
                            let frac =
                                ((py - st.header_h() - t.3 / 2.0) / (view - t.3)).clamp(0.0, 1.0);
                            st.scroll = frac * (st.content_h - view);
                        }
                        st.dragging_bar = true;
                        st.bar_start_y = py;
                        st.bar_start_scroll = st.scroll;
                        st.down_idx = -1;
                        st.dirty = true;
                        return Some(0);
                    }
                    st.down_idx = st.hit(px, py);
                    st.down_pt = (px, py);
                    Some(0)
                }
                WM_MOUSEMOVE => {
                    if st.dragging_bar {
                        let t = st.thumb_rect();
                        let track = st.view_h() - t.3;
                        if track > 0.0 {
                            st.scroll = (st.bar_start_scroll
                                + (py - st.bar_start_y) * (st.content_h - st.view_h()) / track)
                                .clamp(0.0, (st.content_h - st.view_h()).max(0.0));
                            st.dirty = true;
                        }
                        return Some(0);
                    }
                    if st.down_idx >= 0 && (w & 0x01) != 0 && !st.dragging_out {
                        let lim = 6.0 * st.s;
                        if (px - st.down_pt.0).abs() > lim || (py - st.down_pt.1).abs() > lim {
                            // Arrastrar fuera (StartDrag, Stack.cs:427).
                            let path = st.entries[st.down_idx as usize].path.clone();
                            st.dragging_out = true;
                            macdock_native::ole::do_drag_drop_files(&[path]);
                            st.closed = true;
                            st.down_idx = -1;
                            st.dirty = true;
                            return Some(0);
                        }
                    }
                    let h = st.hit(px, py);
                    if h != st.hover {
                        st.hover = h;
                        st.dirty = true;
                    }
                    Some(0)
                }
                0x0204 => {
                    // WM_RBUTTONDOWN: no arrastra (downIdx = -1 en el juez).
                    st.down_idx = -1;
                    Some(0)
                }
                0x0205 => {
                    // WM_RBUTTONUP: menú contextual de la entrada; el
                    // bucle lo muestra (bloquear aquí dejaría el handler
                    // dentro del menú y la pila sin cerrar al pedir QL).
                    let i = st.hit(px, py);
                    if i >= 0 {
                        st.ctx_request = Some((i as usize, win_px + px as i32, win_py + py as i32));
                    }
                    Some(0)
                }
                WM_LBUTTONUP => {
                    if st.dragging_bar {
                        st.dragging_bar = false;
                        return Some(0);
                    }
                    st.down_idx = -1;
                    let bb = st.back_btn;
                    if !st.history.is_empty()
                        && px >= bb.0
                        && px < bb.0 + bb.2
                        && py >= bb.1
                        && py < bb.1 + bb.3
                    {
                        st.go_back();
                        st.dirty = true;
                        return Some(0);
                    }
                    let ob = st.open_btn;
                    if px >= ob.0 && px < ob.0 + ob.2 && py >= ob.1 && py < ob.1 + ob.3 {
                        if !st.folders.is_empty() {
                            macdock_native::shell_execute_open(Path::new(&st.folders[0]));
                        }
                        st.closed = true;
                        return Some(0);
                    }
                    let i = st.hit(px, py);
                    if i >= 0 {
                        let e = &st.entries[i as usize];
                        if e.dir {
                            let p = e.path.clone();
                            st.enter_folder(p);
                        } else {
                            let p = e.path.clone();
                            macdock_native::shell_execute_open(Path::new(&p));
                            st.closed = true;
                        }
                        st.dirty = true;
                    }
                    Some(0)
                }
                _ => None,
            }
        }),
    )?;
    window.show_no_activate();
    window.activate();
    {
        let measure = macdock_native::LayeredSurface::create(0, 8, 8)
            .and_then(|surf| Canvas::from_hdc(surf.dc()).map(|c| (c, surf)));
        if let Some((mc, _surf)) = measure {
            let sz = mc.measure_text_named("Abrir en el Explorador", "Inter", 12.0 * s);
            let mut st = ui.borrow_mut();
            st.open_btn = (
                pw as f32 - st.pad() - sz.0 - 16.0 * s,
                11.0 * s,
                sz.0 + 16.0 * s,
                26.0 * s,
            );
            st.back_btn = (st.pad() - 4.0 * s, 10.0 * s, 26.0 * s, 28.0 * s);
        }
    }
    macdock_native::window::invalidate(window.hwnd());
    let win = StackWin {
        window,
        item_idx: idx,
        ui,
    };
    Some(win)
}

// ---------- Auto-ocultamiento, pantalla completa y esquinas (Dock.cs:5364-5538) ----------

fn shell_window_class(c: &str) -> bool {
    matches!(
        c,
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "Windows.UI.Core.CoreWindow"
            | "XamlExplorerHostIslandWindow"
            | "#32768"
            | "TopLevelWindowForOverflowXamlIsland"
            | "MultitaskingViewFrame"
            | "ForegroundStaging"
            | "ApplicationManager_DesktopShellWindow"
            | "TaskListThumbnailWnd"
    )
}

fn screen_bounds_of(window: &LayeredWindow) -> (i32, i32, i32, i32) {
    if let Some(r) = win32::get_window_rect(window.hwnd()) {
        let cx = (r.left + r.right) / 2;
        let cy = (r.top + r.bottom) / 2;
        for m in macdock_native::monitors() {
            let b = m.bounds;
            if cx >= b.left && cx < b.right && cy >= b.top && cy < b.bottom {
                return (b.left, b.top, b.right, b.bottom);
            }
        }
    }
    let (wl, wt, ww, wh, _) = crate::primary_work();
    (wl, wt, wl + ww, wt + wh)
}

/// ¿Una ventana ajena toca la zona del dock? (Covered, Dock.cs:5481).
fn dock_covered(state: &DockState, window: &LayeredWindow, x: i32, y: i32) -> bool {
    let fg = win32::foreground_window();
    if fg == 0 || fg == window.hwnd() || win32::is_iconic(fg) || !win32::is_window_visible(fg) {
        return false;
    }
    let c = win32::class_name(fg);
    if matches!(
        c.as_str(),
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "Windows.UI.Core.CoreWindow"
            | "XamlExplorerHostIslandWindow"
            | "#32768"
            | "TopLevelWindowForOverflowXamlIsland"
    ) || c.starts_with("WindowsForms10")
    {
        return false;
    }
    if win32::window_process_id(fg) == std::process::id() {
        return false;
    }
    let Some(r) = win32::get_window_rect(fg) else {
        return false;
    };
    let Some(first) = state.placed.first() else {
        return false;
    };
    let Some(last) = state.placed.last() else {
        return false;
    };
    let metrics = dock_metrics(state.cfg.icon_size as f32, state.scale);
    let left = x as f32 + first.x - metrics.pad_x;
    let right = x as f32 + last.x + last.w + metrics.pad_x;
    let top = y as f32 + (state.window_h as f32 - metrics.bottom_m - metrics.bar_h);
    r.bottom as f32 > top
        && (r.top as f32) < (y + state.window_h) as f32
        && (r.right as f32) > left
        && (r.left as f32) < right
}

/// Pantalla completa en primer plano (CheckFullscreen, Dock.cs:5366).
fn compute_full_app(state: &DockState, window: &LayeredWindow) -> bool {
    let fg = win32::foreground_window();
    if fg == 0 || fg == window.hwnd() || win32::is_iconic(fg) || !win32::is_window_visible(fg) {
        return false;
    }
    let pid = win32::window_process_id(fg);
    if pid == std::process::id() || shell_window_class(&win32::class_name(fg)) {
        return false;
    }
    let path = win32::process_path(pid).unwrap_or_default();
    if path.to_lowercase().ends_with("\\explorer.exe") {
        return false;
    }
    let quns = win32::sh_query_user_notification_state();
    let busy = quns == Some(2);
    let d3d = quns == Some(3) || quns == Some(4);
    let mon = screen_bounds_of(window);
    let Some(r) = win32::get_window_rect(fg) else {
        return d3d;
    };
    let tol = (2.0 * state.scale) as i32;
    let tol = tol.max(2);
    let covers = r.left <= mon.0 + tol
        && r.top <= mon.1 + tol
        && r.right >= mon.2 - tol
        && r.bottom >= mon.3 - tol;
    let caption = win32::get_window_long_ptr(fg, -16) as i32 & 0x00C00000 != 0;
    let full = covers && (!caption || busy || d3d);
    full || d3d
}

fn show_dock(state: &Rc<RefCell<DockState>>, window: &LayeredWindow) {
    let mut st = state.borrow_mut();
    if st.hidden_full {
        st.hidden_full = false;
        st.slide = 1.0;
        win32::show_window(window.hwnd(), 8);
    }
    st.slide_target = 0.0;
    st.mag_x = -1000.0;
}

fn hide_dock(state: &Rc<RefCell<DockState>>) {
    let mut st = state.borrow_mut();
    st.preview = None;
    st.peeking = false;
    if !st.hidden_full && st.slide_target != 1.0 {
        st.slide_target = 1.0;
    }
}

fn hide_fullscreen(state: &Rc<RefCell<DockState>>, window: &LayeredWindow) {
    let mut st = state.borrow_mut();
    st.preview = None;
    st.volume_popup = None;
    st.open_volume = None;
    st.slide = 0.0;
    st.slide_target = 0.0;
    st.mag = 0.0;
    st.hover = None;
    st.hidden_full = true;
    win32::show_window(window.hwnd(), 0);
    st.icon_bitmaps.clear();
    st.bg_column = None;
    st.caps_scratch = None;
    st.frame_scratch = Vec::new();
    st.frame_release_at = None;
    st.last_icon_insert = None;
}

// ---------- Menú contextual (BuildDockMenu, Dock.cs:4849) ----------

#[derive(Clone)]
enum MenuAction {
    None,
    Launch(usize),
    FocusWindow(isize),
    MinimizeAll(Vec<isize>),
    ToggleMaximize(isize),
    CloseWindows(Vec<isize>),
    RemoveFromDock(usize),
    KeepInDock(usize),
    ActivateItem(usize),
    EmptyTrash,
    TogglePeripherals,
    ToggleStack(usize),
    ToggleDesktopIcons,
    OpenFolder(String),
    PressKeys(&'static [u8]),
    OpenSettings,
    OpenLauncher,
    CloseMacDock,
    AppVolume(usize, AppVolumeTarget),
    AppToggleMute(AppVolumeTarget),
}

#[derive(Clone)]
struct MenuItem {
    label: String,
    bold: bool,
    enabled: bool,
    separator: bool,
    action: MenuAction,
}

impl MenuItem {
    fn new(label: &str, action: MenuAction) -> Self {
        MenuItem {
            label: label.to_string(),
            bold: false,
            enabled: true,
            separator: false,
            action,
        }
    }
    fn header(label: &str) -> Self {
        MenuItem {
            label: label.to_string(),
            bold: false,
            enabled: false,
            separator: false,
            action: MenuAction::None,
        }
    }
    fn sep() -> Self {
        MenuItem {
            label: String::new(),
            bold: false,
            enabled: false,
            separator: true,
            action: MenuAction::None,
        }
    }
}

struct MenuUi {
    closed: bool,
    hover: i32,
    dirty: bool,
    result: Option<usize>,
}

struct MenuWin {
    window: LayeredWindow,
    items: Vec<MenuItem>,
    ui: Rc<RefCell<MenuUi>>,
    rect: (i32, i32, i32, i32),
    was_down: bool,
}

fn build_menu_items(state: &DockState, hit: Option<usize>) -> Vec<MenuItem> {
    let mut items: Vec<MenuItem> = Vec::new();
    if let Some(idx) = hit {
        if let Some(item) = state.items.get(idx) {
            match item.kind {
                ItemKind::App => {
                    let mut first = MenuItem::new(
                        if item.running {
                            "Nueva ventana"
                        } else {
                            "Abrir"
                        },
                        MenuAction::Launch(idx),
                    );
                    first.bold = !item.running;
                    items.push(first);
                    let hwnds = if item.windows.is_empty() {
                        find_item_windows(&state.items, idx)
                    } else {
                        item.windows.clone()
                    };
                    if !hwnds.is_empty() {
                        items.push(MenuItem::header("Ventanas abiertas"));
                        for h in hwnds.iter().take(10) {
                            let mut title = win32::window_text(*h);
                            if title.chars().count() > 60 {
                                title = title.chars().take(57).collect::<String>() + "...";
                            }
                            items.push(MenuItem::new(
                                if title.is_empty() { &item.name } else { &title },
                                MenuAction::FocusWindow(*h),
                            ));
                        }
                    }
                    if item.lnk_name.is_some() {
                        items.push(MenuItem::new(
                            "Quitar del dock",
                            MenuAction::RemoveFromDock(idx),
                        ));
                    } else if !item.target.is_empty() {
                        items.push(MenuItem::new(
                            "Mantener en el dock",
                            MenuAction::KeepInDock(idx),
                        ));
                    }
                    if let Some(target) = app_volume_target(item) {
                        let (_, snapshot) = macdock_native::audio_service::snapshot();
                        let rows = target.rows(&state.cfg, snapshot);
                        let labels = macdock_media::volume::audio_menu_labels(
                            true,
                            rows.first().is_some_and(|row| row.muted),
                        );
                        items.push(MenuItem::new(
                            labels[0],
                            MenuAction::AppVolume(idx, target.clone()),
                        ));
                        if !rows.is_empty() {
                            items.push(MenuItem::new(labels[1], MenuAction::AppToggleMute(target)));
                        }
                    }
                    if item.running && !hwnds.is_empty() {
                        items.push(MenuItem::new(
                            "Minimizar",
                            MenuAction::MinimizeAll(hwnds.clone()),
                        ));
                        let w0 = hwnds[0];
                        let zoomed = win32::is_zoomed(w0);
                        items.push(MenuItem::new(
                            if zoomed {
                                "Restaurar tamaño"
                            } else {
                                "Maximizar"
                            },
                            MenuAction::ToggleMaximize(w0),
                        ));
                        items.push(MenuItem::new(
                            if hwnds.len() > 1 {
                                "Cerrar todas las ventanas"
                            } else {
                                "Cerrar"
                            },
                            MenuAction::CloseWindows(hwnds.clone()),
                        ));
                    }
                }
                ItemKind::Trash => {
                    let mut open = MenuItem::new("Abrir", MenuAction::ActivateItem(idx));
                    open.bold = true;
                    items.push(open);
                    items.push(MenuItem::new("Vaciar papelera...", MenuAction::EmptyTrash));
                }
                ItemKind::Clock => {
                    let mut wifi = MenuItem::new(
                        "Wi-Fi, volumen y batería",
                        MenuAction::PressKeys(&[0x5B, 0x41]),
                    );
                    wifi.bold = true;
                    items.push(wifi);
                    items.push(MenuItem::new(
                        "Notificaciones y calendario",
                        MenuAction::PressKeys(&[0x5B, 0x4E]),
                    ));
                    items.push(MenuItem::new(
                        "Configuración de Windows",
                        MenuAction::OpenFolder("ms-settings:".into()),
                    ));
                }
                ItemKind::Peripheral => {
                    let mut ver = MenuItem::new("Ver periféricos", MenuAction::TogglePeripherals);
                    ver.bold = true;
                    items.push(ver);
                }
                ItemKind::Stack => {
                    let mut ver = MenuItem::new(
                        "Ver lo que hay en el escritorio",
                        MenuAction::ToggleStack(idx),
                    );
                    ver.bold = true;
                    items.push(ver);
                    items.push(MenuItem::new(
                        if desktop_icons_visible() {
                            "Ocultar iconos del escritorio"
                        } else {
                            "Mostrar iconos del escritorio"
                        },
                        MenuAction::ToggleDesktopIcons,
                    ));
                    items.push(MenuItem::new(
                        "Abrir en el Explorador",
                        MenuAction::OpenFolder(item.target.clone()),
                    ));
                }
                ItemKind::Downloads => {
                    let mut ver = MenuItem::new("Ver descargas", MenuAction::ToggleStack(idx));
                    ver.bold = true;
                    items.push(ver);
                    items.push(MenuItem::new(
                        "Abrir en el Explorador",
                        MenuAction::OpenFolder(item.target.clone()),
                    ));
                }
                _ => {}
            }
        }
    }
    if !items.is_empty() {
        items.push(MenuItem::sep());
    }
    items.push(MenuItem::new("Lanzador", MenuAction::OpenLauncher));
    items.push(MenuItem::new(
        "Ajustes de EDRIONYX…",
        MenuAction::OpenSettings,
    ));
    items.push(MenuItem::new("Cerrar EDRIONYX", MenuAction::CloseMacDock));
    items
}

fn desktop_icons_visible() -> bool {
    let mut dv = win32::find_window_ex(
        macdock_native::find_window(Some("Progman"), None).unwrap_or(0),
        0,
        Some("SHELLDLL_DefView"),
        None,
    );
    if dv == 0 {
        let mut w = 0;
        loop {
            w = win32::find_window_ex(0, w, Some("WorkerW"), None);
            if w == 0 {
                break;
            }
            dv = win32::find_window_ex(w, 0, Some("SHELLDLL_DefView"), None);
            if dv != 0 {
                break;
            }
        }
    }
    if dv == 0 {
        return true;
    }
    let lv = win32::find_window_ex(dv, 0, Some("SysListView32"), None);
    lv == 0 || win32::is_window_visible(lv)
}

fn desktop_icons_toggle() {
    let mut dv = win32::find_window_ex(
        macdock_native::find_window(Some("Progman"), None).unwrap_or(0),
        0,
        Some("SHELLDLL_DefView"),
        None,
    );
    if dv == 0 {
        let mut w = 0;
        loop {
            w = win32::find_window_ex(0, w, Some("WorkerW"), None);
            if w == 0 {
                break;
            }
            dv = win32::find_window_ex(w, 0, Some("SHELLDLL_DefView"), None);
            if dv != 0 {
                break;
            }
        }
    }
    if dv != 0 {
        win32::send_message(dv, 0x0111, 0x7402, 0);
    }
}

#[allow(clippy::too_many_arguments)] // espejo de OnRenderMenuItemBackground con contexto
fn draw_menu(
    canvas: &Canvas,
    ui: &MenuUi,
    items: &[MenuItem],
    rects: &[(i32, i32, i32, i32)],
    pw: i32,
    ph: i32,
    s: f32,
    light: bool,
) {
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
    let dim = if light {
        argb(255, 150, 150, 156)
    } else {
        argb(255, 120, 120, 128)
    };
    let sep = if light {
        argb(255, 222, 222, 226)
    } else {
        argb(255, 62, 62, 68)
    };
    canvas.clear(0, pw, ph);
    canvas.fill_rounded_rect(
        bg,
        RectF {
            x: 0.0,
            y: 0.0,
            width: pw as f32,
            height: ph as f32,
        },
        (8.0 * s).max(2.0),
    );
    canvas.stroke_rounded_rect(
        sep,
        1.0,
        RectF {
            x: 0.5,
            y: 0.5,
            width: (pw - 1) as f32,
            height: (ph - 1) as f32,
        },
        (8.0 * s).max(2.0),
    );
    for (i, item) in items.iter().enumerate() {
        let (rx, ry, rw, rh) = rects[i];
        if item.separator {
            if let Some(pen) = Pen::new(sep, 1.0) {
                let mid = ry + rh / 2;
                canvas
                    .graphics()
                    .draw_line_f(&pen, 10.0, mid as f32, (pw - 10) as f32, mid as f32);
            }
            continue;
        }
        let selected = ui.hover == i as i32 && item.enabled;
        if selected {
            canvas.fill_rounded_rect(
                argb(255, 10, 122, 255),
                RectF {
                    x: (rx + 2) as f32,
                    y: (ry + 1) as f32,
                    width: (rw - 4) as f32,
                    height: (rh - 2) as f32,
                },
                5.0,
            );
        }
        let color = if !item.enabled {
            dim
        } else if selected {
            argb(255, 255, 255, 255)
        } else {
            fg
        };
        canvas.draw_text_named_styled(
            &item.label,
            "Inter",
            13.0 * s,
            if item.bold { 1 } else { 0 },
            RectF {
                x: rx as f32 + 11.0 * s,
                y: ry as f32,
                width: (rw as f32 - 25.0 * s).max(1.0),
                height: rh as f32,
            },
            color,
            false,
            true,
        );
    }
}

fn open_menu_window(
    state: &DockState,
    items: Vec<MenuItem>,
    sx: i32,
    sy: i32,
    keyboard: bool,
    focus: Option<usize>,
) -> Option<MenuWin> {
    let s = state.scale;
    let light = state.light;
    if items.is_empty() {
        return None;
    }
    let measure = macdock_native::LayeredSurface::create(0, 8, 8)
        .and_then(|surf| Canvas::from_hdc(surf.dc()).map(|c| (c, surf)));
    let (mc, _surfkeeping) = measure?;
    let font_h = mc.measure_text_named("Ag", "Inter", 13.0 * s).1;
    let mut max_w = 0.0f32;
    for it in &items {
        if !it.separator {
            let (w, _) = mc.measure_text_named(&it.label, "Inter", 13.0 * s);
            max_w = max_w.max(w + if it.bold { 2.0 * s } else { 0.0 });
        }
    }
    drop(mc);
    drop(_surfkeeping);
    let pw = (max_w + 30.0 * s) as i32;
    let pad_v = (5.0 * s) as i32;
    let item_h = |it: &MenuItem| -> i32 {
        if it.separator {
            (10.0 * s) as i32
        } else {
            font_h as i32 + (8.0 * s) as i32
        }
    };
    let ph: i32 = items.iter().map(&item_h).sum::<i32>() + 2 * pad_v;
    let rects: Vec<(i32, i32, i32, i32)> = {
        let mut y = pad_v;
        items
            .iter()
            .map(|it| {
                let h = item_h(it);
                let r = (0, y, pw, h);
                y += h;
                r
            })
            .collect()
    };
    let (wl, wt, ww, wh, _) = crate::primary_work();
    let px = (wl + 8).max((wl + ww - pw - 8).min(sx));
    let py = (wt + 8).max((wt + wh - ph - 8).min(sy));
    let ui = Rc::new(RefCell::new(MenuUi {
        closed: false,
        hover: focus
            .filter(|&i| items.get(i).is_some_and(|it| it.enabled && !it.separator))
            .or_else(|| {
                keyboard.then(|| items.iter().position(|it| it.enabled && !it.separator))?
            })
            .map(|i| i as i32)
            .unwrap_or(-1),
        dirty: true,
        result: None,
    }));
    let ui_handler = ui.clone();
    let items_handler = items.clone();
    let rects_handler = rects.clone();
    let (pw_cap, ph_cap) = (pw, ph);
    let window = LayeredWindow::create_opaque(
        "MacDockMenu",
        "",
        px,
        py,
        pw,
        ph,
        Box::new(move |hwnd, msg, w, l| {
            if msg == 0x000F {
                let (dc, ps) = macdock_native::window::begin_paint(hwnd);
                if dc != 0 {
                    if let Some(c) = Canvas::from_hdc(dc) {
                        let ui = ui_handler.borrow();
                        draw_menu(
                            &c,
                            &ui,
                            &items_handler,
                            &rects_handler,
                            pw_cap,
                            ph_cap,
                            s,
                            light,
                        );
                    }
                    macdock_native::window::end_paint(hwnd, &ps);
                }
                return Some(0);
            }
            if msg == 0x0014 {
                return Some(0);
            }
            let Ok(mut ui) = ui_handler.try_borrow_mut() else {
                return Some(0);
            };
            let px = (l & 0xFFFF) as i16 as i32;
            let py = ((l >> 16) & 0xFFFF) as i16 as i32;
            match msg {
                WM_CLOSE => {
                    ui.closed = true;
                    Some(0)
                }
                0x0100 => {
                    let count = items_handler.len();
                    match w {
                        0x1B => ui.closed = true,
                        0x26 | 0x28 if count > 0 => {
                            let step: i32 = if w == 0x26 { -1 } else { 1 };
                            let mut idx = if ui.hover >= 0 {
                                ui.hover
                            } else if step > 0 {
                                -1
                            } else {
                                count as i32
                            };
                            for _ in 0..count {
                                idx = (idx + step + count as i32) % count as i32;
                                let i = idx as usize;
                                if items_handler[i].enabled && !items_handler[i].separator {
                                    ui.hover = idx;
                                    ui.dirty = true;
                                    break;
                                }
                            }
                        }
                        0x24 | 0x23 if count > 0 => {
                            let forward: Vec<usize> = if w == 0x24 {
                                (0..count).collect()
                            } else {
                                (0..count).rev().collect()
                            };
                            for i in forward {
                                if items_handler[i].enabled && !items_handler[i].separator {
                                    ui.hover = i as i32;
                                    ui.dirty = true;
                                    break;
                                }
                            }
                        }
                        0x0D if ui.hover >= 0 && (ui.hover as usize) < count => {
                            let i = ui.hover as usize;
                            if items_handler[i].enabled && !items_handler[i].separator {
                                ui.result = Some(i);
                            }
                            ui.closed = true;
                        }
                        _ => {}
                    }
                    Some(0)
                }
                WM_MOUSEMOVE => {
                    let hit = rects_handler
                        .iter()
                        .position(|(rx, ry, rw, rh)| {
                            px >= *rx && px < rx + rw && py >= *ry && py < *ry + rh
                        })
                        .map(|i| i as i32)
                        .unwrap_or(-1);
                    if hit != ui.hover {
                        ui.hover = hit;
                        ui.dirty = true;
                    }
                    Some(0)
                }
                WM_LBUTTONUP => {
                    if let Some(i) = rects_handler.iter().position(|(rx, ry, rw, rh)| {
                        px >= *rx && px < rx + rw && py >= *ry && py < *ry + rh
                    }) {
                        if items_handler[i].enabled && !items_handler[i].separator {
                            ui.result = Some(i);
                        }
                        ui.closed = true;
                    }
                    Some(0)
                }
                _ => None,
            }
        }),
    )?;
    if keyboard {
        window.activate();
    } else {
        window.show_no_activate();
    }
    macdock_native::window::invalidate(window.hwnd());
    Some(MenuWin {
        window,
        items,
        ui,
        rect: (px, py, pw, ph),
        was_down: false,
    })
}

fn execute_menu_action(
    state: &Rc<RefCell<DockState>>,
    window: &LayeredWindow,
    data_dir: &str,
    items: &[MenuItem],
    idx: usize,
) {
    let Some(item) = items.get(idx) else {
        return;
    };
    let (wx, wy) = win32::get_window_rect(window.hwnd())
        .map(|r| (r.left, r.top))
        .unwrap_or((0, 0));
    match &item.action {
        MenuAction::OpenLauncher => {
            state.borrow_mut().open_launcher = true;
        }
        MenuAction::OpenSettings => {
            state.borrow_mut().open_settings = true;
        }
        MenuAction::None => {}
        MenuAction::TogglePeripherals => {
            state.borrow_mut().open_battery = true;
        }
        MenuAction::Launch(i) => {
            let action = state
                .borrow()
                .items
                .get(*i)
                .map(plan_launch_action)
                .unwrap_or(AppAction::None);
            execute_app_action(&action, &mut RealAppBackend);
        }
        MenuAction::ActivateItem(i) => {
            activate(&mut state.borrow_mut(), *i, wx, wy, data_dir);
        }
        MenuAction::FocusWindow(h) => {
            win32::focus_window(*h);
        }
        MenuAction::MinimizeAll(hs) => {
            for h in hs {
                win32::show_window(*h, 6);
            }
        }
        MenuAction::ToggleMaximize(h) => {
            win32::show_window(*h, if win32::is_zoomed(*h) { 9 } else { 3 });
        }
        MenuAction::CloseWindows(hs) => {
            for h in hs {
                macdock_native::post_message(*h, 0x10, 0, 0);
            }
        }
        MenuAction::RemoveFromDock(i) => {
            let (lnk_name, cfg, scale, peripherals) = {
                let st = state.borrow();
                (
                    st.items.get(*i).and_then(|it| it.lnk_name.clone()),
                    st.cfg.clone(),
                    st.scale,
                    st.peripherals.clone(),
                )
            };
            if let Some(name) = lnk_name {
                let _ = std::fs::remove_file(Path::new(data_dir).join("Apps").join(name));
            }
            let utilities = state.borrow().utilities.clone();
            let items2 = load_items(&cfg, data_dir, scale, &peripherals, utilities.as_ref());
            state.borrow_mut().items = items2;
        }
        MenuAction::KeepInDock(i) => {
            let (name, target, cfg, scale, peripherals) = {
                let st = state.borrow();
                let it = st.items.get(*i);
                (
                    it.map(|x| x.name.clone()).unwrap_or_default(),
                    it.map(|x| x.target.clone()).unwrap_or_default(),
                    st.cfg.clone(),
                    st.scale,
                    st.peripherals.clone(),
                )
            };
            let clean: String = name
                .chars()
                .map(|c| {
                    if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                        '_'
                    } else {
                        c
                    }
                })
                .collect();
            let apps_dir = Path::new(data_dir).join("Apps");
            let _ = std::fs::create_dir_all(&apps_dir);
            let lnk_name = (1..)
                .map(|number| match number {
                    1 => format!("{clean}.lnk"),
                    _ => format!("{clean} ({number}).lnk"),
                })
                .find(|name| !apps_dir.join(name).exists())
                .unwrap_or_default();
            let (file, args) = if packaged_target(&target) {
                ("explorer.exe", Some(target.as_str()))
            } else {
                (target.as_str(), None)
            };
            if macdock_native::shell_com::create_lnk(
                &apps_dir.join(&lnk_name),
                Path::new(file),
                args,
            ) {
                let order_path = Path::new(data_dir).join("order.txt");
                let mut lines: Vec<String> = std::fs::read_to_string(&order_path)
                    .map(|t| t.lines().map(|s| s.to_string()).collect())
                    .unwrap_or_default();
                lines.push(lnk_name);
                let _ = std::fs::write(&order_path, format!("{}\r\n", lines.join("\r\n")));
                let utilities = state.borrow().utilities.clone();
                let items2 = load_items(&cfg, data_dir, scale, &peripherals, utilities.as_ref());
                state.borrow_mut().items = items2;
            }
        }
        MenuAction::EmptyTrash => {
            win32::sh_empty_recycle_bin(window.hwnd());
        }
        MenuAction::ToggleStack(i) => {
            state.borrow_mut().open_stack = Some(*i);
        }
        MenuAction::ToggleDesktopIcons => desktop_icons_toggle(),
        MenuAction::OpenFolder(p) => {
            macdock_native::shell_execute_open(Path::new(p));
        }
        MenuAction::PressKeys(keys) => {
            win32::press_keys(keys);
        }
        MenuAction::CloseMacDock => {
            window.post(WM_CLOSE, 0, 0);
        }
        MenuAction::AppVolume(index, target) => {
            let mut st = state.borrow_mut();
            let item = st
                .items
                .get(*index)
                .filter(|item| app_volume_target(item).as_ref() == Some(target));
            if let (Some(item), Some(rect)) = (item, volume_icon_rect(&st, *index, window.hwnd())) {
                st.open_volume = Some((target.clone(), item.name.clone(), rect));
            }
        }
        MenuAction::AppToggleMute(target) => {
            let target = target.clone();
            let cfg = state.borrow().cfg.clone();
            let _ = crate::ui_worker::submit(move || {
                let rows = target.rows(&cfg, macdock_native::audio_service::query_sessions());
                if let Some(row) = rows.first() {
                    target.apply(row, row.volume, !row.muted);
                }
            });
        }
    }
}

/// Bucle del Dock: ticks solo cuando hay movimiento; bloqueante en reposo
/// (cursor real). `duration` None = hasta WM_CLOSE (runtime).
#[allow(clippy::too_many_arguments)]
fn burst_loop(
    state: &Rc<RefCell<DockState>>,
    canvas: &Canvas,
    window: &LayeredWindow,
    stats: &mut macdock_render::FrameStats,
    last_draw: &mut std::time::Instant,
    last_mag: &mut f32,
    last_mx: &mut f32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    duration_ms: Option<u64>,
    scripted_mouse: Option<&mut dyn FnMut(f32) -> f32>,
    data_dir: &str,
) {
    burst_loop_inner(
        state,
        canvas,
        window,
        stats,
        last_draw,
        last_mag,
        last_mx,
        x,
        y,
        width,
        height,
        duration_ms,
        scripted_mouse,
        data_dir,
        false,
    );
}

#[allow(clippy::too_many_arguments)]
fn burst_loop_inner(
    state: &Rc<RefCell<DockState>>,
    canvas: &Canvas,
    window: &LayeredWindow,
    stats: &mut macdock_render::FrameStats,
    last_draw: &mut std::time::Instant,
    last_mag: &mut f32,
    last_mx: &mut f32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    duration_ms: Option<u64>,
    mut scripted_mouse: Option<&mut dyn FnMut(f32) -> f32>,
    data_dir: &str,
    modal: bool,
) -> Option<u32> {
    let started = std::time::Instant::now();
    #[cfg(feature = "test-harness")]
    let mut idle_wakes =
        (!modal && std::env::var("MACDOCK_TEST_REPOSO").as_deref() == Ok("medicion")).then(|| {
            (
                std::time::Instant::now(),
                0_u32,
                0_u32,
                0_u32,
                [0_u32; 4],
                std::collections::BTreeMap::<&str, u32>::new(),
            )
        });
    loop {
        let pause_updates = crate::game_mode::effects().pause_updates;
        let player_wake = (!pause_updates).then(crate::player_window::tick).flatten();
        let widget_glass_wake = (!pause_updates).then(crate::widgets::tick_glass).flatten();
        let reflow = state.borrow().reflow.clone();
        let (x, y, width, height) = reflow
            .as_ref()
            .map_or((x, y, width, height), |view| view.bounds);
        let canvas = reflow.as_ref().map_or(canvas, |view| &view.canvas);
        let present = |x, y| {
            #[cfg(feature = "test-harness")]
            let started = std::time::Instant::now();
            let presented = match &reflow {
                Some(view) => view.surface.present_existing(x, y, 255),
                None => window.present(x, y, 255),
            };
            #[cfg(feature = "test-harness")]
            record_glass_bench_paint(7, started.elapsed());
            presented
        };
        let mut st = state.borrow_mut();
        if st.closed {
            break;
        }
        {
            let metrics = dock_metrics(st.cfg.icon_size as f32, st.scale);
            let edge = if st.hidden_full || st.slide > 0.01 {
                y + height
            } else {
                y + (height as f32 - metrics.bottom_m - metrics.bar_h) as i32
            };
            let DockState {
                system_hud,
                cfg,
                scale,
                full_app,
                ..
            } = &mut *st;
            if system_hud
                .as_mut()
                .is_some_and(|hud| !hud.tick(cfg, *scale, edge, *full_app))
            {
                *system_hud = None;
                cfg.volume_hud = false;
                let _ = std::fs::write(Path::new(data_dir).join("config.ini"), cfg.to_ini_text());
            }
        }
        if std::mem::take(&mut st.refresh_due) && st.taskbar.is_active() {
            let enabled = st.cfg.auto_refresh;
            let lowered = st.refresh_lowered;
            drop(st);
            state.borrow_mut().refresh_lowered = apply_refresh_rate(enabled, lowered);
            continue;
        }
        if st.cfg.auto_theme && st.taskbar.is_active() {
            let now = std::time::Instant::now();
            if st.next_theme_check.is_none_or(|at| at <= now) {
                st.next_theme_check = Some(now + std::time::Duration::from_secs(30));
                let (_, _, _, _, hour, minute, _) = win32::local_time();
                let light = scheduled_light(
                    (i32::from(hour), i32::from(minute)),
                    st.cfg.light_from,
                    st.cfg.dark_from,
                );
                let current = macdock_native::registry::system_uses_light_theme();
                let mut applied = current;
                if current != light {
                    let sub = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
                    let value = i32::from(light);
                    let system = macdock_native::registry::write_hkcu_dword(
                        sub,
                        "SystemUsesLightTheme",
                        value,
                    );
                    let apps =
                        macdock_native::registry::write_hkcu_dword(sub, "AppsUseLightTheme", value);
                    if system {
                        applied = light;
                    }
                    if system || apps {
                        let _ = crate::ui_worker::submit(|| {
                            win32::broadcast_setting_change("ImmersiveColorSet")
                        });
                    }
                }
                apply_dock_theme(&mut st, applied);
            }
        }
        if !modal && modal_switch_requested(&st) {
            st.menu = None;
            st.stack = None;
            st.preview = None;
            st.volume_popup = None;
            st.open_volume = None;
        }
        if let Some((target, name, rect)) = st.open_volume.take() {
            if let Some(popup) = &mut st.volume_popup {
                popup.retarget(target, name, rect);
            } else {
                st.volume_popup = crate::volume_popup::VolumePopup::open(
                    0,
                    st.light,
                    &st.cfg,
                    Some((target, name, rect)),
                )
                .map(Box::new);
            }
            if st.volume_popup.is_some() {
                st.slide_target = 0.0;
                st.leave_since = None;
            }
        }
        if st.volume_popup.as_mut().is_some_and(|popup| !popup.tick()) {
            st.volume_popup = None;
        }
        if !modal && !st.pending_drops.is_empty() {
            let drops = std::mem::take(&mut st.pending_drops);
            drop(st);
            for request in drops {
                match request {
                    DockDrop::Pin(paths, at) => pin_drop(state, data_dir, &paths, at),
                    DockDrop::Recycle(paths) => {
                        macdock_finder::ops::recycle(window.hwnd(), &paths);
                    }
                    DockDrop::Folder(paths, target, ctrl) => {
                        macdock_finder::ops::drop_paths(
                            window.hwnd(),
                            &paths,
                            &target,
                            ctrl,
                            false,
                        );
                    }
                    DockDrop::Finder(path) => {
                        let path = Path::new(&path);
                        let folder = if path.is_dir() {
                            Some(path)
                        } else {
                            path.parent()
                        };
                        if let Some(folder) = folder {
                            let mut st = state.borrow_mut();
                            st.finder_at = Some(folder.to_string_lossy().into_owned());
                            st.open_finder = true;
                        }
                    }
                    DockDrop::Launch(paths, target, mut args) => {
                        for path in paths {
                            if !args.is_empty() {
                                args.push(' ');
                            }
                            let trailing = path.len() - path.trim_end_matches('\\').len();
                            args.push_str(&format!("\"{path}{}\"", "\\".repeat(trailing)));
                        }
                        macdock_native::shell_execute_open_args(Path::new(&target), &args);
                    }
                }
            }
            continue;
        }
        let explorer_selection = if modal {
            None
        } else {
            st.quicklook_rx
                .as_ref()
                .map(std::sync::mpsc::Receiver::try_recv)
        };
        if let Some(result) = explorer_selection {
            match result {
                Ok(Some(path)) => {
                    st.quicklook_rx = None;
                    let light = st.light;
                    let enabled = st.cfg.quick_look_explorer;
                    drop(st);
                    if enabled {
                        crate::finder_window::run_quicklook(&path, light);
                    }
                    continue;
                }
                Ok(None) | Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    st.quicklook_rx = None
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if !modal && st.open_finder {
            st.open_finder = false;
            let at = st.finder_at.take();
            drop(st);
            crate::finder_window::run_finder_window_with_reopen(
                data_dir,
                at.as_deref().unwrap_or(""),
                &|| {
                    let mut st = state.borrow_mut();
                    !st.closed && st.finder_at.is_none() && std::mem::take(&mut st.open_finder)
                },
            );
            continue;
        }
        if !modal && st.open_spotlight {
            st.open_spotlight = false;
            drop(st);
            crate::run_spotlight_window_with_reopen(data_dir, &|| {
                let mut st = state.borrow_mut();
                !st.closed && std::mem::take(&mut st.open_spotlight)
            });
            continue;
        }
        if !modal && st.open_launcher {
            st.open_launcher = false;
            st.launcher_running = true;
            let diag_l = st.cfg.diagnostico;
            drop(st);
            let t0 = std::time::Instant::now();
            let state_l = state.clone();
            let _launcher_rc = crate::launcher_window::run_launcher_window(
                data_dir,
                &move || {
                    let st = state_l.borrow();
                    st.open_centro || st.open_settings || st.closed
                },
                &|| request_panel_settings(state),
                &|| {
                    let mut st = state.borrow_mut();
                    !st.closed && std::mem::take(&mut st.open_launcher)
                },
                &|| {
                    let mut st = state.borrow_mut();
                    !st.closed && std::mem::take(&mut st.launcher_win_toggle)
                },
            );
            {
                let mut st = state.borrow_mut();
                st.launcher_running = false;
                let toggle = std::mem::take(&mut st.launcher_win_toggle);
                if toggle && !st.closed {
                    st.open_launcher = !st.open_launcher;
                }
            }
            #[cfg(feature = "test-harness")]
            if std::env::var_os("MACDOCK_TEST_LAUNCHER_STEPS").is_some() {
                std::process::exit(_launcher_rc);
            }
            crate::ui_worker::maybe_log_stall(data_dir, diag_l, "lanzador-modal", t0.elapsed());
            continue;
        }
        if let Some((mx, my)) = st.open_desktop_menu.filter(|_| !modal) {
            st.open_desktop_menu = None;
            let light = st.light;
            let has_stack = st.items.iter().any(|it| it.kind == ItemKind::Stack);
            let owner = window.hwnd();
            drop(st);
            match crate::desktop_menu::run_desktop_menu(mx, my, owner, light, has_stack) {
                Some(crate::desktop_menu::DesktopOutcome::OpenFinderAt(path)) => {
                    let mut st2 = state.borrow_mut();
                    st2.finder_at = Some(path);
                    st2.open_finder = true;
                }
                Some(crate::desktop_menu::DesktopOutcome::ToggleStack) => {
                    let idx = state
                        .borrow()
                        .items
                        .iter()
                        .position(|it| it.kind == ItemKind::Stack);
                    if let Some(idx) = idx {
                        state.borrow_mut().open_stack = Some(idx);
                    }
                }
                None => {}
            }
            continue;
        }
        if !modal && (st.open_system_menu.is_some() || st.menubar_menu.is_some()) {
            let menu = if let Some(anchor) = st.open_system_menu.take() {
                st.menubar.as_ref().map(|mb| mb.system_menu_at(anchor))
            } else {
                st.menubar_menu.take()
            };
            drop(st);
            if let Some(action) = menu.and_then(|menu| menu.run()) {
                if let Some(mb) = state.borrow_mut().menubar.as_mut() {
                    mb.do_system_action(action);
                }
            }
            continue;
        }
        if !modal && st.open_settings {
            st.open_settings = false;
            drop(st);
            if crate::settings_window::focus_existing() {
                continue;
            }
            let state_s = state.clone();
            let pending_config = std::cell::Cell::new(None);
            let settings_rc = crate::settings_window::run_settings_window(
                data_dir,
                &move || {
                    let s = state_s.borrow();
                    s.open_launcher || s.open_centro
                },
                &|cfg| {
                    pending_config.set(apply_settings(state, window, data_dir, cfg.clone()));
                },
            );
            if let Some(cfg) = pending_config.take() {
                let _ = apply_settings(state, window, data_dir, cfg);
            }
            if settings_rc == 77 {
                // Reinicio como administrador/estándar ya lanzado: este
                // Dock se cierra y la instancia nueva toma el puesto.
                state.borrow_mut().closed = true;
            }
            #[cfg(feature = "test-harness")]
            if std::env::var_os("MACDOCK_TEST_SETTINGS_ISLAND").is_some() {
                let mut st = state.borrow_mut();
                st.settings_probe_exit = settings_rc;
                st.closed = true;
            }
            continue;
        }
        if !modal && st.open_battery {
            st.open_battery = false;
            let (entries, scale_b, light_b) = (st.peripherals.clone(), st.scale, st.light);
            let cfg = st.cfg.clone();
            let anchor = {
                let idx = st
                    .items
                    .iter()
                    .position(|it| it.kind == ItemKind::Peripheral);
                let cx = idx
                    .and_then(|i| st.placed.get(i))
                    .map(|p| x + p.cx as i32)
                    .unwrap_or(x + width / 2);
                (cx, y)
            };
            drop(st);
            crate::battery_popup::run_peripherals_window(
                &entries,
                scale_b,
                light_b,
                anchor,
                &cfg,
                &|| state.borrow().closed,
                &|| std::mem::take(&mut state.borrow_mut().open_battery),
            );
            continue;
        }
        if !modal && st.open_centro {
            st.open_centro = false;
            let dock_anchor = st.centro_anchor.take();
            let anch = dock_anchor
                .or_else(|| st.menubar.as_ref().map(|mb| mb.centro_anchor()))
                .unwrap_or((
                    x + width - (12.0 * st.scale) as i32,
                    y + (6.0 * st.scale) as i32,
                ));
            let mut cfg_c = st.cfg.clone();
            let scale_c = st.scale;
            let light_c = st.light;
            let peripherals = if st.cfg.perifericos_centro {
                st.peripherals.clone()
            } else {
                Vec::new()
            };
            drop(st);
            let screen = macdock_native::monitors()
                .into_iter()
                .find(|monitor| {
                    let b = monitor.bounds;
                    anch.0 >= b.left && anch.0 < b.right && anch.1 >= b.top && anch.1 < b.bottom
                })
                .map(|monitor| {
                    let w = monitor.work;
                    (w.left, w.top, w.right - w.left, w.bottom - w.top)
                })
                .unwrap_or_else(crate::primary_bounds);
            if cfg_c.diagnostico {
                crate::log_error(
                    data_dir,
                    &format!("centro snapshot: flag consumida anchor={anch:?} dock={} screen={screen:?} scale={scale_c} estilo={}", dock_anchor.is_some(), cfg_c.centro_estilo),
                );
            }
            let state_for_centro = state.clone();
            let state_for_centro2 = state.clone();
            let t0 = std::time::Instant::now();
            let diag_c = cfg_c.diagnostico;
            let theme_changed = crate::centro_window::run_centro_window(
                &mut cfg_c,
                scale_c,
                light_c,
                anch,
                dock_anchor.is_none(),
                screen,
                &peripherals,
                &move || state_for_centro.borrow().closed,
                data_dir,
                &move || {
                    let st = state_for_centro2.borrow();
                    st.open_launcher || st.open_settings
                },
                &|| request_panel_settings(state),
                &|| {
                    let mut st = state.borrow_mut();
                    if st.closed || !std::mem::take(&mut st.open_centro) {
                        return false;
                    }
                    st.centro_anchor = None;
                    true
                },
            );
            crate::ui_worker::maybe_log_stall(data_dir, diag_c, "centro-modal", t0.elapsed());
            {
                let mut st = state.borrow_mut();
                st.cfg.centro_piezas = cfg_c.centro_piezas;
            }
            if theme_changed {
                let mut st2 = state.borrow_mut();
                st2.cfg.auto_theme = false;
                if std::fs::create_dir_all(data_dir).is_ok() {
                    let _ = std::fs::write(
                        Path::new(data_dir).join("config.ini"),
                        st2.cfg.to_ini_text(),
                    );
                }
                apply_dock_theme(
                    &mut st2,
                    macdock_native::registry::system_uses_light_theme(),
                );
                st2.last_cursor = (i32::MIN, i32::MIN);
            }
            continue;
        }
        let work_start = std::time::Instant::now();
        let cursor = match &mut scripted_mouse {
            Some(f) => {
                let mx = f(started.elapsed().as_secs_f32());
                (x + mx as i32, y + 10)
            }
            None => {
                let c = macdock_native::cursor_pos();
                (c.x, c.y)
            }
        };
        let mx = (cursor.0 - x) as f32;
        let slide_px_now = {
            let m = dock_metrics(st.cfg.icon_size as f32, st.scale);
            (st.slide * (m.bottom_m + m.bar_h + 8.0 * st.scale)) as i32
        };
        let ey = y + slide_px_now;
        let inside =
            mx >= -100.0 && mx <= width as f32 + 100.0 && cursor.1 >= ey && cursor.1 <= ey + height;
        let now = std::time::Instant::now();
        let dt = now
            .duration_since(*last_draw)
            .as_secs_f32()
            .clamp(0.001, 0.05);
        *last_draw = now;
        let target = if inside { 1.0 } else { 0.0 };
        use macdock_dock::animations::approach;
        let allowed = st.motion_allowed;
        st.mag = approach(st.mag, target, dt, 0.060, 0.01, allowed);
        let sliding = st.slide != st.slide_target;
        if sliding {
            st.slide = approach(st.slide, st.slide_target, dt, 0.050, 0.015, allowed);
            if st.slide == 1.0 {
                // Oculto por deslizamiento: liberar cachés pesadas.
                st.icon_bitmaps.clear();
                st.bg_column = None;
                st.caps_scratch = None;
                st.frame_scratch = Vec::new();
                st.frame_release_at = None;
                st.last_icon_insert = None;
            }
        }
        if inside {
            if st.mag_x < 0.0 || !st.pointer_inside {
                st.mag_x = mx;
            } else {
                st.mag_x = approach(st.mag_x, mx, dt, 0.022, 0.01, allowed);
            }
            st.mouse_x = st.mag_x;
        } else {
            st.mouse_x = -1000.0;
        }
        let was_inside = st.pointer_inside;
        st.pointer_inside = inside;
        if inside && !was_inside {
            refresh_language_item(&mut st);
        }
        let frame_ms = crate::anim_engine::now_ms();
        let mut bounce_frame = false;
        let mut bouncing = false;
        let launch_bounce = st.cfg.anim_launch_bounce;
        for item in st.items.iter_mut().filter(|it| it.launch_at_ms > 0) {
            bounce_frame = true;
            if !allowed
                || (!launch_bounce && item.kind != ItemKind::Downloads)
                || item.running
                || frame_ms - item.launch_at_ms >= bounce_duration_ms(item)
            {
                item.launch_at_ms = 0;
            } else {
                bouncing = true;
            }
        }
        st.motion_active = st.mag != target
            || (inside && st.mag_x != mx)
            || st.slide != st.slide_target
            || bouncing;
        // Hover por posición (como FastTick: cursor real o guionizado).
        let previous_hover = st.hover;
        {
            let kinds: Vec<DockItemKind> =
                st.items.iter().map(|it| layout_kind(&it.kind)).collect();
            let hit = if inside {
                hit_index(&st.placed, &kinds, st.mouse_x)
            } else {
                -1
            };
            st.hover = if hit >= 0 { Some(hit as usize) } else { None };
            if st.dragging {
                // El arrastre solo reordena en la capa de ratón real; en la
                // prueba guionizada se fuerza con drag_mouse más abajo.
            }
        }
        let moving_icons = st.cfg.fast_motion_magnifier(st.scale)
            && inside
            && st.cfg.magnify
            && st.cfg.magnification > 1.0
            && (st.mag != target
                || st.mag_x != mx
                || st.last_cursor.0 != i32::MIN && cursor.0 != st.last_cursor.0);
        let restore_icons = st.icons_in_motion && !moving_icons;
        st.icons_in_motion = moving_icons;
        let changed = restore_icons
            || previous_hover != st.hover
            || cursor != st.last_cursor
            || (st.mag - *last_mag).abs() > 0.001
            || (st.mag_x - *last_mx).abs() > 0.01
            || st.dragging
            || sliding
            || bounce_frame;
        st.last_cursor = cursor;
        let needs_draw = changed && !st.hidden_full;
        drop(st);
        if needs_draw {
            let mut st2 = state.borrow_mut();
            draw_dock(canvas, window, &mut st2, stats);
            *last_mag = st2.mag;
            *last_mx = st2.mag_x;
            let m2 = dock_metrics(st2.cfg.icon_size as f32, st2.scale);
            let spy = (st2.slide * (m2.bottom_m + m2.bar_h + 8.0 * st2.scale)) as i32;
            present(x, y + spy);
        }
        // Vista previa DWM: abrir tras 400 ms de hover (Dock.cs:4393) y
        // cerrar al salir del icono/area; clic enfoca la ventana destino.
        // La ventana vive en DockState para sobrevivir entre ráfagas del
        // arnés (la captura de la puerta ocurre tras terminar la ráfaga).
        {
            let hover_now = state.borrow().hover;
            let mut pw_opt = state.borrow_mut().preview.take();
            if pw_opt.is_some() {
                let (over, closed_ui, activate, dirty) = {
                    let pw = pw_opt.as_ref().unwrap();
                    let in_rect = cursor.0 >= pw.rect.0
                        && cursor.0 < pw.rect.0 + pw.rect.2
                        && cursor.1 >= pw.rect.1
                        && cursor.1 < pw.rect.1 + pw.rect.3;
                    let ui = pw.ui.borrow();
                    (in_rect, ui.closed, ui.activate, ui.dirty)
                };
                if let Some(h) = activate {
                    win32::bring_window_to_top(h);
                    win32::set_foreground_window(h);
                }
                let item_idx = pw_opt.as_ref().unwrap().item_idx;
                if closed_ui || activate.is_some() || (hover_now != Some(item_idx) && !over) {
                    pw_opt = None;
                    state.borrow_mut().hover_since = None;
                } else if dirty {
                    let pw = pw_opt.as_ref().unwrap();
                    draw_preview(pw, &state.borrow());
                    pw.window.present(pw.rect.0, pw.rect.1, 247);
                    pw.ui.borrow_mut().dirty = false;
                }
            }
            if pw_opt.is_none() {
                match hover_now {
                    Some(idx) => {
                        let eligible = {
                            let st = state.borrow();
                            preview_target(&st, idx, x, ey, mx, cursor.1, scripted_mouse.is_none())
                        };
                        if eligible {
                            let since_opt = state.borrow().hover_since;
                            match since_opt {
                                Some((i, since)) if i == idx => {
                                    if since.elapsed().as_millis() >= 400 {
                                        pw_opt = open_preview(&state.borrow(), idx, x, y);
                                        state.borrow_mut().hover_since = None;
                                    }
                                }
                                _ => {
                                    state.borrow_mut().hover_since =
                                        Some((idx, std::time::Instant::now()))
                                }
                            }
                        } else {
                            state.borrow_mut().hover_since = None;
                        }
                    }
                    None => state.borrow_mut().hover_since = None,
                }
            }
            state.borrow_mut().preview = pw_opt;
        }
        // Borde (EdgeTick, Dock.cs:5507): pantalla completa, esquinas
        // calientes y auto-ocultamiento por ventana que tapa el dock.
        {
            let edge_need = {
                let st = state.borrow();
                (st.cfg.auto_hide && !st.cfg.reserve_space)
                    || st.cfg.hot_corners
                    || st.cfg.lanzador_esquina != 0
            };
            // Sin timer fijo: la revisión de borde corre cuando el
            // cursor se movió desde la última, cuando vence la
            // permanencia de una esquina (350 ms) o la primera vez.
            // El plazo de la esquina gobierna el único despertar.
            let corner_due = {
                let st = state.borrow();
                (st.cfg.hot_corners || st.cfg.lanzador_esquina != 0)
                    && st
                        .corners
                        .next_deadline(std::time::Instant::now())
                        .is_some_and(|ms| ms == 0)
            };
            let edge_due = {
                let st = state.borrow();
                corner_due || st.edge_last.is_none() || st.last_edge_cursor != cursor
            };
            let game_visibility = std::mem::take(&mut state.borrow_mut().game_visibility_dirty);
            if (edge_need && edge_due) || game_visibility {
                state.borrow_mut().edge_last = Some(std::time::Instant::now());
                state.borrow_mut().last_edge_cursor = cursor;
                // Pantalla completa solo al cambiar el primer
                // plano (como el hook del juez): al arrancar se
                // toma línea base sin ocultar nada.
                let fg_now = win32::foreground_window() as isize;
                let fg_changed = {
                    let mut st2 = state.borrow_mut();
                    if st2.last_fg == 0 {
                        st2.last_fg = fg_now;
                        false
                    } else if st2.last_fg != fg_now {
                        st2.last_fg = fg_now;
                        true
                    } else {
                        false
                    }
                };
                let effects = crate::game_mode::effects();
                let full_now = if effects.active {
                    effects.hide_fullscreen
                } else if game_visibility && !edge_need {
                    false
                } else if fg_changed || state.borrow().game_signal {
                    crate::widgets::reassert_desktop();
                    crate::player_window::reassert_desktop();
                    compute_full_app(&state.borrow(), window)
                } else {
                    state.borrow().full_app
                };
                if full_now != state.borrow().full_app {
                    {
                        let mut st = state.borrow_mut();
                        st.full_app = full_now;
                        st.full_app_gate
                            .store(full_now, std::sync::atomic::Ordering::Relaxed);
                    }
                    let widget_batteries = if full_now {
                        Vec::new()
                    } else {
                        state.borrow().peripherals.clone()
                    };
                    crate::widgets::hide(full_now, &widget_batteries);
                    crate::player_window::apply((&state.borrow().cfg).into(), data_dir, full_now);
                    if let Some(mb) = state.borrow_mut().menubar.as_mut() {
                        mb.set_full(full_now);
                    }
                    if full_now {
                        hide_fullscreen(state, window);
                    } else {
                        let covered_now = {
                            let st = state.borrow();
                            st.cfg.auto_hide
                                && !st.cfg.reserve_space
                                && dock_covered(&st, window, x, y)
                        };
                        if !covered_now {
                            show_dock(state, window);
                        }
                    }
                    let (hide, diag) = {
                        let st = state.borrow();
                        (st.cfg.hide_taskbar, st.cfg.diagnostico)
                    };
                    state
                        .borrow_mut()
                        .taskbar
                        .on_fullscreen_change(full_now, hide, diag);
                }
                if !state.borrow().full_app {
                    let blocked = {
                        let st = state.borrow();
                        st.dragging
                            || st.pressed.is_some()
                            || st.stack.is_some()
                            || st.volume_popup.is_some()
                            || st
                                .preview
                                .as_ref()
                                .map(|pw| {
                                    cursor.0 >= pw.rect.0
                                        && cursor.0 < pw.rect.0 + pw.rect.2
                                        && cursor.1 >= pw.rect.1
                                        && cursor.1 < pw.rect.1 + pw.rect.3
                                })
                                .unwrap_or(false)
                    };
                    if !blocked {
                        let (hot, lanz) = {
                            let st = state.borrow();
                            (st.cfg.hot_corners, st.cfg.lanzador_esquina)
                        };
                        if hot || lanz != 0 {
                            let bounds = screen_bounds_of(window);
                            let buttons = win32::key_down(0x01) || win32::key_down(0x02);
                            let action = state.borrow_mut().corners.tick(
                                cursor,
                                bounds,
                                false,
                                hot,
                                lanz,
                                buttons,
                                std::time::Instant::now(),
                            );
                            match action {
                                Some(3) => {
                                    state.borrow_mut().open_launcher = true;
                                }
                                Some(1) => {
                                    win32::press_keys(&[0x5B, 0x09]);
                                }
                                Some(2) => {
                                    win32::press_keys(&[0x5B, 0x44]);
                                }
                                _ => {}
                            }
                        }
                        let hide_wanted = {
                            let st = state.borrow();
                            st.cfg.auto_hide
                                && !st.cfg.reserve_space
                                && dock_covered(&st, window, x, y)
                        };
                        let dock_shown = {
                            let st = state.borrow();
                            !st.hidden_full && st.slide_target == 0.0
                        };
                        if !hide_wanted {
                            state.borrow_mut().peeking = false;
                            if !dock_shown {
                                show_dock(state, window);
                            }
                        } else if !dock_shown {
                            let sb = screen_bounds_of(window);
                            let in_x = cursor.0 >= x && cursor.0 <= x + width;
                            if in_x && cursor.1 >= sb.3 - 2 {
                                state.borrow_mut().peeking = true;
                                state.borrow_mut().leave_since = None;
                                show_dock(state, window);
                            }
                        } else {
                            let (in_x, zone_top) = {
                                let st = state.borrow();
                                let m = dock_metrics(st.cfg.icon_size as f32, st.scale);
                                let top = st.window_h as f32 - m.bottom_m - m.bar_h;
                                let zone = y as f32 + top
                                    - if st.mag > 0.05 {
                                        m.ic * (st.cfg.magnification - 1.0)
                                    } else {
                                        0.0
                                    }
                                    - 10.0 * st.scale;
                                (cursor.0 >= x && cursor.0 <= x + width, zone as i32)
                            };
                            if in_x && cursor.1 >= zone_top {
                                state.borrow_mut().peeking = true;
                                state.borrow_mut().leave_since = None;
                            } else {
                                let leave = state.borrow().leave_since;
                                match leave {
                                    None => {
                                        state.borrow_mut().leave_since =
                                            Some(std::time::Instant::now())
                                    }
                                    Some(t) => {
                                        let limit_ms = if state.borrow().peeking { 600 } else { 0 };
                                        if t.elapsed().as_millis() as i64 > limit_ms {
                                            hide_dock(state);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        // Expiración de la caché de iconos: a los 10 s sin inserciones
        // se reduce a 256 KiB (el reposo tras barrer vuelve a ~10 MiB).
        {
            let mut st = state.borrow_mut();
            if let Some(t) = st.last_icon_insert {
                if t.elapsed().as_secs() >= 10
                    && !st.pointer_inside
                    && st.icon_bitmaps.bytes() > 256 * 1024
                {
                    st.icon_bitmaps.evict_down_to(256 * 1024);
                    st.last_icon_insert = None;
                    // Segundo compactado tras expirar: el churn del
                    // asentamiento ya pasó (T0, palanca 8).
                    win32::heap_compact_process();
                }
            }
        }
        // Menú contextual: apertura por bandera (clic derecho) y cierre
        // por acción, Esc o clic fuera; la acción se ejecuta al cerrar.
        if !modal {
            let flag = state.borrow_mut().open_menu.take();
            if let Some((hit, sx, sy)) = flag {
                state.borrow_mut().preview = None;
                let menu_items = build_menu_items(&state.borrow(), hit);
                let opened = open_menu_window(&state.borrow(), menu_items, sx, sy, false, None);
                state.borrow_mut().menu = opened;
                state.borrow_mut().layout_menu_targets = None;
                state.borrow_mut().layout_menu_window = 0;
            }
            let layouts_flag = state.borrow_mut().open_layouts.take();
            if let Some((sx, sy)) = layouts_flag {
                let (layout_items, targets, target_hwnd, focus) = {
                    let st = state.borrow();
                    let target_hwnd = st.utilities.foreground_window();
                    let (rows, targets) =
                        crate::dock_utilities::layout_menu_for(st.utilities.as_ref(), target_hwnd);
                    let focus = rows.iter().position(|(_, current)| *current);
                    let menu_items = rows
                        .iter()
                        .map(|(name, current)| {
                            let mark = if *current { "  \u{2713}" } else { "" };
                            let mut item =
                                MenuItem::new(&format!("{}{}", name, mark), MenuAction::None);
                            item.bold = *current;
                            item
                        })
                        .collect::<Vec<_>>();
                    (menu_items, targets, target_hwnd, focus)
                };
                if !layout_items.is_empty() {
                    state.borrow_mut().preview = None;
                    let opened =
                        open_menu_window(&state.borrow(), layout_items, sx, sy, true, focus);
                    let mut st = state.borrow_mut();
                    st.menu = opened;
                    st.layout_menu_targets = Some(targets);
                    st.layout_menu_window = target_hwnd;
                }
            }
            let mut mw_opt = state.borrow_mut().menu.take();
            if mw_opt.is_some() {
                let (closed, dirty, result, outside) = {
                    let mw = mw_opt.as_ref().unwrap();
                    let ui = mw.ui.borrow();
                    let down_now = win32::key_down(0x01);
                    let outside = down_now
                        && !mw.was_down
                        && !(cursor.0 >= mw.rect.0
                            && cursor.0 < mw.rect.0 + mw.rect.2
                            && cursor.1 >= mw.rect.1
                            && cursor.1 < mw.rect.1 + mw.rect.3);
                    (ui.closed, ui.dirty, ui.result, outside)
                };
                if closed || outside {
                    let items_take = mw_opt.as_ref().unwrap().items.clone();
                    let targets = state.borrow_mut().layout_menu_targets.take();
                    let target_hwnd = state.borrow_mut().layout_menu_window;
                    state.borrow_mut().layout_menu_window = 0;
                    mw_opt = None;
                    if let Some(act) = result {
                        if let Some(hkls) = targets {
                            if let Some(hkl) = hkls.get(act).copied() {
                                let changed = {
                                    let mut st = state.borrow_mut();
                                    st.utilities.post_layout_change(target_hwnd, hkl);
                                    refresh_language_item(&mut st)
                                };
                                if changed {
                                    let mut st2 = state.borrow_mut();
                                    draw_dock(canvas, window, &mut st2, stats);
                                    let m2 = dock_metrics(st2.cfg.icon_size as f32, st2.scale);
                                    let spy = (st2.slide
                                        * (m2.bottom_m + m2.bar_h + 8.0 * st2.scale))
                                        as i32;
                                    drop(st2);
                                    present(x, y + spy);
                                }
                            }
                        } else {
                            execute_menu_action(state, window, data_dir, &items_take, act);
                        }
                    }
                } else {
                    let down_now = win32::key_down(0x01);
                    mw_opt.as_mut().unwrap().was_down = down_now;
                    if dirty {
                        let hwnd = mw_opt.as_ref().unwrap().window.hwnd();
                        macdock_native::window::invalidate(hwnd);
                        mw_opt.as_ref().unwrap().ui.borrow_mut().dirty = false;
                    }
                }
            }
            state.borrow_mut().menu = mw_opt;
            if state.borrow().open_volume.is_some() {
                continue;
            }
        }
        // Pila abierta: toggle por bandera (`activate` en Descargas/
        // Escritorio) y cierre/dibujo por dirty de su ventana.
        if !modal {
            let flag = state.borrow_mut().open_stack.take();
            if let Some(idx) = flag {
                let same = state.borrow().stack.as_ref().map(|sw| sw.item_idx) == Some(idx);
                state.borrow_mut().stack = None;
                if !same {
                    let opened = open_stack_window(&state.borrow(), idx, x, y);
                    state.borrow_mut().stack = opened;
                }
            }
            // Menú contextual de la pila (clic derecho en una entrada):
            // se muestra desde el bucle, no desde el handler.
            let ctx_req = state
                .borrow()
                .stack
                .as_ref()
                .and_then(|sw| sw.ui.borrow_mut().ctx_request.take());
            if let Some((entry_idx, sx, sy)) = ctx_req {
                let (path, is_dir, light) = {
                    let st = state.borrow();
                    match st.stack.as_ref() {
                        Some(sw) => {
                            let ui = sw.ui.borrow();
                            match ui.entries.get(entry_idx) {
                                Some(e) => (e.path.clone(), e.dir, ui.light),
                                None => (String::new(), false, ui.light),
                            }
                        }
                        None => (String::new(), false, st.light),
                    }
                };
                if !path.is_empty() {
                    if let Some(sw) = state.borrow().stack.as_ref() {
                        sw.ui.borrow_mut().ctx_open = true;
                    }
                    let rows = stack_ctx_items(is_dir);
                    let ctx_items: Vec<crate::context_menu::CtxItem> =
                        rows.iter().map(|(it, _)| it.clone()).collect();
                    let picked = crate::context_menu::run_context_menu(sx, sy, &ctx_items, light);
                    if let Some(sw) = state.borrow().stack.as_ref() {
                        sw.ui.borrow_mut().ctx_open = false;
                    }
                    if let Some(choice) = picked {
                        if let Some((_, action)) = rows.get(choice) {
                            let mut close_after = false;
                            match action {
                                StackCtxAction::Open => {
                                    if is_dir {
                                        if let Some(sw) = state.borrow().stack.as_ref() {
                                            sw.ui.borrow_mut().enter_folder(path.clone());
                                        }
                                    } else {
                                        macdock_native::shell_execute_open(Path::new(&path));
                                        close_after = true;
                                    }
                                }
                                StackCtxAction::QuickLook => {
                                    if let Some(sw) = state.borrow().stack.as_ref() {
                                        sw.ui.borrow_mut().quicklook = Some(path.clone());
                                    }
                                    close_after = true;
                                }
                                StackCtxAction::ExplorerDir => {
                                    macdock_native::shell_execute_open_args(
                                        Path::new("explorer.exe"),
                                        &format!("\"{path}\""),
                                    );
                                    close_after = true;
                                }
                                StackCtxAction::Reveal => {
                                    macdock_native::shell_execute_open_args(
                                        Path::new("explorer.exe"),
                                        &format!("/select,\"{path}\""),
                                    );
                                    close_after = true;
                                }
                                StackCtxAction::CopyPath => {
                                    macdock_native::ole::clipboard_set_text(&path);
                                }
                            }
                            if let Some(sw) = state.borrow().stack.as_ref() {
                                let mut ui = sw.ui.borrow_mut();
                                if close_after {
                                    ui.closed = true;
                                }
                                ui.dirty = true;
                            }
                        }
                    }
                }
            }
            let mut close_stack = false;
            if let Some(sw) = state.borrow().stack.as_ref() {
                let (closed, dirty) = {
                    let ui = sw.ui.borrow();
                    (ui.closed, ui.dirty)
                };
                if closed {
                    close_stack = true;
                } else if dirty {
                    macdock_native::window::invalidate(sw.window.hwnd());
                    sw.ui.borrow_mut().dirty = false;
                }
            }
            if close_stack {
                let sw = state.borrow_mut().stack.take();
                let ql = sw.as_ref().and_then(|sw| sw.ui.borrow().quicklook.clone());
                if let Some(path) = ql {
                    let light = state.borrow().light;
                    crate::finder_window::run_quicklook(&path, light);
                }
            }
        }
        // Isla (Ola B): un paso por iteración; su propio trotleo de 16 ms
        // y `wake_ms` gobiernan el dibujo y los despertares en reposo.
        // MenuBar (Ola C): app activa, auto-ocultación y repintado por clave.
        {
            let mut st = state.borrow_mut();
            if st.glass.is_some() {
                let metrics = dock_metrics(st.cfg.icon_size as f32, st.scale);
                let bar = st
                    .placed
                    .first()
                    .zip(st.placed.last())
                    .filter(|_| !st.full_app && st.slide == 0.0)
                    .map(|(first, last)| macdock_native::Rect {
                        left: x + (first.x - metrics.pad_x).floor() as i32,
                        top: y + (height as f32 - metrics.bottom_m - metrics.bar_h).floor() as i32,
                        right: x + (last.x + last.w + metrics.pad_x).ceil() as i32,
                        bottom: y + (height as f32 - metrics.bottom_m).ceil() as i32,
                    });
                let frozen = bar
                    .filter(|_| st.pointer_inside && st.cfg.magnify && st.cfg.magnification > 1.0);
                let was_frozen = std::mem::replace(&mut st.glass_frozen, frozen.is_some());
                let glass = st.glass.as_mut().unwrap();
                let changed = if let Some(rect) = frozen {
                    glass.tick_frozen(rect)
                } else {
                    if was_frozen {
                        glass.release_dock_band();
                    }
                    glass.tick_dock(bar, was_frozen)
                };
                if changed {
                    draw_dock(canvas, window, &mut st, stats);
                    present(x, y);
                }
            }
            if st.cfg.diagnostico {
                crate::glass_engine::log_stats(data_dir, false);
            }
            if let Some(isl) = st.island.as_mut() {
                isl.tick();
                let offset = isl.take_offset();
                let panel = isl.take_panel();
                if offset.is_some() || panel.is_some_and(|v| v != st.cfg.isla_ultimo_panel) {
                    let mut cfg = crate::load_or_create_config(data_dir);
                    if let Some((dx, dy)) = offset {
                        st.cfg.isla_dx = dx;
                        st.cfg.isla_dy = dy;
                        cfg.isla_dx = dx;
                        cfg.isla_dy = dy;
                    }
                    if let Some(panel) = panel {
                        st.cfg.isla_ultimo_panel = panel;
                        cfg.isla_ultimo_panel = panel;
                    }
                    let _ =
                        std::fs::write(Path::new(data_dir).join("config.ini"), cfg.to_ini_text());
                }
            }
            let tray_active = st.taskbar.tray_active();
            let animate_tray = st.motion_allowed && !crate::game_mode::effects().active;
            let (want_centro, want_launcher, want_settings, want_tray, menu, volume_wheel) =
                if let Some(mb) = st.menubar.as_mut() {
                    let menu = mb.tick(cursor, tray_active, animate_tray);
                    (
                        mb.take_open_centro(),
                        mb.take_open_launcher(),
                        mb.take_open_settings(),
                        mb.take_tray_anchor(),
                        menu,
                        mb.take_volume_wheel(),
                    )
                } else {
                    (false, false, false, None, None, (0, 0))
                };
            if st.cfg.volumen_app_menu && volume_wheel.0 != 0 && st.volume_rx.is_none() {
                queue_app_volume(
                    &mut st,
                    AppVolumeTarget::Pid(volume_wheel.0),
                    volume_wheel.1,
                );
            }
            if menu.is_some() {
                st.menubar_menu = menu;
            }
            if want_centro {
                st.open_centro = true;
                st.centro_anchor = None;
            }
            if want_launcher {
                st.open_launcher = true;
            }
            if want_settings {
                st.open_settings = true;
            }
            if let Some(anchor) = want_tray {
                let hide = st.cfg.hide_taskbar;
                let diag = st.cfg.diagnostico;
                let full = st.full_app;
                st.taskbar.show_tray(anchor, hide, diag, full);
            }
        }
        // Barra de tareas y bandeja (`HideTaskbar`/`ShowTray` del juez):
        // eventos WinEvent en cola, temporizadores de la bandeja y repaso de 1 s.
        {
            let events = win32::drain_win_events();
            let foreground_changed = events.iter().any(|(event, _)| *event == 0x0003);
            let signal = std::mem::take(&mut state.borrow_mut().game_signal);
            if foreground_changed || signal {
                update_game_mode(state, window, data_dir);
            }
            let effects = crate::game_mode::effects();
            let mut st = state.borrow_mut();
            let language_changed = foreground_changed && refresh_language_item(&mut st);
            let mut animation_config =
                macdock_dock::animations::WindowAnimationConfig::from_config(&st.cfg);
            animation_config.anim_ventanas &= st.motion_allowed;
            let animate_windows = !effects.active
                && !st.full_app
                && st.external_animations
                && (animation_config.abrir_enabled()
                    || animation_config.genie_enabled()
                    || animation_config.cerrar_enabled());
            st.taskbar.sync_motion_events(animate_windows);
            if animate_windows {
                let first = st.window_animations.is_none();
                let mut engine = st.window_animations.take().unwrap_or_else(|| {
                    Box::new(crate::anim_engine::AnimEngine::new(animation_config))
                });
                let changed = engine.configure(animation_config);
                if first || changed {
                    engine.foreground_changed(win32::foreground_window());
                }
                for &(event, hwnd) in &events {
                    use macdock_dock::window_anims::{
                        EVENT_MINIMIZE_END, EVENT_MINIMIZE_START, EVENT_SHOW,
                    };
                    if matches!(
                        event,
                        EVENT_MINIMIZE_START | EVENT_MINIMIZE_END | EVENT_SHOW
                    ) {
                        let item = st
                            .items
                            .iter()
                            .position(|item| item.windows.contains(&hwnd))
                            .or_else(|| {
                                if win32::window_process_id(hwnd) == std::process::id()
                                    || win32::get_ancestor(hwnd, 2) != hwnd
                                {
                                    return None;
                                }
                                let path = win32::process_path(win32::window_process_id(hwnd))?;
                                let path = norm_path(&path);
                                st.items.iter().position(|item| {
                                    item.kind == ItemKind::App
                                        && !item.target.is_empty()
                                        && !entry_is_explorer(item)
                                        && norm_path(&item.target) == path
                                })
                            });
                        let center = item.and_then(|index| dock_tile_point(&st, index));
                        let metrics = dock_metrics(st.cfg.icon_size as f32, st.scale);
                        let slide = st.slide * (metrics.bottom_m + metrics.bar_h + 8.0 * st.scale);
                        engine.set_target(
                            hwnd,
                            center.map(|(ix, iy)| (x + ix, y + slide as i32 + iy)),
                        );
                    }
                    engine.on_event(event, hwnd);
                }
                if engine.wake_ms().is_some() {
                    engine.tick();
                }
                st.window_animations = Some(engine);
            } else {
                st.window_animations = None;
            }
            let own_pid = std::process::id();
            st.running_refresh_pending |= st.taskbar_created
                || events.iter().any(|&(event, hwnd)| {
                    if matches!(event, 0x8001 | 0x8003)
                        && st.items.iter().any(|item| item.windows.contains(&hwnd))
                    {
                        return true;
                    }
                    let pid = win32::window_process_id(hwnd);
                    pid != 0
                        && (pid != own_pid || finder_window_class(&win32::class_name(hwnd)))
                        && win32::get_ancestor(hwnd, 2) == hwnd
                        && (event == 0x0003
                            || (matches!(event, 0x8000 | 0x8002) && win32::is_window_visible(hwnd)))
                });
            if language_changed {
                draw_dock(canvas, window, &mut st, stats);
                let m = dock_metrics(st.cfg.icon_size as f32, st.scale);
                let offset = (st.slide * (m.bottom_m + m.bar_h + 8.0 * st.scale)) as i32;
                present(x, y + offset);
            }
            if foreground_changed && !effects.static_glass {
                #[cfg(feature = "test-harness")]
                crate::glass_engine::trace::count(crate::glass_engine::trace::Event::Foreground);
                crate::glass_engine::invalidate_probes();
                crate::widgets::refresh_visible_glass();
            }
            if !effects.active && (st.taskbar_created || foreground_changed) {
                crate::widgets::reassert_desktop();
                crate::player_window::reassert_desktop();
            }
            let hide = st.cfg.hide_taskbar;
            let diag = st.cfg.diagnostico;
            let full = st.full_app;
            st.taskbar.bind_overflow_window(window.hwnd());
            if !effects.active {
                for &(ev, hwnd) in &events {
                    st.taskbar.tray_visibility_event(ev, hwnd, hide, diag, full);
                }
                st.taskbar
                    .tray_timers(std::time::Instant::now(), hide, diag, full);
                let overflow_name = if st.taskbar.overflow_error() {
                    "No se pudo abrir. Usa la bandeja de Windows"
                } else {
                    "Mostrar iconos ocultos"
                };
                if let Some(item) = st
                    .items
                    .iter_mut()
                    .find(|i| i.kind == ItemKind::HiddenIcons)
                {
                    if item.name != overflow_name {
                        item.name.clear();
                        item.name.push_str(overflow_name);
                    }
                }
            }
            if st.taskbar.is_active() {
                let hide = st.cfg.hide_taskbar;
                let diag = st.cfg.diagnostico;
                let full = st.full_app;
                if st.taskbar_created {
                    st.taskbar_created = false;
                    st.taskbar.on_taskbar_created(hide, diag, full);
                }
                for (ev, hwnd) in events {
                    st.taskbar.trace_win_event(ev, hwnd);
                    if ev == 0x0003 {
                        st.taskbar.on_foreground_event(hide, diag, full);
                        continue;
                    }
                    if hide && crate::taskbar::is_taskbar_window(hwnd) {
                        st.taskbar.visibility_event(ev, hwnd, hide, diag, full);
                    }
                }
                let now = std::time::Instant::now();
                let due = match st.last_taskbar_poll {
                    None => true,
                    Some(t) => t.elapsed().as_millis() >= 1000,
                };
                if due {
                    st.last_taskbar_poll = Some(now);
                    if hide {
                        st.taskbar.update_policy(hide, diag, full);
                    }
                    st.taskbar.check_tray_flow(now, hide, diag, full);
                    let options = st.keyboard_hook.as_ref().map(|(_, flags)| flags.clone());
                    let config = keyboard_hook_options(&st.cfg);
                    drop(st);
                    if let Some(options) = options {
                        refresh_keyboard_options(&options, config);
                    }
                }
            } else {
                st.taskbar_created = false;
            }
        }
        // Aviso de descargas: equivalente al FileSystemWatcher de C#
        // (Dock.cs:1100-1134), con sondeo de 1 s para no bloquear el tick.
        {
            let due = state
                .borrow()
                .downloads_scan
                .is_none_or(|t| t.elapsed().as_millis() >= 1000);
            if due {
                let target = {
                    let mut st = state.borrow_mut();
                    st.downloads_scan = Some(std::time::Instant::now());
                    st.items
                        .iter()
                        .find(|item| item.kind == ItemKind::Downloads)
                        .map(|item| item.target.clone())
                };
                if let Some(target) = target.filter(|target| !target.is_empty()) {
                    let initialized = state.borrow().downloads_initialized;
                    let names = download_files(&target);
                    let (added, index) = {
                        let mut st = state.borrow_mut();
                        let mut added = 0usize;
                        for name in names {
                            if st.downloads_seen.insert(name) && initialized {
                                added += 1;
                            }
                        }
                        st.downloads_initialized = true;
                        let index = st
                            .items
                            .iter()
                            .position(|item| item.kind == ItemKind::Downloads);
                        (added, index)
                    };
                    if added > 0 {
                        let mut st = state.borrow_mut();
                        if let Some(index) = index {
                            st.items[index].badge += added;
                            st.items[index].launch_at_ms = crate::anim_engine::now_ms();
                        }
                        draw_dock(canvas, window, &mut st, stats);
                        let metrics = dock_metrics(st.cfg.icon_size as f32, st.scale);
                        let spy =
                            (st.slide * (metrics.bottom_m + metrics.bar_h + 8.0 * st.scale)) as i32;
                        drop(st);
                        present(x, y + spy);
                    }
                }
            }
        }
        // Anclados de la barra de tareas de Windows: se copian al Dock
        // cuando aparece un .lnk nuevo (Dock.cs:1180-1206).
        {
            let due = state
                .borrow()
                .taskbar_pins_scan
                .is_none_or(|t| t.elapsed().as_millis() >= 2000);
            if due {
                let folder = taskbar_pins_folder().filter(|folder| folder.is_dir());
                if let Some(folder) = folder {
                    let initialized = state.borrow().taskbar_pins_initialized;
                    let new = {
                        let mut st = state.borrow_mut();
                        st.taskbar_pins_scan = Some(std::time::Instant::now());
                        new_taskbar_pins(&folder, &mut st.taskbar_pins_seen)
                    };
                    if !initialized {
                        state.borrow_mut().taskbar_pins_initialized = true;
                    } else if !new.is_empty() {
                        let at = state
                            .borrow()
                            .items
                            .iter()
                            .filter(|item| item.lnk_name.is_some())
                            .count();
                        pin_drop(state, data_dir, &new, at);
                    }
                }
            }
        }
        // BatteryHub periódico (Dock.cs:2035-2086): escaneo cada 5 min
        // solo si algo muestra los periféricos; el plazo de 2 s lo
        // aplica el proveedor dentro del barrido PnP.
        {
            let due = {
                let st = state.borrow();
                let now = std::time::Instant::now();
                ((battery_wanted(&st.cfg) || crate::widgets::battery_visible())
                    && pnp_due(st.last_pnp_scan, now))
                    || (st.cfg.battery_hub && reconnect_due(st.battery_reconnect_at, now))
            };
            if due && !crate::game_mode::effects().pause_updates {
                let mut errors = Vec::new();
                let pnp = macdock_battery::pnp::PnpBatteryProvider;
                let readings = macdock_battery::scan_hub(&[&pnp], &|| false, &|| 0, &mut errors);
                let now_ms = crate::anim_engine::now_ms();
                let mut st = state.borrow_mut();
                st.last_pnp_scan = Some(std::time::Instant::now());
                st.battery_reconnect_at = None;
                st.pstate.apply(&readings, now_ms);
                let new_entries = visible_peripherals(&st.pstate.entries, &st.cfg);
                crate::widgets::update_batteries(&new_entries);
                let changed =
                    peripheral_signature(&new_entries) != peripheral_signature(&st.peripherals);
                {
                    let DockState {
                        island,
                        cfg,
                        peripherals,
                        ..
                    } = &mut *st;
                    if let Some(isl) = island {
                        isl.update_system_notice(cfg);
                        if changed {
                            isl.update_peripheral_notice(cfg, peripherals, &new_entries);
                        }
                        if changed && cfg.perifericos_isla {
                            isl.set_peripherals(new_entries.clone());
                        }
                    }
                }
                st.peripherals = new_entries;
                if changed {
                    drop(st);
                    let mut st2 = state.borrow_mut();
                    draw_dock(canvas, window, &mut st2, stats);
                    let m2 = dock_metrics(st2.cfg.icon_size as f32, st2.scale);
                    let spy = (st2.slide * (m2.bottom_m + m2.bar_h + 8.0 * st2.scale)) as i32;
                    present(x, y + spy);
                }
            }
        }
        // AppNap (Dock.cs:3597): cada 3 s, solo con el interruptor
        // activado o con algo frenado por despertar. Sin batería o
        // con el interruptor apagado se despierta todo (WakeAll).
        {
            let due = {
                let st = state.borrow();
                (st.cfg.app_nap || st.nap.count() > 0)
                    && match st.last_nap {
                        None => true,
                        Some(t) => t.elapsed().as_millis() >= 3000,
                    }
            };
            if due && !crate::game_mode::effects().active {
                let enabled = state.borrow().cfg.app_nap;
                let on_battery = sys::system_battery()
                    .is_some_and(|(_, charging, present)| present && !charging);
                let mut st = state.borrow_mut();
                st.last_nap = Some(std::time::Instant::now());
                if !enabled || !on_battery {
                    if st.nap.count() > 0 {
                        st.nap.wake_all();
                    }
                } else {
                    st.nap.update();
                }
            }
        }
        if !modal && modal_switch_requested(&state.borrow()) {
            continue;
        }
        {
            let received = state
                .borrow()
                .volume_rx
                .as_ref()
                .and_then(|rx| rx.try_recv().ok());
            if received.is_some() {
                let mut st = state.borrow_mut();
                st.volume_rx = None;
                if let Some((name, volume, muted)) = received.flatten() {
                    if st.cfg.volumen_app_osd {
                        st.volume_osd = Some(VolumeOsd {
                            name,
                            volume,
                            muted,
                            shown: std::time::Instant::now(),
                            duration: std::time::Duration::from_secs_f32(
                                st.cfg.volumen_app_osd_seg.clamp(0.5, 5.0),
                            ),
                        });
                    }
                }
            }
            let (active, expired) = {
                let st = state.borrow();
                let active = st
                    .volume_osd
                    .as_ref()
                    .is_some_and(|osd| osd.shown.elapsed() < osd.duration);
                (active, st.osd_painted && !active)
            };
            if active || expired {
                let mut st = state.borrow_mut();
                if expired {
                    st.volume_osd = None;
                    st.osd_painted = false;
                } else {
                    st.osd_painted = true;
                }
                draw_dock(canvas, window, &mut st, stats);
                let spy = {
                    let m2 = dock_metrics(st.cfg.icon_size as f32, st.scale);
                    (st.slide * (m2.bottom_m + m2.bar_h + 8.0 * st.scale)) as i32
                };
                drop(st);
                present(x, y + spy);
            }
        }
        {
            let mut st = state.borrow_mut();
            // Los menús y el arrastre guardan índices de la composición actual.
            if st.running_refresh_pending
                && !crate::game_mode::effects().pause_updates
                && st.menu.is_none()
                && st.pressed.is_none()
                && !st.dragging
            {
                st.running_refresh_pending = false;
                let show_open = st.cfg.mostrar_aplicaciones_abiertas;
                let count = st.items.len();
                let (layout_changed, dots_changed) = refresh_running(&mut st.items, show_open);
                if layout_changed {
                    st.preview = None;
                    st.hover = None;
                    st.hover_since = None;
                    st.last_cursor = (i32::MIN, i32::MIN);
                }
                let view = if st.items.len() != count {
                    resize_dock(&mut st, window)
                } else {
                    None
                };
                if layout_changed || dots_changed {
                    let m = dock_metrics(st.cfg.icon_size as f32, st.scale);
                    let offset = (st.slide * (m.bottom_m + m.bar_h + 8.0 * st.scale)) as i32;
                    if let Some(view) = view {
                        let (x, y, _, _) = view.bounds;
                        draw_dock(&view.canvas, window, &mut st, stats);
                        view.surface.present_existing(x, y + offset, 255);
                    } else {
                        draw_dock(canvas, window, &mut st, stats);
                        present(x, y + offset);
                    }
                }
            }
        }
        if let Some(d) = duration_ms {
            if started.elapsed().as_millis() >= d as u128 {
                break;
            }
        }
        if scripted_mouse.is_none() && st_is_settled(state) {
            // Liberación ociosa del frame/tapas a los 1,5 s sin uso
            // (un disparo; en animación se retienen para no recrearlos).
            let release_at = state.borrow().frame_release_at;
            if let Some(at) = release_at {
                if at.elapsed().as_millis() >= 1500 {
                    let mut st = state.borrow_mut();
                    st.caps_scratch = None;
                    release_frame_idle(&mut st.frame_scratch);
                    st.frame_release_at = None;
                }
            }
            // Tras el pico de arranque (primer dibujo asentado), devolver
            // las páginas libres del heap una sola vez (T0, palanca 4).
            if !state.borrow().startup_compacted {
                state.borrow_mut().startup_compacted = true;
                win32::heap_compact_process();
            }
            // Reposo: bloquear hasta el próximo mensaje; con borde activo
            // (auto-ocultar/esquinas) despertares de 120 ms como el timer.
            let (wake, _source) = {
                let st = state.borrow();
                let mut best = None;
                let mut source = "";
                let mut consider = |deadline: Option<u64>, label| {
                    if let Some(ms) = deadline.filter(|&ms| best.is_none_or(|current| ms < current))
                    {
                        best = Some(ms);
                        source = label;
                    }
                };
                consider(player_wake, "reproductor");
                consider(widget_glass_wake, "widgets");
                // Un clic fuera del menú no envía mensajes a nuestras ventanas.
                consider(st.menu.is_some().then_some(16), "menu");
                consider(st.icons_in_motion.then_some(16), "iconos");
                consider(
                    st.window_animations
                        .as_ref()
                        .and_then(|engine| engine.wake_ms()),
                    "animacion",
                );
                consider(
                    st.system_hud
                        .as_ref()
                        .and_then(crate::volume_hud::Hud::wake),
                    "volumen-sistema",
                );
                if let Some(at) = st.next_theme_check.filter(|_| st.cfg.auto_theme) {
                    let ms = (at
                        .saturating_duration_since(std::time::Instant::now())
                        .as_millis() as u64)
                        .max(1);
                    consider(Some(ms), "tema");
                }
                consider(
                    st.glass.as_ref().and_then(|glass| {
                        if st.glass_frozen && glass.has_frame() {
                            // Al saltar fuera de la ventana, el Dock puede no recibir WM_MOUSEMOVE.
                            Some(50)
                        } else {
                            glass.wake()
                        }
                    }),
                    "cristal-dock",
                );
                consider(st.island.as_ref().and_then(|isl| isl.wake_ms()), "isla");
                consider(st.menubar.as_ref().and_then(|bar| bar.wake_ms()), "barra");
                if st.cfg.hot_corners || st.cfg.lanzador_esquina != 0 {
                    if let Some(cm) = st.corners.next_deadline(std::time::Instant::now()) {
                        let cm = cm.max(1);
                        consider(Some(cm), "esquinas");
                    }
                }
                if !crate::game_mode::effects().pause_updates
                    && (battery_wanted(&st.cfg) || crate::widgets::battery_visible())
                {
                    if let Some(last) = st.last_pnp_scan {
                        let remain =
                            (BATTERY_REFRESH_MS.saturating_sub(last.elapsed().as_millis())) as u64;
                        let remain = remain.max(16);
                        consider(Some(remain), "perifericos-periodico");
                    }
                }
                if st.cfg.battery_hub && !crate::game_mode::effects().pause_updates {
                    if let Some(at) = st.battery_reconnect_at {
                        let remain =
                            (BATTERY_RECONNECT_MS.saturating_sub(at.elapsed().as_millis())) as u64;
                        let remain = remain.max(16);
                        consider(Some(remain), "perifericos-reconexion");
                    }
                }
                if let Some(popup) = &st.volume_popup {
                    let soon = popup.wake();
                    consider(Some(soon), "volumen-por-app");
                }
                if let Some(osd) = &st.volume_osd {
                    if !osd.shown.elapsed().ge(&osd.duration) {
                        consider(Some(33), "aviso-volumen");
                    }
                }
                if let Some(at) = st.frame_release_at {
                    let remain = (1500u128.saturating_sub(at.elapsed().as_millis())) as u64;
                    let remain = remain.max(16);
                    consider(Some(remain), "liberar-superficie");
                }
                if !crate::game_mode::effects().active && (st.cfg.app_nap || st.nap.count() > 0) {
                    let remain = match st.last_nap {
                        Some(t) => (3000u128.saturating_sub(t.elapsed().as_millis())) as u64,
                        None => 16,
                    };
                    let remain = remain.max(16);
                    consider(Some(remain), "app-nap");
                }
                if st.taskbar.is_active() && (st.cfg.hide_taskbar || st.taskbar.tray_flow_active())
                {
                    let remain = match st.last_taskbar_poll {
                        Some(t) => (1000u128.saturating_sub(t.elapsed().as_millis())) as u64,
                        None => 16,
                    };
                    let remain = remain.max(16);
                    consider(Some(remain), "barra-tareas");
                    consider(
                        st.taskbar.next_tray_wake_ms(std::time::Instant::now()),
                        "bandeja",
                    );
                }
                (best, source)
            };
            crate::ui_worker::maybe_log_stall(
                data_dir,
                state.borrow().cfg.diagnostico,
                "dock",
                work_start.elapsed(),
            );
            if modal {
                return wake.map(|ms| ms as u32);
            }
            let wake = match (wake, duration_ms) {
                (wake, Some(limit)) => {
                    let remaining = limit.saturating_sub(started.elapsed().as_millis() as u64);
                    Some(wake.map_or(remaining, |ms| ms.min(remaining)))
                }
                (wake, None) => wake,
            };
            let waited = match wake {
                Some(ms) => wait_for_message(Some(ms as u32)),
                None => wait_for_message(None),
            };
            #[cfg(feature = "test-harness")]
            if let Some((since, scheduled, messages, frozen, deadlines, sources)) =
                idle_wakes.as_mut()
            {
                if waited {
                    *messages += 1;
                } else if let Some(ms) = wake {
                    *scheduled += 1;
                    *sources.entry(_source).or_default() += 1;
                    *frozen += u32::from(state.borrow().glass_frozen);
                    deadlines[match ms {
                        0..=16 => 0,
                        17..=49 => 1,
                        50 => 2,
                        _ => 3,
                    }] += 1;
                }
                let elapsed = since.elapsed();
                if elapsed >= std::time::Duration::from_secs(60) {
                    use std::io::Write as _;
                    if let Ok(mut output) = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(Path::new(data_dir).join("despertares.csv"))
                    {
                        let _ = writeln!(output, "{},{scheduled},{messages}", elapsed.as_millis());
                    }
                    if let Ok(mut output) = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(Path::new(data_dir).join("despertares-plazos.txt"))
                    {
                        let _ = writeln!(
                            output,
                            "cristal_congelado={frozen} plazos_0_16_17_49_50_mayores={deadlines:?} origen={sources:?}"
                        );
                    }
                    *since = std::time::Instant::now();
                    *scheduled = 0;
                    *messages = 0;
                    *frozen = 0;
                    *deadlines = [0; 4];
                    sources.clear();
                }
            }
            if waited {
                pump_for(0, &mut || {});
            }
        } else if modal {
            return Some(16);
        } else {
            pump_for(2, &mut || {});
        }
    }
    None
}

fn request_panel_settings(state: &RefCell<DockState>) {
    let mut st = state.borrow_mut();
    if !st.closed {
        st.open_settings = true;
    }
}

fn modal_switch_requested(st: &DockState) -> bool {
    st.closed
        || st.open_finder
        || st.open_spotlight
        || st.open_launcher
        || st.open_settings
        || st.open_battery
        || st.open_centro
        || st.open_desktop_menu.is_some()
        || st.open_system_menu.is_some()
        || st.menubar_menu.is_some()
        || !st.pending_drops.is_empty()
}

/// Artefactos de la ventana del Dock ya creada (setup compartido por el
/// arnés de prueba y el runtime real).
/// Instala el gancho de ratón del menú de escritorio (`SetDesktopMenu`
/// del juez): come el clic derecho sobre el escritorio sin iconos y
/// avisa al Dock con un mensaje registrado (punto en w/l).
fn install_desktop_hook(hwnd: macdock_native::Hwnd, msg: u32) -> Option<win32::MouseHook> {
    let mut eat = false;
    win32::MouseHook::install(move |_code, m, x, y| {
        if m == 0x0204 {
            if win32::is_desktop_at(x, y) && !win32::desktop_icons_visible() {
                eat = true;
                return true;
            }
            false
        } else if m == 0x0205 && eat {
            eat = false;
            macdock_native::post_message(hwnd, msg, x as usize, y as isize);
            true
        } else {
            false
        }
    })
}

struct DockSetup {
    state: Rc<RefCell<DockState>>,
    canvas: Canvas,
    window: LayeredWindow,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    scale: f32,
}

fn setup_dock(
    data_dir: &str,
    seed_demo: bool,
    system_integration: bool,
    class_name: &str,
) -> Option<DockSetup> {
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let _ = std::fs::create_dir_all(data_dir);
    let dir = Path::new(data_dir);
    // Sembrar .lnk de demostración solo dentro de la carpeta aislada.
    if seed_demo {
        let apps_dir = dir.join("Apps");
        let _ = std::fs::create_dir_all(&apps_dir);
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
        let demos: [(&str, String); 3] = [
            ("Explorador.lnk", format!("{windir}\\explorer.exe")),
            (
                "Bloc de notas.lnk",
                format!("{windir}\\System32\\notepad.exe"),
            ),
            ("Calculadora.lnk", format!("{windir}\\System32\\calc.exe")),
        ];
        for (name, target) in &demos {
            let lnk = apps_dir.join(name);
            if !lnk.exists() {
                macdock_native::shell_com::create_lnk(&lnk, Path::new(target), None);
            }
        }
        if !dir.join("order.txt").exists() {
            let names: Vec<&str> = demos.iter().map(|(n, _)| *n).collect();
            let _ = std::fs::write(dir.join("order.txt"), names.join("\r\n"));
        }
    }
    let cfg = crate::load_or_create_config(data_dir);
    let mut game = crate::game_mode::Runtime::default();
    game.update(&cfg.game_mode, system_integration);
    let (wl, wt, ww, wh, scale) = crate::primary_work();
    #[cfg(feature = "test-harness")]
    let scale = if !system_integration
        && std::env::var_os("MACDOCK_TEST_DOCK_REAL_INPUTS").is_some()
        && std::env::var_os("MACDOCK_TEST_DOCK_LAYOUT_100").is_some()
    {
        1.0
    } else if !system_integration {
        match std::env::var("MACDOCK_TEST_DOCK_GLASS_BENCH").as_deref() {
            Ok("100") => 1.0,
            Ok("125") => 1.25,
            Ok("150") => 1.5,
            Ok("200") => 2.0,
            _ => scale,
        }
    } else {
        scale
    };
    let _ = wt;
    // Periféricos reales (PnP) para el anillo del Dock.
    let mut perr = Vec::new();
    let pnp = macdock_battery::pnp::PnpBatteryProvider;
    let readings = if crate::game_mode::effects().pause_updates {
        Vec::new()
    } else {
        macdock_battery::scan_hub(&[&pnp], &|| false, &|| 0, &mut perr)
    };
    let mut pstate = macdock_battery::PeripheralState::default();
    if readings.is_empty() && seed_demo {
        let now = crate::anim_engine::now_ms();
        pstate.apply(
            &[macdock_battery::DeviceBattery::at(
                "demo-1",
                "Ratón de prueba",
                "Ratón",
                Some(66),
                None,
                Some(true),
                "Prueba",
                now,
            )],
            now,
        );
    } else {
        pstate.apply(&readings, crate::anim_engine::now_ms());
    }
    let peripherals = visible_peripherals(&pstate.entries, &cfg);
    let metrics = dock_metrics(cfg.icon_size as f32, scale);
    let utilities = crate::dock_utilities::new_backend();
    let items = load_items(&cfg, data_dir, scale, &peripherals, utilities.as_ref());
    let peripheral_count = if cfg.perifericos_dock {
        peripherals.len().min(4)
    } else {
        0
    };
    let peripheral_more = if peripherals.len() > 4 {
        metrics.peripheral_ring * 0.55 + metrics.peripheral_gap
    } else {
        0.0
    };
    // Isla del runtime real (Ola B): solo con Isla=1 en config; la puerta
    // visual siembra Isla=0 y no se ve afectada.
    let light_now = macdock_native::registry::system_uses_light_theme();
    let bar_h = crate::menubar_window::bar_height(scale);
    let menubar = if cfg.menu_bar {
        let (bx, by, bw, _bh) = crate::primary_bounds();
        crate::menubar_window::MenuBarWin::create(&cfg, scale, light_now, (bx, by, bw))
    } else {
        None
    };
    let island = if cfg.isla {
        crate::island_window::create_runtime(
            &cfg,
            scale,
            light_now,
            (wl, wt, ww, wh),
            if cfg.perifericos_isla {
                peripherals.clone()
            } else {
                Vec::new()
            },
            system_integration,
            false,
            if cfg.menu_bar { bar_h } else { 0 },
            data_dir,
        )
    } else {
        None
    };
    let rest: f32 = items
        .iter()
        .map(|it| {
            slot_width(
                layout_kind(&it.kind),
                &metrics,
                peripheral_count,
                peripheral_more,
            )
        })
        .sum();
    let max_mag = if cfg.magnify { cfg.magnification } else { 1.0 };
    let (width, height) = dock_window_size(rest, &metrics, scale, max_mag, ww);
    let x = wl + (ww - width) / 2;
    let y = wt + wh - height;
    let state = Rc::new(RefCell::new(DockState {
        cfg: cfg.clone(),
        taskbar: crate::taskbar::TaskbarRuntime::new(data_dir, system_integration),
        taskbar_created: false,
        last_taskbar_poll: None,
        volume_osd: None,
        volume_rx: None,
        open_volume: None,
        volume_popup: None,
        osd_painted: false,
        scale,
        items,
        running_refresh_pending: false,
        placed: Vec::new(),
        mouse_x: -1000.0,
        mag: 0.0,
        mag_x: -1000.0,
        motion_allowed: crate::anim_engine::motion_allowed(&cfg),
        external_animations: system_integration,
        window_animations: None,
        pointer_inside: false,
        motion_active: false,
        icons_in_motion: false,
        glass_frozen: false,
        hover: None,
        pressed: None,
        drag_from: None,
        press_at: (0.0, 0.0),
        dragging: false,
        last_cursor: (i32::MIN, i32::MIN),
        peripherals,
        pstate,
        last_pnp_scan: Some(std::time::Instant::now()),
        battery_reconnect_at: None,
        icon_bitmaps: IconCache::new(),
        icon_key: String::new(),
        bg_column: None,
        glass: None,
        reflow: None,
        closed: false,
        open_finder: false,
        finder_at: None,
        open_desktop_menu: None,
        desktop_hook: None,
        open_spotlight: false,
        open_launcher: false,
        launcher_running: false,
        launcher_win_toggle: false,
        open_settings: false,
        open_system_menu: None,
        menubar_menu: None,
        open_battery: false,
        open_centro: false,
        centro_anchor: None,
        preview: None,
        hover_since: None,
        open_stack: None,
        stack: None,
        menu: None,
        open_menu: None,
        open_layouts: None,
        layout_menu_targets: None,
        layout_menu_window: 0,
        utilities,
        island,
        menubar,
        caps_scratch: None,
        frame_scratch: Vec::new(),
        frame_release_at: None,
        last_icon_insert: None,
        slide: 0.0,
        slide_target: 0.0,
        hidden_full: false,
        full_app: false,
        full_app_gate: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        game: Some(game),
        game_signal: false,
        game_visibility_dirty: crate::game_mode::effects().active,
        #[cfg(feature = "test-harness")]
        settings_probe_exit: 1,
        last_fg: 0,
        peeking: false,
        leave_since: None,
        corners: macdock_dock::corners::HotCorners::new(),
        edge_last: None,
        last_edge_cursor: (i32::MIN, i32::MIN),
        startup_compacted: false,
        nap: sys::AppNap::new(),
        last_nap: None,
        refresh_due: cfg.auto_refresh,
        refresh_lowered: false,
        next_theme_check: None,
        downloads_seen: std::collections::HashSet::new(),
        downloads_scan: None,
        downloads_initialized: false,
        taskbar_pins_seen: std::collections::HashSet::new(),
        taskbar_pins_scan: None,
        taskbar_pins_initialized: false,
        pending_drops: Vec::new(),
        ole_drop: None,
        keyboard_hook: None,
        quicklook_rx: None,
        system_hud: None,
        light: macdock_native::registry::system_uses_light_theme(),
        window_w: width,
        window_h: height,
    }));
    let handler_state = state.clone();
    let (win_x, win_y) = (x, y);
    let msg_finder = macdock_native::register_window_message("MacDockOpenFinder");
    let msg_spot = macdock_native::register_window_message("MacDockOpenSpotlight");
    let msg_trim = macdock_native::register_window_message("MacDockTrim");
    let msg_launcher = macdock_native::register_window_message("MacDockOpenLauncher");
    let msg_win_tap = macdock_native::register_window_message("MacDockWinTap");
    let msg_ole_drop = macdock_native::register_window_message("MacDockOleDrop");
    let msg_settings = macdock_native::register_window_message("MacDockOpenSettings");
    let msg_desktop_menu = macdock_native::register_window_message("MacDockDesktopMenu");
    let msg_taskbar_created = macdock_native::register_window_message("TaskbarCreated");
    let diagnostic_dir = data_dir.to_owned();
    #[cfg(feature = "test-harness")]
    let memory_test =
        !system_integration && std::env::var("MACDOCK_TEST_REPOSO").as_deref() == Ok("memoria");
    #[cfg(feature = "test-harness")]
    let measure_test = !system_integration
        && matches!(
            std::env::var("MACDOCK_TEST_REPOSO").as_deref(),
            Ok("medicion" | "medicion-selector")
        );
    let Some(window) = LayeredWindow::create(
        class_name,
        "EDRIONYX",
        x,
        y,
        width,
        height,
        Box::new(move |hwnd, msg, w, l| {
            if msg == WM_DROPFILES {
                let point = macdock_native::window::drop_client_point(w);
                let paths = macdock_native::window::take_drop_files(w);
                if let (Some(point), Ok(mut st)) = (point, handler_state.try_borrow_mut()) {
                    if let Some(request) =
                        plan_dock_drop(&st, point.x as f32, paths, win32::key_down(0x11))
                    {
                        st.pending_drops.push(request);
                    }
                }
                return Some(0);
            }
            // try_borrow: un mensaje síncrono reentrante durante el
            // bucle (p. ej. al abrir el Centro) no debe tumbar el Dock;
            // el siguiente tick ya redibuja/actualiza el estado.
            let Ok(mut st) = handler_state.try_borrow_mut() else {
                return Some(0);
            };
            let (win_x, win_y) = st
                .reflow
                .as_ref()
                .map_or((win_x, win_y), |view| (view.bounds.0, view.bounds.1));
            let px = (l & 0xFFFF) as i16 as i32 as f32;
            let py = (l >> 16) as i16 as f32;
            match msg {
                #[cfg(feature = "test-harness")]
                WM_LBUTTONDOWN | WM_LBUTTONUP if measure_test => Some(0),
                #[cfg(feature = "test-harness")]
                0x8057 if memory_test => {
                    match w {
                        1 => st.open_centro = true,
                        2 => st.open_launcher = true,
                        3 => {
                            st.finder_at = Some(
                                Path::new(&diagnostic_dir)
                                    .join("finder-memoria")
                                    .to_string_lossy()
                                    .into_owned(),
                            );
                            st.open_finder = true;
                        }
                        4 => st.open_settings = true,
                        _ => {}
                    }
                    Some(0)
                }
                WM_MOUSEMOVE => {
                    st.mouse_x = px;
                    if let Some(from) = st.drag_from.filter(|_| w & 1 != 0) {
                        let threshold = 8.0 * st.scale;
                        st.dragging |= (px - st.press_at.0).abs() > threshold
                            || (py - st.press_at.1).abs() > threshold;
                        if st.dragging {
                            let kinds: Vec<_> =
                                st.items.iter().map(|it| layout_kind(&it.kind)).collect();
                            let to = hit_index(&st.placed, &kinds, px);
                            if to >= 0 && move_pin(&mut st.items, from, to as usize) {
                                st.drag_from = Some(to as usize);
                                st.last_cursor = (i32::MIN, i32::MIN);
                            }
                        }
                    }
                    Some(0)
                }
                WM_LBUTTONDOWN => {
                    if let Some(popup) = &st.volume_popup {
                        popup.close();
                    }
                    st.mouse_x = px;
                    let kinds: Vec<DockItemKind> =
                        st.items.iter().map(|it| layout_kind(&it.kind)).collect();
                    let hit = hit_index(&st.placed, &kinds, px);
                    st.pressed = if hit >= 0 { Some(hit as usize) } else { None };
                    if st.cfg.diagnostico {
                        let kind = st.pressed.map(|i| &st.items[i].kind);
                        crate::log_error(
                            &diagnostic_dir,
                            &format!("dock pulsar x={px} hit={hit} kind={kind:?}"),
                        );
                    }
                    st.drag_from = st.pressed.filter(|&i| st.items[i].lnk_name.is_some());
                    st.press_at = (px, py);
                    st.dragging = false;
                    if st.drag_from.is_some() {
                        win32::set_capture(hwnd);
                    }
                    Some(0)
                }
                WM_LBUTTONUP => {
                    let was_dragging = st.dragging;
                    if st.drag_from.take().is_some() {
                        win32::release_capture();
                    }
                    if std::mem::take(&mut st.dragging) {
                        save_order(&st, &diagnostic_dir);
                    }
                    if !was_dragging {
                        if let Some(idx) = st.pressed.take() {
                            let limit = st.cfg.icon_size as f32 * st.scale / 2.0;
                            let near = (px - st.press_at.0).abs() <= limit
                                && (py - st.press_at.1).abs() <= limit;
                            if st.cfg.diagnostico {
                                let kinds: Vec<_> =
                                    st.items.iter().map(|it| layout_kind(&it.kind)).collect();
                                let hit = hit_index(&st.placed, &kinds, px);
                                crate::log_error(
                                    &diagnostic_dir,
                                    &format!(
                                        "dock soltar x={px} hit={hit} pressed={idx} cerca={near}"
                                    ),
                                );
                            }
                            // La lupa puede mover el mosaico entre pulsar y soltar.
                            if near && idx < st.items.len() {
                                activate(&mut st, idx, win_x, win_y, &diagnostic_dir);
                                if st.cfg.diagnostico && st.items[idx].kind == ItemKind::Clock {
                                    crate::log_error(
                                        &diagnostic_dir,
                                        &format!(
                                            "reloj flag={} anchor={:?}",
                                            st.open_centro, st.centro_anchor
                                        ),
                                    );
                                }
                                return Some(0);
                            }
                        }
                    }
                    st.pressed = None;
                    Some(0)
                }
                0x0215 => {
                    if std::mem::take(&mut st.dragging) {
                        save_order(&st, &diagnostic_dir);
                    }
                    st.drag_from = None;
                    st.pressed = None;
                    Some(0)
                }
                m if m == WM_CLOSE => {
                    st.closed = true;
                    Some(0)
                }
                m if m == msg_finder => {
                    st.open_finder = true;
                    Some(0)
                }
                m if m == msg_spot => {
                    st.open_spotlight = true;
                    Some(0)
                }
                m if m == msg_launcher => {
                    st.open_launcher = true;
                    Some(0)
                }
                m if m == msg_ole_drop => {
                    let drop = st.ole_drop.as_ref().and_then(|target| target.take_drop());
                    if let Some((paths, x, _y)) = drop {
                        if let Some(request) = plan_dock_drop(
                            &st,
                            x as f32
                                - st.reflow.as_ref().map_or(win_x, |view| view.bounds.0) as f32,
                            paths,
                            win32::key_down(0x11),
                        ) {
                            st.pending_drops.push(request);
                        }
                    }
                    Some(0)
                }
                m if m == msg_win_tap => {
                    if w == 1
                        && !st.closed
                        && st.cfg.lanzador_tecla_win
                        && !st.full_app
                        && !st.full_app_gate.load(std::sync::atomic::Ordering::Relaxed)
                    {
                        if st.launcher_running {
                            st.launcher_win_toggle = !st.launcher_win_toggle;
                        } else {
                            st.open_launcher = !st.open_launcher;
                        }
                    }
                    Some(0)
                }
                WM_HOTKEY
                    if w as i32 == SPOTLIGHT_HOTKEY
                        && (st.cfg.spotlight_key || crate::game_mode::effects().active) =>
                {
                    st.open_spotlight = true;
                    Some(0)
                }
                WM_HOTKEY
                    if w as i32 == LAUNCHER_HOTKEY
                        && (st.cfg.lanzador_atajo != 0 || crate::game_mode::effects().active) =>
                {
                    st.open_launcher = true;
                    Some(0)
                }
                WM_HOTKEY
                    if w as i32 == GAME_CENTER_HOTKEY && crate::game_mode::effects().active =>
                {
                    st.open_centro = true;
                    Some(0)
                }
                WM_HOTKEY => st
                    .system_hud
                    .as_mut()
                    .filter(|_| (20..=22).contains(&w))
                    .map(|hud| {
                        hud.key(w);
                        0
                    }),
                WM_EXPLORER_QUICKLOOK
                    if st.cfg.quick_look_explorer && st.quicklook_rx.is_none() =>
                {
                    let (tx, rx) = std::sync::mpsc::channel();
                    st.quicklook_rx = Some(rx);
                    std::thread::spawn(move || {
                        win32::describe_current_worker("macdock-explorer-selection");
                        let _ = tx.send(macdock_native::shell_com::explorer_selected_path(l));
                        macdock_native::post_message(hwnd, 0, 0, 0);
                    });
                    Some(0)
                }
                m if m == msg_settings => {
                    st.open_settings = true;
                    Some(0)
                }
                0x020A => {
                    let delta = ((w >> 16) as i16) as i32;
                    if delta != 0 && st.cfg.volumen_app_dock {
                        let cursor = macdock_native::cursor_pos();
                        let left = win32::get_window_rect(hwnd).map_or(win_x, |r| r.left);
                        let mx = (cursor.x - left) as f32;
                        let kinds: Vec<DockItemKind> =
                            st.items.iter().map(|it| layout_kind(&it.kind)).collect();
                        let hit = hit_index(&st.placed, &kinds, mx);
                        if hit >= 0 {
                            let idx = hit as usize;
                            let rect = volume_icon_rect(&st, idx, hwnd).filter(|r| {
                                cursor.x >= r.left
                                    && cursor.x < r.right
                                    && cursor.y >= r.top
                                    && cursor.y < r.bottom
                            });
                            if let Some(rect) = rect {
                                if let Some(target) = app_volume_target(&st.items[idx]) {
                                    st.open_volume =
                                        Some((target.clone(), st.items[idx].name.clone(), rect));
                                    queue_app_volume(&mut st, target, delta);
                                }
                            }
                        }
                    }
                    Some(0)
                }
                m if m == msg_trim => {
                    st.icon_bitmaps.clear();
                    st.bg_column = None;
                    st.caps_scratch = None;
                    st.frame_scratch = Vec::new();
                    st.frame_release_at = None;
                    st.last_icon_insert = None;
                    if let Some(isl) = st.island.as_mut() {
                        isl.trim();
                    }
                    if let Some(mb) = st.menubar.as_mut() {
                        mb.trim();
                    }
                    Some(0)
                }
                m if m == msg_desktop_menu => {
                    // Gancho de ratón: clic derecho comido en el
                    // escritorio; el bucle muestra el menú Mac.
                    st.open_desktop_menu = Some((w as i32, l as i32));
                    Some(0)
                }
                m if m == msg_taskbar_created => {
                    st.taskbar_created = true;
                    Some(0)
                }
                0x007E | 0x02E0 => {
                    st.game_signal = true;
                    // WM_DISPLAYCHANGE / WM_DPICHANGED: la caché de barras
                    // puede apuntar a monitores viejos; reaplicar como el juez.
                    let hide = st.cfg.hide_taskbar;
                    let diag = st.cfg.diagnostico;
                    let full = st.full_app;
                    st.taskbar.on_display_change(hide, diag, full);
                    #[cfg(feature = "test-harness")]
                    crate::glass_engine::trace::count(crate::glass_engine::trace::Event::Display);
                    crate::glass_engine::invalidate_probes();
                    Some(0)
                }
                0x001A => {
                    st.motion_allowed = crate::anim_engine::motion_allowed(&st.cfg);
                    if w == 20 {
                        #[cfg(feature = "test-harness")]
                        crate::glass_engine::trace::count(
                            crate::glass_engine::trace::Event::WallpaperSetting,
                        );
                        crate::glass_engine::invalidate_probes();
                    }
                    None
                }
                0x0219 if matches!(w, 0x0000 | 0x0007 | 0x8000 | 0x8004) => {
                    // WM_DEVICECHANGE: debounce de reconexión de
                    // BatteryHub (QueueBatteryReconnect, Dock.cs:2143).
                    // Cada evento reinicia el plazo de 1,5 s.
                    if st.cfg.battery_hub {
                        st.battery_reconnect_at = Some(std::time::Instant::now());
                    }
                    Some(0)
                }
                0x0218 if matches!(w, 7 | 10 | 18) => {
                    st.game_signal = true;
                    st.motion_allowed = crate::anim_engine::motion_allowed(&st.cfg);
                    st.refresh_due |= st.cfg.auto_refresh;
                    let DockState { island, cfg, .. } = &mut *st;
                    if let Some(island) = island
                        .as_mut()
                        .filter(|_| !crate::game_mode::effects().pause_updates)
                    {
                        island.update_system_notice(cfg);
                    }
                    Some(1)
                }
                0x0205 => {
                    // WM_RBUTTONUP: menú contextual (ShowMenu, Dock.cs:4932).
                    let py = (l >> 16) as i16 as i32 as f32;
                    let kinds: Vec<DockItemKind> =
                        st.items.iter().map(|it| layout_kind(&it.kind)).collect();
                    let hit = hit_index(&st.placed, &kinds, px);
                    st.open_menu = Some((
                        if hit >= 0 { Some(hit as usize) } else { None },
                        win_x + px as i32,
                        win_y + py as i32,
                    ));
                    Some(0)
                }
                _ => {
                    let _ = w;
                    None
                }
            }
        }),
    ) else {
        crate::out("DOCK_FAIL crear ventana");
        return None;
    };
    let Some(dc) = window.dc() else {
        crate::out("DOCK_FAIL sin DC");
        return None;
    };
    let Some(canvas) = Canvas::from_hdc(dc) else {
        crate::out("DOCK_FAIL sin canvas");
        return None;
    };
    window.set_game_no_activate(crate::game_mode::effects().active);
    window.show_no_activate();
    if system_integration {
        macdock_native::window::accept_dropped_files(window.hwnd(), false);
        let ole_msg = macdock_native::register_window_message("MacDockOleDrop");
        state.borrow_mut().ole_drop =
            macdock_native::ole::register_drop_target(window.hwnd(), ole_msg);
    }
    if system_integration
        && state.borrow().cfg.desktop_menu
        && !crate::game_mode::effects().remove_hooks
    {
        let hook = install_desktop_hook(window.hwnd(), msg_desktop_menu);
        state.borrow_mut().desktop_hook = hook;
    }
    if system_integration {
        if cfg.volume_hud {
            let mut st = state.borrow_mut();
            st.system_hud = crate::volume_hud::Hud::register(window.hwnd());
            if st.system_hud.is_none() {
                st.cfg.volume_hud = false;
                let _ = std::fs::write(dir.join("config.ini"), st.cfg.to_ini_text());
            }
        }
        let full_app_gate = state.borrow().full_app_gate.clone();
        state.borrow_mut().keyboard_hook =
            install_keyboard_hook(window.hwnd(), &cfg, full_app_gate);
        sync_hotkey(
            window.hwnd(),
            SPOTLIGHT_HOTKEY,
            spotlight_binding(&cfg, crate::game_mode::effects().active),
            data_dir,
        );
        sync_hotkey(
            window.hwnd(),
            LAUNCHER_HOTKEY,
            launcher_binding(&cfg, crate::game_mode::effects().active),
            data_dir,
        );
        sync_hotkey(
            window.hwnd(),
            GAME_CENTER_HOTKEY,
            crate::game_mode::effects().active.then_some((0x4006, 0x78)),
            data_dir,
        );
        let (hide, diag) = {
            let st = state.borrow();
            (st.cfg.hide_taskbar, st.cfg.diagnostico)
        };
        state.borrow_mut().taskbar.setup(hide, diag);
    }
    Some(DockSetup {
        state,
        canvas,
        window,
        x,
        y,
        width,
        height,
        scale,
    })
}

fn dock_tile_point(st: &DockState, idx: usize) -> Option<(i32, i32)> {
    let item = st.placed.get(idx)?;
    let metrics = dock_metrics(st.cfg.icon_size as f32, st.scale);
    let top = st.window_h as f32 - metrics.bottom_m - metrics.bar_h;
    let center_y = top + metrics.pad_y + metrics.ic - metrics.ic * item.scale / 2.0;
    Some(((item.x + item.w / 2.0) as i32, center_y as i32))
}

#[cfg(feature = "test-harness")]
fn dock_test_wait_window(title: &str) -> Option<Hwnd> {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(4);
    while std::time::Instant::now() < until {
        let mut hwnd = 0;
        loop {
            hwnd = win32::find_window_ex(0, hwnd, None, Some(title));
            if hwnd == 0 {
                break;
            }
            if win32::window_process_id(hwnd) == std::process::id()
                && win32::is_window_visible(hwnd)
            {
                return Some(hwnd);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    None
}

#[cfg(feature = "test-harness")]
fn dock_test_post_click(hwnd: Hwnd, point: macdock_native::Point, lp: isize) -> bool {
    win32::set_cursor_pos(point.x, point.y);
    win32::window_from_point(point) == hwnd
        && macdock_native::post_message(hwnd, WM_LBUTTONDOWN, 1, lp)
        && macdock_native::post_message(hwnd, WM_LBUTTONUP, 0, lp)
}

#[cfg(feature = "test-harness")]
fn compare_magnifier_frames(
    st: &mut DockState,
    window: &LayeredWindow,
    data_dir: &str,
) -> Option<(String, bool)> {
    use macdock_native::gdiplus::BitmapImage;
    use macdock_render::FrameStats;
    use std::fmt::Write as _;

    let (width, height) = (st.window_w, st.window_h);
    let surface = macdock_native::LayeredSurface::create(0, width, height)?;
    let canvas = Canvas::from_hdc(surface.dc())?;
    let target = Rc::new(DockRender {
        canvas,
        surface,
        bounds: (0, 0, width, height),
    });
    let original = st.reflow.replace(target.clone());
    let (original_x, original_motion) = (st.mag_x, st.icons_in_motion);
    let result = (|| {
        let mut report = String::new();
        let mut valid = true;
        for (index, position) in [0.35, 0.50, 0.65].into_iter().enumerate() {
            st.mag_x = width as f32 * position;
            let mut render = |fast| {
                st.icons_in_motion = fast;
                draw_dock(&target.canvas, window, st, &mut FrameStats::new());
                target.canvas.graphics().flush();
                capture::bitmap_to_argb(target.surface.dib_handle()).map(|(_, _, pixels)| pixels)
            };
            let exact = render(false)?;
            let control = render(false)?;
            let fast = render(true)?;
            let mut changed = 0;
            let mut max_delta = 0;
            let mut large_delta = 0;
            let mut new_bad_alpha = 0;
            let invalid = |pixel: u32| {
                let [b, g, r, a] = pixel.to_le_bytes();
                b.max(g).max(r) > a
            };
            let heatmap: Vec<_> = exact
                .iter()
                .zip(&fast)
                .map(|(&a, &b)| {
                    let delta = a
                        .to_le_bytes()
                        .into_iter()
                        .zip(b.to_le_bytes())
                        .map(|(a, b)| a.abs_diff(b))
                        .max()
                        .unwrap_or_default();
                    changed += usize::from(delta > 0);
                    max_delta = max_delta.max(delta);
                    large_delta += usize::from(delta > 32);
                    new_bad_alpha += usize::from(invalid(b) && !invalid(a));
                    0xff00_0000 | (u32::from(delta) << 16)
                })
                .collect();
            valid &= exact == control && new_bad_alpha == 0;
            writeln!(
                report,
                "fotograma={index} distintos={changed}/{} delta_maximo={max_delta} delta_mayor_32={large_delta} pargb_invalidos_nuevos={new_bad_alpha} control_identico={}",
                exact.len(), exact == control,
            ).ok()?;
            for (label, pixels) in [
                ("exacta", &exact),
                ("rapida", &fast),
                ("diferencia", &heatmap),
            ] {
                let path = Path::new(data_dir).join(format!("lupa-{index}-{label}.png"));
                if !BitmapImage::from_pargb_pixels(width, height, pixels)?.save_png(&path) {
                    return None;
                }
            }
        }
        Some((report, valid))
    })();
    st.reflow = original;
    st.mag_x = original_x;
    st.icons_in_motion = original_motion;
    result
}

#[cfg(feature = "test-harness")]
fn run_glass_bench(setup: DockSetup, data_dir: &str) -> i32 {
    use crate::glass_engine::{self, GlassMode};
    use macdock_core::glass::Surface;
    use macdock_render::FrameStats;
    use std::time::Instant;

    let DockSetup {
        state,
        canvas,
        window,
        x,
        y,
        width,
        height,
        scale,
    } = setup;
    let profile = glass_engine::mode(&state.borrow().cfg, Surface::Dock);
    let hwnd = window.hwnd();
    {
        let mut st = state.borrow_mut();
        let DockState { glass, cfg, .. } = &mut *st;
        glass_engine::Layer::apply(glass, cfg, Surface::Dock, hwnd);
        if profile != GlassMode::Static && glass.is_none() {
            return 2;
        }
    }
    window.show_no_activate();
    window.activate();
    if win32::foreground_window() != hwnd {
        return 3;
    }
    let mut painted = FrameStats::new();
    let mut frames = FrameStats::new();
    let mut last_draw = Instant::now();
    let mut last_mag = -1.0;
    let mut last_mx = f32::MAX;
    let mut tick = |px, painted: &mut FrameStats| {
        burst_loop_inner(
            &state,
            &canvas,
            &window,
            painted,
            &mut last_draw,
            &mut last_mag,
            &mut last_mx,
            x,
            y,
            width,
            height,
            None,
            Some(&mut |_| px),
            data_dir,
            true,
        );
    };
    for _ in 0..30 {
        tick(-1000.0, &mut painted);
        pump_for(16, &mut || {});
    }
    let before = glass_engine::bench_counters();
    if (profile != GlassMode::Static && before[2] == 0) || win32::foreground_window() != hwnd {
        return 4;
    }
    if std::env::var_os("MACDOCK_TEST_REPAINT_IDLE").is_some() {
        let mut draw = FrameStats::new();
        let mut present = FrameStats::new();
        for _ in 0..120 {
            if win32::session_locked() || win32::foreground_window() != hwnd {
                return 4;
            }
            let start = Instant::now();
            draw_dock(&canvas, &window, &mut state.borrow_mut(), &mut painted);
            draw.push(start.elapsed().as_secs_f64() * 1000.0);
            let start = Instant::now();
            if !window.present(x, y, 255) {
                return 4;
            }
            present.push(start.elapsed().as_secs_f64() * 1000.0);
            pump_for(0, &mut || {});
        }
        let dpi = (96.0 * scale).round() as u32;
        let report = format!(
            "repintar: {}\npresentar: {}\n",
            draw.summary_line(f64::from(scale), dpi),
            present.summary_line(f64::from(scale), dpi)
        );
        return i32::from(
            std::fs::write(Path::new(data_dir).join("repintado-v32.txt"), report).is_err(),
        );
    }
    let warm_gdi = win32::process_gdi_count();
    painted = FrameStats::new();
    GLASS_BENCH_PAINT.with_borrow_mut(|stats| *stats = Some(Default::default()));
    GLASS_BENCH_COUNTS.with(|counts| counts.set([0; 6]));
    for i in 0..120 {
        let t = (i % 60) as f32 / 60.0;
        let mx = width as f32 * (0.25 + 0.5 * (1.0 - (2.0 * t - 1.0).abs()));
        let started = Instant::now();
        tick(mx, &mut painted);
        frames.push(started.elapsed().as_secs_f64() * 1000.0);
        pump_for(16, &mut || {});
    }
    let after = glass_engine::bench_counters();
    let counts = GLASS_BENCH_COUNTS.with(std::cell::Cell::get);
    let cache_bytes = state.borrow().icon_bitmaps.bytes();
    let phases = GLASS_BENCH_PAINT.with_borrow_mut(|stats| stats.take().unwrap());
    let hover = std::array::from_fn::<_, 7, _>(|i| after[i] - before[i]);
    let mut rest_diff = 0;
    let mut valid_frames = true;
    let pixel_diff = if state.borrow().cfg.fast_motion_magnifier(scale) {
        let surface = window.surface.as_ref().unwrap();
        let rest_x = state.borrow().last_cursor.0 - x;
        for _ in 0..30 {
            tick(rest_x as f32, &mut FrameStats::new());
            pump_for(16, &mut || {});
        }
        let mut st = state.borrow_mut();
        canvas.graphics().flush();
        let resting = capture::bitmap_to_argb(surface.dib_handle()).unwrap().2;
        let settled = !st.icons_in_motion;
        st.icons_in_motion = false;
        draw_dock(&canvas, &window, &mut st, &mut FrameStats::new());
        canvas.graphics().flush();
        let rest_reference = capture::bitmap_to_argb(surface.dib_handle()).unwrap().2;
        rest_diff = resting
            .iter()
            .zip(&rest_reference)
            .filter(|(a, b)| a != b)
            .count();
        rest_diff += usize::from(!settled);
        let pixels = if scale >= 1.5 {
            let Some((report, valid)) = compare_magnifier_frames(&mut st, &window, data_dir) else {
                return 6;
            };
            valid_frames = valid;
            report
        } else {
            String::new()
        };
        format!("{pixels}pixeles_reposo_distintos={rest_diff}\n")
    } else {
        String::new()
    };
    for _ in 0..30 {
        tick(-1000.0, &mut FrameStats::new());
        pump_for(16, &mut || {});
    }
    let leave = glass_engine::bench_counters();
    let dpi = (96.0 * scale).round() as u32;
    let budget = if frames.p95() <= 6.9 { "sí" } else { "no" };
    let mut line = format!(
        "{profile:?} total: {}\npintura: {}\np95 <= 6.9 ms: {budget}\ncalentamiento={before:?} hover={hover:?} salida={:?}\ncampos=solicitudes,sondas,capturas,procesados,captura_us,desenfoques,desenfoque_us\ngdi={warm_gdi}->{}\nrecuento={counts:?}\ncampos_recuento=aciertos_iconos,fallos_iconos,bytes_bitmaps_generados,copias_banda,bytes_copiados_al_DIB,iconos_directos\ncache_bytes={cache_bytes}\n",
        frames.summary_line(f64::from(scale), dpi),
        painted.summary_line(f64::from(scale), dpi),
        std::array::from_fn::<_, 7, _>(|i| leave[i] - after[i]),
        win32::process_gdi_count(),
    );
    line.push_str(&pixel_diff);
    use std::fmt::Write as _;
    let _ = writeln!(line, "p95_total_ms={:.6}", frames.p95());
    for (name, timing) in [
        "banda y tapas",
        "cristal (composición y copia)",
        "asignar bitmap de tapas",
        "copia al DIB",
        "limpieza y geometría",
        "iconos e indicadores",
        "reescalado de iconos (incluido arriba)",
        "UpdateLayeredWindow",
        "normalización de alfa en movimiento",
    ]
    .into_iter()
    .zip(phases)
    {
        let _ = writeln!(
            line,
            "{name}: {}",
            timing.summary_line(f64::from(scale), dpi)
        );
    }
    if std::fs::write(Path::new(data_dir).join("hover-cristal.txt"), line).is_err() {
        return 5;
    }
    let refreshed = profile == GlassMode::Static || leave[0] > after[0];
    i32::from(
        win32::foreground_window() != hwnd
            || painted.len() != 120
            || [0, 1, 2, 5].into_iter().any(|i| hover[i] != 0)
            || rest_diff != 0
            || !valid_frames
            || !refreshed,
    )
}

#[cfg(feature = "test-harness")]
fn run_game_transitions(setup: &DockSetup, data_dir: &str) -> i32 {
    use crate::glass_engine::GlassMode;
    use macdock_core::game_mode::{Detector, Mode, Options, Process, ShellState};
    use std::fmt::Write as _;

    let (x, y, width, height) = crate::primary_bounds();
    let stand_in = |class, width, height| {
        LayeredWindow::create_opaque(
            class,
            "Juego simulado",
            x,
            y,
            width,
            height,
            Box::new(|_, _, _, _| None),
        )
    };
    let Some(borderless) = stand_in("MacDockJuegoSinBordes", width, height) else {
        return 2;
    };
    let Some(windowed) = stand_in("MacDockJuegoVentana", width / 2, height / 2) else {
        return 2;
    };
    let mut detector = Detector::default();
    let options = Options::default();
    let process = Process {
        pid: std::process::id(),
        started: 1,
    };
    if !win32::is_borderless_full_monitor(borderless.hwnd())
        || win32::is_borderless_full_monitor(windowed.hwnd())
        || detector
            .evaluate(
                &options,
                Some((process, "video.exe")),
                ShellState::Ordinary,
                false,
            )
            .active
        || !detector
            .evaluate(
                &options,
                Some((process, "juego.exe")),
                ShellState::Exclusive,
                false,
            )
            .exclusive
    {
        return 3;
    }

    let original = setup.state.borrow().cfg.game_mode.clone();
    let original_style = win32::get_window_long_ptr(setup.window.hwnd(), -20);
    let original_effects = crate::game_mode::effects();
    let glass_mode = || {
        crate::glass_engine::mode(
            &setup.state.borrow().cfg,
            macdock_core::glass::Surface::Dock,
        )
    };
    let original_glass = glass_mode();
    let mut stats = macdock_render::FrameStats::new();
    let mut last_draw = std::time::Instant::now();
    let mut last_mag = -1.0;
    let mut last_x = f32::MAX;
    let mut step = || {
        burst_loop_inner(
            &setup.state,
            &setup.canvas,
            &setup.window,
            &mut stats,
            &mut last_draw,
            &mut last_mag,
            &mut last_x,
            setup.x,
            setup.y,
            setup.width,
            setup.height,
            None,
            Some(&mut |_| -1000.0),
            data_dir,
            true,
        );
    };
    let mut report = String::new();
    let mut valid = true;
    let mut max_restore = std::time::Duration::ZERO;
    for round in 1..=300 {
        {
            let mut st = setup.state.borrow_mut();
            st.cfg.game_mode.mode = Mode::Always;
            if let Some(runtime) = &mut st.game {
                runtime.forced_shell = Some(ShellState::Exclusive);
            }
        }
        update_game_mode(&setup.state, &setup.window, data_dir);
        step();
        let effects = crate::game_mode::effects();
        valid &= effects.active
            && effects.remove_hooks == original.remove_hooks
            && effects.pause_updates == original.pause_updates
            && effects.static_glass == original.static_glass
            && (!effects.static_glass || glass_mode() == GlassMode::Static)
            && {
                let st = setup.state.borrow();
                !effects.remove_hooks || (st.keyboard_hook.is_none() && st.desktop_hook.is_none())
            }
            && setup.state.borrow().full_app == original.hide_fullscreen
            && win32::get_window_long_ptr(setup.window.hwnd(), -20) & 0x08000000 != 0;
        let restoring = std::time::Instant::now();
        setup.state.borrow_mut().cfg.game_mode = original.clone();
        update_game_mode(&setup.state, &setup.window, data_dir);
        step();
        max_restore = max_restore.max(restoring.elapsed());
        valid &= crate::game_mode::effects() == original_effects
            && glass_mode() == original_glass
            && !setup.state.borrow().full_app
            && win32::get_window_long_ptr(setup.window.hwnd(), -20) == original_style;
        pump_for(0, &mut || {});
        if round % 10 == 0 {
            let _ = writeln!(
                report,
                "{round},{},{},{}",
                win32::process_handle_count(),
                win32::process_gdi_count(),
                win32::process_user_count()
            );
        }
    }
    let last = report.lines().last().and_then(|row| row.split_once(','));
    let warm = report.lines().nth(5).and_then(|row| row.split_once(','));
    valid &= last
        .zip(warm)
        .is_some_and(|((_, end), (_, start))| end == start);
    let saved = std::fs::write(Path::new(data_dir).join("modo-juego-ciclos.csv"), report).is_ok();

    let mut widget_config = setup.state.borrow().cfg.clone();
    for widget in &mut widget_config.widgets {
        widget.enabled = false;
    }
    let clock = &mut widget_config.widgets[macdock_core::widgets::Widget::Clock.index()];
    clock.enabled = true;
    clock.glass = GlassMode::Static;
    widget_config.widget_clock.seconds = true;
    widget_config.widgets_above = false;
    win32::begin_timer_probe();
    crate::widgets::apply(&widget_config, data_dir, &[]);
    let before = win32::timer_probe_counts();
    setup.state.borrow_mut().cfg.game_mode.mode = Mode::Always;
    update_game_mode(&setup.state, &setup.window, data_dir);
    let during = win32::timer_probe_counts();
    let hooks = {
        let st = setup.state.borrow();
        usize::from(st.keyboard_hook.is_some()) + usize::from(st.desktop_hook.is_some())
    };
    let restoring = std::time::Instant::now();
    setup.state.borrow_mut().cfg.game_mode = original;
    update_game_mode(&setup.state, &setup.window, data_dir);
    let after = win32::timer_probe_counts();
    max_restore = max_restore.max(restoring.elapsed());
    crate::widgets::close();
    win32::finish_timer_probe();

    valid &= before.0 > 0 && during == (0, 0) && after.0 == before.0 && hooks == 0;
    let latency_saved = std::fs::write(
        Path::new(data_dir).join("modo-juego-restauracion-us.txt"),
        format!(
            "max_us={}\ntemporizadores_antes={before:?}\ntemporizadores_durante={during:?}\n\
             temporizadores_despues={after:?}\nganchos_durante={hooks}\n",
            max_restore.as_micros()
        ),
    )
    .is_ok();
    i32::from(!valid || !saved || !latency_saved || max_restore > std::time::Duration::from_secs(2))
}

#[cfg(feature = "test-harness")]
pub fn run_dock_test(data_dir: &str) -> i32 {
    let real_inputs = std::env::var_os("MACDOCK_TEST_DOCK_REAL_INPUTS").is_some();
    let Some(setup) = setup_dock(data_dir, !real_inputs, false, "MacDockDockTest") else {
        return 1;
    };
    if std::env::var_os("MACDOCK_TEST_TRAY_DESKTOP").is_some() {
        use crate::dock_utilities::work_area_for_anchor;
        use macdock_native::tray_worker::{has_visible_overflow, visible_overflow_at};
        use std::time::Instant;
        if win32::session_locked() || has_visible_overflow() {
            return 2;
        }
        let Some(_fixture) = macdock_native::tray_worker::FixtureIcon::add(setup.window.hwnd())
        else {
            return 2;
        };
        let anchor = {
            let mut state = setup.state.borrow_mut();
            draw_dock(
                &setup.canvas,
                &setup.window,
                &mut state,
                &mut Default::default(),
            );
            let Some(index) = state
                .items
                .iter()
                .position(|item| item.kind == ItemKind::HiddenIcons)
            else {
                return 1;
            };
            dock_item_anchor(&state, index, setup.x, setup.y, 6.0)
        };
        let mut report = String::from(
            "apertura;ancla;colocación;rect_final;apertura_ms;cierre_ms;abrió;cerró\n",
        );
        let mut passed = true;
        let toggle = || {
            {
                let mut st = setup.state.borrow_mut();
                st.taskbar.bind_overflow_window(setup.window.hwnd());
                st.taskbar.show_tray(anchor, false, true, false);
            }
            let start = Instant::now();
            loop {
                macdock_native::window::pump_for(5, &mut || {});
                let mut st = setup.state.borrow_mut();
                st.taskbar.tray_timers(Instant::now(), false, true, false);
                let (hwnd, error, pending) = st.taskbar.overflow_result();
                if let Some(error) = error {
                    return Err(error);
                }
                if !pending {
                    return Ok(hwnd.is_some());
                }
                if start.elapsed().as_secs() >= 6 {
                    return Err("Plazo agotado".to_owned());
                }
            }
        };
        for name in ["fría", "cálida"] {
            if win32::session_locked() {
                return 2;
            }
            let started = std::time::Instant::now();
            let opened = toggle() == Ok(true);
            let elapsed = started.elapsed().as_millis();
            let placement = setup.state.borrow().taskbar.overflow_placement();
            let rect = visible_overflow_at(anchor).and_then(|hwnd| {
                Some((
                    win32::get_window_rect(hwnd)?,
                    work_area_for_anchor(Some(anchor), hwnd),
                ))
            });
            let closing = Instant::now();
            let closed = visible_overflow_at(anchor).is_some()
                && toggle() == Ok(false)
                && visible_overflow_at(anchor).is_none();
            let close_ms = closing.elapsed().as_millis();
            use std::fmt::Write;
            let _ = writeln!(
                report,
                "{name};{anchor:?};{placement:?};{rect:?};{elapsed};{close_ms};{opened};{closed}"
            );
            passed &= !win32::session_locked()
                && opened
                && closed
                && rect.is_some_and(|(r, (l, t, right, bottom))| {
                    r.left >= l
                        && r.top >= t
                        && r.right <= right
                        && r.bottom <= bottom
                        && r.bottom <= anchor.1
                        && r.left <= anchor.0
                        && r.right >= anchor.0
                });
            if !closed {
                break;
            }
        }
        let saved = std::fs::write(Path::new(data_dir).join("tray-escritorio.csv"), report).is_ok();
        return i32::from(!passed || !saved);
    }
    if std::env::var_os("MACDOCK_TEST_GAME_MODE").is_some() {
        return run_game_transitions(&setup, data_dir);
    }
    if std::env::var_os("MACDOCK_TEST_DOCK_TASKBAR").is_some() {
        let message = macdock_native::register_window_message("TaskbarCreated");
        let hwnd = setup.window.hwnd();
        if message == 0 || setup.state.borrow().taskbar.is_active() {
            return 2;
        }
        win32::send_message(hwnd, message, 0, 0);
        let received = setup.state.borrow().taskbar_created;
        let mut last_position = f32::MAX;
        burst_loop_inner(
            &setup.state,
            &setup.canvas,
            &setup.window,
            &mut macdock_render::FrameStats::new(),
            &mut std::time::Instant::now(),
            &mut -1.0,
            &mut last_position,
            setup.x,
            setup.y,
            setup.width,
            setup.height,
            None,
            Some(&mut |_| -1000.0),
            data_dir,
            true,
        );
        let consumed = !setup.state.borrow().taskbar_created;
        let report =
            format!("TaskbarCreated: recibido={received} consumido={consumed} integración=false");
        crate::out(&report);
        let saved = std::fs::write(Path::new(data_dir).join("taskbar-created.txt"), report).is_ok();
        return i32::from(!(received && consumed && saved));
    }
    if std::env::var_os("MACDOCK_TEST_DOCK_REORDER").is_some() {
        let hwnd = setup.window.hwnd();
        let (from, to, mut expected) = {
            let mut st = setup.state.borrow_mut();
            relayout(&mut st);
            let pins: Vec<_> = st
                .items
                .iter()
                .enumerate()
                .filter_map(|(i, item)| Some((i, item.lnk_name.as_ref()?.clone())))
                .collect();
            let [(first, _), (second, _), ..] = pins.as_slice() else {
                return 2;
            };
            let (Some(from), Some(to)) =
                (dock_tile_point(&st, *first), dock_tile_point(&st, *second))
            else {
                return 2;
            };
            (
                from,
                to,
                pins.into_iter().map(|(_, name)| name).collect::<Vec<_>>(),
            )
        };
        let lp = |(x, y): (i32, i32)| ((y as u32) << 16 | (x as u32 & 0xffff)) as isize;
        let order = Path::new(data_dir).join("order.txt");
        if !std::fs::read_to_string(&order)
            .is_ok_and(|text| text.lines().eq(expected.iter().map(String::as_str)))
        {
            return 2;
        }
        setup.window.show_no_activate();
        win32::send_message(hwnd, WM_LBUTTONDOWN, 1, lp(from));
        win32::send_message(hwnd, WM_MOUSEMOVE, 1, lp(to));
        if !setup.state.borrow().dragging {
            return 3;
        }
        win32::send_message(hwnd, WM_LBUTTONUP, 0, lp(to));
        expected.swap(0, 1);
        let ok = std::fs::read_to_string(&order)
            .is_ok_and(|text| text.lines().eq(expected.iter().map(String::as_str)));
        crate::out(&format!("DOCK_REORDER persistido={ok} orden={expected:?}"));
        return i32::from(!ok);
    }
    if std::env::var_os("MACDOCK_TEST_DOCK_PREVIEW_TARGET").is_some() {
        let mut st = setup.state.borrow_mut();
        relayout(&mut st);
        let Some(idx) = st.items.iter().position(|item| item.kind == ItemKind::App) else {
            return 2;
        };
        let Some((mx, my)) = dock_tile_point(&st, idx) else {
            return 2;
        };
        st.items[idx].running = false;
        let eligible = |st: &DockState| {
            preview_target(st, idx, setup.x, setup.y, mx as f32, setup.y + my, true)
        };
        let stopped = eligible(&st);
        st.items[idx].running = true;
        let running = eligible(&st);
        crate::out(&format!(
            "PREVIEW_TARGET stopped={stopped} running={running}"
        ));
        return i32::from(stopped || !running);
    }
    if std::env::var_os("MACDOCK_TEST_DOCK_GLASS_BENCH").is_some() {
        return run_glass_bench(setup, data_dir);
    }
    let DockSetup {
        state,
        canvas,
        window,
        x,
        y,
        width,
        height,
        scale,
    } = setup;
    let mut window = window;
    let dir = Path::new(data_dir);
    if std::env::var_os("MACDOCK_TEST_DOCK_EXPLORER_ACTIONS").is_some() {
        struct Spy {
            iconic: Vec<isize>,
            commands: Vec<(String, String)>,
            shown: Vec<(isize, i32)>,
            focused: Vec<isize>,
        }
        impl AppActionBackend for Spy {
            fn open_shell(&mut self, file: &str, args: &str) -> bool {
                self.commands.push((file.to_string(), args.to_string()));
                true
            }
            fn is_iconic(&self, hwnd: isize) -> bool {
                self.iconic.contains(&hwnd)
            }
            fn show_window(&mut self, hwnd: isize, cmd: i32) {
                self.shown.push((hwnd, cmd));
            }
            fn focus_window(&mut self, hwnd: isize) -> bool {
                self.focused.push(hwnd);
                true
            }
        }
        fn spy() -> Spy {
            Spy {
                iconic: Vec::new(),
                commands: Vec::new(),
                shown: Vec::new(),
                focused: Vec::new(),
            }
        }
        let mut ok = true;
        let mut lines = Vec::new();
        let explorer = state
            .borrow()
            .items
            .iter()
            .find(|it| it.kind == ItemKind::App && entry_is_explorer(it))
            .cloned();
        let Some(explorer) = explorer else {
            let _ = std::fs::write(dir.join("explorer-actions.txt"), "sin explorador\n");
            window.destroy();
            return 1;
        };
        let lnk = explorer.lnk_path.clone().unwrap_or_default();
        let loaded_ok = !lnk.is_empty() && entry_is_explorer(&explorer);
        ok &= loaded_ok;
        lines.push(format!(
            "cargado ok={} lnk={:?} aumid={} target={:?} args={:?}",
            loaded_ok as i32, lnk, explorer.aumid, explorer.target, explorer.args
        ));

        let finder = plan_app_action(&explorer, &[], true, false);
        let mut s = spy();
        execute_app_action(&finder, &mut s);
        let finder_ok = finder == AppAction::OpenFinder && s.commands.is_empty();
        ok &= finder_ok;
        lines.push(format!("finder_ok={}", finder_ok as i32));

        let native = plan_app_action(&explorer, &[], false, false);
        let mut s = spy();
        execute_app_action(&native, &mut s);
        let native_ok = native == AppAction::LaunchLnk(lnk.clone())
            && s.commands == vec![(lnk.clone(), String::new())];
        ok &= native_ok;
        lines.push(format!(
            "nativo_lnk_ok={} comandos={:?}",
            native_ok as i32, s.commands
        ));

        let menu = build_menu_items(
            &state.borrow(),
            Some(
                state
                    .borrow()
                    .items
                    .iter()
                    .position(|it| it.kind == ItemKind::App && entry_is_explorer(it))
                    .unwrap_or(0),
            ),
        );
        let menu_ok = menu.first().is_some_and(|m| {
            matches!(m.action, MenuAction::Launch(_))
                && (m.label == "Abrir" || m.label == "Nueva ventana")
        });
        let menu_launch = plan_launch_action(&explorer);
        let mut s = spy();
        execute_app_action(&menu_launch, &mut s);
        let menu_cmd_ok = menu_ok
            && menu_launch == AppAction::LaunchLnk(lnk.clone())
            && s.commands == vec![(lnk.clone(), String::new())];
        ok &= menu_cmd_ok;
        lines.push(format!(
            "menu_abrir_ok={} etiqueta={:?} comandos={:?}",
            menu_cmd_ok as i32,
            menu.first().map(|m| m.label.as_str()),
            s.commands
        ));

        for use_finder in [true, false] {
            let action = plan_app_action(&explorer, &[50], use_finder, false);
            let mut s = spy();
            execute_app_action(&action, &mut s);
            let f_ok = action == AppAction::Focus(vec![50])
                && s.focused == vec![50]
                && s.commands.is_empty();
            let action = plan_app_action(&explorer, &[40, 50], use_finder, false);
            let mut s = spy();
            s.iconic = vec![40, 50];
            execute_app_action(&action, &mut s);
            let r_ok = s.shown == vec![(40, 9)] && s.focused == vec![40] && s.commands.is_empty();
            ok &= f_ok && r_ok;
            lines.push(format!(
                "ventana_use_finder_{}={} enfocar={} restaurar={}",
                use_finder as i32,
                (f_ok && r_ok) as i32,
                f_ok as i32,
                r_ok as i32
            ));
        }
        let min_action = plan_app_action(&explorer, &[50, 51], true, true);
        let mut s = spy();
        execute_app_action(&min_action, &mut s);
        let min_ok =
            s.shown == vec![(50, 6), (51, 6)] && s.focused.is_empty() && s.commands.is_empty();
        ok &= min_ok;
        lines.push(format!(
            "minimizar_ok={} mostrado={:?}",
            min_ok as i32, s.shown
        ));

        let folder_entry = DockEntry {
            name: "Documentos".into(),
            target: r"C:\Users\reyes\Documentos".into(),
            args: String::new(),
            lnk_name: Some("Documentos.lnk".into()),
            lnk_path: Some(r"C:\Datos\Apps\Documentos.lnk".into()),
            kind: ItemKind::App,
            icon: None,
            running: false,
            windows: Vec::new(),
            badge: 0,
            launch_at_ms: 0,
            aumid: String::new(),
        };
        let mut folder_ok = true;
        for use_finder in [true, false] {
            let action = plan_app_action(&folder_entry, &[], use_finder, false);
            folder_ok &= action == AppAction::LaunchLnk(r"C:\Datos\Apps\Documentos.lnk".into());
        }
        ok &= folder_ok;
        lines.push(format!("carpeta_anclada_ok={}", folder_ok as i32));

        relayout(&mut state.borrow_mut());
        let drop_ok = {
            let st = state.borrow();
            let ex_idx = st
                .items
                .iter()
                .position(|it| it.kind == ItemKind::App && entry_is_explorer(it));
            let Some(ex_idx) = ex_idx else { return 1 };
            let cx = st.placed.get(ex_idx).map(|p| p.cx).unwrap_or(0.0);
            let folder = r"C:\Users\reyes\Documentos\Informe".to_string();
            let request = plan_drop_over(&st.items, &st.placed, cx, vec![folder.clone()], false);
            request == Some(DockDrop::Finder(folder))
        };
        ok &= drop_ok;
        lines.push(format!("soltar_en_explorador_ok={}", drop_ok as i32));

        // Botón central: no pulsar ni abrir nada.
        let before_pressed = state.borrow().pressed;
        let before_finder = state.borrow().open_finder;
        let (hx, hy) = {
            let st = state.borrow();
            let i = st
                .items
                .iter()
                .position(|it| it.kind == ItemKind::App && entry_is_explorer(it))
                .unwrap_or(0);
            let cx = st.placed.get(i).map(|p| p.cx).unwrap_or(0.0) as i32;
            (cx, height - (20.0 * scale) as i32)
        };
        let lp = (((hy as u32) << 16) | (hx as u32 & 0xFFFF)) as isize;
        win32::send_message(window.hwnd(), 0x0207, 1, lp);
        win32::send_message(window.hwnd(), 0x0208, 0, lp);
        pump_for(40, &mut || {});
        let middle_ok = before_pressed.is_none()
            && !before_finder
            && state.borrow().pressed.is_none()
            && !state.borrow().open_finder;
        ok &= middle_ok;
        lines.push(format!("boton_central_ok={}", middle_ok as i32));

        // Lupa activada/desactivada: pulsar el mosaico del Explorador lo marca.
        let mut mag_ok = true;
        let original_mag = state.borrow().cfg.magnify;
        for mag_on in [false, true] {
            let lp_press = {
                let mut st = state.borrow_mut();
                st.cfg.magnify = mag_on;
                let ex_idx = st
                    .items
                    .iter()
                    .position(|it| it.kind == ItemKind::App && entry_is_explorer(it))
                    .unwrap_or(0);
                let rest_cx = st.placed.get(ex_idx).map(|p| p.cx).unwrap_or(0.0);
                st.mag = if mag_on { 1.0 } else { 0.0 };
                st.mag_x = if mag_on { rest_cx } else { -1000.0 };
                st.mouse_x = st.mag_x;
                relayout(&mut st);
                let cx = st.placed.get(ex_idx).map(|p| p.cx).unwrap_or(rest_cx) as i32;
                (((hy as u32) << 16) | (cx as u32 & 0xFFFF)) as isize
            };
            win32::send_message(window.hwnd(), WM_LBUTTONDOWN, 1, lp_press);
            let picked = state.borrow().pressed.is_some();
            win32::send_message(window.hwnd(), 0x0215, 0, 0);
            let cleared = state.borrow().pressed.is_none();
            mag_ok &= picked && cleared;
        }
        {
            let mut st = state.borrow_mut();
            st.cfg.magnify = original_mag;
            st.mag = 0.0;
            st.mag_x = -1000.0;
            st.mouse_x = -1000.0;
            relayout(&mut st);
        }
        ok &= mag_ok;
        lines.push(format!("lupa_ok={}", mag_ok as i32));

        let line = format!(
            "DOCK_EXPLORER_ACTIONS ok={} {}\n",
            ok as i32,
            lines.join(" | ")
        );
        let _ = std::fs::write(dir.join("explorer-actions.txt"), &line);
        crate::out(line.trim_end());
        window.destroy();
        return if ok { 0 } else { 1 };
    }
    if std::env::var_os("MACDOCK_TEST_DOCK_ITEMS").is_some() {
        let text = {
            let st = state.borrow();
            let mut lines = vec![format!(
                "use_finder={} magnify={} diagnostico={}",
                st.cfg.use_finder, st.cfg.magnify, st.cfg.diagnostico
            )];
            for it in st.items.iter().filter(|it| it.kind == ItemKind::App) {
                lines.push(format!(
                    "name={} target={} args={} lnk_name={:?} lnk_path={:?} aumid={} explorer={}",
                    it.name,
                    it.target,
                    it.args,
                    it.lnk_name,
                    it.lnk_path,
                    it.aumid,
                    entry_is_explorer(it),
                ));
            }
            lines.join("\n")
        };
        let _ = std::fs::write(dir.join("dock-items.txt"), &text);
        crate::out(&text);
        window.destroy();
        return 0;
    }
    if real_inputs {
        let real = state.borrow().cfg.keys();
        let baseline = Config::parse(
            "UseFinder=1\nIsla=0\nMenuBar=1\nCentroEstilo=1\nCentroPiezas=895\n\
             Clock12h=1\nHideTaskbar=0\nDesktopMenu=0\nDiagnostico=0\n",
        )
        .keys();
        let differences: Vec<_> = real
            .iter()
            .filter(|(key, value)| baseline.get(*key) != Some(*value))
            .map(|(key, _)| key.as_str())
            .collect();
        let _ = std::fs::write(dir.join("config-diff-keys.txt"), differences.join("\n"));
    }
    let mut stats = macdock_render::FrameStats::default();
    let mut last_draw = std::time::Instant::now();
    let mut last_mag = -1.0f32;
    let mut last_mx = f32::MAX;

    let click_mode = if std::env::var_os("MACDOCK_TEST_DOCK_CLICK_EXPLORER").is_some() {
        Some("explorer")
    } else if std::env::var_os("MACDOCK_TEST_DOCK_CLICK_CLOCK").is_some() {
        Some("clock")
    } else {
        None
    };
    if let Some(mode) = click_mode {
        win32::set_cursor_pos(10, 10);
        burst_loop(
            &state,
            &canvas,
            &window,
            &mut stats,
            &mut last_draw,
            &mut last_mag,
            &mut last_mx,
            x,
            y,
            width,
            height,
            Some(180),
            None,
            data_dir,
        );
        let hwnd = window.hwnd();
        let rect = win32::get_window_rect(hwnd);
        let visible = win32::is_window_visible(hwnd);
        let nonzero = rect
            .map(|r| r.right - r.left > 0 && r.bottom - r.top > 0)
            .unwrap_or(false);
        let drawn = rect
            .and_then(|r| {
                capture::capture_rect(Rect {
                    left: r.left,
                    top: r.top,
                    right: r.right,
                    bottom: r.bottom,
                })
            })
            .map(|(_, _, pixels)| {
                let mut colors = std::collections::HashSet::new();
                for px in pixels.iter().step_by(7) {
                    colors.insert(*px);
                }
                colors.len() > 8
            })
            .unwrap_or(false);
        let saved = save_screen_rect(hwnd, dir, &format!("click-{mode}.bmp"));
        let idx = {
            let st = state.borrow();
            st.items.iter().position(|it| match mode {
                "explorer" => it.kind == ItemKind::App && entry_is_explorer(it),
                _ => it.kind == ItemKind::Clock,
            })
        };
        let mut ok = visible && nonzero && drawn && saved && idx.is_some();
        let mut detail = String::new();
        if let Some(idx) = idx {
            if real_inputs {
                if let Some((px, py)) = dock_tile_point(&state.borrow(), idx) {
                    let rect = win32::get_window_rect(hwnd).unwrap();
                    win32::set_cursor_pos(rect.left + px, rect.top + py);
                }
                burst_loop(
                    &state,
                    &canvas,
                    &window,
                    &mut stats,
                    &mut last_draw,
                    &mut last_mag,
                    &mut last_mx,
                    x,
                    y,
                    width,
                    height,
                    Some(350),
                    None,
                    data_dir,
                );
            }
            let (cx, cy) = {
                let st = state.borrow();
                let cx = st.placed.get(idx).map_or(width / 2, |p| p.cx as i32);
                if real_inputs {
                    dock_tile_point(&st, idx).unwrap()
                } else {
                    (cx, height - (20.0 * scale) as i32)
                }
            };
            if real_inputs {
                let rect = win32::get_window_rect(hwnd).unwrap();
                let point = macdock_native::Point {
                    x: rect.left + cx,
                    y: rect.top + cy,
                };
                let lp = (((cy as u32) << 16) | (cx as u32 & 0xFFFF)) as isize;
                let routed = if std::env::var_os("MACDOCK_TEST_CLOCK_SLIP").is_some() {
                    let p = state.borrow().placed[idx];
                    let right_edge = (p.x + p.w).ceil() as i32;
                    let down_x = right_edge - (5.0 * scale).ceil() as i32;
                    let up_x = right_edge + 2;
                    let at = |px| (((cy as u32) << 16) | (px as u32 & 0xFFFF)) as isize;
                    win32::set_cursor_pos(rect.left + down_x, point.y);
                    let routed = win32::window_from_point(macdock_native::cursor_pos()) == hwnd;
                    macdock_native::post_message(hwnd, WM_LBUTTONDOWN, 1, at(down_x));
                    pump_for(0, &mut || {});
                    win32::set_cursor_pos(rect.left + up_x, point.y);
                    macdock_native::post_message(hwnd, WM_MOUSEMOVE, 1, at(up_x));
                    macdock_native::post_message(hwnd, WM_LBUTTONUP, 0, at(up_x));
                    routed
                } else if let Ok(scenario) = std::env::var("MACDOCK_TEST_CLOCK_MODAL") {
                    let settings = scenario.starts_with("settings");
                    let close_first = scenario.ends_with("-closed");
                    let driver = std::thread::spawn(move || {
                        let title = if settings { "Ajustes" } else { "Lanzador" };
                        let Some(modal) = dock_test_wait_window(title) else {
                            macdock_native::post_message(hwnd, WM_CLOSE, 0, 0);
                            return false;
                        };
                        if close_first {
                            return macdock_native::post_message(modal, WM_CLOSE, 0, 0);
                        }
                        let posted = dock_test_post_click(hwnd, point, lp);
                        let until = std::time::Instant::now() + std::time::Duration::from_secs(1);
                        while posted
                            && win32::is_window_visible(modal)
                            && std::time::Instant::now() < until
                        {
                            std::thread::sleep(std::time::Duration::from_millis(20));
                        }
                        if win32::is_window_visible(modal) {
                            macdock_native::post_message(modal, WM_CLOSE, 0, 0);
                        }
                        posted
                    });
                    let requested = || {
                        let st = state.borrow();
                        st.open_centro || st.closed
                    };
                    if settings {
                        crate::settings_window::run_settings_window(data_dir, &requested, &|_| {});
                    } else {
                        crate::launcher_window::run_launcher_window(
                            data_dir,
                            &requested,
                            &|| {},
                            &|| false,
                            &|| false,
                        );
                    }
                    let routed = driver.join().unwrap_or(false);
                    crate::log_error(
                        data_dir,
                        &format!(
                            "reloj modal={scenario} click_enviado={routed} flag_al_salir={}",
                            state.borrow().open_centro,
                        ),
                    );
                    routed && (!close_first || dock_test_post_click(hwnd, point, lp))
                } else {
                    dock_test_post_click(hwnd, point, lp)
                };
                crate::log_error(data_dir, &format!(
                    "reloj hover: escala={scale} lupa={} dock=({}, {}) punto=({}, {}) destino_dock={routed}",
                    state.borrow().cfg.magnify, rect.left, rect.top, point.x, point.y,
                ));
                ok &= routed;
                if routed {
                    pump_for(0, &mut || {});
                }
            } else {
                let lp = (((cy as u32) << 16) | (cx as u32 & 0xFFFF)) as isize;
                win32::send_message(hwnd, 0x0200, 0, lp);
                win32::send_message(hwnd, 0x0201, 1, lp);
                win32::send_message(hwnd, 0x0202, 0, lp);
            }
            let st = state.borrow();
            match mode {
                "explorer" => {
                    // Con `UseFinder=1` el clic abre Finder y no lanza explorer.exe.
                    ok &= st.cfg.use_finder
                        && st.open_finder
                        && st.finder_at.is_none()
                        && !st.open_centro;
                    detail = format!(
                        "use_finder={} open_finder={} finder_at={} open_centro={}",
                        st.cfg.use_finder,
                        st.open_finder,
                        st.finder_at.is_some(),
                        st.open_centro
                    );
                }
                _ => {
                    let anchor_ok = st
                        .centro_anchor
                        .map(|(ax, ay)| {
                            let stx = state.borrow();
                            let want_x = if let Some(p) = stx.placed.get(idx) {
                                x + (p.x + p.w / 2.0) as i32
                            } else {
                                x + width / 2
                            };
                            (ax - want_x).abs() <= 2 && ay >= y && ay <= y + height
                        })
                        .unwrap_or(false);
                    ok &= st.open_centro && anchor_ok && !st.open_finder;
                    detail = format!(
                        "open_centro={} anchor_ok={} anchor={:?} open_finder={}",
                        st.open_centro, anchor_ok, st.centro_anchor, st.open_finder
                    );
                }
            }
        }
        if mode == "clock" && std::env::var_os("MACDOCK_TEST_CLOCK_FULL").is_some() {
            let (tx, rx) = std::sync::mpsc::channel();
            let expected_above = state.borrow().centro_anchor;
            std::thread::spawn(move || {
                let center = dock_test_wait_window("Centro de Control");
                let visible = center.is_some_and(|center| {
                    let rect = win32::get_window_rect(center);
                    let (x, y, w, h) = crate::primary_bounds();
                    let on_screen = rect.is_some_and(|r| {
                        r.right > r.left
                            && r.bottom > r.top
                            && r.left >= x
                            && r.top >= y
                            && r.right <= x + w
                            && r.bottom <= y + h
                            && expected_above.is_none_or(|(_, anchor_y)| r.bottom <= anchor_y)
                    });
                    macdock_native::post_message(center, WM_CLOSE, 0, 0);
                    on_screen
                });
                let _ = tx.send(visible);
                macdock_native::post_message(hwnd, WM_CLOSE, 0, 0);
            });
            burst_loop(
                &state,
                &canvas,
                &window,
                &mut stats,
                &mut last_draw,
                &mut last_mag,
                &mut last_mx,
                x,
                y,
                width,
                height,
                None,
                None,
                data_dir,
            );
            let center_in_position = rx
                .recv_timeout(std::time::Duration::from_secs(1))
                .unwrap_or(false);
            ok &= center_in_position;
            detail.push_str(&format!(" center_in_position={center_in_position}"));
        }
        let line = format!(
            "DOCK_CLICK {mode} ok={} visible={visible} nonzero={nonzero} drawn={drawn} saved={saved} idx={idx:?} {detail}",
            ok as i32
        );
        let _ = std::fs::write(dir.join("dock-click.txt"), &line);
        crate::out(&line);
        window.destroy();
        return if ok { 0 } else { 1 };
    }

    if std::env::var_os("MACDOCK_TEST_WIN_TAP").is_some() {
        let hwnd = window.hwnd();
        let msg = macdock_native::register_window_message("MacDockWinTap");
        let gate = state.borrow().full_app_gate.clone();
        let mut ok = state.borrow().cfg.lanzador_tecla_win;
        let mut detail = String::new();
        if ok {
            macdock_native::post_message(hwnd, msg, 1, 0);
            pump_for(0, &mut || {});
            let opened = state.borrow().open_launcher;
            ok &= opened;
            detail.push_str(&format!("tap_open={opened}"));
            state.borrow_mut().open_launcher = false;

            state.borrow_mut().launcher_running = true;
            for expected in [true, false] {
                macdock_native::post_message(hwnd, msg, 1, 0);
                pump_for(0, &mut || {});
                let st = state.borrow();
                ok &= st.launcher_win_toggle == expected && !st.open_launcher;
            }
            state.borrow_mut().launcher_running = false;

            state.borrow_mut().full_app = true;
            gate.store(true, std::sync::atomic::Ordering::Relaxed);
            macdock_native::post_message(hwnd, msg, 1, 0);
            pump_for(0, &mut || {});
            let blocked_full = !state.borrow().open_launcher;
            ok &= blocked_full;
            detail.push_str(&format!(" fullscreen_blocked={blocked_full}"));
            state.borrow_mut().full_app = false;
            gate.store(false, std::sync::atomic::Ordering::Relaxed);

            state.borrow_mut().cfg.lanzador_tecla_win = false;
            macdock_native::post_message(hwnd, msg, 1, 0);
            pump_for(0, &mut || {});
            let blocked_off = !state.borrow().open_launcher;
            ok &= blocked_off;
            detail.push_str(&format!(" option_off_blocked={blocked_off}"));
            state.borrow_mut().cfg.lanzador_tecla_win = true;
        }
        let line = format!(
            "WIN_TAP ok={} enabled={} visible={} nonzero={} drawn={} {}",
            ok as i32,
            state.borrow().cfg.lanzador_tecla_win,
            win32::is_window_visible(hwnd),
            win32::get_window_rect(hwnd).is_some_and(|r| r.right > r.left && r.bottom > r.top),
            crate::verify_window_surface(hwnd).2,
            detail
        );
        let _ = std::fs::write(dir.join("win-tap.txt"), &line);
        crate::out(&line);
        window.destroy();
        return if ok { 0 } else { 1 };
    }

    if let Ok(folder) = std::env::var("MACDOCK_TEST_DOWNLOADS") {
        let _ = std::fs::create_dir_all(&folder);
        burst_loop(
            &state,
            &canvas,
            &window,
            &mut stats,
            &mut last_draw,
            &mut last_mag,
            &mut last_mx,
            x,
            y,
            width,
            height,
            Some(1200),
            None,
            data_dir,
        );
        let name = format!("macdock-nuevo-{}.txt", std::process::id());
        let _ = std::fs::write(Path::new(&folder).join(&name), b"descarga");
        burst_loop(
            &state,
            &canvas,
            &window,
            &mut stats,
            &mut last_draw,
            &mut last_mag,
            &mut last_mx,
            x,
            y,
            width,
            height,
            Some(1400),
            None,
            data_dir,
        );
        let (badge, init, seen, target) = {
            let st = state.borrow();
            let item = st
                .items
                .iter()
                .find(|item| item.kind == ItemKind::Downloads);
            (
                item.map(|item| item.badge).unwrap_or(0),
                st.downloads_initialized,
                st.downloads_seen.len(),
                item.map(|item| item.target.clone()).unwrap_or_default(),
            )
        };
        let _ = std::fs::remove_file(Path::new(&folder).join(name));
        let line = format!(
            "DOWNLOADS badge={badge} init={init} seen={seen} target={target} ok={}",
            i32::from(badge > 0)
        );
        let _ = std::fs::write(dir.join("downloads.txt"), &line);
        crate::out(&line);
        window.destroy();
        return i32::from(badge == 0);
    }

    // Banco continuo de lupa (Diagnostico): barrido triangular del cursor
    // guionizado sobre los iconos durante MACDOCK_TEST_DOCK_BENCH_MS.
    if let Ok(ms) = std::env::var("MACDOCK_TEST_DOCK_BENCH_MS") {
        if let Ok(ms) = ms.parse::<u64>() {
            if ms > 0 {
                relayout(&mut state.borrow_mut());
                let (lo, hi) = {
                    let st = state.borrow();
                    (
                        st.placed.first().map(|p| p.cx).unwrap_or(0.0),
                        st.placed.last().map(|p| p.cx).unwrap_or(width as f32),
                    )
                };
                let mut sweep = |t: f32| {
                    let period = 4.0f32;
                    let phase = (t % period) / period;
                    if phase < 0.5 {
                        lo + (hi - lo) * (phase * 2.0)
                    } else {
                        hi - (hi - lo) * ((phase - 0.5) * 2.0)
                    }
                };
                burst_loop(
                    &state,
                    &canvas,
                    &window,
                    &mut stats,
                    &mut last_draw,
                    &mut last_mag,
                    &mut last_mx,
                    x,
                    y,
                    width,
                    height,
                    Some(ms),
                    Some(&mut sweep),
                    data_dir,
                );
                let dpi = (scale * 96.0).round() as u32;
                let summary = stats.summary_line(scale as f64, dpi);
                crate::out(&format!("Fotogramas (prueba): {summary}"));
                let _ = std::fs::write(
                    dir.join("dock-frames.txt"),
                    format!(
                        "{summary}\nframes={}\nicon_cache_entries={}\nicon_cache_bytes={}\n",
                        stats.len(),
                        state.borrow().icon_bitmaps.len(),
                        state.borrow().icon_bitmaps.bytes()
                    ),
                );
                window.destroy();
                return if stats.len() >= 300 { 0 } else { 1 };
            }
        }
    }

    // 1) Reposo (cursor real en la esquina, como en la captura del original).
    win32::set_cursor_pos(10, 10);
    burst_loop(
        &state,
        &canvas,
        &window,
        &mut stats,
        &mut last_draw,
        &mut last_mag,
        &mut last_mx,
        x,
        y,
        width,
        height,
        Some(400),
        Some(&mut |_| -1000.0),
        data_dir,
    );
    pump_for(120, &mut || {});
    let mut captures = Vec::new();
    captures.push(save_screen_rect(window.hwnd(), dir, "dock.bmp"));
    // Retención con cursor real para medir el reposo (tools/medir.ps1);
    // sin la variable, la puerta visual no la activa.
    if let Ok(ms) = std::env::var("MACDOCK_TEST_DOCK_HOLD_MS") {
        if let Ok(ms) = ms.parse::<u64>() {
            if ms > 0 {
                burst_loop(
                    &state,
                    &canvas,
                    &window,
                    &mut stats,
                    &mut last_draw,
                    &mut last_mag,
                    &mut last_mx,
                    x,
                    y,
                    width,
                    height,
                    Some(ms),
                    None,
                    data_dir,
                );
            }
        }
    }
    // 2) Lupa sobre el tercer elemento visible (cursor real en el icono).
    // La puerta coloca el cursor lógico con [int](cx/escala) y Windows lo
    // redondea a píxel físico; el ratón guionizado debe caer en el mismo.
    let mid_x = {
        let st = state.borrow();
        let cx = x + st.placed.get(2).map_or(width as f32 / 2.0, |p| p.cx) as i32;
        let logical = ((cx as f64 / scale as f64) + 0.5).floor() as i32;
        let physical = ((logical as f64 * scale as f64) + 0.5).floor() as i32;
        (physical - x) as f32
    };
    win32::set_cursor_pos(x + mid_x as i32, y + height - 30);
    burst_loop(
        &state,
        &canvas,
        &window,
        &mut stats,
        &mut last_draw,
        &mut last_mag,
        &mut last_mx,
        x,
        y,
        width,
        height,
        Some(330),
        Some(&mut |_| mid_x),
        data_dir,
    );
    pump_for(60, &mut || {});
    captures.push(save_screen_rect(window.hwnd(), dir, "dock-lupa.bmp"));
    // 2b) Vista previa: hover mantenido 1200 ms (salta a los 400 ms) y
    // captura del rect de la puerta de vista.
    burst_loop(
        &state,
        &canvas,
        &window,
        &mut stats,
        &mut last_draw,
        &mut last_mag,
        &mut last_mx,
        x,
        y,
        width,
        height,
        Some(1200),
        Some(&mut |_| mid_x),
        data_dir,
    );
    {
        let rect = Rect {
            left: x - 12,
            top: y - 240,
            right: x + width + 12,
            bottom: y + height + 12,
        };
        if let Some((w, h, pixels)) = capture::capture_rect(rect) {
            let _ = std::fs::write(
                dir.join("dock-vista.bmp"),
                capture::encode_bmp_argb(w, h, &pixels),
            );
        }
    }
    burst_loop(
        &state,
        &canvas,
        &window,
        &mut stats,
        &mut last_draw,
        &mut last_mag,
        &mut last_mx,
        x,
        y,
        width,
        height,
        Some(250),
        Some(&mut |_| -1000.0),
        data_dir,
    );
    pump_for(60, &mut || {});
    win32::set_cursor_pos(10, 10);
    // 5) Pila de Descargas.
    let stack_ok = {
        let downloads_idx = state
            .borrow()
            .items
            .iter()
            .position(|it| it.kind == ItemKind::Downloads);
        if let Some(idx) = downloads_idx {
            // Como el clic de la puerta: primero asentar la lupa sobre
            // Descargas (el ancla usa el layout magnificado, Dock.cs:4802).
            let dl_cx = state
                .borrow()
                .placed
                .get(idx)
                .map(|p| p.cx)
                .unwrap_or(width as f32 / 2.0);
            win32::set_cursor_pos(x + dl_cx as i32, y + height - 30);
            burst_loop(
                &state,
                &canvas,
                &window,
                &mut stats,
                &mut last_draw,
                &mut last_mag,
                &mut last_mx,
                x,
                y,
                width,
                height,
                Some(600),
                Some(&mut |_| dl_cx),
                data_dir,
            );
            state.borrow_mut().open_stack = Some(idx);
            burst_loop(
                &state,
                &canvas,
                &window,
                &mut stats,
                &mut last_draw,
                &mut last_mag,
                &mut last_mx,
                x,
                y,
                width,
                height,
                Some(900),
                Some(&mut |_| dl_cx),
                data_dir,
            );
            let rect = Rect {
                left: x - 12,
                top: y - 330,
                right: x + width + 12,
                bottom: y + height + 12,
            };
            let ok = if let Some((w, h, pixels)) = capture::capture_rect(rect) {
                std::fs::write(
                    dir.join("dock-pila.bmp"),
                    capture::encode_bmp_argb(w, h, &pixels),
                )
                .is_ok()
            } else {
                false
            };
            if let Some(sw) = state.borrow().stack.as_ref() {
                sw.window.post(WM_CLOSE, 0, 0);
            }
            burst_loop(
                &state,
                &canvas,
                &window,
                &mut stats,
                &mut last_draw,
                &mut last_mag,
                &mut last_mx,
                x,
                y,
                width,
                height,
                Some(250),
                Some(&mut |_| -1000.0),
                data_dir,
            );
            ok
        } else {
            false
        }
    };
    // 3) Reordenación guionizada: primer app al tercer lugar (persiste).
    {
        let mut st = state.borrow_mut();
        let from = st.items.iter().position(|it| it.kind == ItemKind::App);
        let to = st
            .items
            .iter()
            .enumerate()
            .filter(|(_, it)| it.kind == ItemKind::App)
            .nth(2)
            .map(|(i, _)| i);
        if let (Some(from), Some(to)) = (from, to) {
            let entry = st.items.remove(from);
            st.items.insert(to, entry);
        }
        save_order(&st, data_dir);
    }
    burst_loop(
        &state,
        &canvas,
        &window,
        &mut stats,
        &mut last_draw,
        &mut last_mag,
        &mut last_mx,
        x,
        y,
        width,
        height,
        Some(300),
        Some(&mut |_| -1000.0),
        data_dir,
    );
    captures.push(save_screen_rect(window.hwnd(), dir, "dock-reordenado.bmp"));
    // 4) Vista previa DWM del escritorio (Progman) sobre ventana propia.
    let preview_ok = run_preview_capture(&window, dir, x, y);
    let dpi = (scale * 96.0).round() as u32;
    let summary = stats.summary_line(scale as f64, dpi);
    crate::out(&format!("Fotogramas (prueba): {summary}"));
    let _ = std::fs::write(
        dir.join("dock-frames.txt"),
        format!(
            "{summary}\nframes={}\npreview={}\npila={}\nitems={}\nicon_cache_entries={}\nicon_cache_bytes={}\n",
            stats.len(),
            preview_ok,
            stack_ok,
            state.borrow().items.len(),
            state.borrow().icon_bitmaps.len(),
            state.borrow().icon_bitmaps.bytes()
        ),
    );
    window.destroy();
    let ok = captures.iter().all(|c| *c) && !stats.is_empty();
    if ok {
        crate::out("DOCK_WINDOW_OK");
        0
    } else {
        crate::out("DOCK_WINDOW_FAIL");
        1
    }
}

/// Runtime real (Ola 0): bucle bloqueante del Dock con cursor real hasta
/// WM_CLOSE (`--exit`). Sin fases guionizadas ni capturas.
pub fn run_dock_window(data_dir: &str, system_integration: bool, foreground: bool) -> i32 {
    #[cfg(feature = "cpu-diagnostics")]
    win32::describe_current_worker("macdock-dock-ui");
    let Some(setup) = setup_dock(data_dir, false, system_integration, "MacDockDock") else {
        return 1;
    };
    let DockSetup {
        state,
        canvas,
        window,
        x,
        y,
        width,
        height,
        ..
    } = setup;
    let window = Rc::new(window);
    let canvas = Rc::new(canvas);
    if foreground {
        if !system_integration {
            let mut st = state.borrow_mut();
            let diag = st.cfg.diagnostico;
            st.taskbar.setup(false, diag);
        }
        window.activate();
    }
    {
        let mut st = state.borrow_mut();
        crate::widgets::apply(&st.cfg, data_dir, &st.peripherals);
        crate::player_window::apply((&st.cfg).into(), data_dir, false);
        #[cfg(feature = "test-harness")]
        if !system_integration {
            if std::env::var_os("MACDOCK_TEST_SETTINGS_ISLAND").is_some() {
                let cfg = st.cfg.clone();
                if apply_settings(&state, &window, data_dir, cfg.clone()) != Some(cfg) {
                    return 1;
                }
                st.open_settings = true;
            }
            match std::env::var("MACDOCK_TEST_REPOSO").as_deref() {
                Ok("centro") => st.open_centro = true,
                Ok("lanzador") => st.open_launcher = true,
                Ok("medicion-selector") => {
                    let size = (48.0 * st.scale) as i32;
                    let left = x + width / 2 - size / 2;
                    let bottom = y + height;
                    if let Ok(path) = std::env::current_exe() {
                        let target = AppVolumeTarget::Path(path.to_string_lossy().into_owned());
                        let icon = Rect {
                            left,
                            top: bottom - size,
                            right: left + size,
                            bottom,
                        };
                        st.open_volume = Some((target, "EDRIONYX".into(), icon));
                    }
                }
                _ => {}
            }
        }
        let DockState {
            cfg, glass, island, ..
        } = &mut *st;
        crate::glass_engine::Layer::apply(
            glass,
            cfg,
            macdock_core::glass::Surface::Dock,
            window.hwnd(),
        );
        if let Some(isl) = island {
            isl.set_glass(cfg);
        }
    }
    let dock_service = {
        use std::ops::ControlFlow;

        let state = state.clone();
        let canvas = canvas.clone();
        let window = window.clone();
        let data_dir = data_dir.to_owned();
        let mut stats = None;
        let mut last_draw = std::time::Instant::now();
        let mut last_mag = -1.0;
        let mut last_mx = f32::MAX;
        crate::modal_loop::DockServiceGuard::install(Box::new(move || {
            let Ok(st) = state.try_borrow_mut() else {
                return ControlFlow::Continue(None);
            };
            if modal_switch_requested(&st) || st.open_menu.is_some() || st.open_stack.is_some() {
                return ControlFlow::Break(());
            }
            drop(st);
            let wake = burst_loop_inner(
                &state,
                &canvas,
                &window,
                stats.get_or_insert_with(Box::<macdock_render::FrameStats>::default),
                &mut last_draw,
                &mut last_mag,
                &mut last_mx,
                x,
                y,
                width,
                height,
                None,
                None,
                &data_dir,
                true,
            );
            let st = state.borrow();
            if modal_switch_requested(&st) || st.open_menu.is_some() || st.open_stack.is_some() {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(wake)
            }
        }))
    };
    let mut stats = macdock_render::FrameStats::default();
    let mut last_draw = std::time::Instant::now();
    let mut last_mag = -1.0f32;
    let mut last_mx = f32::MAX;
    // Tras la precarga de iconos (extracción COM con churn): soltar
    // los bloques libres finales de la arena antes del reposo.
    win32::heap_compact_process();
    #[cfg(feature = "test-harness")]
    if !system_integration && std::env::var_os("MACDOCK_TEST_LAUNCHER_STEPS").is_some() {
        let open_launcher = macdock_native::register_window_message("MacDockOpenLauncher");
        macdock_native::post_message(window.hwnd(), open_launcher, 0, 0);
    }
    burst_loop(
        &state,
        &canvas,
        &window,
        &mut stats,
        &mut last_draw,
        &mut last_mag,
        &mut last_mx,
        x,
        y,
        width,
        height,
        None,
        None,
        data_dir,
    );
    drop(dock_service);
    crate::widgets::close();
    crate::player_window::close();
    if let Some(mut mb) = state.borrow_mut().menubar.take() {
        mb.destroy();
    }
    if let Some(mut isl) = state.borrow_mut().island.take() {
        isl.destroy();
    }
    if state.borrow().cfg.diagnostico {
        crate::glass_engine::log_stats(data_dir, true);
    }
    state.borrow_mut().taskbar.restore();
    if system_integration {
        apply_refresh_rate(false, state.borrow().refresh_lowered);
        win32::unregister_hot_key(window.hwnd(), SPOTLIGHT_HOTKEY);
        win32::unregister_hot_key(window.hwnd(), LAUNCHER_HOTKEY);
        win32::unregister_hot_key(window.hwnd(), GAME_CENTER_HOTKEY);
    }
    drop(window);
    #[cfg(feature = "test-harness")]
    if std::env::var_os("MACDOCK_TEST_SETTINGS_ISLAND").is_some() {
        return state.borrow().settings_probe_exit;
    }
    0
}

fn preferred_refresh_rate(rates: &[i32], on_battery: bool) -> Option<i32> {
    if !on_battery {
        rates.iter().copied().max()
    } else if rates.contains(&60) {
        Some(60)
    } else {
        rates
            .iter()
            .copied()
            .filter(|&rate| rate >= 48)
            .min()
            .or_else(|| rates.iter().copied().min())
    }
}

fn scheduled_light(now: (i32, i32), light_from: (i32, i32), dark_from: (i32, i32)) -> bool {
    if light_from <= dark_from {
        now >= light_from && now < dark_from
    } else {
        now >= light_from || now < dark_from
    }
}

fn apply_dock_theme(st: &mut DockState, light: bool) {
    if light == st.light {
        return;
    }
    st.light = light;
    st.last_cursor = (i32::MIN, i32::MIN);
    if let Some(menubar) = st.menubar.as_mut() {
        menubar.set_light(light);
    }
    if let Some(island) = st.island.as_mut() {
        island.apply_config(&st.cfg, light);
    }
}

fn apply_refresh_rate(enabled: bool, lowered: bool) -> bool {
    if !enabled && !lowered {
        return false;
    }
    let on_battery =
        enabled && sys::system_battery().is_some_and(|(_, ac, present)| present && !ac);
    let rates = sys::display_rates(None);
    if rates.len() < 2 {
        return lowered;
    }
    let Some(target) = preferred_refresh_rate(&rates, on_battery) else {
        return lowered;
    };
    let Some(current) = sys::display_frequency(None) else {
        return lowered;
    };
    if current == target {
        return lowered && on_battery;
    }
    if sys::set_display_frequency(None, target) {
        on_battery
    } else {
        lowered
    }
}

#[cfg(test)]
#[test]
fn dock_glass_background_keeps_premultiplied_edges() {
    use crate::glass_engine::{GlassMode, Layer};
    use macdock_core::glass::Optics;

    let mut failures = Vec::new();
    for scale in [1.0, 1.25, 1.5] {
        let width = (320.0 * scale) as i32;
        let height = (100.0 * scale) as i32;
        let bounds = RectF {
            x: 12.0 * scale,
            y: 30.0 * scale,
            width: 296.0 * scale,
            height: 60.0 * scale,
        };
        let surface = macdock_native::LayeredSurface::create(0, width, height).unwrap();
        let canvas = Canvas::from_hdc(surface.dc()).unwrap();
        for light in [true, false] {
            for mode in [GlassMode::Static, GlassMode::Frosted, GlassMode::Live] {
                canvas.clear(0, width, height);
                draw_background_layered(
                    &canvas,
                    Some(&surface),
                    &mut None,
                    &mut None,
                    &mut Vec::new(),
                    &mut None,
                    bounds.x,
                    bounds.y,
                    bounds.x + bounds.width,
                    bounds.y + bounds.height,
                    light,
                    scale,
                    48.0 * scale,
                    width,
                    height,
                );
                if let Some(layer) = Layer::preview(Optics {
                    mode: Some(mode),
                    ..Default::default()
                }) {
                    layer.draw(
                        &canvas,
                        bounds,
                        18.0 * scale,
                        if light { 0xfff4_f4f6 } else { 0xff23_2326 },
                    );
                }
                let (_, _, pixels) =
                    macdock_native::capture::bitmap_to_argb(surface.dib_handle()).unwrap();
                let mut invalid = 0;
                let mut outside_white = 0;
                let mut first = None;
                for (i, &pixel) in pixels.iter().enumerate() {
                    let x = i % width as usize;
                    let y = i / width as usize;
                    let alpha = pixel >> 24;
                    let rgb = [pixel >> 16 & 255, pixel >> 8 & 255, pixel & 255];
                    if rgb.into_iter().any(|channel| channel > alpha) {
                        invalid += 1;
                        first.get_or_insert((x, y, format!("{pixel:08X}")));
                    }
                    if (y as f32) < bounds.y && rgb.into_iter().all(|channel| channel >= 230) {
                        outside_white += 1;
                    }
                }
                let result = format!(
                    "{mode:?} claro={light} escala={scale}: PArgb inválido={invalid}, blanco exterior={outside_white}, primero={first:?}"
                );
                println!("{result}");
                if invalid != 0 || outside_white != 0 {
                    failures.push(result);
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(test)]
#[test]
fn static_glass_preserves_the_dock_background_pixel_hash() {
    use macdock_core::glass::Surface;
    use std::hash::{DefaultHasher, Hash, Hasher};

    for (mode, light) in [(1, true), (1, false)] {
        let cfg = macdock_core::Config::parse(&format!("Vidrio.dock={mode},30,80,75\n"));
        let surface = macdock_native::LayeredSurface::create(0, 320, 100).unwrap();
        let canvas = Canvas::from_hdc(surface.dc()).unwrap();
        let render = |glass: Option<&crate::glass_engine::Layer>| {
            canvas.clear(0, 320, 100);
            draw_background_layered(
                &canvas,
                Some(&surface),
                &mut None,
                &mut None,
                &mut Vec::new(),
                &mut None,
                12.0,
                30.0,
                308.0,
                90.0,
                light,
                1.0,
                48.0,
                320,
                100,
            );
            if let Some(glass) = glass {
                glass.draw(
                    &canvas,
                    RectF {
                        x: 12.0,
                        y: 30.0,
                        width: 296.0,
                        height: 60.0,
                    },
                    18.0,
                    if light { 0xfff4_f4f6 } else { 0xff23_2326 },
                );
            }
            macdock_native::capture::bitmap_to_argb(surface.dib_handle())
                .unwrap()
                .2
        };
        let baseline = render(None);
        assert!(baseline.iter().any(|pixel| *pixel >> 24 != 0));
        let mut layer = None;
        crate::glass_engine::Layer::apply(&mut layer, &cfg, Surface::Dock, 0);
        let static_render = render(layer.as_deref());
        let hash = |pixels: &[u32]| {
            let mut hasher = DefaultHasher::new();
            pixels.hash(&mut hasher);
            hasher.finish()
        };
        assert_eq!(hash(&baseline), hash(&static_render));
        assert_eq!(baseline, static_render);
    }
}

#[cfg(test)]
#[test]
fn moving_caps_reuse_the_scratch_without_retaining_old_pixels() {
    let surface = macdock_native::LayeredSurface::create(0, 640, 200).unwrap();
    let canvas = Canvas::from_hdc(surface.dc()).unwrap();
    let mut column = None;
    let mut frame = Vec::new();
    let mut render = |left, right, scratch: &mut Option<BitmapImage>| {
        canvas.clear(0, 640, 200);
        draw_background_layered(
            &canvas,
            Some(&surface),
            &mut column,
            scratch,
            &mut frame,
            &mut None,
            left,
            60.0,
            right,
            180.0,
            false,
            2.0,
            96.0,
            640,
            200,
        );
        macdock_native::capture::bitmap_to_argb(surface.dib_handle())
            .unwrap()
            .2
    };
    let mut scratch = None;
    let initial = render(52.50, 613.00, &mut scratch);
    let reused = render(13.25, 580.75, &mut scratch);
    let fresh = render(13.25, 580.75, &mut None);
    assert_ne!(initial, reused);
    assert_eq!(reused, fresh);
}

#[cfg(test)]
#[test]
fn launcher_shortcut_ids_match_persisted_csharp_options() {
    assert_eq!(launcher_hotkey(0), None);
    assert_eq!(launcher_hotkey(1), Some((0x4006, 0x7B)));
    assert_eq!(launcher_hotkey(2), Some((0x4006, 0x7A)));
    assert_eq!(launcher_hotkey(3), Some((0x4003, 0x20)));
}

#[cfg(test)]
#[test]
fn refresh_rate_matches_csharp_battery_and_ac_selection() {
    assert_eq!(preferred_refresh_rate(&[144, 48, 60], true), Some(60));
    assert_eq!(preferred_refresh_rate(&[144, 48, 30], true), Some(48));
    assert_eq!(preferred_refresh_rate(&[40, 30], true), Some(30));
    assert_eq!(preferred_refresh_rate(&[60, 144, 48], false), Some(144));
    assert_eq!(preferred_refresh_rate(&[], true), None);
}

#[cfg(test)]
#[test]
fn automatic_theme_schedule_handles_midnight_and_boundaries() {
    assert!(scheduled_light((7, 30), (7, 30), (20, 15)));
    assert!(!scheduled_light((20, 15), (7, 30), (20, 15)));
    assert!(scheduled_light((1, 0), (20, 15), (7, 30)));
    assert!(!scheduled_light((7, 30), (20, 15), (7, 30)));
    assert!(!scheduled_light((7, 30), (7, 30), (7, 30)));
}

#[cfg(test)]
#[test]
fn dock_app_owns_a_foreground_dialog_via_its_root_owner() {
    let root = |hwnd| if hwnd == 11 || hwnd == 12 { 10 } else { hwnd };
    assert!(owns_window(&[10], 12, root));
    assert!(owns_window(&[11], 12, root));
    assert!(!owns_window(&[10], 20, root));
    assert!(!owns_window(&[10], 0, root));
}

fn st_is_settled(state: &Rc<RefCell<DockState>>) -> bool {
    let st = state.borrow();
    !st.motion_active && !st.dragging && !st.items.iter().any(|item| item.launch_at_ms > 0)
}

fn bounce_duration_ms(item: &DockEntry) -> i64 {
    if item.kind == ItemKind::Downloads {
        900
    } else {
        1600
    }
}

fn run_preview_capture(_dock: &LayeredWindow, dir: &Path, x: i32, y: i32) -> bool {
    use macdock_native::window::LayeredWindow;
    let Some(progman) = macdock_native::find_window(Some("Progman"), None) else {
        return false;
    };
    let Some(mut preview) = LayeredWindow::create(
        "MacDockPreviewTest",
        "",
        x,
        y - 220,
        320,
        200,
        Box::new(|_, _, _, _| None),
    ) else {
        return false;
    };
    preview.show_no_activate();
    let created = dwm::Thumbnail::register(preview.hwnd(), progman);
    let Some(thumb) = created else {
        preview.destroy();
        return false;
    };
    let (sw, sh) = thumb.source_size().unwrap_or((320, 200));
    let scale = (320.0f32 / sw.max(1) as f32).min(200.0f32 / sh.max(1) as f32);
    let dw = (sw as f32 * scale) as i32;
    let dh = (sh as f32 * scale) as i32;
    let dx = (320 - dw) / 2;
    let dy = (200 - dh) / 2;
    thumb.update(&dwm::ThumbnailProps {
        dest: Rect {
            left: dx,
            top: dy,
            right: dx + dw,
            bottom: dy + dh,
        },
        source: Rect {
            left: 0,
            top: 0,
            right: sw,
            bottom: sh,
        },
        opacity: 255,
        visible: true,
        source_client_area_only: false,
    });
    pump_for(350, &mut || {});
    let ok = crate::save_capture(preview.hwnd(), &dir.join("dock-vista-progman.bmp"));
    drop(thumb);
    preview.destroy();
    ok
}

fn norm_path(p: &str) -> String {
    // NormPath: GetFullPath + TrimEnd('\\') + minúsculas (aprox. Léxica).
    let replaced = p.replace('/', "\\");
    let mut out = replaced.trim_end_matches('\\').to_lowercase();
    if out.len() == 2 && out.ends_with(':') {
        out.push('\\');
    }
    out
}

fn name_from_aumid(aumid: &str) -> String {
    let mut s = aumid;
    if let Some(i) = s.find('!') {
        if i > 0 {
            s = &s[..i];
        }
    }
    if let Some(i) = s.find('_') {
        if i > 0 {
            s = &s[..i];
        }
    }
    if let Some(i) = s.rfind('.') {
        if i + 1 < s.len() {
            s = &s[i + 1..];
        }
    }
    s.to_string()
}

struct RunningWindow {
    hwnd: Hwnd,
    path: String,
    aumid: String,
    explorer: bool,
    packaged: bool,
}

fn running_process_eligible(pid: u32, own_pid: u32, class: &str) -> bool {
    pid != 0 && (pid != own_pid || finder_window_class(class))
}

impl RunningWindow {
    fn matches(&self, item: &DockEntry) -> bool {
        if self.explorer || entry_is_explorer(item) {
            return self.explorer && entry_is_explorer(item);
        }
        let same_id = !self.aumid.is_empty() && self.aumid.eq_ignore_ascii_case(&item.aumid);
        let same_path = !self.packaged && norm_path(&self.path) == norm_path(&item.target);
        same_id || same_path
    }
}

fn running_windows() -> Vec<RunningWindow> {
    let mut wins = Vec::new();
    let mut paths = std::collections::HashMap::new();
    let my_pid = std::process::id();
    win32::enum_windows(|h| {
        let pid = win32::window_process_id(h);
        let own_class = (pid == my_pid).then(|| win32::class_name(h));
        if !running_process_eligible(pid, my_pid, own_class.as_deref().unwrap_or_default()) {
            return true;
        }
        let own_finder = pid == my_pid;
        if !dock_window_eligible(h, own_finder) {
            return true;
        }
        if own_finder {
            wins.push(RunningWindow {
                hwnd: h,
                path: String::new(),
                aumid: String::new(),
                explorer: true,
                packaged: false,
            });
            return true;
        }
        let Some(path) = paths.entry(pid).or_insert_with(|| win32::process_path(pid)) else {
            return true;
        };
        let exe = exe_file_name(path);
        let explorer = exe.eq_ignore_ascii_case("explorer.exe");
        if explorer && !explorer_window_class(&win32::class_name(h)) {
            return true;
        }
        let aumid = macdock_native::shell_com::window_aumid(h).unwrap_or_default();
        let frame = exe.eq_ignore_ascii_case("ApplicationFrameHost.exe");
        if frame && aumid.is_empty() {
            return true;
        }
        wins.push(RunningWindow {
            hwnd: h,
            path: path.clone(),
            packaged: frame || aumid.contains('!'),
            aumid,
            explorer,
        });
        true
    });
    wins
}

fn matching_pin(items: &[DockEntry], window: &RunningWindow) -> Option<usize> {
    let pins = || {
        items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.kind == ItemKind::App && item.lnk_path.is_some())
    };
    if !window.aumid.is_empty() && !window.explorer {
        if let Some((index, _)) = pins().find(|(_, item)| {
            !entry_is_explorer(item) && window.aumid.eq_ignore_ascii_case(&item.aumid)
        }) {
            return Some(index);
        }
    }
    if let Some((index, _)) = pins().find(|(_, item)| window.matches(item)) {
        return Some(index);
    }
    if window.explorer || window.packaged {
        return None;
    }
    let exe = exe_file_name(&window.path);
    let mut candidates = pins().filter(|(_, item)| {
        !entry_is_explorer(item)
            && (exe_file_name(&item.target).eq_ignore_ascii_case(&exe)
                || item
                    .args
                    .split_ascii_whitespace()
                    .zip(item.args.split_ascii_whitespace().skip(1))
                    .any(|(flag, name)| {
                        flag.eq_ignore_ascii_case("--processStart")
                            && name.trim_matches('"').eq_ignore_ascii_case(&exe)
                    }))
    });
    let (index, _) = candidates.next()?;
    candidates.next().is_none().then_some(index)
}

fn transient_entry(window: &RunningWindow) -> DockEntry {
    let (target, name) = if window.packaged {
        (
            format!("shell:AppsFolder\\{}", window.aumid),
            name_from_aumid(&window.aumid),
        )
    } else {
        let name = win32::file_description(&window.path).unwrap_or_else(|| {
            Path::new(&window.path)
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| exe_file_name(&window.path))
        });
        (window.path.clone(), name)
    };
    // La misma imagen del Shell que usa el juez; el HWND sirve de respaldo.
    let icon = macdock_native::shell_com::shell_icon(&target, 128, 4)
        .or_else(|| macdock_native::shell_com::window_icon_pixels(window.hwnd));
    DockEntry {
        name,
        target,
        args: String::new(),
        lnk_name: None,
        lnk_path: None,
        kind: ItemKind::App,
        icon,
        running: true,
        windows: Vec::new(),
        badge: 0,
        launch_at_ms: 0,
        aumid: window.aumid.clone(),
    }
}

fn refresh_running(items: &mut Vec<DockEntry>, show_open: bool) -> (bool, bool) {
    merge_running(items, running_windows(), show_open, transient_entry)
}

fn merge_running(
    items: &mut Vec<DockEntry>,
    windows: Vec<RunningWindow>,
    show_open: bool,
    make_transient: impl Fn(&RunningWindow) -> DockEntry,
) -> (bool, bool) {
    let mut transients: Vec<_> = items
        .extract_if(.., |item| {
            item.kind == ItemKind::App && item.lnk_path.is_none()
        })
        .collect();
    for item in &mut transients {
        item.windows.clear();
    }
    let mut pins = vec![Vec::new(); items.len()];
    let mut layout_changed = false;
    for window in windows {
        if let Some(index) = matching_pin(items, &window) {
            pins[index].push(window.hwnd);
            continue;
        }
        if !show_open || window.explorer {
            continue;
        }
        if let Some(item) = transients.iter_mut().find(|item| window.matches(item)) {
            item.windows.push(window.hwnd);
        } else {
            let mut item = make_transient(&window);
            item.windows.push(window.hwnd);
            transients.push(item);
            layout_changed = true;
        }
    }
    let count = transients.len();
    transients.retain(|item| !item.windows.is_empty());
    layout_changed |= count != transients.len();
    let mut dots_changed = false;
    for (item, windows) in items
        .iter_mut()
        .zip(pins)
        .filter(|(item, _)| item.kind == ItemKind::App)
    {
        dots_changed |= item.running == windows.is_empty();
        assign_running_windows(item, windows);
    }
    let separator = items
        .iter()
        .position(|item| item.kind == ItemKind::Separator)
        .unwrap_or(items.len());
    items.splice(separator..separator, transients);
    (layout_changed, dots_changed)
}

fn save_screen_rect(hwnd: Hwnd, dir: &Path, name: &str) -> bool {
    let Some(r) = win32::get_window_rect(hwnd) else {
        return false;
    };
    let pad = 12;
    let rect = Rect {
        left: r.left - pad,
        top: r.top - pad,
        right: r.right + pad,
        bottom: r.bottom + pad,
    };
    match capture::capture_rect(rect) {
        Some((w, h, pixels)) => {
            std::fs::write(dir.join(name), capture::encode_bmp_argb(w, h, &pixels)).is_ok()
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_apps_follow_windows_without_reordering_survivors() {
        let window = |hwnd, path: &str| RunningWindow {
            hwnd,
            path: path.into(),
            aumid: String::new(),
            explorer: false,
            packaged: false,
        };
        let pinned = r"C:\Apps\Fija.exe";
        let first = r"C:\Apps\Primera.exe";
        let second = r"C:\Apps\Segunda.exe";
        let mut separator = app_entry("", None, "");
        separator.kind = ItemKind::Separator;
        let mut items = vec![app_entry(pinned, Some("Fija.lnk"), "Fija"), separator];
        let mock_icon = |w: &RunningWindow| {
            let mut item = app_entry(&w.path, None, &w.path);
            item.aumid.clone_from(&w.aumid);
            item.running = true;
            item
        };
        assert_eq!(
            merge_running(
                &mut items,
                vec![window(1, pinned), window(2, first)],
                true,
                mock_icon
            ),
            (true, true)
        );
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].windows, [1]);
        assert!(items[0].running);
        assert_eq!(items[1].target, first);

        assert_eq!(
            merge_running(
                &mut items,
                vec![
                    window(3, second),
                    window(4, first),
                    window(2, first),
                    window(1, pinned)
                ],
                true,
                mock_icon
            ),
            (true, false)
        );
        assert_eq!(items[1].windows, [4, 2]);
        assert_eq!(items[2].target, second);
        assert!(items[3].kind == ItemKind::Separator);
        assert_eq!(
            merge_running(
                &mut items,
                vec![window(3, second), window(4, first), window(1, pinned)],
                true,
                mock_icon
            ),
            (false, false)
        );
        assert_eq!(items[1].windows, [4]);
        assert_eq!(
            merge_running(&mut items, vec![window(3, second)], true, mock_icon),
            (true, true)
        );
        assert!(!items[0].running);
        assert_eq!(items[1].target, second);

        assert_eq!(
            merge_running(
                &mut items,
                vec![window(3, second), window(5, pinned)],
                false,
                mock_icon
            ),
            (true, true)
        );
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].windows, [5]);
        assert_eq!(
            merge_running(
                &mut items,
                vec![window(3, second), window(5, pinned)],
                true,
                mock_icon
            ),
            (true, false)
        );
        assert_eq!(items[1].windows, [3]);
    }

    #[test]
    fn running_apps_exclude_own_panels_and_keep_packaged_identities_separate() {
        for class in [
            "MacDockDock",
            "MacDockSettings",
            "MacDockLauncher",
            "MacDockCentro",
            "MacDockIsla",
        ] {
            assert!(!running_process_eligible(42, 42, class));
        }
        assert!(running_process_eligible(43, 42, ""));
        assert!(!running_process_eligible(0, 42, ""));
        let mut explorer = app_entry(r"C:\Windows\explorer.exe", Some("Explorer.lnk"), "Explorer");
        explorer.aumid = "Microsoft.Windows.Explorer".into();
        assert!(running_process_eligible(42, 42, "MacDockFinder_1"));
        let finder = RunningWindow {
            hwnd: 1,
            path: String::new(),
            aumid: String::new(),
            explorer: true,
            packaged: false,
        };
        assert_eq!(matching_pin(&[explorer], &finder), Some(0));

        let path = r"C:\Windows\ApplicationFrameHost.exe";
        let mut item = app_entry(path, Some("UWP.lnk"), "Uno");
        item.aumid = "Paquete!Uno".into();
        let one = RunningWindow {
            hwnd: 2,
            path: path.into(),
            aumid: "PAQUETE!UNO".into(),
            explorer: false,
            packaged: true,
        };
        let two = RunningWindow {
            hwnd: 3,
            aumid: "Paquete!Dos".into(),
            ..one
        };
        assert_eq!(matching_pin(std::slice::from_ref(&item), &two), None);
        assert!(!two.matches(&item));
        let same = RunningWindow {
            aumid: "paquete!uno".into(),
            ..two
        };
        assert_eq!(matching_pin(&[item], &same), Some(0));
    }

    #[test]
    fn running_apps_default_on_and_persist_opt_out() {
        assert!(Config::default().mostrar_aplicaciones_abiertas);
        assert!(Config::parse("VistaPrevia=0\n").mostrar_aplicaciones_abiertas);
        let disabled = Config::parse("MostrarAplicacionesAbiertas=0\n");
        assert!(!Config::parse(&disabled.to_ini_text()).mostrar_aplicaciones_abiertas);
    }

    fn bmp() -> BitmapImage {
        BitmapImage::new_argb_allocated(4, 4).expect("bitmap de prueba")
    }

    #[test]
    fn win_tap_opens_only_when_enabled_and_unblocked() {
        let tap = |dnd, full, locked| {
            let mut gate = WinTapGate::new(true);
            gate.input(0x5B, true, 100, false, full, dnd, locked, false);
            gate.input(0x5B, false, 300, false, full, dnd, locked, false)
        };
        assert_eq!(tap(false, false, false), macdock_core::WinTapResult::Tap);
        assert_eq!(tap(true, false, false), macdock_core::WinTapResult::None);
        assert_eq!(tap(false, true, false), macdock_core::WinTapResult::None);
        assert_eq!(tap(false, false, true), macdock_core::WinTapResult::None);
        let mut disabled = WinTapGate::new(false);
        assert_eq!(
            disabled.input(0x5B, true, 100, false, false, false, false, false),
            macdock_core::WinTapResult::None
        );
    }

    #[test]
    fn win_combinations_are_not_intercepted() {
        for key in [0x45, 0x44, 0x4C, 0x25, 0x26, 0x27, 0x28] {
            let mut gate = WinTapGate::new(true);
            assert_eq!(
                gate.input(0x5B, true, 100, false, false, false, false, false),
                macdock_core::WinTapResult::None
            );
            assert_eq!(
                gate.input(key, true, 120, false, false, false, false, false),
                macdock_core::WinTapResult::Shortcut
            );
            assert_eq!(
                gate.input(0x5B, false, 140, false, false, false, false, false),
                macdock_core::WinTapResult::None
            );
        }
    }

    #[test]
    fn win_tap_conserva_atajos_y_no_duplica_toques() {
        use macdock_core::WinTapResult::Tap;
        let left = (0x5b, true, 100);
        let up = (0x5b, false, 200);
        let right = (0x5c, true, 100);
        let right_up = (0x5c, false, 200);
        let scenarios = [
            ("izquierda", vec![left, up], 1),
            ("derecha", vec![right, right_up], 1),
            ("larga", vec![left, (up.0, false, 601)], 0),
            ("repetición", vec![left, left, up, up], 1),
            ("dos toques", vec![left, up, left, up], 2),
            ("tres toques", vec![left, up, left, up, left, up], 3),
            ("dos teclas Win", vec![left, right, up, right_up], 0),
            ("Win+D", vec![left, (0x44, true, 150), up], 0),
            ("Win+E", vec![left, (0x45, true, 150), up], 0),
            ("Win+flecha", vec![left, (0x25, true, 150), up], 0),
            ("Win+S", vec![left, (0x53, true, 150), up], 0),
            ("Win+R", vec![left, (0x52, true, 150), up], 0),
        ];
        for (name, events, expected) in scenarios {
            let mut gate = WinTapGate::new(true);
            let mut taps = 0;
            for (key, down, time) in events {
                taps += usize::from(
                    gate.input(key, down, time, false, false, false, false, false) == Tap,
                );
            }
            assert_eq!(taps, expected, "{name}");
        }
        for blocked in 0..6 {
            let mut gate = WinTapGate::new(blocked != 0);
            gate.input(
                left.0,
                true,
                100,
                blocked == 1,
                false,
                false,
                false,
                blocked == 2,
            );
            let result = gate.input(
                up.0,
                false,
                200,
                false,
                blocked == 3,
                blocked == 4,
                blocked == 5,
                false,
            );
            assert_ne!(result, Tap, "bloqueo {blocked}");
        }
    }

    #[test]
    fn keyboard_hook_options_require_an_explicit_setting() {
        let off = Config::default();
        let gate = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        assert!(!keyboard_hook_needed(&off));
        assert!(install_keyboard_hook(0, &off, gate).is_none());
        let on = Config {
            lanzador_tecla_win: true,
            ..off
        };
        assert!(keyboard_hook_needed(&on));
        assert_eq!(keyboard_hook_options(&on), 2);
    }

    #[test]
    fn peripheral_aliases_and_hidden_ids_apply_to_visible_surfaces() {
        let entry = |id: &str| PeripheralEntry {
            id: id.into(),
            name: id.into(),
            device_type: "Ratón".into(),
            glyph: macdock_battery::glyph_for("Ratón", id),
            percent: Some(50),
            charging: None,
            last_seen_ms: 0,
            connected: true,
        };
        let entries = [entry("uno"), entry("dos")];
        let mut cfg = Config::default();
        cfg.set_battery_name("UNO", "Ratón");
        cfg.set_battery_name("dos", "");
        let visible = visible_peripherals(&entries, &cfg);
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].name, "Ratón");
        assert_eq!(entries[0].name, "uno");
        cfg.battery_hub = false;
        assert!(visible_peripherals(&entries, &cfg).is_empty());
    }

    #[test]
    fn taskbar_pin_observer_reports_only_new_lnk_files() {
        let dir = std::env::temp_dir().join(format!("macdock-taskbar-pins-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.lnk"), b"x").unwrap();
        std::fs::write(dir.join("b.txt"), b"x").unwrap();
        let mut seen = std::collections::HashSet::new();
        assert_eq!(new_taskbar_pins(&dir, &mut seen).len(), 1);
        assert!(new_taskbar_pins(&dir, &mut seen).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn download_observer_ignores_temporary_and_hidden_files() {
        for name in [
            "~temp",
            ".oculto",
            "x.crdownload",
            "x.part",
            "x.tmp",
            "x.partial",
            "desktop.ini",
        ] {
            assert!(!download_name(name), "{name}");
        }
        assert!(download_name("informe.pdf"));
    }

    #[test]
    fn dock_drop_pins_only_application_files() {
        for ext in ["lnk", "EXE", "url", "appref-ms"] {
            assert!(pin_extension(Path::new(&format!("Ejemplo.{ext}"))).is_some());
        }
        assert!(pin_extension(Path::new("Ejemplo.jpg")).is_none());
        assert!(pin_extension(Path::new("Ejemplo.lnk.txt")).is_none());
    }

    #[test]
    fn dock_drag_reorders_only_pinned_entries() {
        let entry = |pin: Option<&str>| DockEntry {
            name: String::new(),
            target: String::new(),
            args: String::new(),
            lnk_name: pin.map(str::to_owned),
            lnk_path: None,
            kind: ItemKind::App,
            icon: None,
            running: false,
            windows: Vec::new(),
            badge: 0,
            launch_at_ms: 0,
            aumid: String::new(),
        };
        let mut items = vec![entry(Some("A.lnk")), entry(Some("B.lnk")), entry(None)];
        assert!(!move_pin(&mut items, 0, 2));
        assert!(!move_pin(&mut items, 2, 1));
        assert!(move_pin(&mut items, 0, 1));
        assert_eq!(items[0].lnk_name.as_deref(), Some("B.lnk"));
        assert_eq!(items[1].lnk_name.as_deref(), Some("A.lnk"));
    }

    #[test]
    fn explorer_detection_matches_target_aumid_and_name() {
        let entry = |target: &str, aumid: &str, name: &str| DockEntry {
            name: name.into(),
            target: target.into(),
            args: String::new(),
            lnk_name: None,
            lnk_path: None,
            kind: ItemKind::App,
            icon: None,
            running: false,
            windows: Vec::new(),
            badge: 0,
            launch_at_ms: 0,
            aumid: aumid.into(),
        };
        assert!(entry_is_explorer(&entry(
            r"C:\WINDOWS\explorer.exe",
            "",
            "Explorador de archivos"
        )));
        assert!(entry_is_explorer(&entry(
            "",
            "Microsoft.Windows.Explorer",
            "Archivos"
        )));
        assert!(entry_is_explorer(&entry("", "", "Explorador")));
        assert!(!entry_is_explorer(&entry(
            r"C:\Windows\System32\notepad.exe",
            "",
            "Notas"
        )));
        assert!(!entry_is_explorer(&entry("", "", "Editor")));
        // App de la Store: explorer.exe solo es el lanzador de shell:AppsFolder.
        let mut bundled = entry(
            r"C:\Windows\explorer.exe",
            "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App",
            "Calculadora",
        );
        bundled.args = r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App".into();
        assert!(!entry_is_explorer(&bundled));
    }

    struct SpyBackend {
        iconic: Vec<isize>,
        commands: Vec<(String, String)>,
        shown: Vec<(isize, i32)>,
        focused: Vec<isize>,
    }

    impl AppActionBackend for SpyBackend {
        fn open_shell(&mut self, file: &str, args: &str) -> bool {
            self.commands.push((file.to_string(), args.to_string()));
            true
        }
        fn is_iconic(&self, hwnd: isize) -> bool {
            self.iconic.contains(&hwnd)
        }
        fn show_window(&mut self, hwnd: isize, cmd: i32) {
            self.shown.push((hwnd, cmd));
        }
        fn focus_window(&mut self, hwnd: isize) -> bool {
            self.focused.push(hwnd);
            true
        }
    }

    fn app_entry(target: &str, lnk: Option<&str>, name: &str) -> DockEntry {
        DockEntry {
            name: name.into(),
            target: target.into(),
            args: String::new(),
            lnk_name: lnk.map(|p| {
                Path::new(p)
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            }),
            lnk_path: lnk.map(str::to_owned),
            kind: ItemKind::App,
            icon: None,
            running: false,
            windows: Vec::new(),
            badge: 0,
            launch_at_ms: 0,
            aumid: String::new(),
        }
    }

    #[test]
    fn explorer_indicator_tracks_only_file_windows_and_loses_stale_handles() {
        let mut item = app_entry(r"C:\Windows\explorer.exe", None, "Explorador");
        let visible = || DockWindowFacts {
            visible: true,
            titled: true,
            sized: true,
            ..DockWindowFacts::default()
        };
        let mut fake = vec![
            (1, "Shell_TrayWnd", visible()),
            (2, "Progman", visible()),
            (3, "WorkerW", visible()),
            (4, "Shell_SecondaryTrayWnd", visible()),
            (5, "NotifyIconOverflowWindow", visible()),
            (
                6,
                "CabinetWClass",
                DockWindowFacts {
                    cloaked: true,
                    ..visible()
                },
            ),
            (
                7,
                "CabinetWClass",
                DockWindowFacts {
                    visible: false,
                    ..visible()
                },
            ),
            (
                8,
                "CabinetWClass",
                DockWindowFacts {
                    tool: true,
                    ..visible()
                },
            ),
            (
                9,
                "CabinetWClass",
                DockWindowFacts {
                    owned: true,
                    ..visible()
                },
            ),
            (
                10,
                "CabinetWClass",
                DockWindowFacts {
                    sized: false,
                    ..visible()
                },
            ),
        ];
        let handles = |windows: &[(isize, &str, DockWindowFacts)]| {
            windows
                .iter()
                .filter(|(_, class, facts)| explorer_window_class(class) && facts.accepts())
                .map(|(hwnd, _, _)| *hwnd)
                .collect()
        };
        assert!(!assign_running_windows(&mut item, handles(&fake)));
        assert!(!item.running);
        for (id, class) in [(11, "CabinetWClass"), (12, "ExploreWClass")] {
            fake.push((id, class, visible()));
            assert!(assign_running_windows(&mut item, handles(&fake)));
            assert!(item.running);
            assert_eq!(item.windows.len(), (id - 10) as usize);
        }
        fake.truncate(10);
        assert!(assign_running_windows(&mut item, handles(&fake)));
        assert!(!item.running);
        assert!(finder_window_class("MacDockFinder_1"));
        assert!(!finder_window_class("MacDockFinderTest_1"));
        assert!(!explorer_window_class("MacDockFinder_1"));
    }

    #[test]
    fn explorer_click_uses_lnk_when_native_and_finder_when_enabled() {
        let explorer = app_entry(
            r"C:\Windows\explorer.exe",
            Some(r"C:\Datos\Apps\File Explorer.lnk"),
            "Explorador de archivos",
        );
        let finder = plan_app_action(&explorer, &[], true, false);
        assert_eq!(finder, AppAction::OpenFinder);
        let mut spy = SpyBackend {
            iconic: Vec::new(),
            commands: Vec::new(),
            shown: Vec::new(),
            focused: Vec::new(),
        };
        execute_app_action(&finder, &mut spy);
        assert!(spy.commands.is_empty());

        let native = plan_app_action(&explorer, &[], false, false);
        assert_eq!(
            native,
            AppAction::LaunchLnk(r"C:\Datos\Apps\File Explorer.lnk".into())
        );
        execute_app_action(&native, &mut spy);
        assert_eq!(
            spy.commands,
            vec![(
                r"C:\Datos\Apps\File Explorer.lnk".to_string(),
                String::new()
            )]
        );

        // Un acceso directo a carpeta no es el Explorador: se abre su .lnk.
        let folder = app_entry(
            r"C:\Users\reyes\Documentos",
            Some(r"C:\Datos\Apps\Documentos.lnk"),
            "Documentos",
        );
        for use_finder in [true, false] {
            let action = plan_app_action(&folder, &[], use_finder, false);
            assert_eq!(
                action,
                AppAction::LaunchLnk(r"C:\Datos\Apps\Documentos.lnk".into())
            );
        }
    }

    #[test]
    fn explorer_with_open_window_focuses_it_without_duplicating() {
        let explorer = app_entry(
            r"C:\Windows\explorer.exe",
            Some(r"C:\Datos\Apps\File Explorer.lnk"),
            "Explorador de archivos",
        );
        for use_finder in [true, false] {
            let action = plan_app_action(&explorer, &[50], use_finder, false);
            assert_eq!(action, AppAction::Focus(vec![50]));
            let mut spy = SpyBackend {
                iconic: Vec::new(),
                commands: Vec::new(),
                shown: Vec::new(),
                focused: Vec::new(),
            };
            execute_app_action(&action, &mut spy);
            assert_eq!(spy.commands, Vec::<(String, String)>::new());
            assert_eq!(spy.focused, vec![50]);

            // Icono minimizado: primero se restaura (SW_RESTORE) y luego se enfoca.
            let action = plan_app_action(&explorer, &[40, 50], use_finder, false);
            let mut spy = SpyBackend {
                iconic: vec![40],
                commands: Vec::new(),
                shown: Vec::new(),
                focused: Vec::new(),
            };
            execute_app_action(&action, &mut spy);
            assert_eq!(spy.focused, vec![50]);
            assert!(spy.commands.is_empty());
        }
    }

    #[test]
    fn explorer_front_window_minimizes_and_iconic_target_restores() {
        let explorer = app_entry(
            r"C:\Windows\explorer.exe",
            Some(r"C:\Datos\Apps\File Explorer.lnk"),
            "Explorador de archivos",
        );
        let action = plan_app_action(&explorer, &[50, 51], true, true);
        assert_eq!(action, AppAction::Minimize(vec![50, 51]));
        let mut spy = SpyBackend {
            iconic: vec![50],
            commands: Vec::new(),
            shown: Vec::new(),
            focused: Vec::new(),
        };
        execute_app_action(&action, &mut spy);
        assert_eq!(spy.shown, vec![(51, 6)]);
        assert!(spy.commands.is_empty());
        assert!(spy.focused.is_empty());

        let action = plan_app_action(&explorer, &[50, 51], false, false);
        let mut spy = SpyBackend {
            iconic: vec![50, 51],
            commands: Vec::new(),
            shown: Vec::new(),
            focused: Vec::new(),
        };
        execute_app_action(&action, &mut spy);
        assert_eq!(spy.shown, vec![(50, 9)]);
        assert_eq!(spy.focused, vec![50]);
    }

    #[test]
    fn bundled_store_app_launches_its_lnk_instead_of_finder_or_explorer() {
        let mut calc = app_entry(
            r"C:\Windows\explorer.exe",
            Some(r"C:\Datos\Apps\Calculadora.lnk"),
            "Calculadora",
        );
        calc.args = r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App".into();
        calc.aumid = "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App".into();
        assert!(!entry_is_explorer(&calc));
        for use_finder in [true, false] {
            let action = plan_app_action(&calc, &[], use_finder, false);
            assert_eq!(
                action,
                AppAction::LaunchLnk(r"C:\Datos\Apps\Calculadora.lnk".into())
            );
        }
    }

    #[test]
    fn menu_open_always_launches_lnk_even_with_finder_and_open_windows() {
        let explorer = app_entry(
            r"C:\Windows\explorer.exe",
            Some(r"C:\Datos\Apps\File Explorer.lnk"),
            "Explorador de archivos",
        );
        for use_finder in [true, false] {
            let _ = plan_app_action(&explorer, &[50], use_finder, true);
            let action = plan_launch_action(&explorer);
            assert_eq!(
                action,
                AppAction::LaunchLnk(r"C:\Datos\Apps\File Explorer.lnk".into())
            );
            let mut spy = SpyBackend {
                iconic: Vec::new(),
                commands: Vec::new(),
                shown: Vec::new(),
                focused: Vec::new(),
            };
            execute_app_action(&action, &mut spy);
            assert_eq!(
                spy.commands,
                vec![(
                    r"C:\Datos\Apps\File Explorer.lnk".to_string(),
                    String::new()
                )]
            );
            assert!(spy.focused.is_empty());
        }
        // Sin .lnk (transitoria) cae al destino con sus argumentos.
        let mut app = app_entry(r"C:\Program Files\Visor\visor.exe", None, "Visor");
        app.args = "--nuevo".into();
        assert_eq!(
            plan_launch_action(&app),
            AppAction::LaunchExe {
                file: r"C:\Program Files\Visor\visor.exe".into(),
                args: "--nuevo".into()
            }
        );
    }

    #[test]
    fn load_items_stores_lnk_path_and_detects_bundled_app() {
        let dir = std::env::temp_dir().join(format!("macdock-load-items-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let apps = dir.join("Apps");
        std::fs::create_dir_all(&apps).unwrap();
        let explorer_lnk = apps.join("File Explorer.lnk");
        assert!(macdock_native::shell_com::create_lnk(
            &explorer_lnk,
            Path::new(r"C:\Windows\explorer.exe"),
            None
        ));
        let calc_lnk = apps.join("Calculadora.lnk");
        let aumid = "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App";
        assert!(macdock_native::shell_com::create_lnk(
            &calc_lnk,
            Path::new(r"C:\Windows\explorer.exe"),
            Some(&format!("shell:AppsFolder\\{aumid}"))
        ));
        std::fs::write(
            dir.join("order.txt"),
            "File Explorer.lnk\r\nCalculadora.lnk\r\n",
        )
        .unwrap();
        let cfg = Config {
            inicio_en_dock: false,
            lanzador_en_dock: false,
            barra_minima: false,
            ..Config::default()
        };
        let utils = crate::dock_utilities::RealUtilities;
        let items = load_items(&cfg, &dir.to_string_lossy(), 1.0, &[], &utils);
        let explorer = items
            .iter()
            .find(|it| it.lnk_name.as_deref() == Some("File Explorer.lnk"))
            .expect("explorer item");
        assert_eq!(
            explorer.lnk_path.as_deref(),
            Some(explorer_lnk.to_string_lossy().as_ref())
        );
        assert!(entry_is_explorer(explorer));
        let calc = items
            .iter()
            .find(|it| it.lnk_name.as_deref() == Some("Calculadora.lnk"))
            .expect("calc item");
        assert!(!entry_is_explorer(calc));
        assert_eq!(calc.aumid, aumid);
        assert_eq!(
            plan_app_action(explorer, &[], false, false),
            AppAction::LaunchLnk(explorer_lnk.to_string_lossy().into_owned())
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn utility_items_only_show_without_menubar_and_hide_single_layout() {
        let dir =
            std::env::temp_dir().join(format!("macdock-utility-items-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let utils = crate::dock_utilities::FakeUtilities::new(
            vec![
                crate::dock_utilities::LayoutInfo {
                    hkl: 0x0409_0409,
                    abbrev: "EN".into(),
                    name: "Inglés (Estados Unidos)".into(),
                },
                crate::dock_utilities::LayoutInfo {
                    hkl: 0x0C0A_0C0A,
                    abbrev: "ES".into(),
                    name: "Español (España)".into(),
                },
            ],
            1,
            0x0409_0409,
        );
        let base = Config {
            inicio_en_dock: false,
            lanzador_en_dock: false,
            barra_minima: false,
            ..Config::default()
        };
        let items = load_items(&base, &dir.to_string_lossy(), 1.0, &[], &utils);
        assert!(items
            .iter()
            .all(|it| !matches!(it.kind, ItemKind::HiddenIcons | ItemKind::KeyboardLanguage)));
        let off = Config {
            menu_bar: false,
            ..base.clone()
        };
        let items = load_items(&off, &dir.to_string_lossy(), 1.0, &[], &utils);
        let first_util = items
            .iter()
            .position(|it| it.kind == ItemKind::HiddenIcons)
            .expect("^");
        assert_eq!(items[first_util - 1].kind, ItemKind::Separator);
        let idx_lang = items
            .iter()
            .position(|it| it.kind == ItemKind::KeyboardLanguage)
            .expect("idioma");
        assert_eq!(idx_lang, first_util + 1);
        assert_eq!(items[idx_lang].target, "EN");
        assert_eq!(
            items[idx_lang].name,
            "Idioma del teclado: Inglés (Estados Unidos)"
        );
        assert_eq!(items[idx_lang + 1].kind, ItemKind::Clock);
        let toggles_off = Config {
            menu_bar: false,
            mostrar_iconos_ocultos: false,
            idioma_teclado: false,
            ..base.clone()
        };
        let items = load_items(&toggles_off, &dir.to_string_lossy(), 1.0, &[], &utils);
        assert!(items
            .iter()
            .all(|it| !matches!(it.kind, ItemKind::HiddenIcons | ItemKind::KeyboardLanguage)));
        let single = crate::dock_utilities::FakeUtilities::new(
            vec![crate::dock_utilities::LayoutInfo {
                hkl: 0x0409_0409,
                abbrev: "EN".into(),
                name: "Inglés (Estados Unidos)".into(),
            }],
            1,
            0x0409_0409,
        );
        let items = load_items(&off, &dir.to_string_lossy(), 1.0, &[], &single);
        assert!(items.iter().any(|it| it.kind == ItemKind::HiddenIcons));
        assert!(!items.iter().any(|it| it.kind == ItemKind::KeyboardLanguage));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn drop_on_explorer_opens_finder_and_drop_on_app_passes_paths() {
        let placed: Vec<macdock_dock::layout::PlacedItem> = [0.0f32, 100.0f32]
            .into_iter()
            .map(|x| macdock_dock::layout::PlacedItem {
                cx: x + 50.0,
                x,
                w: 100.0,
                scale: 1.0,
            })
            .collect();
        let explorer = app_entry(
            r"C:\Windows\explorer.exe",
            Some(r"C:\Datos\Apps\File Explorer.lnk"),
            "Explorador de archivos",
        );
        let mut app = app_entry(r"C:\Program Files\Visor\visor.exe", None, "Visor");
        app.args = "--nuevo".into();
        let items = [explorer, app];
        let folder = r"C:\Users\reyes\Documentos\Informe".to_string();
        assert_eq!(
            plan_drop_over(&items, &placed, 50.0, vec![folder.clone()], false),
            Some(DockDrop::Finder(folder.clone()))
        );
        assert_eq!(
            plan_drop_over(&items, &placed, 150.0, vec![folder.clone()], false),
            Some(DockDrop::Launch(
                vec![folder],
                r"C:\Program Files\Visor\visor.exe".into(),
                "--nuevo".into()
            ))
        );
    }

    #[test]
    fn icon_cache_evicts_oldest_over_cap() {
        let _token = macdock_native::gdiplus::Token::start().expect("gdi+");
        let mut cache = IconCache::new();
        for i in 0..6 {
            cache.insert(format!("k{i}"), bmp(), 200 * 1024);
        }
        assert!(cache.bytes() <= ICON_CACHE_CAP_BYTES);
        assert!(cache.len() < 6);
        assert!(cache.contains("k5"));
        assert!(!cache.contains("k0"));
    }

    #[test]
    fn icon_cache_evict_down_to_and_clear() {
        let _token = macdock_native::gdiplus::Token::start().expect("gdi+");
        let mut cache = IconCache::new();
        for k in ["a", "b", "c"] {
            cache.insert(k.to_string(), bmp(), 100);
        }
        // Tocar "a" la vuelve la mas reciente; al reducir a 200 sale "b".
        let _ = cache.get("a");
        cache.evict_down_to(200);
        assert_eq!(cache.bytes(), 200);
        assert!(cache.contains("a"));
        assert!(!cache.contains("b"));
        assert!(cache.contains("c"));
        cache.clear();
        assert_eq!(cache.len(), 0);
        assert_eq!(cache.bytes(), 0);
    }

    #[test]
    fn icon_cache_replace_same_key_keeps_accounting() {
        let _token = macdock_native::gdiplus::Token::start().expect("gdi+");
        let mut cache = IconCache::new();
        cache.insert("k".to_string(), bmp(), 100);
        cache.insert("k".to_string(), bmp(), 40);
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.bytes(), 40);
    }

    #[test]
    fn cached_icons_match_a_fresh_scale_at_fractional_positions() {
        let pixels = [0, 0x8040_2000, 0xff80_6090, 0x8040_2000];
        let mut cache = IconCache::new();
        cache.cap = ICON_CACHE_HOVER_CAP_BYTES;
        for step in [48, 60, 72, 96, 132, 180] {
            let key = step.to_string();
            let rect = RectF {
                x: 3.25,
                y: 4.75,
                width: step as f32 + 0.6,
                height: step as f32 + 0.6,
            };
            let render = |image: Option<&BitmapImage>| {
                let surface = macdock_native::LayeredSurface::create(0, 224, 224).unwrap();
                let canvas = Canvas::from_hdc(surface.dc()).unwrap();
                canvas.clear(0xff28_2828, 224, 224);
                if let Some(image) = image {
                    draw_scaled_icon(&canvas, image, rect);
                }
                drop(canvas);
                macdock_native::capture::bitmap_to_argb(surface.dib_handle())
                    .unwrap()
                    .2
            };
            cache.insert(
                key.clone(),
                scale_icon(2, 2, &pixels, step).unwrap(),
                step as usize * step as usize * 4,
            );
            let cold = render(Some(&scale_icon(2, 2, &pixels, step).unwrap()));
            let empty = render(None);
            assert!(cold.iter().zip(&empty).any(|(a, b)| a != b), "paso {step}");
            let warm = render(cache.get(&key));
            let different = cold.iter().zip(&warm).filter(|(a, b)| a != b).count();
            assert_eq!(different, 0, "píxeles distintos en paso {step}");
        }
    }

    #[test]
    fn stack_ctx_items_dir_and_file() {
        let file = stack_ctx_items(false);
        assert_eq!(
            file.iter()
                .map(|(it, _)| it.label.as_str())
                .collect::<Vec<_>>(),
            vec![
                "Abrir",
                "Vista rápida (Espacio)",
                "Mostrar en el Explorador",
                "Copiar ruta"
            ]
        );
        let dir = stack_ctx_items(true);
        assert_eq!(dir.len(), 5);
        assert_eq!(dir[2].0.label, "Abrir con el Explorador");
        assert_eq!(dir[2].1, StackCtxAction::ExplorerDir);
        assert_eq!(dir[0].1, StackCtxAction::Open);
        assert_eq!(dir[1].1, StackCtxAction::QuickLook);
        assert_eq!(dir[3].1, StackCtxAction::Reveal);
        assert_eq!(dir[4].1, StackCtxAction::CopyPath);
    }

    #[test]
    fn pnp_due_after_five_minutes() {
        let t0 = std::time::Instant::now();
        assert!(pnp_due(None, t0));
        assert!(!pnp_due(
            Some(t0),
            t0 + std::time::Duration::from_millis(299_999)
        ));
        assert!(pnp_due(
            Some(t0),
            t0 + std::time::Duration::from_millis(300_000)
        ));
    }

    #[test]
    fn battery_wanted_gates_periodic_refresh() {
        let base = || Config {
            battery_hub: true,
            perifericos_dock: false,
            perifericos_isla: false,
            perifericos_centro: false,
            isla_bateria: false,
            ..Default::default()
        };
        assert!(!battery_wanted(&base()));
        assert!(battery_wanted(&Config {
            perifericos_centro: true,
            ..base()
        }));
        assert!(!battery_wanted(&Config {
            battery_hub: false,
            perifericos_centro: true,
            isla_bateria: true,
            ..base()
        }));
    }

    #[test]
    fn reconnect_due_after_debounce() {
        let t0 = std::time::Instant::now();
        assert!(!reconnect_due(None, t0));
        assert!(!reconnect_due(
            Some(t0),
            t0 + std::time::Duration::from_millis(1499)
        ));
        assert!(reconnect_due(
            Some(t0),
            t0 + std::time::Duration::from_millis(1500)
        ));
    }

    #[test]
    fn peripheral_signature_detects_changes() {
        let mk = |pct: i32| PeripheralEntry {
            id: "a".into(),
            name: "Ratón".into(),
            device_type: "Ratón".into(),
            glyph: macdock_battery::glyph_for("Ratón", "Ratón"),
            percent: Some(pct),
            charging: None,
            last_seen_ms: 0,
            connected: true,
        };
        assert_eq!(
            peripheral_signature(&[mk(50)]),
            peripheral_signature(&[mk(50)])
        );
        assert_ne!(
            peripheral_signature(&[mk(50)]),
            peripheral_signature(&[mk(51)])
        );
    }

    #[test]
    fn frame_lifecycle_acquire_release_reuse() {
        let mut scratch: Vec<u32> = Vec::new();
        let mut frame = acquire_frame(&mut scratch, 4, 3);
        assert_eq!(frame.len(), 12);
        assert!(frame.iter().all(|&v| v == 0));
        frame[0] = 7;
        scratch = frame;
        let cap = scratch.capacity();
        assert!(cap >= 12);
        // Re-adquirir el mismo tamaño: reutiliza la asignación y limpia.
        let frame2 = acquire_frame(&mut scratch, 4, 3);
        assert_eq!(frame2.capacity(), cap);
        assert!(frame2.iter().all(|&v| v == 0));
        scratch = frame2;
        // Liberación ociosa: sin elementos ni capacidad retenida.
        release_frame_idle(&mut scratch);
        assert!(scratch.is_empty());
        assert_eq!(scratch.capacity(), 0);
        // Re-adquirir tras liberar: tamaño exacto de nuevo.
        let frame3 = acquire_frame(&mut scratch, 2, 2);
        assert_eq!(frame3.len(), 4);
        assert!(frame3.iter().all(|&v| v == 0));
    }

    #[test]
    fn preview_geometry_single_entry() {
        let g = preview_geometry(1, (640, 900, 108), (0, 0, 1920, 1040), 1.25);
        assert_eq!((g.pw, g.ph), (214, 168));
        assert_eq!(g.pad, 12);
        assert_eq!(g.title_h, 34);
        assert_eq!(g.image_h, 110);
        assert_eq!(g.tile_w, 190);
        assert_eq!(g.tiles, vec![(12, 12, 190, 144)]);
        assert_eq!(g.px, 640 + (108 - 214) / 2);
        assert_eq!(g.py, 900 + 2 - 168);
        assert_eq!(g.counter_w, 0);
    }

    #[test]
    fn preview_geometry_counter_over_four() {
        let g = preview_geometry(6, (640, 900, 108), (0, 0, 1920, 1040), 1.25);
        assert!(g.counter_w > 0);
        assert_eq!(g.tiles.len(), 4);
    }

    #[test]
    fn stack_load_groups_and_arrange() {
        let base = std::env::temp_dir().join(format!("macdock-stack-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("sub")).unwrap();
        for name in ["b.txt", "a.png", "c.zip", "notas.md"] {
            std::fs::write(base.join(name), b"x").unwrap();
        }
        std::fs::write(base.join("desktop.ini"), b"x").unwrap();
        std::fs::write(base.join("prog.crdownload"), b"x").unwrap();
        let entries = stack_load_entries(&[base.to_string_lossy().into_owned()], false);
        let names: Vec<String> = entries.iter().map(|e| e.name.clone()).collect();
        assert_eq!(names, vec!["sub", "b.txt", "notas.md", "a.png", "c.zip"]);
        assert_eq!(entries[0].group, "Carpetas");
        assert_eq!(entries[1].group, "Documentos");
        let mut st = StackState {
            entries,
            icons: HashMap::new(),
            content_h: 0.0,
            scroll: 0.0,
            hover: -1,
            filter: String::new(),
            title: "Prueba".into(),
            folders: Vec::new(),
            by_date: false,
            history: Vec::new(),
            closed: false,
            dirty: false,
            alt_down: false,
            dragging_bar: false,
            bar_start_y: 0.0,
            bar_start_scroll: 0.0,
            down_idx: -1,
            down_pt: (0.0, 0.0),
            dragging_out: false,
            s: 1.25,
            light: true,
            width: 755,
            height: 400,
            group_counts: HashMap::new(),
            open_btn: (0.0, 0.0, 0.0, 0.0),
            back_btn: (0.0, 0.0, 0.0, 0.0),
            quicklook: None,
            ctx_request: None,
            ctx_open: false,
        };
        st.arrange();
        assert_eq!(st.entries[0].rect, (17.5, 35.0, 120.0, 125.0));
        assert_eq!(st.entries[1].rect.1, 195.0);
        assert_eq!(st.content_h, 640.0);
        let _ = std::fs::remove_dir_all(&base);
    }
}
