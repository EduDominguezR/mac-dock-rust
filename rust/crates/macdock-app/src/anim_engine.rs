//! Motor de animaciones en tiempo real (Ola A): captura del primer
//! plano, overlays en capa click-through y ticks de 16 ms solo mientras
//! hay animaciones (sin timers en reposo, como el original). Consume el
//! núcleo puro `macdock-dock::window_anims`; sin `unsafe` aquí.

use macdock_dock::animations::{
    alpha_at, ease_in_out, scale_at, scale_rect, WindowAnimationConfig,
};
use macdock_dock::window_anims::{
    capture_size, evaluate_window, genie_alpha, looks_blank, snapshot_clone_decision, ActiveAnim,
    AnimCommand, AnimCore, AnimKind, SnapshotMeta, WindowFacts,
};
use macdock_native::gdiplus::BitmapImage;
use macdock_native::window::LayeredWindow;
use macdock_native::{capture, dwm, win32, Hwnd, LayeredSurface};
use macdock_render::canvas::Canvas;
use std::collections::HashMap;
use std::sync::{mpsc, Arc};
use std::time::{Instant, SystemTime};

const WS_EX_TRANSPARENT: u32 = 0x20;
const WS_EX_TOPMOST: u32 = 0x08;
const GENIE_SEGMENTS: i32 = 30;

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub(crate) fn motion_allowed(cfg: &macdock_core::Config) -> bool {
    motion_allowed_for(cfg.anim_ventanas, cfg.app_nap)
}

pub(crate) fn motion_allowed_for(animations: bool, app_nap: bool) -> bool {
    motion_enabled(
        animations,
        win32::client_area_animation(),
        app_nap
            && macdock_native::sys::system_battery()
                .is_some_and(|(_, charging, present)| present && !charging),
    )
}

fn motion_enabled(animations: bool, system_motion: bool, battery_saver: bool) -> bool {
    animations && system_motion && !battery_saver
}

fn capture_pixels(rect: macdock_native::Rect, width: i32, height: i32) -> Option<Vec<u32>> {
    let (_, _, mut pixels) = capture::capture_rect_scaled(rect, width, height)?;
    // El cuarto byte de una captura BI_RGB no contiene alfa de pantalla.
    for pixel in &mut pixels {
        *pixel |= 0xff00_0000;
    }
    Some(pixels)
}

fn travel_bounds((x, y, w, h): (i32, i32, i32, i32), (tx, ty): (i32, i32)) -> (i32, i32, i32, i32) {
    let left = x.min(tx.saturating_sub(w / 2));
    let top = y.min(ty.saturating_sub(h / 2));
    let right = x.saturating_add(w).max(tx.saturating_add(w / 2 + 1));
    let bottom = y.saturating_add(h).max(ty.saturating_add(h / 2 + 1));
    (
        left,
        top,
        right.saturating_sub(left),
        bottom.saturating_sub(top),
    )
}

fn toward_icon(
    (x, y, w, h): (i32, i32, i32, i32),
    (tx, ty): (i32, i32),
    progress: f64,
) -> (i32, i32, i32, i32) {
    let (w, h) = (f64::from(w), f64::from(h));
    let (cx, cy) = (f64::from(x) + w / 2.0, f64::from(y) + h / 2.0);
    let scale = 1.0 - 0.9 * progress;
    let (dw, dh) = (w * scale, h * scale);
    let x = cx + (f64::from(tx) - cx) * progress - dw / 2.0;
    let y = cy + (f64::from(ty) - cy) * progress - dh / 2.0;
    (
        x.round() as i32,
        y.round() as i32,
        dw.round() as i32,
        dh.round() as i32,
    )
}

#[test]
fn motion_respects_each_disable_reason() {
    assert!(motion_enabled(true, true, false));
    assert!(!motion_enabled(false, true, false));
    assert!(!motion_enabled(true, false, false));
    assert!(!motion_enabled(true, true, true));
}

