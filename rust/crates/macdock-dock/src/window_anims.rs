//! Núcleo puro de `WindowAnimations.cs`: elegibilidad de ventana,
//! máquina de estados de eventos (apertura/Genie/cierre), snapshots y
//! parámetros de fotograma. El motor con ventanas reales vive en la app
//! y consume estos comandos; aquí no hay Win32.

use crate::animations::{WindowAnimationConfig, CLOSE_DURATION_MS, OPEN_DURATION_MS};
use std::collections::HashMap;

pub const MAX_CONCURRENT: usize = 2;
pub const OPEN_WAIT_MS: i64 = 120;
pub const PENDING_CLOSE_MS: i64 = 400;
pub const PENDING_MAX_MS: i64 = 3000;
pub const SNAP_MAX_AGE_MS: i64 = 10_000;
pub const SNAP_REFRESH_MS: i64 = 500;
pub const RECENT_MINIMIZE_MS: i64 = 1500;

// Eventos de WinEvent (mismos valores que el original).
pub const EVENT_CREATE: u32 = 0x8000;
pub const EVENT_DESTROY: u32 = 0x8001;
pub const EVENT_SHOW: u32 = 0x8002;
pub const EVENT_HIDE: u32 = 0x8003;
pub const EVENT_MINIMIZE_START: u32 = 0x0016;
pub const EVENT_MINIMIZE_END: u32 = 0x0017;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WinMeta {
    pub eligible: bool,
    pub has_caption: bool,
    pub has_owner: bool,
    pub fullscreen: bool,
    pub popup: bool,
    pub class: String,
    pub reason: String,
}

pub fn is_system_class(cls: &str) -> bool {
    if cls.is_empty() {
        return true;
    }
    matches!(
        cls,
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "NotifyIconOverflowWindow"
            | "Windows.UI.Core.CoreWindow"
            | "#32768"
            | "#32769"
            | "tooltips_class32"
            | "SysShadow"
            | "MultitaskingViewFrame"
            | "XamlExplorerHostIslandWindow"
    ) || cls.to_lowercase().starts_with("tooltip")
}

/// Entradas para `EvaluateWindow` (todo lo que el original consulta).
#[derive(Clone, Debug)]
pub struct WindowFacts {
    pub is_window: bool,
    pub class: String,
    pub visible: bool,
    pub iconic: bool,
    pub is_root: bool,
    pub ex_style: i32,
    pub style: i32,
    pub has_owner: bool,
    pub pid: u32,
    pub my_pid: u32,
    pub process_path: String,
    pub cloaked: bool,
    pub width: i32,
    pub height: i32,
    pub win_x: i32,
    pub win_y: i32,
    pub monitor: Option<(i32, i32, i32, i32, bool)>, // l,t,r,b,zoomed
}

pub const GWL_EXSTYLE: i32 = -20;
pub const GWL_STYLE: i32 = -16;
pub const WS_CAPTION: i32 = 0x00C0_0000;
pub const WS_CHILD: i32 = 0x4000_0000;
pub const WS_POPUP: i32 = i32::MIN;

