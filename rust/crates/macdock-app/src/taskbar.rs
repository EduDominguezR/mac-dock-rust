//! Barra de tareas de Windows (`HideTaskbar` de `Dock.cs:4948-5173` y
//! `5615-5737`): política de auto-ocultar, ocultado/restauración con
//! `taskbar.marker` v3, vigía WinEvent y evento `TaskbarCreated`.

use macdock_native::win32;
use std::path::PathBuf;
use std::time::Instant;

const GWL_EXSTYLE: i32 = -20;
const WS_EX_LAYERED: isize = 0x0008_0000;
const EVENT_SYSTEM_FOREGROUND: u32 = 0x0003;
const EVENT_OBJECT_SHOW: u32 = 0x8002;
const EVENT_OBJECT_HIDE: u32 = 0x8003;
const SW_HIDE: i32 = 0;
const SW_SHOW: i32 = 5;
const SW_SHOWNA: i32 = 8;
const SWP_NOSIZE: u32 = 0x0001;
const SWP_NOZORDER: u32 = 0x0004;
const SWP_NOACTIVATE: u32 = 0x0010;

/// Estilo original guardado de una barra (paso 2 del juez).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrayStyle {
    pub hwnd: isize,
    pub device: Option<String>,
    pub ex: isize,
    pub added_layered: bool,
    pub cr_key: u32,
    pub alpha: u8,
    pub flags: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarkerTarget {
    Device(String),
    Index(i64),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkerStyle {
    pub target: MarkerTarget,
    pub ex: isize,
    pub added_layered: bool,
    pub cr_key: u32,
    pub alpha: u8,
    pub flags: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarkerLine {
    Style(MarkerStyle),
    Position { idx: i64, left: i32, top: i32 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedMarker {
    pub restore_auto_hide: bool,
    pub lines: Vec<MarkerLine>,
    pub malformed: bool,
}

/// `taskbar.marker` v3 (`A|1` y `B|<equipo>|ex|layered|cr|alfa|flags`) y
/// formatos antiguos (`1`, `S|...` y `R|...`), como `RestoreStaleTaskbar`.
pub fn parse_marker(text: &str) -> ParsedMarker {
    let mut parsed = ParsedMarker {
        restore_auto_hide: text.trim() == "1",
        lines: Vec::new(),
        malformed: false,
    };
    for raw in text.split('\n') {
        let line = raw.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let p: Vec<&str> = line.split('|').collect();
        if p[0] == "A" && p.len() >= 2 && p[1] == "1" {
            parsed.restore_auto_hide = true;
        } else if p[0] == "B" && p.len() >= 7 {
            let (ex, add, cr, al, fl) = match (
                p[2].parse::<isize>(),
                p[3].parse::<i64>(),
                p[4].parse::<u32>(),
                p[5].parse::<u8>(),
                p[6].parse::<u32>(),
            ) {
                (Ok(ex), Ok(add), Ok(cr), Ok(al), Ok(fl)) => (ex, add, cr, al, fl),
                _ => {
                    parsed.malformed = true;
                    continue;
                }
            };
            let target = if let Some(rest) = p[1].strip_prefix('#') {
                rest.parse::<i64>().ok().map(MarkerTarget::Index)
            } else {
                Some(MarkerTarget::Device(p[1].to_string()))
            };
            if let Some(target) = target {
                parsed.lines.push(MarkerLine::Style(MarkerStyle {
                    target,
                    ex,
                    added_layered: add != 0,
                    cr_key: cr,
                    alpha: al,
                    flags: fl,
                }));
            }
        } else if p[0] == "S" && p.len() >= 7 {
            match (
                p[1].parse::<i64>(),
                p[2].parse::<isize>(),
                p[3].parse::<i64>(),
                p[4].parse::<u32>(),
                p[5].parse::<u8>(),
                p[6].parse::<u32>(),
            ) {
                (Ok(idx), Ok(ex), Ok(add), Ok(cr), Ok(al), Ok(fl)) => {
                    parsed.lines.push(MarkerLine::Style(MarkerStyle {
                        target: MarkerTarget::Index(idx),
                        ex,
                        added_layered: add != 0,
                        cr_key: cr,
                        alpha: al,
                        flags: fl,
                    }));
                }
                _ => parsed.malformed = true,
            }
        } else if p[0] == "R" && p.len() >= 6 {
            if let (Ok(idx), Ok(left), Ok(top)) = (
                p[1].parse::<i64>(),
                p[2].parse::<i32>(),
                p[3].parse::<i32>(),
            ) {
                parsed.lines.push(MarkerLine::Position { idx, left, top });
            }
        }
    }
    parsed
}

/// Texto del marcador v3 tal como lo escribe `WriteMarker` del juez.
pub fn format_marker(auto_hide: bool, styles: &[TrayStyle]) -> String {
    let mut text = String::new();
    if auto_hide {
        text.push_str("A|1\r\n");
    }
    for (idx, st) in styles.iter().enumerate() {
        let device = st.device.clone().unwrap_or_else(|| format!("#{idx}"));
        text.push_str(&format!(
            "B|{}|{}|{}|{}|{}|{}\r\n",
            device,
            st.ex,
            if st.added_layered { 1 } else { 0 },
            st.cr_key,
            st.alpha,
            st.flags
        ));
    }
    text
}

fn is_overflow_class(c: &str) -> bool {
    c == "NotifyIconOverflowWindow" || c == "TopLevelWindowForOverflowXamlIsland"
}

fn is_tray_focus_class(c: &str) -> bool {
    matches!(
        c,
        "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "XamlExplorerHostIslandWindow"
    ) || is_overflow_class(c)
}

fn is_tray_foreground(backend: &dyn TaskbarBackend, hwnd: isize, cls: &str) -> bool {
    if is_tray_focus_class(cls) {
        return true;
    }
    if cls != "Windows.UI.Core.CoreWindow"
        && cls != "Windows.UI.Composition.DesktopWindowContentBridge"
    {
        return false;
    }
    let pid = backend.window_process_id(hwnd);
    let name = backend
        .process_path(pid)
        .map(|p| p.rsplit('\\').next().unwrap_or(p.as_str()).to_string())
        .unwrap_or_default();
    name.eq_ignore_ascii_case("ShellExperienceHost.exe")
        || name.eq_ignore_ascii_case("explorer.exe")
}

/// ¿La ventana es la barra principal o secundaria de Windows?
pub fn is_taskbar_window(hwnd: isize) -> bool {
    if hwnd == 0 {
        return false;
    }
    matches!(
        win32::class_name(hwnd).as_str(),
        "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
    )
}

fn is_shell_window(class: &str) -> bool {
    matches!(
        class,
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

pub struct RealTaskbarBackend;

pub trait TaskbarBackend {
    fn find_window(&self, class: &str) -> Option<isize>;
    fn secondary_trays(&self) -> Vec<isize>;
    fn is_window(&self, hwnd: isize) -> bool;
    fn is_visible(&self, hwnd: isize) -> bool;
    fn show_window(&self, hwnd: isize, cmd: i32);
    fn foreground(&self) -> isize;
    fn class_name(&self, hwnd: isize) -> String;
    fn window_process_id(&self, hwnd: isize) -> u32;
    fn process_path(&self, pid: u32) -> Option<String>;
    fn monitor_device(&self, hwnd: isize) -> Option<String>;
    fn appbar_state(&self, hwnd: isize) -> isize;
    fn appbar_set_state(&self, hwnd: isize, state: isize);
    fn exstyle(&self, hwnd: isize) -> isize;
    fn set_exstyle(&self, hwnd: isize, ex: isize);
    fn layered(&self, hwnd: isize) -> Option<(u32, u8, u32)>;
    fn set_layered(&self, hwnd: isize, cr_key: u32, alpha: u8, flags: u32);
    fn is_cloaked(&self, hwnd: isize) -> bool;
    fn marker_exists(&self, path: &std::path::Path) -> bool;
    fn read_marker(&self, path: &std::path::Path) -> Option<String>;
    fn write_marker(&self, path: &std::path::Path, text: Option<&str>);
    fn remove_marker(&self, path: &std::path::Path) -> bool;
    fn get_window_rect(&self, hwnd: isize) -> Option<macdock_native::Rect>;
    fn dpi_for_window(&self, hwnd: isize) -> u32;
    fn set_window_pos(&self, hwnd: isize, x: i32, y: i32, cx: i32, cy: i32, flags: u32);
    fn set_foreground_window(&self, hwnd: isize) -> bool;
    fn press_keys(&self, keys: &[u8]);
    fn toggle_overflow_uia(
        &self,
        _anchor: (i32, i32),
        _data_dir: &str,
    ) -> Option<Result<bool, String>> {
        None
    }
    fn set_win_event_hook(&self, min_event: u32, max_event: u32) -> isize;
    fn unhook_win_event(&self, hook: isize);
    fn local_time(&self) -> (u16, u16, u16, u16, u16, u16, u16);
    fn cursor_pos(&self) -> macdock_native::Point;
    fn monitors(&self) -> Vec<macdock_native::MonitorRaw>;
    fn primary_work(&self) -> (i32, i32, i32, i32, f32);
    fn log_error(&self, data_dir: &str, text: &str);
    fn write_log(&self, data_dir: &str, file: &str, line: &str);
}

impl TaskbarBackend for RealTaskbarBackend {
    fn find_window(&self, class: &str) -> Option<isize> {
        macdock_native::find_window(Some(class), None)
    }
    fn secondary_trays(&self) -> Vec<isize> {
        let mut extra = Vec::new();
        win32::enum_windows(|h| {
            if win32::class_name(h) == "Shell_SecondaryTrayWnd" {
                extra.push(h);
            }
            true
        });
        extra
    }
    fn is_window(&self, hwnd: isize) -> bool {
        win32::is_window(hwnd)
    }
    fn is_visible(&self, hwnd: isize) -> bool {
        win32::is_window_visible(hwnd)
    }
    fn show_window(&self, hwnd: isize, cmd: i32) {
        win32::show_window(hwnd, cmd);
    }
    fn foreground(&self) -> isize {
        win32::foreground_window()
    }
    fn class_name(&self, hwnd: isize) -> String {
        win32::class_name(hwnd)
    }
    fn window_process_id(&self, hwnd: isize) -> u32 {
        win32::window_process_id(hwnd)
    }
    fn process_path(&self, pid: u32) -> Option<String> {
        win32::process_path(pid)
    }
    fn monitor_device(&self, hwnd: isize) -> Option<String> {
        win32::monitor_device_of(hwnd)
    }
    fn appbar_state(&self, hwnd: isize) -> isize {
        win32::appbar_state(hwnd)
    }
    fn appbar_set_state(&self, hwnd: isize, state: isize) {
        win32::appbar_set_state(hwnd, state);
    }
    fn exstyle(&self, hwnd: isize) -> isize {
        win32::get_window_long_ptr(hwnd, GWL_EXSTYLE)
    }
    fn set_exstyle(&self, hwnd: isize, ex: isize) {
        win32::set_window_long_ptr(hwnd, GWL_EXSTYLE, ex);
    }
    fn layered(&self, hwnd: isize) -> Option<(u32, u8, u32)> {
        win32::layered_attributes(hwnd)
    }
    fn set_layered(&self, hwnd: isize, cr_key: u32, alpha: u8, flags: u32) {
        win32::set_layered_window_attributes(hwnd, cr_key, alpha, flags);
    }
    fn is_cloaked(&self, hwnd: isize) -> bool {
        macdock_native::dwm::dwm_get_window_attribute_i32(hwnd, 14).unwrap_or(0) != 0
    }
    fn marker_exists(&self, path: &std::path::Path) -> bool {
        path.exists()
    }
    fn read_marker(&self, path: &std::path::Path) -> Option<String> {
        std::fs::read_to_string(path).ok()
    }
    fn write_marker(&self, path: &std::path::Path, text: Option<&str>) {
        macdock_native::write_marker_file(path, text);
    }
    fn remove_marker(&self, path: &std::path::Path) -> bool {
        std::fs::remove_file(path).is_ok()
    }
    fn get_window_rect(&self, hwnd: isize) -> Option<macdock_native::Rect> {
        win32::get_window_rect(hwnd)
    }
    fn dpi_for_window(&self, hwnd: isize) -> u32 {
        macdock_native::dpi_for_window(hwnd)
    }
    fn set_window_pos(&self, hwnd: isize, x: i32, y: i32, cx: i32, cy: i32, flags: u32) {
        win32::set_window_pos(hwnd, 0, x, y, cx, cy, flags);
    }
    fn set_foreground_window(&self, hwnd: isize) -> bool {
        win32::set_foreground_window(hwnd)
    }
    fn press_keys(&self, keys: &[u8]) {
        win32::press_keys(keys);
    }
    fn toggle_overflow_uia(
        &self,
        anchor: (i32, i32),
        data_dir: &str,
    ) -> Option<Result<bool, String>> {
        Some(crate::dock_utilities::toggle_native_overflow(
            Some(anchor),
            data_dir,
        ))
    }
    fn set_win_event_hook(&self, min_event: u32, max_event: u32) -> isize {
        win32::set_win_event_queue_hook(min_event, max_event)
    }
    fn unhook_win_event(&self, hook: isize) {
        win32::unhook_win_event(hook);
    }
    fn local_time(&self) -> (u16, u16, u16, u16, u16, u16, u16) {
        win32::local_time()
    }
    fn cursor_pos(&self) -> macdock_native::Point {
        macdock_native::cursor_pos()
    }
    fn monitors(&self) -> Vec<macdock_native::MonitorRaw> {
        macdock_native::monitors()
    }
    fn primary_work(&self) -> (i32, i32, i32, i32, f32) {
        crate::primary_work()
    }
    fn log_error(&self, data_dir: &str, text: &str) {
        crate::log_error(data_dir, text);
    }
    fn write_log(&self, data_dir: &str, file: &str, line: &str) {
        crate::write_log_file(data_dir, file, line);
    }
}

/// `FindOverflow`: isla XAML o ventana clásica de iconos ocultos, no oculta por DWM.
fn find_overflow_with(backend: &dyn TaskbarBackend, visible_only: bool) -> Option<isize> {
    for class in [
        "TopLevelWindowForOverflowXamlIsland",
        "NotifyIconOverflowWindow",
    ] {
        let Some(h) = backend.find_window(class) else {
            continue;
        };
        if backend.is_cloaked(h) || (visible_only && !backend.is_visible(h)) {
            continue;
        }
        return Some(h);
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayWaitStep {
    Wait,
    SendEnter,
    Show(isize),
    Timeout,
}

/// Decisión de cada tick del temporizador de 170/1500 ms (`OnTrayWait`).
pub fn tray_wait_step(enter_sent: bool, tray_shown: bool, overflow: Option<isize>) -> TrayWaitStep {
    if tray_shown {
        TrayWaitStep::Wait
    } else if !enter_sent {
        TrayWaitStep::SendEnter
    } else {
        match overflow {
            Some(h) => TrayWaitStep::Show(h),
            None => TrayWaitStep::Timeout,
        }
    }
}

/// `PositionTray`: cuadro centrado bajo el ancla, dentro del área de trabajo.
pub fn tray_position(
    rect: (i32, i32, i32, i32),
    dpi: u32,
    work: (i32, i32, i32, i32),
    anchor: (i32, i32),
) -> Option<(i32, i32)> {
    let (left, top, right, bottom) = rect;
    let w = right - left;
    let hh = bottom - top;
    if w <= 0 || hh <= 0 {
        return None;
    }
    let scale = if dpi > 0 { dpi as f32 / 96.0 } else { 1.0 };
    let gap = (4.0 * scale) as i32;
    let (wl, wt, ww, wh) = work;
    let (wr, wb) = (wl + ww, wt + wh);
    let mut x = anchor.0 - w / 2;
    let mut y = anchor.1 + gap;
    x = (wl + 4).max((wr - w - 4).min(x));
    if y + hh > wb {
        y = wt.max(anchor.1 - hh - gap);
    }
    Some((x, y))
}

pub struct TaskbarRuntime<B = RealTaskbarBackend> {
    backend: B,
    active: bool,
    data_dir: PathBuf,
    tray_main: isize,
    tray_all: Vec<isize>,
    cache_ready: bool,
    original_visibility: Vec<(isize, bool)>,
    saved_auto_hide: bool,
    have_saved_state: bool,
    marker_auto_hide: bool,
    styles: Vec<TrayStyle>,
    sightings: Vec<(isize, Instant, String)>,
    restored: bool,
    event_hook: isize,
    foreground_hook: isize,
    tray_wnd: isize,
    tray_anchor: (i32, i32),
    tray_prev_fg: isize,
    tray_enter_sent: bool,
    tray_wait_until: Option<Instant>,
    tray_wait_enter_at: Option<Instant>,
    tray_wait_check_at: Option<Instant>,
    tray_pos_at: Option<Instant>,
    tray_event: String,
    trace_dir: Option<PathBuf>,
}

impl TaskbarRuntime<RealTaskbarBackend> {
    pub fn new(data_dir: &str, active: bool) -> Self {
        Self::with_backend(RealTaskbarBackend, data_dir, active)
    }
}

impl<B: TaskbarBackend> TaskbarRuntime<B> {
    pub fn with_backend(backend: B, data_dir: &str, active: bool) -> Self {
        Self {
            backend,
            active,
            data_dir: PathBuf::from(data_dir),
            tray_main: 0,
            tray_all: Vec::new(),
            cache_ready: false,
            original_visibility: Vec::new(),
            saved_auto_hide: false,
            have_saved_state: false,
            marker_auto_hide: false,
            styles: Vec::new(),
            sightings: Vec::new(),
            restored: false,
            event_hook: 0,
            foreground_hook: 0,
            tray_wnd: 0,
            tray_anchor: (0, 0),
            tray_prev_fg: 0,
            tray_enter_sent: false,
            tray_wait_until: None,
            tray_wait_enter_at: None,
            tray_wait_check_at: None,
            tray_pos_at: None,
            tray_event: String::new(),
            trace_dir: None,
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn set_diagnostics(&mut self, enabled: bool) {
        self.trace_dir = enabled
            .then(|| crate::isolated_diagnostic_dir(&self.data_dir.to_string_lossy()))
            .flatten();
    }

    fn trace(&self, text: impl FnOnce() -> String) {
        if let Some(dir) = &self.trace_dir {
            self.backend
                .write_log(&dir.to_string_lossy(), "barra-tareas.txt", &text());
        }
    }

    pub fn trace_win_event(&mut self, event: u32, hwnd: isize) {
        if self.trace_dir.is_none() {
            return;
        }
        self.ensure_trays();
        self.trace(|| {
            format!(
                "WinEvent={event:#06x} hwnd={hwnd:#x} barra={:?}",
                self.tray_all
                    .iter()
                    .map(|&tray| (tray, self.backend.is_visible(tray)))
                    .collect::<Vec<_>>()
            )
        });
    }

    fn marker_path(&self) -> PathBuf {
        self.data_dir.join("taskbar.marker")
    }

    fn log(&self, text: &str) {
        self.backend
            .log_error(&self.data_dir.to_string_lossy(), text);
    }

    fn refresh_tray_cache(&mut self) {
        self.tray_main = self.backend.find_window("Shell_TrayWnd").unwrap_or(0);
        self.tray_all.clear();
        if self.tray_main != 0 {
            self.tray_all.push(self.tray_main);
        }
        self.tray_all.extend(self.backend.secondary_trays());
        self.cache_ready = true;
    }

    fn tray_cache_valid(&self) -> bool {
        if !self.cache_ready {
            return false;
        }
        if self.tray_main != 0 && !self.backend.is_window(self.tray_main) {
            return false;
        }
        self.tray_all.iter().all(|&t| self.backend.is_window(t))
    }

    fn ensure_trays(&mut self) {
        if !self.tray_cache_valid() {
            self.refresh_tray_cache();
        }
    }

    fn trays(&mut self) -> Vec<isize> {
        self.ensure_trays();
        self.tray_all.clone()
    }

    fn write_marker(&self) {
        let text = format_marker(self.marker_auto_hide, &self.styles);
        self.backend.write_marker(
            &self.marker_path(),
            if text.is_empty() { None } else { Some(&text) },
        );
    }

    fn log_tray_visible(&mut self, tray: isize, visible: bool, source: Option<&str>, diag: bool) {
        if !diag {
            return;
        }
        if !visible {
            if let Some(pos) = self.sightings.iter().position(|(h, _, _)| *h == tray) {
                let (_, at, desc) = self.sightings.remove(pos);
                let ms = at.elapsed().as_secs_f64() * 1000.0;
                let line = format!("{desc} ocultación_ms={ms:.1}\r\n");
                self.backend
                    .write_log(&self.data_dir.to_string_lossy(), "error.log", &line);
            }
            return;
        }
        if self.sightings.iter().any(|(h, _, _)| *h == tray) {
            return;
        }
        let ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_millis())
            .unwrap_or(0);
        let (_, _, _, _, hh, mm, ss) = self.backend.local_time();
        let fg = self.backend.foreground();
        let fg_cls = if fg == 0 {
            "-".to_string()
        } else {
            self.backend.class_name(fg)
        };
        let cursor = self.backend.cursor_pos();
        let edge = self
            .backend
            .monitors()
            .into_iter()
            .find(|m| {
                cursor.x >= m.bounds.left
                    && cursor.x < m.bounds.right
                    && cursor.y >= m.bounds.top
                    && cursor.y < m.bounds.bottom
            })
            .map(|m| m.bounds.bottom - 1 - cursor.y)
            .unwrap_or(0);
        let desc = format!(
            "Barra visible {hh:02}:{mm:02}:{ss:02}.{ms:03} hwnd={tray} primer_plano={fg_cls} trayWnd=0 trayShowHook=0 evento=Inicio origen={} borde_inferior_px={edge}",
            source.unwrap_or("Comprobación")
        );
        self.sightings.push((tray, Instant::now(), desc));
    }

    fn restore_stale(&mut self) {
        let path = self.marker_path();
        if !self.backend.marker_exists(&path) {
            return;
        }
        let Some(txt) = self.backend.read_marker(&path) else {
            return;
        };
        let tray = self.backend.find_window("Shell_TrayWnd").unwrap_or(0);
        if tray == 0 {
            self.log("taskbar.marker pendiente: la barra de Windows todavia no existe; se conserva para reintentar");
            return;
        }
        let parsed = parse_marker(&txt);
        let restore_auto_hide = parsed.restore_auto_hide;
        let mut ok = !parsed.malformed;
        let trays = self.trays();
        let mut by_dev: std::collections::HashMap<String, isize> = std::collections::HashMap::new();
        for &t in &trays {
            if let Some(d) = self.backend.monitor_device(t) {
                by_dev.entry(d).or_insert(t);
            }
        }
        for line in &parsed.lines {
            match line {
                MarkerLine::Style(st) => {
                    let h = match &st.target {
                        MarkerTarget::Device(dev) => match by_dev.get(dev) {
                            Some(&h) => h,
                            None => continue,
                        },
                        MarkerTarget::Index(idx) => {
                            if *idx < 0 {
                                ok = false;
                                continue;
                            }
                            match usize::try_from(*idx)
                                .ok()
                                .and_then(|i| trays.get(i).copied())
                            {
                                Some(h) => h,
                                None => continue,
                            }
                        }
                    };
                    self.backend.set_exstyle(h, st.ex);
                    if !st.added_layered {
                        self.backend.set_layered(h, st.cr_key, st.alpha, st.flags);
                    }
                }
                MarkerLine::Position { idx, left, top } => {
                    if *idx < 0 {
                        ok = false;
                        continue;
                    }
                    if let Some(&h) = usize::try_from(*idx).ok().and_then(|i| trays.get(i)) {
                        self.backend.set_window_pos(
                            h,
                            *left,
                            *top,
                            0,
                            0,
                            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                        );
                    }
                }
            }
        }
        self.backend.show_window(tray, SW_SHOW);
        if restore_auto_hide {
            let state = self.backend.appbar_state(tray);
            self.backend.appbar_set_state(tray, state & !1);
        }
        self.marker_auto_hide = false;
        if ok {
            self.backend.remove_marker(&path);
        } else {
            self.log(
                "taskbar.marker: restauracion incompleta; el marker se conserva para reintentar",
            );
        }
    }

    /// Antes de Win+B: barra en capa con alfa 0 mientras el cuadro está abierto.
    fn begin_tray_invisible(&mut self, hide_taskbar: bool) {
        if !hide_taskbar {
            return;
        }
        let trays = self.trays();
        for tray in trays {
            let ex = self.backend.exstyle(tray);
            let added_layered = (ex & WS_EX_LAYERED) == 0;
            let (cr_key, alpha, flags) = if added_layered {
                (0, 0, 0)
            } else {
                self.backend.layered(tray).unwrap_or((0, 0, 0))
            };
            let device = self.backend.monitor_device(tray);
            self.styles.push(TrayStyle {
                hwnd: tray,
                device,
                ex,
                added_layered,
                cr_key,
                alpha,
                flags,
            });
            self.write_marker();
            self.backend.set_exstyle(tray, ex | WS_EX_LAYERED);
            self.backend.set_layered(tray, 0, 0, 2);
        }
    }

    /// Restaura exactamente lo guardado; idempotente.
    fn restore_tray_hiding(&mut self) {
        if self.styles.is_empty() {
            return;
        }
        let styles = std::mem::take(&mut self.styles);
        for st in styles {
            if !self.backend.is_window(st.hwnd) {
                continue;
            }
            self.backend.set_exstyle(st.hwnd, st.ex);
            if !st.added_layered {
                self.backend
                    .set_layered(st.hwnd, st.cr_key, st.alpha, st.flags);
            }
        }
        self.write_marker();
    }

    pub fn apply_policy(&mut self, hide_taskbar: bool, diag: bool, full_app: bool) {
        self.trace(|| {
            format!(
                "política ocultar={hide_taskbar} pantalla_completa={full_app} restaurada={}",
                self.restored
            )
        });
        if !self.active || !hide_taskbar || self.restored {
            return;
        }
        let trays = self.trays();
        if self.tray_main == 0 {
            return;
        }
        let state = self.backend.appbar_state(self.tray_main);
        if !self.have_saved_state {
            self.saved_auto_hide = state & 1 != 0;
            self.have_saved_state = true;
        }
        self.track_visibility(&trays);
        if state & 1 == 0 {
            if !self.saved_auto_hide {
                self.marker_auto_hide = true;
                self.write_marker();
            }
            self.backend.appbar_set_state(self.tray_main, state | 1);
            self.trace(|| {
                format!(
                    "auto-ocultar solicitado={} leído={}",
                    state | 1,
                    self.backend.appbar_state(self.tray_main)
                )
            });
        }
        self.hide_taskbar_if_shown(hide_taskbar, diag, full_app);
    }

    fn track_visibility(&mut self, trays: &[isize]) {
        for &tray in trays {
            if !self.original_visibility.iter().any(|(h, _)| *h == tray) {
                let visible = self.backend.is_visible(tray);
                self.original_visibility.push((tray, visible));
            }
        }
    }

    pub fn update_policy(&mut self, hide_taskbar: bool, diag: bool, full_app: bool) {
        if !self.active || !hide_taskbar || self.restored {
            return;
        }
        self.hide_taskbar_if_shown(hide_taskbar, diag, full_app);
    }

    /// Cambio en vivo de `HideTaskbar` (`Ajustes`).
    pub fn apply_config(&mut self, hide_taskbar: bool, was_hide: bool, diag: bool, full_app: bool) {
        self.set_diagnostics(diag);
        if !self.active || self.restored {
            return;
        }
        if hide_taskbar {
            if !was_hide || !self.have_saved_state {
                self.apply_policy(hide_taskbar, diag, full_app);
            } else {
                self.update_policy(hide_taskbar, diag, full_app);
            }
        } else if was_hide {
            self.disable_policy();
        }
    }

    fn disable_policy(&mut self) {
        self.restore_tray_hiding();
        self.restore_taskbar_policy();
        self.have_saved_state = false;
        self.marker_auto_hide = false;
        self.write_marker();
    }

    /// Cambio de primer plano (`WinEvent 0x0003`): like `UpdateTrayPolicy`.
    pub fn on_foreground_event(&mut self, hide_taskbar: bool, diag: bool, full_app: bool) {
        if !self.active || self.restored {
            return;
        }
        if self.tray_flow_active() {
            self.check_tray_flow(Instant::now(), hide_taskbar, diag, full_app);
        }
        if hide_taskbar {
            self.apply_policy(hide_taskbar, diag, full_app);
        }
    }

    /// Salida/entrada de pantalla completa (`ShowAfterFullscreen`).
    pub fn on_fullscreen_change(&mut self, full_app: bool, hide_taskbar: bool, diag: bool) {
        if full_app || !self.active || self.restored || !hide_taskbar {
            return;
        }
        self.apply_policy(hide_taskbar, diag, false);
    }

    /// Cambio de pantalla/DPI (`OnDisplayChanged`).
    pub fn on_display_change(&mut self, hide_taskbar: bool, diag: bool, full_app: bool) {
        if !self.active || self.restored {
            return;
        }
        self.cache_ready = false;
        self.tray_main = 0;
        self.tray_all.clear();
        if hide_taskbar {
            self.apply_policy(hide_taskbar, diag, full_app);
        }
    }

    fn hide_taskbar_if_shown(&mut self, hide_taskbar: bool, diag: bool, full_app: bool) {
        if !self.active || !hide_taskbar || self.restored {
            return;
        }
        let mut blocked = full_app || self.tray_wnd != 0 || self.tray_wait_until.is_some();
        let mut focus_checked = false;
        let trays = self.trays();
        self.track_visibility(&trays);
        for tray in trays {
            if !self.backend.is_visible(tray) {
                self.log_tray_visible(tray, false, None, diag);
                continue;
            }
            self.log_tray_visible(tray, true, None, diag);
            if !blocked && !focus_checked {
                let fg = self.backend.foreground();
                let fcls = if fg != 0 {
                    self.backend.class_name(fg)
                } else {
                    String::new()
                };
                blocked = matches!(fcls.as_str(), "Shell_TrayWnd" | "Shell_SecondaryTrayWnd")
                    || is_tray_foreground(&self.backend, fg, &fcls);
                focus_checked = true;
            }
            if !blocked {
                self.hide_tray(tray, diag);
            }
        }
    }

    fn hide_tray(&mut self, tray: isize, diag: bool) {
        if self.backend.is_visible(tray) {
            self.log_tray_visible(tray, true, None, diag);
            self.backend.show_window(tray, SW_HIDE);
            self.trace(|| {
                format!(
                    "ocultar hwnd={tray:#x} visible_leído={}",
                    self.backend.is_visible(tray)
                )
            });
        }
        if !self.backend.is_visible(tray) {
            self.log_tray_visible(tray, false, None, diag);
        }
    }

    pub fn visibility_event(
        &mut self,
        ev: u32,
        hwnd: isize,
        hide_taskbar: bool,
        diag: bool,
        full_app: bool,
    ) {
        if !self.active || self.restored {
            return;
        }
        if !matches!(
            self.backend.class_name(hwnd).as_str(),
            "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) {
            return;
        }
        if !matches!(ev, EVENT_OBJECT_SHOW | EVENT_OBJECT_HIDE) {
            return;
        }
        let visible = self.backend.is_visible(hwnd);
        self.log_tray_visible(
            hwnd,
            visible,
            Some(if ev == EVENT_OBJECT_SHOW {
                "SHOW"
            } else {
                "HIDE"
            }),
            diag,
        );
        if !visible {
            return;
        }
        self.ensure_trays();
        if !self.tray_all.contains(&hwnd) {
            self.refresh_tray_cache();
        }
        self.apply_policy(hide_taskbar, diag, full_app);
        if !self.backend.is_visible(hwnd) {
            self.log_tray_visible(hwnd, false, None, diag);
        }
    }

    pub fn on_taskbar_created(&mut self, hide_taskbar: bool, diag: bool, full_app: bool) {
        self.trace(|| "TaskbarCreated".into());
        if !self.active || self.restored {
            return;
        }
        self.discard_tray_state();
        if !self.have_saved_state {
            self.restore_stale();
        }
        self.apply_policy(hide_taskbar, diag, full_app);
    }

    fn discard_tray_state(&mut self) {
        self.restore_tray_hiding();
        self.cache_ready = false;
        self.tray_main = 0;
        self.tray_all.clear();
    }

    fn restore_taskbar_policy(&mut self) {
        self.trace(|| "restaurar política".into());
        let main = self.backend.find_window("Shell_TrayWnd").unwrap_or(0);
        if self.have_saved_state && main != 0 {
            let state = self.backend.appbar_state(main);
            let original = if self.saved_auto_hide {
                state | 1
            } else {
                state & !1
            };
            if state != original {
                self.backend.appbar_set_state(main, original);
            }
            if (self.backend.appbar_state(main) & 1) != (original & 1) {
                self.log("No se pudo restaurar el auto-ocultamiento de Windows.");
            }
            self.trace(|| {
                format!(
                    "restaurar auto-ocultar solicitado={original} leído={}",
                    self.backend.appbar_state(main)
                )
            });
        }
        let visibility = std::mem::take(&mut self.original_visibility);
        for (h, was_visible) in visibility {
            if self.backend.is_window(h) && self.backend.is_visible(h) != was_visible {
                self.backend
                    .show_window(h, if was_visible { SW_SHOWNA } else { SW_HIDE });
                if self.backend.is_visible(h) != was_visible {
                    self.log("No se pudo restaurar la visibilidad de la barra de tareas.");
                }
            }
            self.trace(|| {
                format!(
                    "restaurar hwnd={h:#x} esperado={was_visible} visible_leído={}",
                    self.backend.is_visible(h)
                )
            });
        }
        if main != 0 && self.marker_auto_hide {
            self.marker_auto_hide = false;
            self.write_marker();
        }
    }

    // ---- Bandeja del sistema (`ShowTray` de `Dock.cs:1371-1607`) ----

    pub fn tray_flow_active(&self) -> bool {
        self.tray_wnd != 0 || self.tray_wait_until.is_some()
    }

    /// Próximo desperdicio de los temporizadores de la bandeja (170/1500/80 ms).
    pub fn next_tray_wake_ms(&self, now: Instant) -> Option<u64> {
        let mut best: Option<u64> = None;
        for at in [
            self.tray_wait_enter_at,
            self.tray_wait_check_at,
            self.tray_pos_at,
        ]
        .into_iter()
        .flatten()
        {
            let remain = at.saturating_duration_since(now).as_millis() as u64;
            let remain = remain.max(16);
            best = Some(best.map_or(remain, |x| x.min(remain)));
        }
        best
    }

    fn log_tray(&self, text: &str, diag: bool) {
        if diag {
            self.log(text);
        }
    }

    fn stop_tray_watch(&mut self) {
        self.tray_wait_until = None;
        self.tray_wait_enter_at = None;
        self.tray_wait_check_at = None;
    }

    fn stop_tray_end(&mut self) {
        self.tray_pos_at = None;
    }

    fn save_tray_foreground(&mut self) {
        self.tray_prev_fg = 0;
        let fg = self.backend.foreground();
        if fg == 0 {
            return;
        }
        if self.backend.window_process_id(fg) == std::process::id() {
            return;
        }
        if is_shell_window(&self.backend.class_name(fg)) {
            return;
        }
        self.tray_prev_fg = fg;
    }

    fn restore_tray_focus(&self) {
        let fg = self.backend.foreground();
        if fg != 0 && !is_tray_focus_class(&self.backend.class_name(fg)) {
            return;
        }
        if self.tray_prev_fg != 0
            && self.backend.is_window(self.tray_prev_fg)
            && self.backend.is_visible(self.tray_prev_fg)
        {
            self.backend.set_foreground_window(self.tray_prev_fg);
            return;
        }
        if let Some(desk) = self.backend.find_window("Progman") {
            self.backend.set_foreground_window(desk);
        }
    }

    fn position_tray(&self, h: isize) {
        let Some(r) = self.backend.get_window_rect(h) else {
            return;
        };
        let (wl, wt, ww, wh, _) = self.backend.primary_work();
        let dpi = self.backend.dpi_for_window(h);
        let Some((x, y)) = tray_position(
            (r.left, r.top, r.right, r.bottom),
            dpi,
            (wl, wt, ww, wh),
            self.tray_anchor,
        ) else {
            return;
        };
        self.backend
            .set_window_pos(h, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
    }

    pub(crate) fn tray_active(&self) -> bool {
        self.tray_wait_until.is_some() || self.tray_wnd != 0
    }

    pub fn show_tray(
        &mut self,
        anchor: (i32, i32),
        hide_taskbar: bool,
        diag: bool,
        full_app: bool,
    ) {
        if !self.active || self.restored || full_app {
            return;
        }
        self.log_tray(&format!("Tray: solicitud anchor={anchor:?}"), diag);
        if let Some(res) = self
            .backend
            .toggle_overflow_uia(anchor, &self.data_dir.to_string_lossy())
        {
            match res {
                Ok(visible) => {
                    self.log_tray(&format!("Tray: UIA overflow visible={visible}"), diag);
                }
                Err(err) => {
                    self.log(&format!("No se pudo abrir los iconos ocultos: {err}"));
                }
            }
            return;
        }
        if let Some(open) = find_overflow_with(&self.backend, true) {
            self.backend.set_foreground_window(open);
            self.backend.press_keys(&[0x1B]);
            self.end_tray(true, hide_taskbar, diag, full_app);
            return;
        }
        let Some(tray) = self.backend.find_window("Shell_TrayWnd") else {
            return;
        };
        self.tray_anchor = anchor;
        if diag {
            self.tray_event = "Win+B".into();
        }
        self.stop_tray_watch();
        self.stop_tray_end();
        self.tray_wnd = 0;
        self.tray_enter_sent = false;
        let now = Instant::now();
        self.tray_wait_until = Some(now + std::time::Duration::from_secs(2));
        self.save_tray_foreground();
        self.restore_tray_hiding();
        self.begin_tray_invisible(hide_taskbar);
        self.tray_wait_enter_at = Some(now + std::time::Duration::from_millis(170));
        self.backend.show_window(tray, SW_SHOW);
        self.backend.set_foreground_window(tray);
        self.backend.press_keys(&[0x5B, 0x42]);
    }

    fn tray_shown(&mut self, h: isize, diag: bool) {
        if self.tray_wait_until.is_none()
            || self.tray_wnd != 0
            || h == 0
            || !self.backend.is_visible(h)
        {
            return;
        }
        self.tray_wnd = h;
        self.log_tray(&format!("Tray: flyout detectado hwnd={h}"), diag);
        self.stop_tray_watch();
        self.position_tray(h);
        self.tray_pos_at = Some(Instant::now() + std::time::Duration::from_millis(80));
    }

    fn end_tray(&mut self, refocus: bool, hide_taskbar: bool, diag: bool, full_app: bool) {
        self.stop_tray_end();
        self.stop_tray_watch();
        self.tray_wnd = 0;
        if refocus {
            self.restore_tray_focus();
        }
        if hide_taskbar && !full_app && !self.restored {
            let trays = self.trays();
            for tray in trays {
                self.hide_tray(tray, diag);
            }
        }
        self.restore_tray_hiding();
        self.log_tray("Tray: barra restaurada/ocultada", diag);
        self.tray_prev_fg = 0;
    }

    /// Eventos WinEvent de cola para la bandeja (SHOW de overflow / HIDE del flyout).
    pub fn tray_visibility_event(
        &mut self,
        ev: u32,
        hwnd: isize,
        hide_taskbar: bool,
        diag: bool,
        full_app: bool,
    ) {
        if !self.active || self.restored || !self.tray_flow_active() {
            return;
        }
        if ev == EVENT_OBJECT_SHOW && hwnd != 0 && is_overflow_class(&self.backend.class_name(hwnd))
        {
            self.tray_shown(hwnd, diag);
        } else if ev == EVENT_OBJECT_HIDE && hwnd != 0 && hwnd == self.tray_wnd {
            self.end_tray(true, hide_taskbar, diag, full_app);
        }
    }

    /// Temporizadores 170/1500/80 ms de la bandeja.
    pub fn tray_timers(&mut self, now: Instant, hide_taskbar: bool, diag: bool, full_app: bool) {
        if !self.active || self.restored || !self.tray_flow_active() {
            return;
        }
        if let Some(at) = self.tray_wait_enter_at {
            if now >= at {
                self.tray_wait_enter_at = None;
                match tray_wait_step(self.tray_enter_sent, self.tray_wnd != 0, None) {
                    TrayWaitStep::Wait => {}
                    TrayWaitStep::SendEnter => {
                        self.tray_enter_sent = true;
                        self.tray_wait_check_at =
                            Some(now + std::time::Duration::from_millis(1500));
                        self.backend.press_keys(&[0x0D]);
                    }
                    _ => {}
                }
            }
        }
        if let Some(at) = self.tray_wait_check_at {
            if now >= at {
                self.tray_wait_check_at = None;
                if self.tray_wnd == 0 {
                    let overflow = find_overflow_with(&self.backend, true);
                    match tray_wait_step(self.tray_enter_sent, false, overflow) {
                        TrayWaitStep::Wait | TrayWaitStep::SendEnter => {}
                        TrayWaitStep::Show(h) => {
                            self.tray_shown(h, diag);
                        }
                        TrayWaitStep::Timeout => {
                            self.log_tray("Tray: timeout sin flyout, restaurando barra", diag);
                            self.stop_tray_watch();
                            self.end_tray(true, hide_taskbar, diag, full_app);
                        }
                    }
                }
            }
        }
        if let Some(at) = self.tray_pos_at {
            if now >= at {
                self.tray_pos_at = None;
                if self.tray_wnd != 0 {
                    self.position_tray(self.tray_wnd);
                }
            }
        }
    }

    /// `CheckTrayFlow` del SlowTick: plazo de espera y salida por cambio de foco.
    pub fn check_tray_flow(
        &mut self,
        now: Instant,
        hide_taskbar: bool,
        diag: bool,
        full_app: bool,
    ) {
        if !self.active || self.restored {
            return;
        }
        let waiting = self.tray_wait_until.is_some();
        if !waiting && self.tray_wnd == 0 {
            return;
        }
        if let Some(until) = self.tray_wait_until {
            if now >= until {
                self.log_tray("Tray: límite de espera Win+B", diag);
                self.end_tray(true, hide_taskbar, diag, full_app);
                return;
            }
        }
        let fg = self.backend.foreground();
        let cls = if fg != 0 {
            self.backend.class_name(fg)
        } else {
            String::new()
        };
        let focus_left = fg != 0
            && fg != self.tray_wnd
            && !matches!(cls.as_str(), "Shell_TrayWnd" | "Shell_SecondaryTrayWnd")
            && !is_tray_foreground(&self.backend, fg, &cls);
        let wnd_gone = self.tray_wnd != 0
            && (!self.backend.is_window(self.tray_wnd) || !self.backend.is_visible(self.tray_wnd));
        if focus_left || wnd_gone {
            self.end_tray(false, hide_taskbar, diag, full_app);
        }
    }

    /// Arranque del runtime real (`SetupTaskbar` + `WinWatch.Add`).
    pub fn setup(&mut self, hide_taskbar: bool, diag: bool) {
        self.set_diagnostics(diag);
        if !self.active {
            return;
        }
        self.restore_stale();
        self.apply_policy(hide_taskbar, diag, false);
        self.event_hook = self
            .backend
            .set_win_event_hook(EVENT_OBJECT_SHOW, EVENT_OBJECT_HIDE);
        self.foreground_hook = self
            .backend
            .set_win_event_hook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND);
    }

    /// Cierre normal (`SafeRestore`: estilos, política y hook).
    pub fn restore(&mut self) {
        if !self.active || self.restored {
            return;
        }
        self.restored = true;
        self.tray_wnd = 0;
        self.tray_wait_until = None;
        self.tray_wait_enter_at = None;
        self.tray_wait_check_at = None;
        self.tray_pos_at = None;
        self.tray_prev_fg = 0;
        self.restore_tray_hiding();
        self.restore_taskbar_policy();
        if self.event_hook != 0 {
            self.backend.unhook_win_event(self.event_hook);
            self.event_hook = 0;
        }
        if self.foreground_hook != 0 {
            self.backend.unhook_win_event(self.foreground_hook);
            self.foreground_hook = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marker_roundtrip_v3() {
        let styles = vec![
            TrayStyle {
                hwnd: 10,
                device: Some("\\\\.\\DISPLAY1".into()),
                ex: -123456,
                added_layered: true,
                cr_key: 0,
                alpha: 0,
                flags: 0,
            },
            TrayStyle {
                hwnd: 20,
                device: None,
                ex: 0x100,
                added_layered: false,
                cr_key: 0x00AB_CDEF,
                alpha: 255,
                flags: 2,
            },
        ];
        let text = format_marker(true, &styles);
        assert_eq!(
            text,
            "A|1\r\nB|\\\\.\\DISPLAY1|-123456|1|0|0|0\r\nB|#1|256|0|11259375|255|2\r\n"
        );
        let parsed = parse_marker(&text);
        assert!(parsed.restore_auto_hide);
        assert!(!parsed.malformed);
        assert_eq!(parsed.lines.len(), 2);
        match &parsed.lines[0] {
            MarkerLine::Style(st) => {
                assert_eq!(st.target, MarkerTarget::Device("\\\\.\\DISPLAY1".into()));
                assert_eq!(st.ex, -123456);
                assert!(st.added_layered);
                assert_eq!((st.cr_key, st.alpha, st.flags), (0, 0, 0));
            }
            _ => panic!("estilo esperado"),
        }
        match &parsed.lines[1] {
            MarkerLine::Style(st) => {
                assert_eq!(st.target, MarkerTarget::Index(1));
                assert_eq!(st.ex, 256);
                assert!(!st.added_layered);
                assert_eq!((st.cr_key, st.alpha, st.flags), (11259375, 255, 2));
            }
            _ => panic!("estilo esperado"),
        }
    }

    #[test]
    fn marker_legacy_and_malformed() {
        assert!(parse_marker("1").restore_auto_hide);
        let parsed = parse_marker("S|0|-20|1|0|0|0\nR|2|10|20|30|40\n");
        assert!(parsed.lines.len() == 2);
        assert_eq!(
            parsed.lines[0],
            MarkerLine::Style(MarkerStyle {
                target: MarkerTarget::Index(0),
                ex: -20,
                added_layered: true,
                cr_key: 0,
                alpha: 0,
                flags: 0,
            })
        );
        assert_eq!(
            parsed.lines[1],
            MarkerLine::Position {
                idx: 2,
                left: 10,
                top: 20
            }
        );
        let bad = parse_marker("B|#0|x|1|0|0|0\r\n");
        assert!(bad.malformed);
        assert!(bad.lines.is_empty());
        let bad_s = parse_marker("S|0|-20|1|0|0|nope\n");
        assert!(bad_s.malformed);
        assert!(!format_marker(false, &[]).contains("A|1"));
    }

    #[test]
    fn tray_classes() {
        assert!(is_tray_focus_class("Shell_TrayWnd"));
        assert!(is_tray_focus_class("NotifyIconOverflowWindow"));
        assert!(is_tray_focus_class("TopLevelWindowForOverflowXamlIsland"));
        assert!(is_tray_focus_class("XamlExplorerHostIslandWindow"));
        assert!(!is_tray_focus_class("Progman"));
        assert!(!is_taskbar_window(0));
        assert!(is_shell_window("Progman"));
        assert!(is_shell_window("Shell_TrayWnd"));
        assert!(!is_shell_window("Chrome_WidgetWin_1"));
    }

    #[test]
    fn tray_wait_phases() {
        assert_eq!(tray_wait_step(false, true, None), TrayWaitStep::Wait);
        assert_eq!(
            tray_wait_step(false, false, Some(7)),
            TrayWaitStep::SendEnter
        );
        assert_eq!(tray_wait_step(true, false, Some(7)), TrayWaitStep::Show(7));
        assert_eq!(tray_wait_step(true, false, None), TrayWaitStep::Timeout);
    }

    #[test]
    fn tray_positioning() {
        let work = (0, 0, 1920, 1040);
        assert_eq!(
            tray_position((0, 0, 300, 200), 96, work, (960, 40)),
            Some((810, 44))
        );
        assert_eq!(
            tray_position((0, 0, 300, 200), 96, work, (1900, 40)),
            Some((1616, 44))
        );
        assert_eq!(
            tray_position((0, 0, 300, 200), 96, work, (100, 40)),
            Some((4, 44))
        );
        assert_eq!(
            tray_position((0, 0, 300, 200), 96, work, (500, 950)),
            Some((350, 746))
        );
        assert_eq!(
            tray_position((0, 0, 300, 200), 144, work, (960, 40)),
            Some((810, 46))
        );
        assert_eq!(
            tray_position((0, 0, 300, 200), 0, work, (960, 40)),
            Some((810, 44))
        );
        assert_eq!(tray_position((0, 0, 0, 200), 96, work, (0, 0)), None);
        assert_eq!(
            tray_position((0, 0, 300, 200), 96, (1920, -100, 1920, 1040), (1905, 10)),
            Some((1924, 14))
        );
    }

    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::path::Path;
    use std::rc::Rc;

    #[derive(Clone)]
    struct FakeWindow {
        class: String,
        pid: u32,
        path: Option<String>,
        visible: bool,
        cloaked: bool,
        device: Option<String>,
        ex: isize,
        layered: Option<(u32, u8, u32)>,
        appbar: isize,
    }

    #[derive(Default)]
    struct FakeState {
        next: isize,
        windows: HashMap<isize, FakeWindow>,
        foreground: isize,
        markers: HashMap<PathBuf, String>,
        hooks: Vec<isize>,
        logs: Vec<String>,
    }

    #[derive(Clone)]
    struct Fake(Rc<RefCell<FakeState>>);

    impl Fake {
        fn new() -> Self {
            Self(Rc::new(RefCell::new(FakeState {
                next: 100,
                ..FakeState::default()
            })))
        }

        fn add(&self, class: &str, visible: bool, device: Option<&str>) -> isize {
            let mut st = self.0.borrow_mut();
            let h = st.next;
            st.next += 1;
            st.windows.insert(
                h,
                FakeWindow {
                    class: class.to_string(),
                    pid: 10,
                    path: None,
                    visible,
                    cloaked: false,
                    device: device.map(str::to_string),
                    ex: 0x100,
                    layered: None,
                    appbar: 0,
                },
            );
            h
        }

        fn remove(&self, h: isize) {
            self.0.borrow_mut().windows.remove(&h);
        }

        fn set_visible(&self, h: isize, visible: bool) {
            if let Some(w) = self.0.borrow_mut().windows.get_mut(&h) {
                w.visible = visible;
            }
        }

        fn set_appbar(&self, h: isize, state: isize) {
            if let Some(w) = self.0.borrow_mut().windows.get_mut(&h) {
                w.appbar = state;
            }
        }

        fn visible(&self, h: isize) -> bool {
            self.0.borrow().windows.get(&h).is_some_and(|w| w.visible)
        }

        fn window(&self, h: isize) -> Option<FakeWindow> {
            self.0.borrow().windows.get(&h).cloned()
        }

        fn set_foreground(&self, h: isize) {
            self.0.borrow_mut().foreground = h;
        }

        fn marker(&self, path: &Path) -> Option<String> {
            self.0.borrow().markers.get(path).cloned()
        }
    }

    impl TaskbarBackend for Fake {
        fn find_window(&self, class: &str) -> Option<isize> {
            let st = self.0.borrow();
            st.windows
                .iter()
                .find(|(_, w)| w.class == class)
                .map(|(h, _)| *h)
        }
        fn secondary_trays(&self) -> Vec<isize> {
            let st = self.0.borrow();
            st.windows
                .iter()
                .filter(|(_, w)| w.class == "Shell_SecondaryTrayWnd")
                .map(|(h, _)| *h)
                .collect()
        }
        fn is_window(&self, hwnd: isize) -> bool {
            self.0.borrow().windows.contains_key(&hwnd)
        }
        fn is_visible(&self, hwnd: isize) -> bool {
            self.0
                .borrow()
                .windows
                .get(&hwnd)
                .is_some_and(|w| w.visible)
        }
        fn show_window(&self, hwnd: isize, cmd: i32) {
            if let Some(w) = self.0.borrow_mut().windows.get_mut(&hwnd) {
                if cmd == SW_SHOW || cmd == SW_SHOWNA {
                    w.visible = true;
                } else if cmd == SW_HIDE {
                    w.visible = false;
                }
            }
        }
        fn foreground(&self) -> isize {
            self.0.borrow().foreground
        }
        fn class_name(&self, hwnd: isize) -> String {
            self.0
                .borrow()
                .windows
                .get(&hwnd)
                .map(|w| w.class.clone())
                .unwrap_or_default()
        }
        fn window_process_id(&self, hwnd: isize) -> u32 {
            self.0
                .borrow()
                .windows
                .get(&hwnd)
                .map(|w| w.pid)
                .unwrap_or(0)
        }
        fn process_path(&self, pid: u32) -> Option<String> {
            let st = self.0.borrow();
            st.windows
                .values()
                .find_map(|w| (w.pid == pid).then(|| w.path.clone()).flatten())
        }
        fn monitor_device(&self, hwnd: isize) -> Option<String> {
            self.0
                .borrow()
                .windows
                .get(&hwnd)
                .and_then(|w| w.device.clone())
        }
        fn appbar_state(&self, hwnd: isize) -> isize {
            self.0
                .borrow()
                .windows
                .get(&hwnd)
                .map(|w| w.appbar)
                .unwrap_or(0)
        }
        fn appbar_set_state(&self, hwnd: isize, state: isize) {
            self.set_appbar(hwnd, state);
        }
        fn exstyle(&self, hwnd: isize) -> isize {
            self.0
                .borrow()
                .windows
                .get(&hwnd)
                .map(|w| w.ex)
                .unwrap_or(0)
        }
        fn set_exstyle(&self, hwnd: isize, ex: isize) {
            if let Some(w) = self.0.borrow_mut().windows.get_mut(&hwnd) {
                w.ex = ex;
                if ex & WS_EX_LAYERED == 0 {
                    w.layered = None;
                }
            }
        }
        fn layered(&self, hwnd: isize) -> Option<(u32, u8, u32)> {
            self.0.borrow().windows.get(&hwnd).and_then(|w| w.layered)
        }
        fn set_layered(&self, hwnd: isize, cr_key: u32, alpha: u8, flags: u32) {
            if let Some(w) = self.0.borrow_mut().windows.get_mut(&hwnd) {
                w.layered = Some((cr_key, alpha, flags));
            }
        }
        fn is_cloaked(&self, hwnd: isize) -> bool {
            self.0
                .borrow()
                .windows
                .get(&hwnd)
                .is_some_and(|w| w.cloaked)
        }
        fn marker_exists(&self, path: &Path) -> bool {
            self.0.borrow().markers.contains_key(path)
        }
        fn read_marker(&self, path: &Path) -> Option<String> {
            self.0.borrow().markers.get(path).cloned()
        }
        fn write_marker(&self, path: &Path, text: Option<&str>) {
            let mut st = self.0.borrow_mut();
            match text.filter(|t| !t.is_empty()) {
                Some(text) => {
                    st.markers.insert(path.to_path_buf(), text.to_string());
                }
                None => {
                    st.markers.remove(path);
                }
            }
        }
        fn remove_marker(&self, path: &Path) -> bool {
            self.0.borrow_mut().markers.remove(path).is_some()
        }
        fn get_window_rect(&self, _: isize) -> Option<macdock_native::Rect> {
            Some(macdock_native::Rect {
                left: 0,
                top: 1032,
                right: 1920,
                bottom: 1080,
            })
        }
        fn dpi_for_window(&self, _: isize) -> u32 {
            96
        }
        fn set_window_pos(&self, _: isize, _: i32, _: i32, _: i32, _: i32, _: u32) {}
        fn set_foreground_window(&self, hwnd: isize) -> bool {
            self.0.borrow_mut().foreground = hwnd;
            true
        }
        fn press_keys(&self, _keys: &[u8]) {}
        fn set_win_event_hook(&self, min_event: u32, max_event: u32) -> isize {
            let mut st = self.0.borrow_mut();
            let id = (min_event as isize) * 10 + max_event as isize;
            st.hooks.push(id);
            id
        }
        fn unhook_win_event(&self, hook: isize) {
            self.0.borrow_mut().hooks.retain(|h| *h != hook);
        }
        fn local_time(&self) -> (u16, u16, u16, u16, u16, u16, u16) {
            (2026, 12, 5, 18, 11, 22, 33)
        }
        fn cursor_pos(&self) -> macdock_native::Point {
            macdock_native::Point { x: 960, y: 1079 }
        }
        fn monitors(&self) -> Vec<macdock_native::MonitorRaw> {
            let area = macdock_native::Rect {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            };
            vec![macdock_native::MonitorRaw {
                bounds: area,
                work: area,
                primary: true,
                dpi_x: 96,
            }]
        }
        fn primary_work(&self) -> (i32, i32, i32, i32, f32) {
            (0, 0, 1920, 1080, 1.0)
        }
        fn log_error(&self, _: &str, _: &str) {}
        fn write_log(&self, _: &str, file: &str, line: &str) {
            if file == "barra-tareas.txt" {
                self.0.borrow_mut().logs.push(line.to_owned());
            }
        }
    }

    fn fake_app(fake: &Fake) -> isize {
        let h = fake.add("Chrome_WidgetWin_1", true, Some("\\\\.\\DISPLAY1"));
        fake.set_foreground(h);
        h
    }

    #[test]
    fn trace_reports_real_visibility_from_backend_only_when_enabled() {
        let fake = Fake::new();
        let tray = fake.add("Shell_TrayWnd", true, None);
        let mut runtime = TaskbarRuntime::with_backend(fake.clone(), "", true);
        runtime.trace_win_event(3, tray);
        assert!(fake.0.borrow().logs.is_empty());
        let original = fake.appbar_state(tray);
        runtime.setup(false, false);
        runtime.trace_dir = Some(PathBuf::from("datos-aislados"));
        runtime.trace_win_event(3, tray);
        assert!(fake
            .0
            .borrow()
            .logs
            .iter()
            .any(|line| line.contains("WinEvent=0x0003") && line.contains("true")));
        assert_eq!(fake.appbar_state(tray), original);
        assert!(fake.is_visible(tray));
        runtime.apply_policy(true, false, false);
        runtime.trace_win_event(3, tray);
        runtime.restore();
        let state = fake.0.borrow();
        assert!(state
            .logs
            .iter()
            .any(|line| line.contains("WinEvent=0x0003") && line.contains("false")));
        assert!(state
            .logs
            .iter()
            .any(|line| line.contains("visible_leído=true")));
    }

    #[test]
    fn fake_policy_hides_and_restores_like_saved_state() {
        let fake = Fake::new();
        let tray = fake.add("Shell_TrayWnd", true, Some("\\\\.\\DISPLAY1"));
        let _app = fake_app(&fake);
        let mut rt = TaskbarRuntime::with_backend(fake.clone(), "mem", true);
        rt.setup(true, false);
        assert!(!fake.visible(tray));
        assert_eq!(fake.window(tray).unwrap().appbar & 1, 1);
        let marker = fake.marker(&rt.marker_path()).unwrap();
        assert!(marker.contains("A|1"));
        assert_eq!(fake.0.borrow().hooks.len(), 2);
        rt.restore();
        assert!(fake.visible(tray));
        assert_eq!(fake.window(tray).unwrap().appbar & 1, 0);
        assert!(fake.marker(&rt.marker_path()).is_none());
        assert!(fake.0.borrow().hooks.is_empty());
    }

    #[test]
    fn fake_show_event_hides_taskbar_again() {
        let fake = Fake::new();
        let tray = fake.add("Shell_TrayWnd", true, Some("\\\\.\\DISPLAY1"));
        let _app = fake_app(&fake);
        let mut rt = TaskbarRuntime::with_backend(fake.clone(), "mem", true);
        rt.setup(true, false);
        fake.set_visible(tray, true);
        rt.visibility_event(EVENT_OBJECT_SHOW, tray, true, false, false);
        assert!(!fake.visible(tray));
    }

    #[test]
    fn fake_delayed_hide_event_reconciles_visible_tray() {
        let fake = Fake::new();
        let tray = fake.add("Shell_TrayWnd", true, Some("\\\\.\\DISPLAY1"));
        let _app = fake_app(&fake);
        let mut rt = TaskbarRuntime::with_backend(fake.clone(), "mem", true);
        rt.setup(true, false);
        fake.set_visible(tray, true);
        rt.visibility_event(EVENT_OBJECT_HIDE, tray, true, false, false);
        assert!(!fake.visible(tray));
    }

    #[test]
    fn fake_start_menu_blocks_until_foreground_event() {
        let fake = Fake::new();
        let tray = fake.add("Shell_TrayWnd", true, Some("\\\\.\\DISPLAY1"));
        let _app = fake_app(&fake);
        let mut rt = TaskbarRuntime::with_backend(fake.clone(), "mem", true);
        rt.setup(true, false);
        let start = fake.add(
            "XamlExplorerHostIslandWindow",
            true,
            Some("\\\\.\\DISPLAY1"),
        );
        fake.set_foreground(start);
        fake.set_visible(tray, true);
        rt.visibility_event(EVENT_OBJECT_SHOW, tray, true, false, false);
        assert!(
            fake.visible(tray),
            "la barra no se oculta con Inicio abierto"
        );
        let _other = fake_app(&fake);
        rt.on_foreground_event(true, false, false);
        assert!(
            !fake.visible(tray),
            "al salir de Inicio se oculta sin esperar 1 s"
        );
    }

    #[test]
    fn fake_live_toggle_hide_taskbar_applies_and_restores() {
        let fake = Fake::new();
        let tray = fake.add("Shell_TrayWnd", true, Some("\\\\.\\DISPLAY1"));
        let _app = fake_app(&fake);
        let mut rt = TaskbarRuntime::with_backend(fake.clone(), "mem", true);
        rt.setup(false, false);
        assert!(fake.visible(tray));
        rt.apply_config(true, false, false, false);
        assert!(!fake.visible(tray));
        assert_eq!(fake.window(tray).unwrap().appbar & 1, 1);
        assert!(fake.marker(&rt.marker_path()).is_some());
        rt.apply_config(false, true, false, false);
        assert!(fake.visible(tray));
        assert_eq!(fake.window(tray).unwrap().appbar & 1, 0);
        assert!(fake.marker(&rt.marker_path()).is_none());
        rt.apply_config(true, false, false, false);
        assert!(!fake.visible(tray));
        assert_eq!(fake.window(tray).unwrap().appbar & 1, 1);
        rt.restore();
        assert!(fake.visible(tray));
        assert_eq!(fake.window(tray).unwrap().appbar & 1, 0);
    }

    #[test]
    fn fake_explorer_restart_race_applies_policy_to_new_tray() {
        let fake = Fake::new();
        let old = fake.add("Shell_TrayWnd", true, Some("\\\\.\\DISPLAY1"));
        let _app = fake_app(&fake);
        let mut rt = TaskbarRuntime::with_backend(fake.clone(), "mem", true);
        rt.setup(true, false);
        assert!(!fake.visible(old));
        fake.remove(old);
        rt.on_taskbar_created(true, false, false);
        let new_tray = fake.add("Shell_TrayWnd", true, Some("\\\\.\\DISPLAY1"));
        rt.visibility_event(EVENT_OBJECT_SHOW, new_tray, true, false, false);
        assert!(!fake.visible(new_tray));
        assert_eq!(fake.window(new_tray).unwrap().appbar & 1, 1);
        assert!(fake.marker(&rt.marker_path()).is_some());
        rt.restore();
        assert!(
            fake.visible(new_tray),
            "la barra nueva se restaura al salir"
        );
        assert_eq!(fake.window(new_tray).unwrap().appbar & 1, 0);
        assert!(fake.marker(&rt.marker_path()).is_none());
    }

    #[test]
    fn fake_secondary_monitor_and_display_change_restore_all_trays() {
        let fake = Fake::new();
        let main = fake.add("Shell_TrayWnd", true, Some("\\\\.\\DISPLAY1"));
        let _app = fake_app(&fake);
        let mut rt = TaskbarRuntime::with_backend(fake.clone(), "mem", true);
        rt.setup(true, false);
        let second = fake.add("Shell_SecondaryTrayWnd", true, Some("\\\\.\\DISPLAY2"));
        rt.on_display_change(true, false, false);
        assert!(!fake.visible(main));
        assert!(!fake.visible(second));
        rt.restore();
        assert!(fake.visible(main));
        assert!(fake.visible(second), "la barra secundaria vuelve al salir");
    }

    #[test]
    fn fake_auto_hide_changed_by_windows_is_reapplied_on_show() {
        let fake = Fake::new();
        let tray = fake.add("Shell_TrayWnd", true, Some("\\\\.\\DISPLAY1"));
        let _app = fake_app(&fake);
        let mut rt = TaskbarRuntime::with_backend(fake.clone(), "mem", true);
        rt.setup(true, false);
        fake.set_appbar(tray, 0);
        fake.set_visible(tray, true);
        rt.visibility_event(EVENT_OBJECT_SHOW, tray, true, false, false);
        assert!(!fake.visible(tray));
        assert_eq!(
            fake.window(tray).unwrap().appbar & 1,
            1,
            "reaplica auto-ocultar si Windows lo cambio"
        );
        rt.restore();
    }

    #[test]
    fn fake_fullscreen_blocks_then_exit_reapplies_policy() {
        let fake = Fake::new();
        let tray = fake.add("Shell_TrayWnd", true, Some("\\\\.\\DISPLAY1"));
        let _app = fake_app(&fake);
        let mut rt = TaskbarRuntime::with_backend(fake.clone(), "mem", true);
        rt.setup(true, false);
        fake.set_visible(tray, true);
        rt.update_policy(true, false, true);
        assert!(
            fake.visible(tray),
            "en pantalla completa no se toca la barra"
        );
        rt.on_fullscreen_change(false, true, false);
        assert!(!fake.visible(tray));
        assert_eq!(fake.window(tray).unwrap().appbar & 1, 1);
        rt.restore();
    }

    #[test]
    fn fake_crash_marker_restores_layered_style_and_auto_hide() {
        let fake = Fake::new();
        let tray = fake.add("Shell_TrayWnd", true, Some("\\\\.\\DISPLAY1"));
        fake.set_appbar(tray, 1);
        let mut first = TaskbarRuntime::with_backend(fake.clone(), "mem", true);
        let markers = first.marker_path();
        fake.set_appbar(tray, 0);
        first.marker_auto_hide = true;
        first.begin_tray_invisible(true);
        assert_eq!(fake.window(tray).unwrap().ex & WS_EX_LAYERED, WS_EX_LAYERED);
        assert_eq!(fake.window(tray).unwrap().layered, Some((0, 0, 2)));
        assert!(fake.marker(&markers).unwrap().contains("A|1"));
        assert!(fake.marker(&markers).unwrap().contains("B|"));
        drop(first);
        fake.set_appbar(tray, 1);
        let mut second = TaskbarRuntime::with_backend(fake.clone(), "mem", true);
        second.restore_stale();
        let w = fake.window(tray).unwrap();
        assert_eq!(w.ex, 0x100, "estilo original restaurado");
        assert_eq!(w.layered, None, "sin capa añadida por MacDock");
        assert!(w.visible, "barra visible tras recuperar el marcador");
        assert_eq!(w.appbar & 1, 0, "auto-ocultar original restaurado");
        assert!(fake.marker(&markers).is_none());
    }

    #[test]
    fn fake_restore_keeps_original_auto_hide_enabled_after_explorer_restart() {
        let fake = Fake::new();
        let old = fake.add("Shell_TrayWnd", true, Some("\\\\.\\DISPLAY1"));
        fake.set_appbar(old, 1);
        let _app = fake_app(&fake);
        let mut rt = TaskbarRuntime::with_backend(fake.clone(), "mem", true);
        rt.setup(true, false);
        assert!(!fake.visible(old));
        assert!(
            fake.marker(&rt.marker_path()).is_none(),
            "no cambió auto-ocultar"
        );
        fake.remove(old);
        rt.on_taskbar_created(true, false, false);
        let new_tray = fake.add("Shell_TrayWnd", true, Some("\\\\.\\DISPLAY1"));
        rt.visibility_event(EVENT_OBJECT_SHOW, new_tray, true, false, false);
        assert!(!fake.visible(new_tray));
        assert_eq!(fake.window(new_tray).unwrap().appbar & 1, 1);
        rt.restore();
        assert!(fake.visible(new_tray));
        assert_eq!(
            fake.window(new_tray).unwrap().appbar & 1,
            1,
            "respeta el auto-ocultar que ya tenía Windows"
        );
    }
}