#[test]
fn icon_travel_stays_inside_overlay_at_four_dpi_scales() {
    for scale in [100, 125, 150, 200] {
        let bounds = (-1200, -600, 320 * scale / 100, 240 * scale / 100);
        let target = (-300, 400);
        let (x, y, w, h) = travel_bounds(bounds, target);
        assert_eq!(toward_icon(bounds, target, 0.0), bounds);
        let end = toward_icon(bounds, target, 1.0);
        assert!((end.0 + end.2 / 2 - target.0).abs() <= 1);
        assert!((end.1 + end.3 / 2 - target.1).abs() <= 1);
        for step in 0..=20 {
            let (l, t, dw, dh) = toward_icon(bounds, target, f64::from(step) / 20.0);
            assert!(l >= x && t >= y && l + dw <= x + w && t + dh <= y + h);
        }
    }
}

struct Snapshot {
    meta: SnapshotMeta,
    pixels: Vec<u32>,
    width: i32,
    height: i32,
    bounds: (i32, i32, i32, i32),
}

struct Overlay {
    canvas: Canvas,
    window: LayeredWindow,
    image: BitmapImage,
    /// Rect de la ventana overlay (para Genie fallback puede ser la unión).
    canvas_rect: (i32, i32, i32, i32),
    genie_source: Option<(LayeredSurface, i32, i32)>,
    opening_target: Option<(i32, i32)>,
}

struct CapturedPixels {
    meta: SnapshotMeta,
    rect: macdock_native::Rect,
    pixels: Vec<u32>,
}

struct PendingCapture {
    hwnd: Hwnd,
    rx: mpsc::Receiver<Option<CapturedPixels>>,
    _active: Arc<()>,
    expires: Instant,
}

pub struct AnimEngine {
    core: AnimCore,
    clock: Instant,
    pending: Option<PendingCapture>,
    last_present: Option<Instant>,
    snapshot: Option<Snapshot>,
    overlays: HashMap<isize, Overlay>,
    previews: HashMap<isize, Overlay>,
    pub fallback_target: (i32, i32),
    icon_target: Option<(Hwnd, (i32, i32))>,
    pub stats: macdock_render::FrameStats,
    pub log: bool,
}

impl AnimEngine {
    pub fn new(cfg: WindowAnimationConfig) -> Self {
        AnimEngine {
            core: AnimCore::new(cfg),
            clock: Instant::now(),
            pending: None,
            last_present: None,
            snapshot: None,
            overlays: HashMap::new(),
            previews: HashMap::new(),
            fallback_target: (0, 0),
            icon_target: None,
            stats: macdock_render::FrameStats::default(),
            log: false,
        }
    }

    pub fn active_count(&self) -> usize {
        self.core.active_count()
    }

    pub fn wake_ms(&self) -> Option<u64> {
        self.core
            .wake_ms(self.elapsed_ms())
            .into_iter()
            .chain(self.pending.as_ref().map(|_| 16))
            .min()
    }

    fn elapsed_ms(&self) -> i64 {
        self.clock.elapsed().as_millis() as i64
    }

    pub fn configure(&mut self, cfg: WindowAnimationConfig) -> bool {
        if self.core.cfg == cfg {
            return false;
        }
        self.destroy_all();
        self.snapshot = None;
        self.icon_target = None;
        self.core = AnimCore::new(cfg);
        true
    }

    pub fn set_target(&mut self, hwnd: Hwnd, center: Option<(i32, i32)>) {
        if center.is_some() || self.icon_target.is_some_and(|(id, _)| id == hwnd) {
            self.icon_target = center.map(|center| (hwnd, center));
        }
    }

    fn icon_center(&self, hwnd: Hwnd) -> Option<(i32, i32)> {
        self.icon_target
            .filter(|(id, _)| *id == hwnd)
            .map(|(_, point)| point)
    }