/// `EvaluateWindow` en el mismo orden y con los mismos motivos.
pub fn evaluate_window(f: &WindowFacts) -> WinMeta {
    let mut meta = WinMeta {
        class: f.class.clone(),
        ..Default::default()
    };
    let reject = |meta: &mut WinMeta, reason: &str| {
        meta.reason = reason.to_string();
        meta.clone()
    };
    if !f.is_window {
        return reject(&mut meta, "no-window");
    }
    if is_system_class(&f.class) {
        return reject(&mut meta, "clase-sistema");
    }
    if !f.visible {
        return reject(&mut meta, "oculta");
    }
    if f.iconic {
        return reject(&mut meta, "minimizada");
    }
    if !f.is_root {
        return reject(&mut meta, "no-raiz");
    }
    if f.ex_style & 0x80 != 0 {
        return reject(&mut meta, "toolwindow");
    }
    if f.ex_style & 0x20 != 0 {
        return reject(&mut meta, "transparente");
    }
    if f.ex_style & 0x0800_0000 != 0 {
        return reject(&mut meta, "noactivate");
    }
    if f.style & WS_CHILD != 0 {
        return reject(&mut meta, "hija");
    }
    meta.has_caption = (f.style & WS_CAPTION) == WS_CAPTION;
    meta.popup = (f.style & WS_POPUP) != 0 && !meta.has_caption;
    if !meta.has_caption {
        return reject(&mut meta, "sin-caption");
    }
    if f.has_owner {
        meta.has_owner = true;
        return reject(&mut meta, "con-dueno");
    }
    if f.pid == 0 {
        return reject(&mut meta, "sin-pid");
    }
    if f.pid == f.my_pid {
        return reject(&mut meta, "propia");
    }
    if f.process_path.is_empty() {
        return reject(&mut meta, "sin-ruta");
    }
    let process_path = f.process_path.to_lowercase();
    if process_path.ends_with("\\macdock.exe") || process_path.ends_with("\\edrionyx.exe") {
        return reject(&mut meta, "macdock");
    }
    if f.cloaked {
        return reject(&mut meta, "cloaked");
    }
    if f.width < 120 || f.height < 80 {
        return reject(&mut meta, &format!("pequena {}x{}", f.width, f.height));
    }
    if let Some((l, t, r, b, zoomed)) = f.monitor {
        meta.fullscreen = f.width >= (r - l) - 2 && f.height >= (b - t) - 2 && !zoomed;
        if meta.fullscreen {
            return reject(&mut meta, "pantalla-completa");
        }
        // mb.Contains(b): la ventana completa dentro del monitor.
        let contains =
            f.win_x >= l && f.win_y >= t && f.win_x + f.width <= r && f.win_y + f.height <= b;
        if !contains {
            return reject(&mut meta, "fuera-monitor");
        }
    }
    meta.eligible = true;
    meta.reason = "ok".to_string();
    meta
}

/// `CaptureSize`: limita a 1920x1080 conservando proporción.
pub fn capture_size(width: i32, height: i32) -> (i32, i32) {
    if width <= 0 || height <= 0 {
        return (1, 1);
    }
    let scale = (1920f64 / width as f64)
        .min(1080f64 / height as f64)
        .min(1.0);
    (
        ((width as f64 * scale) as i32).max(1),
        ((height as f64 * scale) as i32).max(1),
    )
}

/// `LooksBlank`: muestreo 6x6; casi todo negro → en blanco.
pub fn looks_blank(pixels: &[u32], width: i32, height: i32) -> bool {
    if width <= 0 || height <= 0 || pixels.is_empty() {
        return false;
    }
    let mut lit = 0i32;
    let mut total = 0i32;
    for y in 0..6 {
        for x in 0..6 {
            let px = ((x + 1) * width / 7).min(width - 1);
            let py = ((y + 1) * height / 7).min(height - 1);
            let idx = (py * width + px) as usize;
            if idx >= pixels.len() {
                continue;
            }
            let c = pixels[idx];
            let (r, g, b) = ((c >> 16) & 0xFF, (c >> 8) & 0xFF, c & 0xFF);
            total += 1;
            if r + g + b > 24 {
                lit += 1;
            }
        }
    }
    lit * 100 < total * 3
}

#[derive(Clone, Debug, PartialEq)]
pub struct SnapshotMeta {
    pub hwnd: isize,
    pub pid: u32,
    pub at_ms: i64,
    pub gen: i64,
    pub width: i32,
    pub height: i32,
    pub eligible: bool,
    pub maximized: bool,
}

/// Decisión de `CloneSnapshot` (sin copiar aún): Ok o motivo exacto.
pub fn snapshot_clone_decision(
    snap: Option<&SnapshotMeta>,
    hwnd: isize,
    since_ms: i64,
    now_ms: i64,
    live_gen: i64,
    live_pid: Option<u32>,
    size_matches: bool,
) -> Result<SnapshotMeta, &'static str> {
    let Some(snap) = snap else {
        return Err("sin-captura");
    };
    if snap.hwnd != hwnd || snap.at_ms < since_ms || now_ms - snap.at_ms > SNAP_MAX_AGE_MS {
        return Err("sin-captura");
    }
    if !snap.eligible {
        return Err("no-elegible");
    }
    if live_gen != snap.gen {
        return Err("sin-captura");
    }
    if let Some(pid) = live_pid {
        if pid != snap.pid {
            return Err("sin-captura");
        }
        if !size_matches {
            return Err("captura-de-otro-tamaño");
        }
    }
    Ok(snap.clone())
}

