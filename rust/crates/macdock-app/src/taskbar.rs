//! Barra de tareas de Windows (`HideTaskbar` de `Dock.cs:4948-5173` y
//! `5615-5737`): política de auto-ocultar, ocultado/restauración con
//! `taskbar.marker` v3, vigía WinEvent y evento `TaskbarCreated`.

use macdock_native::win32;
use std::path::PathBuf;
use std::time::Instant;

const GWL_EXSTYLE: i32 = -20;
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

fn is_tray_foreground(hwnd: isize, cls: &str) -> bool {
    if is_tray_focus_class(cls) {
        return true;
    }
    if cls != "Windows.UI.Core.CoreWindow"
        && cls != "Windows.UI.Composition.DesktopWindowContentBridge"
    {
        return false;
    }
    let pid = win32::window_process_id(hwnd);
    let name = win32::process_path(pid)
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

pub struct TaskbarRuntime {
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
}

impl TaskbarRuntime {
    pub fn new(data_dir: &str, active: bool) -> Self {
        Self {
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
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    fn marker_path(&self) -> PathBuf {
        self.data_dir.join("taskbar.marker")
    }

    fn log(&self, text: &str) {
        crate::log_error(&self.data_dir.to_string_lossy(), text);
    }

    fn refresh_tray_cache(&mut self) {
        self.tray_main = macdock_native::find_window(Some("Shell_TrayWnd"), None).unwrap_or(0);
        self.tray_all.clear();
        if self.tray_main != 0 {
            self.tray_all.push(self.tray_main);
        }
        let mut extra = Vec::new();
        win32::enum_windows(|h| {
            if win32::class_name(h) == "Shell_SecondaryTrayWnd" {
                extra.push(h);
            }
            true
        });
        self.tray_all.extend(extra);
        self.cache_ready = true;
    }

    fn tray_cache_valid(&self) -> bool {
        if !self.cache_ready {
            return false;
        }
        if self.tray_main != 0 && !win32::is_window(self.tray_main) {
            return false;
        }
        self.tray_all.iter().all(|&t| win32::is_window(t))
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
        macdock_native::write_marker_file(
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
                crate::write_log_file(&self.data_dir.to_string_lossy(), "error.log", &line);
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
        let (_, _, _, _, hh, mm, ss) = win32::local_time();
        let fg = win32::foreground_window();
        let fg_cls = if fg == 0 {
            "-".to_string()
        } else {
            win32::class_name(fg)
        };
        let cursor = macdock_native::cursor_pos();
        let edge = macdock_native::monitors()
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
        if !path.exists() {
            return;
        }
        let Ok(txt) = std::fs::read_to_string(&path) else {
            return;
        };
        let tray = macdock_native::find_window(Some("Shell_TrayWnd"), None).unwrap_or(0);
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
            if let Some(d) = win32::monitor_device_of(t) {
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
                    win32::set_window_long_ptr(h, GWL_EXSTYLE, st.ex);
                    if !st.added_layered {
                        win32::set_layered_window_attributes(h, st.cr_key, st.alpha, st.flags);
                    }
                }
                MarkerLine::Position { idx, left, top } => {
                    if *idx < 0 {
                        ok = false;
                        continue;
                    }
                    if let Some(&h) = usize::try_from(*idx).ok().and_then(|i| trays.get(i)) {
                        win32::set_window_pos(
                            h,
                            0,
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
        win32::show_window(tray, SW_SHOW);
        if restore_auto_hide {
            let state = win32::appbar_state(tray);
            win32::appbar_set_state(tray, state & !1);
        }
        self.marker_auto_hide = false;
        if ok {
            let _ = std::fs::remove_file(&path);
        } else {
            self.log(
                "taskbar.marker: restauracion incompleta; el marker se conserva para reintentar",
            );
        }
    }

    /// Restaura exactamente lo guardado; idempotente.
    fn restore_tray_hiding(&mut self) {
        if self.styles.is_empty() {
            return;
        }
        let styles = std::mem::take(&mut self.styles);
        for st in styles {
            if !win32::is_window(st.hwnd) {
                continue;
            }
            win32::set_window_long_ptr(st.hwnd, GWL_EXSTYLE, st.ex);
            if !st.added_layered {
                win32::set_layered_window_attributes(st.hwnd, st.cr_key, st.alpha, st.flags);
            }
        }
        self.write_marker();
    }

    pub fn apply_policy(&mut self, hide_taskbar: bool, diag: bool, full_app: bool) {
        if !self.active || !hide_taskbar || self.restored {
            return;
        }
        let trays = self.trays();
        if self.tray_main == 0 {
            return;
        }
        let state = win32::appbar_state(self.tray_main);
        if !self.have_saved_state {
            self.saved_auto_hide = state & 1 != 0;
            self.have_saved_state = true;
        }
        for tray in trays {
            if !self.original_visibility.iter().any(|(h, _)| *h == tray) {
                self.original_visibility
                    .push((tray, win32::is_window_visible(tray)));
            }
        }
        if state & 1 == 0 {
            if !self.saved_auto_hide {
                self.marker_auto_hide = true;
                self.write_marker();
            }
            win32::appbar_set_state(self.tray_main, state | 1);
        }
        self.hide_taskbar_if_shown(hide_taskbar, diag, full_app);
    }

    pub fn update_policy(&mut self, hide_taskbar: bool, diag: bool, full_app: bool) {
        if !self.active || !hide_taskbar || self.restored {
            return;
        }
        self.hide_taskbar_if_shown(hide_taskbar, diag, full_app);
    }

    fn hide_taskbar_if_shown(&mut self, hide_taskbar: bool, diag: bool, full_app: bool) {
        if !self.active || !hide_taskbar || self.restored {
            return;
        }
        let mut blocked = full_app;
        let mut focus_checked = false;
        let trays = self.trays();
        for tray in trays {
            if !win32::is_window_visible(tray) {
                self.log_tray_visible(tray, false, None, diag);
                continue;
            }
            self.log_tray_visible(tray, true, None, diag);
            if !blocked && !focus_checked {
                let fg = win32::foreground_window();
                let fcls = if fg != 0 {
                    win32::class_name(fg)
                } else {
                    String::new()
                };
                blocked = is_taskbar_window(fg) || is_tray_foreground(fg, &fcls);
                focus_checked = true;
            }
            if !blocked {
                self.hide_tray(tray, diag);
            }
        }
    }

    fn hide_tray(&mut self, tray: isize, diag: bool) {
        if win32::is_window_visible(tray) {
            self.log_tray_visible(tray, true, None, diag);
            win32::show_window(tray, SW_HIDE);
        }
        if !win32::is_window_visible(tray) {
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
        if !self.active || self.restored || !is_taskbar_window(hwnd) {
            return;
        }
        if ev == EVENT_OBJECT_HIDE {
            self.log_tray_visible(hwnd, false, None, diag);
            return;
        }
        if ev != EVENT_OBJECT_SHOW {
            return;
        }
        self.log_tray_visible(hwnd, true, Some("SHOW"), diag);
        self.ensure_trays();
        if !self.tray_all.contains(&hwnd) {
            self.refresh_tray_cache();
            self.apply_policy(hide_taskbar, diag, full_app);
        }
        if !win32::is_window_visible(hwnd) {
            self.log_tray_visible(hwnd, false, None, diag);
            return;
        }
        self.update_policy(hide_taskbar, diag, full_app);
    }

    pub fn on_taskbar_created(&mut self, hide_taskbar: bool, diag: bool, full_app: bool) {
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
        if !self.have_saved_state {
            return;
        }
        let main = macdock_native::find_window(Some("Shell_TrayWnd"), None).unwrap_or(0);
        if main != 0 {
            let state = win32::appbar_state(main);
            let original = if self.saved_auto_hide {
                state | 1
            } else {
                state & !1
            };
            if state != original {
                win32::appbar_set_state(main, original);
            }
            if (win32::appbar_state(main) & 1) != (original & 1) {
                self.log("No se pudo restaurar el auto-ocultamiento de Windows.");
            }
        }
        let visibility = std::mem::take(&mut self.original_visibility);
        for (h, was_visible) in visibility {
            if win32::is_window(h) && win32::is_window_visible(h) != was_visible {
                win32::show_window(h, if was_visible { SW_SHOWNA } else { SW_HIDE });
                if win32::is_window_visible(h) != was_visible {
                    self.log("No se pudo restaurar la visibilidad de la barra de tareas.");
                }
            }
        }
        if main != 0 && self.marker_auto_hide {
            self.marker_auto_hide = false;
            self.write_marker();
        }
    }

    /// Arranque del runtime real (`SetupTaskbar` + `WinWatch.Add`).
    pub fn setup(&mut self, hide_taskbar: bool, diag: bool) {
        if !self.active {
            return;
        }
        self.restore_stale();
        self.apply_policy(hide_taskbar, diag, false);
        if hide_taskbar {
            self.event_hook = win32::set_win_event_queue_hook(EVENT_OBJECT_SHOW, EVENT_OBJECT_HIDE);
        }
    }

    /// Cierre normal (`SafeRestore`: estilos, política y hook).
    pub fn restore(&mut self) {
        if !self.active || self.restored {
            return;
        }
        self.restored = true;
        self.restore_tray_hiding();
        self.restore_taskbar_policy();
        if self.event_hook != 0 {
            win32::unhook_win_event(self.event_hook);
            self.event_hook = 0;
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
    }
}