    pub fn foreground_changed(&mut self, hwnd: Hwnd) {
        if self.core.needs_foreground_snapshot() || self.core.has_pending_open(hwnd) {
            self.request_capture(hwnd);
        }
    }

    fn say(&self, text: &str) {
        if self.log {
            macdock_native::win32::console_println(text);
        }
    }

    fn facts_for(&self, hwnd: Hwnd) -> WindowFacts {
        let rect = win32::get_window_rect(hwnd);
        let (x, y, w, h) = rect
            .map(|r| (r.left, r.top, r.right - r.left, r.bottom - r.top))
            .unwrap_or((0, 0, 0, 0));
        let pid = win32::window_process_id(hwnd);
        let monitor = macdock_native::monitors().into_iter().find(|m| {
            m.bounds.left <= x && x < m.bounds.right && m.bounds.top <= y && y < m.bounds.bottom
        });
        WindowFacts {
            is_window: win32::is_window(hwnd),
            class: win32::class_name(hwnd),
            visible: win32::is_window_visible(hwnd),
            iconic: win32::is_iconic(hwnd),
            is_root: win32::get_ancestor(hwnd, 2) == hwnd,
            ex_style: win32::get_window_long_ptr(hwnd, -20) as i32,
            style: win32::get_window_long_ptr(hwnd, -16) as i32,
            has_owner: win32::window_owner(hwnd).is_some(),
            pid,
            my_pid: std::process::id(),
            process_path: win32::process_path(pid).unwrap_or_default(),
            cloaked: dwm::dwm_get_window_attribute_i32(hwnd, 14).unwrap_or(0) != 0,
            width: w,
            height: h,
            win_x: x,
            win_y: y,
            monitor: monitor.map(|m| {
                (
                    m.bounds.left,
                    m.bounds.top,
                    m.bounds.right,
                    m.bounds.bottom,
                    win32::is_zoomed(hwnd),
                )
            }),
        }
    }

    /// `CaptureWindow` del original. `force` equivale al bypass A1_TEST
    /// (ventana de prueba propia) saltándose las guardas de pid/ruta.
    pub fn capture_foreground(&mut self, hwnd: Hwnd, force: bool) -> bool {
        if !win32::is_window(hwnd) || !win32::is_window_visible(hwnd) || win32::is_iconic(hwnd) {
            return false;
        }
        if dwm::dwm_get_window_attribute_i32(hwnd, 14).unwrap_or(0) != 0 {
            return false;
        }
        let Some(rect) = win32::get_window_rect(hwnd) else {
            return false;
        };
        let bw = rect.right - rect.left;
        let bh = rect.bottom - rect.top;
        if bw <= 0 || bh <= 0 {
            return false;
        }
        let pid = win32::window_process_id(hwnd);
        let meta = if force {
            macdock_dock::window_anims::WinMeta {
                eligible: true,
                ..Default::default()
            }
        } else {
            evaluate_window(&self.facts_for(hwnd))
        };
        if !meta.eligible {
            return false;
        }
        let (sw, sh) = capture_size(bw, bh);
        let Some(pixels) = capture_pixels(rect, sw, sh) else {
            return false;
        };
        if looks_blank(&pixels, sw, sh) {
            return false;
        }
        let gen = self.core.generation(hwnd);
        let meta = SnapshotMeta {
            hwnd,
            pid,
            at_ms: self.elapsed_ms(),
            gen,
            width: sw,
            height: sh,
            eligible: true,
            maximized: win32::is_zoomed(hwnd),
        };
        self.snapshot = Some(Snapshot {
            meta: meta.clone(),
            pixels,
            width: sw,
            height: sh,
            bounds: (rect.left, rect.top, bw, bh),
        });
        let cmds = self.core.notify_capture(&meta);
        self.process_commands(cmds);
        true
    }