/// Alfa del Genie: opaco hasta el 80 %, fundido lineal después.
pub fn genie_alpha(t: f32) -> u8 {
    if t < 0.8 {
        255
    } else {
        (255.0 * (1.0 - (t - 0.8) / 0.2)) as i32 as u8
    }
}

/// Duración según el tipo (las constantes de AnimationShape).
pub fn duration_ms(kind: AnimKind, cfg: &WindowAnimationConfig) -> i32 {
    match kind {
        AnimKind::Open => OPEN_DURATION_MS,
        AnimKind::Close => CLOSE_DURATION_MS,
        AnimKind::Genie => cfg.genie_duration_ms(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimKind {
    Open,
    Genie,
    Close,
}

#[derive(Clone, Debug)]
pub struct ActiveAnim {
    pub hwnd: isize,
    pub pid: u32,
    pub gen: i64,
    pub kind: AnimKind,
    pub started_ms: i64,
    pub genie_target: (i32, i32),
    pub genie_fallback: bool,
    pub bounds: (i32, i32, i32, i32),
}

#[derive(Clone, Debug)]
pub struct PendingOpen {
    pub pid: u32,
    pub gen: i64,
    pub started_ms: i64,
}

#[derive(Clone, Debug)]
pub struct PendingClose {
    pub gen: i64,
    pub pid: u32,
    pub at_ms: i64,
    pub from_hide: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AnimCommand {
    RequestCapture(isize),
    ScheduleOpenTimeout(isize),
    StartOpen {
        hwnd: isize,
        pid: u32,
        gen: i64,
    },
    /// Pedir el inicio de Genie (el runtime aporta snapshot/destino).
    StartGenieRequest(isize),
    StartGenie {
        hwnd: isize,
        pid: u32,
        gen: i64,
    },
    ShowClosePreview(isize),
    ScheduleCloseConfirm(isize),
    ConfirmCloseNow(isize),
    CancelOverlay(isize),
    Omit(&'static str, isize, String),
    StartClose {
        hwnd: isize,
        pid: u32,
        gen: i64,
    },
}

/// Núcleo de estado del manager (sin Win32 ni hilos).
#[derive(Default, Clone, Debug)]
pub struct AnimCore {
    pub cfg: WindowAnimationConfig,
    generations: HashMap<isize, i64>,
    gen_counter: i64,
    active: Vec<ActiveAnim>,
    pending_open: HashMap<isize, PendingOpen>,
    pending_close: HashMap<isize, PendingClose>,
    minimize_start: HashMap<isize, i64>,
}

impl AnimCore {
    pub fn new(cfg: WindowAnimationConfig) -> Self {
        AnimCore {
            cfg,
            generations: HashMap::new(),
            gen_counter: 0,
            active: Vec::new(),
            pending_open: HashMap::new(),
            pending_close: HashMap::new(),
            minimize_start: HashMap::new(),
        }
    }

    pub fn needs_foreground_snapshot(&self) -> bool {
        self.cfg.client_area_animation && (self.cfg.genie_enabled() || self.cfg.cerrar_enabled())
    }

    pub fn has_pending_open(&self, hwnd: isize) -> bool {
        self.pending_open.contains_key(&hwnd)
    }

    pub fn generation(&mut self, hwnd: isize) -> i64 {
        if let Some(g) = self.generations.get(&hwnd) {
            return *g;
        }
        self.gen_counter += 1;
        self.generations.insert(hwnd, self.gen_counter);
        self.gen_counter
    }
    pub fn forget_generation(&mut self, hwnd: isize) {
        self.generations.remove(&hwnd);
    }

    pub fn already_animating(&self, hwnd: isize) -> bool {
        self.active.iter().any(|a| a.hwnd == hwnd)
    }
    pub fn has_slot(&self) -> bool {
        self.active.len() + self.pending_close.len() < MAX_CONCURRENT
    }
    pub fn was_recently_minimized(&self, hwnd: isize, now_ms: i64) -> bool {
        self.minimize_start
            .get(&hwnd)
            .is_some_and(|t| now_ms - t < RECENT_MINIMIZE_MS)
    }
    pub fn any_overlay_active(&self) -> bool {
        !self.active.is_empty() || !self.pending_close.is_empty()
    }
    pub fn active_count(&self) -> usize {
        self.active.len()
    }
    pub fn pending_close_count(&self) -> usize {
        self.pending_close.len()
    }

    pub fn wake_ms(&self, now_ms: i64) -> Option<u64> {
        self.pending_open
            .values()
            .map(|p| p.started_ms.saturating_add(OPEN_WAIT_MS + 1))
            .chain(
                self.pending_close
                    .values()
                    .map(|p| p.at_ms.saturating_add(PENDING_CLOSE_MS)),
            )
            .map(|due| due.saturating_sub(now_ms).max(1) as u64)
            .chain((!self.active.is_empty()).then_some(16))
            .min()
    }

    pub fn has_pending_close(&self, hwnd: isize) -> bool {
        self.pending_close.contains_key(&hwnd)
    }

    fn reopen(&mut self, hwnd: isize) -> Option<AnimCommand> {
        let pending = self.pending_close.remove(&hwnd).is_some();
        let count = self.active.len();
        self.active
            .retain(|a| a.hwnd != hwnd || a.kind == AnimKind::Open);
        (pending || count != self.active.len()).then_some(AnimCommand::CancelOverlay(hwnd))
    }

    fn cancel_pending_close(&mut self, hwnd: isize) {
        self.pending_close.remove(&hwnd);
    }

    /// `HandleShow` (SHOW o MINIMIZEEND ya filtrados por el llamador).
    pub fn handle_show(
        &mut self,
        hwnd: isize,
        pid: u32,
        eligible: bool,
        now_ms: i64,
    ) -> Vec<AnimCommand> {
        if self.already_animating(hwnd) || self.pending_open.contains_key(&hwnd) {
            return Vec::new();
        }
        if !eligible {
            return vec![AnimCommand::Omit("apertura", hwnd, "no-elegible".into())];
        }
        if !self.has_slot() {
            return vec![AnimCommand::Omit("apertura", hwnd, "límite-de-2".into())];
        }
        let gen = self.generation(hwnd);
        self.pending_open.insert(
            hwnd,
            PendingOpen {
                pid,
                gen,
                started_ms: now_ms,
            },
        );
        vec![
            AnimCommand::RequestCapture(hwnd),
            AnimCommand::ScheduleOpenTimeout(hwnd),
        ]
    }

    /// La captura llegó (NotifyCapture): completa la apertura si encaja.
    pub fn notify_capture(&mut self, snap: &SnapshotMeta) -> Vec<AnimCommand> {
        let Some(req) = self.pending_open.get(&snap.hwnd) else {
            return Vec::new();
        };
        if snap.pid != req.pid
            || snap.gen != req.gen
            || !(req.started_ms..=req.started_ms.saturating_add(OPEN_WAIT_MS)).contains(&snap.at_ms)
        {
            return Vec::new();
        }
        let (pid, gen) = (req.pid, req.gen);
        self.pending_open.remove(&snap.hwnd);
        vec![AnimCommand::StartOpen {
            hwnd: snap.hwnd,
            pid,
            gen,
        }]
    }

    /// `HandleMinimize`: registra el inicio y pide Genie si hay snapshot.
    pub fn handle_minimize(&mut self, hwnd: isize, now_ms: i64) -> Vec<AnimCommand> {
        self.minimize_start.insert(hwnd, now_ms);
        self.pending_open.remove(&hwnd);
        let mut commands = Vec::new();
        if self
            .active
            .iter()
            .any(|a| a.hwnd == hwnd && a.kind == AnimKind::Genie)
        {
            return commands;
        }
        let preview = self.pending_close.remove(&hwnd).is_some();
        if self.cancel_active(hwnd) || preview {
            commands.push(AnimCommand::CancelOverlay(hwnd));
        }
        if !self.cfg.genie_enabled() {
            return commands;
        }
        if !self.has_slot() {
            commands.push(AnimCommand::Omit(
                "minimización",
                hwnd,
                "límite-de-2".into(),
            ));
        } else {
            commands.push(AnimCommand::StartGenieRequest(hwnd));
        }
        commands
    }

    /// `HandleHide`: crea el cierre pendiente si procede.
    pub fn handle_hide(
        &mut self,
        hwnd: isize,
        has_snapshot: bool,
        now_ms: i64,
    ) -> Vec<AnimCommand> {
        if !self.cfg.cerrar_enabled()
            || self.was_recently_minimized(hwnd, now_ms)
            || self.already_animating(hwnd)
            || self.pending_close.contains_key(&hwnd)
        {
            return Vec::new();
        }
        if !self.has_slot() {
            return vec![AnimCommand::Omit("cierre", hwnd, "límite-de-2".into())];
        }
        if !has_snapshot {
            return vec![AnimCommand::Omit("cierre", hwnd, "sin-captura".into())];
        }
        let gen = self.generation(hwnd);
        self.pending_close.insert(
            hwnd,
            PendingClose {
                gen,
                pid: 0,
                at_ms: now_ms,
                from_hide: true,
            },
        );
        vec![
            AnimCommand::ShowClosePreview(hwnd),
            AnimCommand::ScheduleCloseConfirm(hwnd),
        ]
    }

    /// `HandleDestroy`: confirma ya si había pendiente (o lo crea con snapshot).
    pub fn handle_destroy(
        &mut self,
        hwnd: isize,
        has_snapshot: bool,
        now_ms: i64,
    ) -> Vec<AnimCommand> {
        self.pending_open.remove(&hwnd);
        self.active
            .retain(|a| !(a.hwnd == hwnd && a.kind != AnimKind::Close));
        let mut cmds = Vec::new();
        if !self.pending_close.contains_key(&hwnd)
            && self.cfg.cerrar_enabled()
            && !self.was_recently_minimized(hwnd, now_ms)
            && has_snapshot
        {
            let gen = self.generation(hwnd);
            self.pending_close.insert(
                hwnd,
                PendingClose {
                    gen,
                    pid: 0,
                    at_ms: now_ms,
                    from_hide: false,
                },
            );
        }
        if self.pending_close.contains_key(&hwnd) {
            cmds.push(AnimCommand::ConfirmCloseNow(hwnd));
        }
        self.forget_generation(hwnd);
        self.minimize_start.remove(&hwnd);
        cmds
    }

    /// `OnWindowEvent` completo (con los hechos que el runtime consulta).
    pub fn on_event(
        &mut self,
        ev: u32,
        hwnd: isize,
        facts: &WindowFacts,
        has_snapshot: bool,
        now_ms: i64,
    ) -> Vec<AnimCommand> {
        if !self.cfg.anim_ventanas || hwnd == 0 {
            return Vec::new();
        }
        if !self.cfg.client_area_animation {
            let omit = match ev {
                EVENT_SHOW | EVENT_MINIMIZE_END if self.cfg.abrir_enabled() => {
                    Some(("apertura", "ClientAreaAnimation=0"))
                }
                EVENT_MINIMIZE_START if self.cfg.genie_enabled() => {
                    Some(("minimización", "ClientAreaAnimation=0"))
                }
                EVENT_HIDE if self.cfg.cerrar_enabled() => {
                    Some(("cierre", "ClientAreaAnimation=0"))
                }
                _ => None,
            };
            return omit
                .map(|(effect, reason)| vec![AnimCommand::Omit(effect, hwnd, reason.into())])
                .unwrap_or_default();
        }
        match ev {
            EVENT_SHOW | EVENT_MINIMIZE_END => {
                let mut cmds: Vec<_> = self.reopen(hwnd).into_iter().collect();
                if !facts.iconic {
                    self.minimize_start.remove(&hwnd);
                }
                if self.cfg.abrir_enabled() {
                    let meta = evaluate_window(facts);
                    cmds.extend(self.handle_show(hwnd, facts.pid, meta.eligible, now_ms));
                }
                cmds
            }
            EVENT_MINIMIZE_START => self.handle_minimize(hwnd, now_ms),
            EVENT_HIDE => {
                self.pending_open.remove(&hwnd);
                if self.cfg.cerrar_enabled() {
                    self.handle_hide(hwnd, has_snapshot, now_ms)
                } else {
                    Vec::new()
                }
            }
            EVENT_DESTROY => self.handle_destroy(hwnd, has_snapshot, now_ms),
            EVENT_CREATE => {
                self.cancel_pending_close(hwnd);
                self.pending_open.remove(&hwnd);
                self.forget_generation(hwnd);
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    /// Tick de expiraciones (aperturas sin captura en 120 ms, cierres a los
    /// 400 ms y consolidación a los 3000 ms). `still_closed` consulta el
    /// runtime si la ventana sigue viva/oculta en la confirmación.
    pub fn tick(&mut self, now_ms: i64, still_closed: &dyn Fn(isize) -> bool) -> Vec<AnimCommand> {
        let mut cmds = Vec::new();
        let expired_open: Vec<isize> = self
            .pending_open
            .iter()
            .filter(|(_, p)| now_ms - p.started_ms > OPEN_WAIT_MS)
            .map(|(h, _)| *h)
            .collect();
        for hwnd in expired_open {
            self.pending_open.remove(&hwnd);
            cmds.push(AnimCommand::Omit(
                "apertura",
                hwnd,
                "sin-captura-en-120ms".into(),
            ));
        }
        let to_confirm: Vec<isize> = self
            .pending_close
            .iter()
            .filter(|(_, p)| now_ms - p.at_ms >= PENDING_CLOSE_MS)
            .map(|(h, _)| *h)
            .collect();
        for hwnd in to_confirm {
            let pc = self.pending_close.remove(&hwnd);
            if let Some(pc) = pc {
                if still_closed(hwnd)
                    && !self.was_recently_minimized(hwnd, now_ms)
                    && !self.already_animating(hwnd)
                    && self.cfg.cerrar_enabled()
                {
                    cmds.push(AnimCommand::StartClose {
                        hwnd,
                        pid: pc.pid,
                        gen: pc.gen,
                    });
                }
            }
        }
        // Consolidación: entradas > PENDING_MAX_MS se descartan.
        self.pending_close
            .retain(|_, p| now_ms - p.at_ms <= PENDING_MAX_MS);
        cmds
    }

    pub fn active_anims(&self) -> Vec<ActiveAnim> {
        self.active.clone()
    }
    pub fn register_active(&mut self, anim: ActiveAnim) {
        self.active.push(anim);
    }
    pub fn cancel_active(&mut self, hwnd: isize) -> bool {
        let n = self.active.len();
        self.active.retain(|a| a.hwnd != hwnd);
        self.active.len() != n
    }
    pub fn finish_elapsed(&mut self, now_ms: i64, cfg: &WindowAnimationConfig) -> Vec<isize> {
        let mut finished = Vec::new();
        self.active.retain(|a| {
            let dur = duration_ms(a.kind, cfg) as i64;
            if now_ms - a.started_ms >= dur {
                finished.push(a.hwnd);
                false
            } else {
                true
            }
        });
        finished
    }
    pub fn cancel_all(&mut self) {
        self.active.clear();
        self.pending_open.clear();
        self.pending_close.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(class: &str) -> WindowFacts {
        WindowFacts {
            is_window: true,
            class: class.into(),
            visible: true,
            iconic: false,
            is_root: true,
            ex_style: 0,
            style: WS_CAPTION | WS_POPUP,
            has_owner: false,
            pid: 4242,
            my_pid: 1111,
            process_path: r"C:\Apps\Algo.exe".into(),
            cloaked: false,
            width: 800,
            height: 600,
            win_x: 10,
            win_y: 10,
            monitor: Some((0, 0, 1920, 1080, false)),
        }
    }

    #[test]
    fn quick_minimize_replaces_open_and_repeated_restore_leaves_no_deadline() {
        let mut core = AnimCore::new(cfg_on());
        let facts = facts("Fixture");
        let hwnd = 7;
        for cycle in 0..300 {
            let start = cycle * 1_000;
            let gen = core.generation(hwnd);
            let active = |kind, started_ms| ActiveAnim {
                hwnd,
                pid: facts.pid,
                gen,
                kind,
                started_ms,
                genie_target: (-100, 900),
                genie_fallback: false,
                bounds: (-550, 50, 500, 400),
            };
            core.register_active(active(AnimKind::Open, start));
            assert_eq!(
                core.on_event(EVENT_MINIMIZE_START, hwnd, &facts, true, start + 10),
                [
                    AnimCommand::CancelOverlay(hwnd),
                    AnimCommand::StartGenieRequest(hwnd)
                ]
            );
            core.register_active(active(AnimKind::Genie, start + 10));
            let restore = core.on_event(EVENT_MINIMIZE_END, hwnd, &facts, true, start + 25);
            assert_eq!(restore.first(), Some(&AnimCommand::CancelOverlay(hwnd)));
            if cycle % 2 == 0 {
                core.on_event(EVENT_DESTROY, hwnd, &facts, false, start + 30);
            }
            core.tick(start + 700, &|_| false);
            assert_eq!(core.active_count(), 0);
            assert_eq!(core.wake_ms(start + 700), None);
        }
    }

    #[test]
    fn evaluate_order_and_reasons() {
        assert!(evaluate_window(&facts("Notepad")).eligible);
        assert_eq!(evaluate_window(&facts("WorkerW")).reason, "clase-sistema");
        assert_eq!(evaluate_window(&facts("")).reason, "clase-sistema");
        let mut f = facts("X");
        f.iconic = true;
        assert_eq!(evaluate_window(&f).reason, "minimizada");
        let mut f = facts("X");
        f.style = WS_POPUP;
        let m = evaluate_window(&f);
        assert_eq!(m.reason, "sin-caption");
        assert!(m.popup);
        let mut f = facts("X");
        f.pid = f.my_pid;
        assert_eq!(evaluate_window(&f).reason, "propia");
        let mut f = facts("X");
        f.process_path = r"C:\MacDock\MacDock.exe".into();
        assert_eq!(evaluate_window(&f).reason, "macdock");
        f.process_path = r"C:\MacDock\Edrionyx.exe".into();
        assert_eq!(evaluate_window(&f).reason, "macdock");
        let mut f = facts("X");
        f.width = 80;
        assert_eq!(evaluate_window(&f).reason, "pequena 80x600");
        let mut f = facts("X");
        f.width = 1920;
        f.height = 1079;
        assert_eq!(evaluate_window(&f).reason, "pantalla-completa");
    }

    #[test]
    fn capture_helpers() {
        assert_eq!(capture_size(3840, 2160), (1920, 1080));
        assert_eq!(capture_size(100, 50), (100, 50));
        let black = vec![0xFF000000u32; 64];
        assert!(looks_blank(&black, 8, 8));
        let mut lit = black.clone();
        lit[10] = 0xFFFFFFFF;
        // 1 de 36 muestras iluminada < 3% → sigue en blanco.
        assert!(looks_blank(&lit, 8, 8));
        let mut bright = vec![0xFFFFFFFFu32; 64];
        assert!(!looks_blank(&bright, 8, 8));
        let _ = &mut bright;
    }

    fn cfg_on() -> WindowAnimationConfig {
        WindowAnimationConfig {
            anim_ventanas: true,
            anim_abrir_scale: true,
            anim_min_genie: true,
            anim_cerrar_scale: true,
            ..Default::default()
        }
    }

    #[test]
    fn reopening_cancels_the_old_overlay_and_idle_has_no_deadline() {
        let hwnd = 100;
        let facts = facts("Normal");
        for cycle in 0..60 {
            let start = cycle * 1_000;
            let mut core = AnimCore::new(cfg_on());
            let gen = core.generation(hwnd);
            core.register_active(ActiveAnim {
                hwnd,
                pid: facts.pid,
                gen,
                kind: AnimKind::Close,
                started_ms: start,
                genie_target: (0, 0),
                genie_fallback: false,
                bounds: (0, 0, 100, 100),
            });
            assert_eq!(core.wake_ms(start), Some(16));
            let events = core.on_event(EVENT_SHOW, hwnd, &facts, false, start + 24);
            assert_eq!(events.first(), Some(&AnimCommand::CancelOverlay(hwnd)));
            assert_eq!(core.active_count(), 0);
            core.tick(start + 500, &|_| true);
            assert_eq!(core.wake_ms(start + 500), None);
        }
    }

    #[test]
    fn show_open_flow() {
        let mut core = AnimCore::new(cfg_on());
        let f = facts("Notepad");
        let cmds = core.on_event(EVENT_SHOW, 100, &f, false, 1000);
        assert!(cmds.contains(&AnimCommand::RequestCapture(100)));
        // La captura llega en plazo → StartOpen.
        let snap = SnapshotMeta {
            hwnd: 100,
            pid: 4242,
            at_ms: 1050,
            gen: core.generation(100),
            width: 800,
            height: 600,
            eligible: true,
            maximized: false,
        };
        let mut stale = snap.clone();
        stale.pid += 1;
        assert!(core.notify_capture(&stale).is_empty());
        stale.pid = snap.pid;
        stale.at_ms = 1121;
        assert!(core.notify_capture(&stale).is_empty());
        let cmds = core.notify_capture(&snap);
        assert_eq!(cmds.len(), 1);
        assert!(matches!(cmds[0], AnimCommand::StartOpen { hwnd: 100, .. }));
        // Sin captura en 120 ms → omisión.
        let mut core = AnimCore::new(cfg_on());
        core.on_event(EVENT_SHOW, 100, &f, false, 1000);
        let cmds = core.tick(1200, &|_| true);
        assert!(cmds
            .iter()
            .any(|c| matches!(c, AnimCommand::Omit("apertura", 100, _))));
    }

    #[test]
    fn minimize_then_hide_is_not_close() {
        let mut core = AnimCore::new(cfg_on());
        let f = facts("Notepad");
        core.on_event(EVENT_MINIMIZE_START, 100, &f, true, 1000);
        // HIDE dentro de 1500 ms del MINIMIZESTART: es Genie, no cierre.
        let cmds = core.on_event(EVENT_HIDE, 100, &f, true, 1200);
        assert!(cmds.is_empty(), "sin comandos: {cmds:?}");
        // Pasados 1500 ms ya no se considera minimización.
        let cmds = core.handle_hide(100, true, 2600);
        assert!(cmds
            .iter()
            .any(|c| matches!(c, AnimCommand::ShowClosePreview(100))));
        // Confirmación a los 400 ms si sigue cerrada.
        let cmds = core.tick(3000, &|_| true);
        assert!(cmds
            .iter()
            .any(|c| matches!(c, AnimCommand::StartClose { hwnd: 100, .. })));
    }

    #[test]
    fn genie_alpha_and_slot_limit() {
        assert_eq!(genie_alpha(0.0), 255);
        assert_eq!(genie_alpha(0.5), 255);
        assert_eq!(genie_alpha(0.8), 255);
        assert_eq!(genie_alpha(0.9), 127);
        assert_eq!(genie_alpha(1.0), 0);
        let mut core = AnimCore::new(cfg_on());
        core.register_active(ActiveAnim {
            hwnd: 1,
            pid: 1,
            gen: 1,
            kind: AnimKind::Open,
            started_ms: 0,
            genie_target: (0, 0),
            genie_fallback: false,
            bounds: (0, 0, 10, 10),
        });
        core.register_active(ActiveAnim {
            hwnd: 2,
            pid: 1,
            gen: 1,
            kind: AnimKind::Close,
            started_ms: 0,
            genie_target: (0, 0),
            genie_fallback: false,
            bounds: (0, 0, 10, 10),
        });
        assert!(!core.has_slot());
        let done = core.finish_elapsed(1000, &cfg_on());
        assert_eq!(done.len(), 2);
        assert!(core.has_slot());
    }

    #[test]
    fn client_area_off_omits() {
        let mut cfg = cfg_on();
        cfg.client_area_animation = false;
        let mut core = AnimCore::new(cfg);
        let f = facts("Notepad");
        let cmds = core.on_event(EVENT_SHOW, 100, &f, false, 0);
        assert_eq!(cmds.len(), 1);
        assert!(
            matches!(&cmds[0], AnimCommand::Omit("apertura", 100, r) if r == "ClientAreaAnimation=0")
        );
    }
}