    fn request_capture(&mut self, hwnd: Hwnd) {
        if hwnd == 0
            || hwnd != win32::foreground_window()
            || self.pending.as_ref().is_some_and(|p| p.hwnd == hwnd)
        {
            return;
        }
        let facts = self.facts_for(hwnd);
        if !evaluate_window(&facts).eligible {
            return;
        }
        let Some(rect) = win32::get_window_rect(hwnd) else {
            return;
        };
        let (bw, bh) = (rect.right - rect.left, rect.bottom - rect.top);
        let (width, height) = capture_size(bw, bh);
        let meta = SnapshotMeta {
            hwnd,
            pid: facts.pid,
            at_ms: self.elapsed_ms(),
            gen: self.core.generation(hwnd),
            width,
            height,
            eligible: true,
            maximized: win32::is_zoomed(hwnd),
        };
        let active = Arc::new(());
        let alive = Arc::downgrade(&active);
        let expires = Instant::now() + std::time::Duration::from_millis(120);
        let rx = crate::ui_worker::submit(move || {
            if alive.strong_count() == 0
                || Instant::now() >= expires
                || win32::foreground_window() != hwnd
            {
                return None;
            }
            let pixels = capture_pixels(rect, width, height)?;
            if win32::foreground_window() != hwnd
                || win32::get_window_rect(hwnd) != Some(rect)
                || looks_blank(&pixels, width, height)
            {
                return None;
            }
            Some(CapturedPixels { meta, rect, pixels })
        });
        self.pending = Some(PendingCapture {
            hwnd,
            rx,
            _active: active,
            expires,
        });
    }

    fn poll_capture(&mut self) {
        let Some(pending) = self.pending.as_ref() else {
            return;
        };
        if Instant::now() >= pending.expires {
            self.pending = None;
            return;
        }
        let result = match pending.rx.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => None,
        };
        self.pending = None;
        if let Some(CapturedPixels { meta, rect, pixels }) = result {
            let m = &meta;
            if win32::foreground_window() == m.hwnd
                && win32::window_process_id(m.hwnd) == m.pid
                && self.core.generation(m.hwnd) == m.gen
            {
                let cmds = self.core.notify_capture(m);
                self.snapshot = Some(Snapshot {
                    width: meta.width,
                    height: meta.height,
                    bounds: (
                        rect.left,
                        rect.top,
                        rect.right - rect.left,
                        rect.bottom - rect.top,
                    ),
                    meta,
                    pixels,
                });
                self.process_commands(cmds);
            }
        }
    }

    fn make_overlay(&self, hwnd: Hwnd, rect: (i32, i32, i32, i32)) -> Option<Overlay> {
        let snap = self.snapshot.as_ref()?;
        if snap.meta.hwnd != hwnd
            || rect.2 <= 0
            || rect.3 <= 0
            || i64::from(rect.2) * i64::from(rect.3) > 8_500_000
        {
            return None;
        }
        let image = BitmapImage::from_argb_pixels(snap.width, snap.height, &snap.pixels)?;
        let window = LayeredWindow::create_with_ex(
            "MacDockAnimOverlay",
            "",
            rect.0,
            rect.1,
            rect.2.max(1),
            rect.3.max(1),
            WS_EX_TRANSPARENT | WS_EX_TOPMOST,
            Box::new(|_, _, _, _| None),
        )?;
        let dc = window.dc()?;
        let canvas = Canvas::from_hdc(dc)?;
        Some(Overlay {
            window,
            canvas,
            image,
            canvas_rect: rect,
            genie_source: None,
            opening_target: None,
        })
    }

    fn launch(&mut self, mut anim: ActiveAnim) {
        let hwnd = anim.hwnd;
        let opening_target = (anim.kind == AnimKind::Open)
            .then(|| self.icon_center(hwnd))
            .flatten();
        let rect = match anim.kind {
            AnimKind::Genie => travel_bounds(anim.bounds, anim.genie_target),
            _ => opening_target.map_or(anim.bounds, |target| travel_bounds(anim.bounds, target)),
        };
        let mut overlay = if let Some(preview) = self.previews.remove(&hwnd) {
            preview
        } else {
            match self.make_overlay(hwnd, rect) {
                Some(overlay) => overlay,
                None => return,
            }
        };
        overlay.opening_target = opening_target;
        if anim.kind == AnimKind::Genie && !anim.genie_fallback {
            overlay.genie_source = self.snapshot.as_ref().and_then(|snap| {
                capture::surface_from_argb(snap.width, snap.height, &snap.pixels)
                    .map(|surface| (surface, snap.width, snap.height))
            });
            anim.genie_fallback = overlay.genie_source.is_none();
        }
        anim.started_ms = self.elapsed_ms();
        let started_ms = anim.started_ms;
        self.core.register_active(anim);
        self.overlays.insert(hwnd, overlay);
        if self.draw_frame(hwnd, started_ms) {
            if let Some(overlay) = self.overlays.get(&hwnd) {
                overlay.window.show_no_activate();
            }
        } else {
            self.core.cancel_active(hwnd);
            self.overlays.remove(&hwnd);
        }
    }

    fn draw_full(&self, overlay: &Overlay, dst: (i32, i32, i32, i32)) {
        overlay
            .canvas
            .graphics()
            .draw_image_full(&overlay.image, dst);
    }

    fn process_commands(&mut self, cmds: Vec<AnimCommand>) {
        for cmd in cmds {
            match cmd {
                AnimCommand::RequestCapture(hwnd) => {
                    if self.pending.as_ref().is_some_and(|p| p.hwnd == hwnd) {
                        self.pending = None;
                    }
                    self.request_capture(hwnd);
                }
                AnimCommand::ScheduleOpenTimeout(_) | AnimCommand::ScheduleCloseConfirm(_) => {}
                AnimCommand::StartOpen { hwnd, pid, gen } => {
                    if let Some(snap) = self.snapshot.clone_meta() {
                        self.launch(ActiveAnim {
                            hwnd,
                            pid,
                            gen,
                            kind: AnimKind::Open,
                            started_ms: 0,
                            genie_target: (0, 0),
                            genie_fallback: false,
                            bounds: snap.bounds,
                        });
                    }
                }
                AnimCommand::StartGenieRequest(hwnd) => {
                    self.launch_genie(hwnd);
                }
                AnimCommand::StartGenie { hwnd, pid, gen } => {
                    if let Some(snap) = self.snapshot.clone_meta() {
                        self.launch(ActiveAnim {
                            hwnd,
                            pid,
                            gen,
                            kind: AnimKind::Genie,
                            started_ms: 0,
                            genie_target: self.icon_center(hwnd).unwrap_or(self.fallback_target),
                            genie_fallback: self.icon_center(hwnd).is_none(),
                            bounds: snap.bounds,
                        });
                    }
                }
                AnimCommand::ShowClosePreview(hwnd) => {
                    if let Some(snap) = self.snapshot.clone_meta() {
                        if snap.meta.hwnd == hwnd {
                            if let Some(overlay) = self.make_overlay(hwnd, snap.bounds) {
                                self.draw_full(&overlay, (0, 0, snap.bounds.2, snap.bounds.3));
                                if overlay.window.present(snap.bounds.0, snap.bounds.1, 255) {
                                    overlay.window.show_no_activate();
                                    self.previews.insert(hwnd, overlay);
                                }
                            }
                        }
                    }
                }
                AnimCommand::ConfirmCloseNow(hwnd) => {
                    self.confirm_close(hwnd, true);
                }
                AnimCommand::CancelOverlay(hwnd) => {
                    self.overlays.remove(&hwnd);
                    self.previews.remove(&hwnd);
                }
                AnimCommand::StartClose { hwnd, pid, gen } => {
                    if let Some(snap) = self.snapshot.clone_meta() {
                        self.launch(ActiveAnim {
                            hwnd,
                            pid,
                            gen,
                            kind: AnimKind::Close,
                            started_ms: 0,
                            genie_target: (0, 0),
                            genie_fallback: false,
                            bounds: snap.bounds,
                        });
                    }
                }
                AnimCommand::Omit(effect, hwnd, reason) => {
                    self.say(&format!(
                        "Anim: {effect} omitida hwnd={hwnd} motivo={reason}"
                    ));
                }
            }
        }
    }

    fn launch_genie(&mut self, hwnd: Hwnd) {
        let Some(snap) = self.snapshot.clone_meta() else {
            self.say(&format!(
                "Anim: minimización omitida hwnd={hwnd} motivo=sin-captura"
            ));
            return;
        };
        // CloneSnapshot del original: mismo HWND, generación, pid y tamaño.
        let live_pid = win32::window_process_id(hwnd);
        let live_size_matches = if win32::is_iconic(hwnd) {
            win32::window_restore_placement(hwnd).is_some_and(|(rect, maximized)| {
                if maximized {
                    snap.meta.maximized
                } else {
                    !snap.meta.maximized
                        && rect.right - rect.left == snap.bounds.2
                        && rect.bottom - rect.top == snap.bounds.3
                }
            })
        } else {
            win32::get_window_rect(hwnd).is_some_and(|r| {
                r.right - r.left == snap.bounds.2 && r.bottom - r.top == snap.bounds.3
            })
        };
        if let Err(reason) = snapshot_clone_decision(
            Some(&snap.meta),
            hwnd,
            0,
            self.elapsed_ms(),
            self.core.generation(hwnd),
            Some(live_pid),
            live_size_matches,
        ) {
            self.say(&format!(
                "Anim: minimización omitida hwnd={hwnd} motivo={reason}"
            ));
            return;
        }
        let icon = self.icon_center(hwnd);
        let target = icon.unwrap_or_else(|| {
            let (x, y, w, h) = snap.bounds;
            if self.fallback_target != (0, 0) {
                return self.fallback_target;
            }
            macdock_native::monitors()
                .into_iter()
                .find(|m| {
                    m.bounds.left <= x
                        && x < m.bounds.right
                        && m.bounds.top <= y
                        && y < m.bounds.bottom
                })
                .map_or((x + w / 2, y + h), |m| {
                    ((m.work.left + m.work.right) / 2, m.work.bottom - 1)
                })
        });
        self.launch(ActiveAnim {
            hwnd,
            pid: snap.meta.pid,
            gen: snap.meta.gen,
            kind: AnimKind::Genie,
            started_ms: 0,
            genie_target: target,
            genie_fallback: icon.is_none(),
            bounds: snap.bounds,
        });
    }

    fn confirm_close(&mut self, hwnd: Hwnd, _destroyed: bool) {
        if let Some(snap) = self.snapshot.clone_meta() {
            if snap.meta.hwnd == hwnd {
                self.launch(ActiveAnim {
                    hwnd,
                    pid: snap.meta.pid,
                    gen: snap.meta.gen,
                    kind: AnimKind::Close,
                    started_ms: 0,
                    genie_target: (0, 0),
                    genie_fallback: false,
                    bounds: snap.bounds,
                });
            }
        }
    }

    /// Consume WinEvent desde el bucle del Dock.
    pub fn on_event(&mut self, ev: u32, hwnd: Hwnd) {
        use macdock_dock::window_anims::{
            EVENT_CREATE, EVENT_DESTROY, EVENT_HIDE, EVENT_MINIMIZE_END, EVENT_MINIMIZE_START,
            EVENT_SHOW,
        };
        if !self.core.cfg.anim_ventanas {
            return;
        }
        if ev == 0x0003 {
            self.foreground_changed(hwnd);
            return;
        }
        if !matches!(
            ev,
            EVENT_CREATE
                | EVENT_DESTROY
                | EVENT_HIDE
                | EVENT_SHOW
                | EVENT_MINIMIZE_START
                | EVENT_MINIMIZE_END
        ) {
            return;
        }
        if win32::window_process_id(hwnd) == std::process::id() {
            return;
        }
        if self.pending.as_ref().is_some_and(|p| p.hwnd == hwnd)
            && matches!(
                ev,
                macdock_dock::window_anims::EVENT_HIDE | macdock_dock::window_anims::EVENT_DESTROY
            )
        {
            self.pending = None;
        }
        let facts = self.facts_for(hwnd);
        let has_snapshot = self.snapshot.as_ref().is_some_and(|s| s.meta.hwnd == hwnd);
        let cmds = self
            .core
            .on_event(ev, hwnd, &facts, has_snapshot, self.elapsed_ms());
        self.process_commands(cmds);
        if !self.core.already_animating(hwnd) {
            self.overlays.remove(&hwnd);
        }
        if !self.core.has_pending_close(hwnd) {
            self.previews.remove(&hwnd);
        }
    }

    /// Tick del motor (llamar desde el bucle de mensajes a ~16 ms mientras
    /// haya animaciones; sin temporizador si no hay ninguna).
    pub fn tick(&mut self) {
        self.poll_capture();
        let now = self.elapsed_ms();
        let cmds = self.core.tick(now, &|h| !win32::is_window_visible(h));
        self.process_commands(cmds);
        let finished = self.core.finish_elapsed(now, &self.core.cfg.clone());
        for hwnd in finished {
            if let Some(mut overlay) = self.overlays.remove(&hwnd) {
                overlay.window.destroy();
            }
        }
        self.previews
            .retain(|&hwnd, _| self.core.has_pending_close(hwnd));
        if self.overlays.is_empty() {
            self.last_present = None;
            return;
        }
        let frame_at = Instant::now();
        if self
            .last_present
            .is_some_and(|last| frame_at.duration_since(last).as_millis() < 16)
        {
            return;
        }
        self.last_present = Some(frame_at);
        // Dibujar fotogramas de las activas.
        let keys: Vec<isize> = self.overlays.keys().copied().collect();
        for hwnd in keys {
            if !self.draw_frame(hwnd, now) {
                self.core.cancel_active(hwnd);
                self.overlays.remove(&hwnd);
            }
        }
    }

    fn draw_frame(&mut self, hwnd: isize, now: i64) -> bool {
        let started = std::time::Instant::now();
        let Some(anim) = self
            .core
            .active_anims()
            .into_iter()
            .find(|a| a.hwnd == hwnd)
        else {
            return false;
        };
        let dur = macdock_dock::window_anims::duration_ms(anim.kind, &self.core.cfg) as i64;
        let t0 = ((now - anim.started_ms) as f32 / dur.max(1) as f32).clamp(0.0, 1.0);
        let bounds = anim.bounds;
        let target = anim.genie_target;
        let Some(overlay) = self.overlays.get(&hwnd) else {
            return false;
        };
        let (x, y, w, h) = overlay.canvas_rect;
        overlay.canvas.clear(0, w, h);
        let alpha = match anim.kind {
            AnimKind::Open | AnimKind::Close => {
                let opening = anim.kind == AnimKind::Open;
                let (sx, sy, sw, sh) = if let Some(target) = overlay.opening_target {
                    toward_icon(
                        bounds,
                        target,
                        1.0 - f64::from(macdock_dock::animations::ease_out(t0)),
                    )
                } else {
                    let (dx, dy, sw, sh) = scale_rect(bounds.2, bounds.3, scale_at(opening, t0));
                    (bounds.0 + dx, bounds.1 + dy, sw, sh)
                };
                self.draw_full(overlay, (sx - x, sy - y, sw, sh));
                alpha_at(opening, t0)
            }
            AnimKind::Genie => {
                let progress = ease_in_out(t0);
                if anim.genie_fallback {
                    let (sx, sy, sw, sh) = toward_icon(bounds, target, f64::from(progress));
                    self.draw_full(overlay, (sx - x, sy - y, sw, sh));
                    (255.0 * (1.0 - progress)) as u8
                } else {
                    overlay.canvas.graphics().flush();
                    if !Self::draw_genie_segments(overlay, bounds, target, progress) {
                        return false;
                    }
                    genie_alpha(t0)
                }
            }
        };
        overlay.canvas.graphics().flush();
        let presented = overlay.window.present(x, y, alpha);
        self.stats.push(started.elapsed().as_secs_f64() * 1000.0);
        presented
    }

    fn draw_genie_segments(
        overlay: &Overlay,
        bounds: (i32, i32, i32, i32),
        target: (i32, i32),
        ease: f32,
    ) -> bool {
        let Some((source, snap_w, snap_h)) = overlay.genie_source.as_ref() else {
            return false;
        };
        let Some(overlay_dc) = overlay.window.dc() else {
            return false;
        };
        let rel_target = (target.0 - bounds.0, target.1 - bounds.1);
        let offset = (
            bounds.0 - overlay.canvas_rect.0,
            bounds.1 - overlay.canvas_rect.1,
        );
        for i in 0..GENIE_SEGMENTS {
            let (x, y, w, h) = macdock_dock::animations::genie_segment(
                bounds.2,
                bounds.3,
                rel_target.0,
                rel_target.1,
                i,
                GENIE_SEGMENTS,
                ease,
            );
            let y0 = i * snap_h / GENIE_SEGMENTS;
            let y1 = (i + 1) * snap_h / GENIE_SEGMENTS;
            if !capture::stretch_blt(
                overlay_dc,
                (
                    x as i32 + offset.0,
                    y as i32 + offset.1,
                    w.max(1.0) as i32,
                    h.max(1.0) as i32,
                ),
                source.dc(),
                (0, y0, *snap_w, (y1 - y0).max(1)),
            ) {
                return false;
            }
        }
        true
    }

    pub fn overlay_hwnds(&self) -> Vec<isize> {
        self.overlays
            .values()
            .map(|overlay| overlay.window.hwnd())
            .collect()
    }
    pub fn destroy_all(&mut self) {
        self.pending = None;
        self.core.cancel_all();
        for (_, mut overlay) in self.overlays.drain() {
            overlay.window.destroy();
        }
        for (_, mut overlay) in self.previews.drain() {
            overlay.window.destroy();
        }
    }

    // ---- Accesos para la prueba aislada (bypass A1_TEST) ----
    pub fn test_capture(&mut self, hwnd: Hwnd) -> bool {
        self.capture_foreground(hwnd, true)
    }
    pub fn test_start_open(&mut self, hwnd: Hwnd) {
        if let Some(snap) = self.snapshot.clone_meta() {
            self.launch(ActiveAnim {
                hwnd,
                pid: snap.meta.pid,
                gen: snap.meta.gen,
                kind: AnimKind::Open,
                started_ms: 0,
                genie_target: (0, 0),
                genie_fallback: false,
                bounds: snap.bounds,
            });
        }
    }
    pub fn test_start_genie(&mut self, hwnd: Hwnd) {
        self.launch_genie(hwnd);
    }
    pub fn test_start_close(&mut self, hwnd: Hwnd) {
        self.confirm_close(hwnd, true);
    }
}

trait CloneMeta {
    fn clone_meta(&self) -> Option<SnapshotMetaBounds>;
}
#[derive(Clone)]
struct SnapshotMetaBounds {
    meta: SnapshotMeta,
    bounds: (i32, i32, i32, i32),
}
impl CloneMeta for Option<Snapshot> {
    fn clone_meta(&self) -> Option<SnapshotMetaBounds> {
        self.as_ref().map(|s| SnapshotMetaBounds {
            meta: s.meta.clone(),
            bounds: s.bounds,
        })
    }
}
