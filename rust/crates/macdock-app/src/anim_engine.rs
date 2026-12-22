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

#[test]
fn motion_respects_each_disable_reason() {
    assert!(motion_enabled(true, true, false));
    assert!(!motion_enabled(false, true, false));
    assert!(!motion_enabled(true, false, false));
    assert!(!motion_enabled(true, true, true));
}

struct Snapshot {
    meta: SnapshotMeta,
    pixels: Vec<u32>,
    width: i32,
    height: i32,
    bounds: (i32, i32, i32, i32),
    src_surface: Option<LayeredSurface>,
}

struct Overlay {
    canvas: Canvas,
    window: LayeredWindow,
    image: BitmapImage,
    /// Rect de la ventana overlay (para Genie fallback puede ser la unión).
    canvas_rect: (i32, i32, i32, i32),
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
    pending: Option<PendingCapture>,
    last_present: Option<Instant>,
    snapshot: Option<Snapshot>,
    overlays: HashMap<isize, Overlay>,
    previews: HashMap<isize, Overlay>,
    pub fallback_target: (i32, i32),
    pub icon_center: Option<(i32, i32)>,
    pub stats: macdock_render::FrameStats,
    pub log: bool,
}

impl AnimEngine {
    pub fn new(cfg: WindowAnimationConfig) -> Self {
        AnimEngine {
            core: AnimCore::new(cfg),
            pending: None,
            last_present: None,
            snapshot: None,
            overlays: HashMap::new(),
            previews: HashMap::new(),
            fallback_target: (0, 0),
            icon_center: None,
            stats: macdock_render::FrameStats::default(),
            log: false,
        }
    }

    pub fn active_count(&self) -> usize {
        self.core.active_count()
    }

    pub fn wake_ms(&self) -> Option<u64> {
        self.core
            .wake_ms(now_ms())
            .into_iter()
            .chain(self.pending.as_ref().map(|_| 16))
            .min()
    }

    pub fn configure(&mut self, cfg: WindowAnimationConfig) {
        if self.core.cfg != cfg {
            self.destroy_all();
            self.snapshot = None;
            self.core = AnimCore::new(cfg);
        }
    }

    pub fn foreground_changed(&mut self, hwnd: Hwnd) {
        if self.core.needs_foreground_snapshot() {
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
        let Some((_, _, pixels)) = capture::capture_rect_scaled(rect, sw, sh) else {
            return false;
        };
        if looks_blank(&pixels, sw, sh) {
            return false;
        }
        let gen = self.core.generation(hwnd);
        self.snapshot = Some(Snapshot {
            meta: SnapshotMeta {
                hwnd,
                pid,
                at_ms: now_ms(),
                gen,
                width: sw,
                height: sh,
                eligible: true,
                maximized: win32::is_zoomed(hwnd),
            },
            pixels,
            width: sw,
            height: sh,
            bounds: (rect.left, rect.top, bw, bh),
            src_surface: None,
        });
        let snap_meta = self.snapshot.as_ref().unwrap().meta.clone();
        let cmds = self.core.notify_capture(&snap_meta);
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
            at_ms: now_ms(),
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
            let (_, _, pixels) = capture::capture_rect_scaled(rect, width, height)?;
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
                    src_surface: None,
                });
                self.process_commands(cmds);
            }
        }
    }

    fn make_overlay(&self, hwnd: Hwnd, rect: (i32, i32, i32, i32)) -> Option<Overlay> {
        let snap = self.snapshot.as_ref()?;
        if snap.meta.hwnd != hwnd {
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
            WS_EX_TRANSPARENT,
            Box::new(|_, _, _, _| None),
        )?;
        let dc = window.dc()?;
        let canvas = Canvas::from_hdc(dc)?;
        window.show_no_activate();
        Some(Overlay {
            window,
            canvas,
            image,
            canvas_rect: rect,
        })
    }

    fn launch(&mut self, anim: ActiveAnim) {
        let hwnd = anim.hwnd;
        let (rect, fallback) = match anim.kind {
            AnimKind::Genie if anim.genie_fallback => {
                let (x, y, w, h) = anim.bounds;
                let (tx, ty) = anim.genie_target;
                let ux = x.min(tx);
                let uy = y.min(ty);
                let ur = (x + w).max(tx + 1);
                let ub = (y + h).max(ty + 1);
                ((ux, uy, ur - ux, ub - uy), true)
            }
            _ => (anim.bounds, anim.genie_fallback),
        };
        let _ = fallback;
        // Reutiliza la preview si existe (cierre).
        let mut overlay = if let Some(mut preview) = self.previews.remove(&hwnd) {
            preview.canvas_rect = rect;
            preview
        } else {
            match self.make_overlay(hwnd, rect) {
                Some(overlay) => overlay,
                None => return,
            }
        };
        overlay.canvas_rect = rect;
        self.core.register_active(anim);
        self.overlays.insert(hwnd, overlay);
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
                            started_ms: now_ms(),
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
                            started_ms: now_ms(),
                            genie_target: self.icon_center.unwrap_or(self.fallback_target),
                            genie_fallback: self.icon_center.is_none(),
                            bounds: snap.bounds,
                        });
                    }
                }
                AnimCommand::ShowClosePreview(hwnd) => {
                    if let Some(snap) = self.snapshot.clone_meta() {
                        if snap.meta.hwnd == hwnd {
                            if let Some(overlay) = self.make_overlay(hwnd, snap.bounds) {
                                self.draw_full(&overlay, (0, 0, snap.bounds.2, snap.bounds.3));
                                overlay.window.present(snap.bounds.0, snap.bounds.1, 255);
                                self.previews.insert(hwnd, overlay);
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
                            started_ms: now_ms(),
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
            // SnapshotSizeMatches con placement: restauraría maximizado solo
            // si la captura también lo estaba.
            snap.meta.maximized
        } else {
            win32::get_window_rect(hwnd).is_some_and(|r| {
                r.right - r.left == snap.bounds.2 && r.bottom - r.top == snap.bounds.3
            })
        };
        if let Err(reason) = snapshot_clone_decision(
            Some(&snap.meta),
            hwnd,
            0,
            now_ms(),
            self.core.generation(hwnd),
            Some(live_pid),
            live_size_matches,
        ) {
            self.say(&format!(
                "Anim: minimización omitida hwnd={hwnd} motivo={reason}"
            ));
            return;
        }
        let target = self.icon_center.unwrap_or(self.fallback_target);
        self.launch(ActiveAnim {
            hwnd,
            pid: snap.meta.pid,
            gen: snap.meta.gen,
            kind: AnimKind::Genie,
            started_ms: now_ms(),
            genie_target: target,
            genie_fallback: self.icon_center.is_none(),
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
                    started_ms: now_ms(),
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
        let cmds = self.core.on_event(ev, hwnd, &facts, has_snapshot, now_ms());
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
        let now = now_ms();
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
            self.draw_frame(hwnd, now);
        }
    }

    fn draw_frame(&mut self, hwnd: isize, now: i64) {
        let started = std::time::Instant::now();
        let Some(anim) = self
            .core
            .active_anims()
            .into_iter()
            .find(|a| a.hwnd == hwnd)
        else {
            return;
        };
        let dur = macdock_dock::window_anims::duration_ms(anim.kind, &self.core.cfg) as i64;
        let t0 = ((now - anim.started_ms) as f32 / dur.max(1) as f32).clamp(0.0, 1.0);
        let bounds = anim.bounds;
        let target = anim.genie_target;
        let fallback = anim.genie_fallback;
        match anim.kind {
            AnimKind::Open | AnimKind::Close => {
                let opening = anim.kind == AnimKind::Open;
                let scale = scale_at(opening, t0);
                let alpha = alpha_at(opening, t0);
                let (sx, sy, sw, sh) = scale_rect(bounds.2, bounds.3, scale);
                if let Some(overlay) = self.overlays.get_mut(&hwnd) {
                    let (ox, oy) = (
                        bounds.0 - overlay.canvas_rect.0,
                        bounds.1 - overlay.canvas_rect.1,
                    );
                    overlay
                        .canvas
                        .clear(0, overlay.canvas_rect.2, overlay.canvas_rect.3);
                    overlay
                        .canvas
                        .graphics()
                        .draw_image_full(&overlay.image, (ox + sx, oy + sy, sw, sh));
                    overlay.window.present(bounds.0, bounds.1, alpha);
                }
            }
            AnimKind::Genie => {
                if fallback {
                    let progress = ease_in_out(t0);
                    let alpha = (255.0 * (1.0 - progress)) as i32 as u8;
                    let scale = 1.0f32 - 0.9 * progress;
                    let w = (bounds.2 as f32 * scale) as i32;
                    let h = (bounds.3 as f32 * scale) as i32;
                    let cx = (bounds.0 as f32 + bounds.2 as f32 / 2.0) * (1.0 - progress)
                        + target.0 as f32 * progress;
                    let cy = (bounds.1 as f32 + bounds.3 as f32 / 2.0) * (1.0 - progress)
                        + target.1 as f32 * progress;
                    if let Some(overlay) = self.overlays.get_mut(&hwnd) {
                        overlay
                            .canvas
                            .clear(0, overlay.canvas_rect.2, overlay.canvas_rect.3);
                        let dx = cx as i32 - overlay.canvas_rect.0 - w / 2;
                        let dy = cy as i32 - overlay.canvas_rect.1 - h / 2;
                        overlay
                            .canvas
                            .graphics()
                            .draw_image_full(&overlay.image, (dx, dy, w.max(1), h.max(1)));
                        overlay
                            .window
                            .present(overlay.canvas_rect.0, overlay.canvas_rect.1, alpha);
                    }
                } else {
                    self.draw_genie_segments(hwnd, bounds, target, ease_in_out(t0), t0);
                }
            }
        }
        self.stats.push(started.elapsed().as_secs_f64() * 1000.0);
    }

    fn draw_genie_segments(
        &mut self,
        hwnd: isize,
        bounds: (i32, i32, i32, i32),
        target: (i32, i32),
        ease: f32,
        t: f32,
    ) {
        // Fuente DC desde los píxeles del snapshot (StretchBlt por segmento).
        let src_ready = {
            let Some(snap) = self.snapshot.as_mut() else {
                return;
            };
            if snap.src_surface.is_none() {
                snap.src_surface =
                    capture::surface_from_argb(snap.width, snap.height, &snap.pixels.to_vec());
            }
            snap.src_surface.is_some()
        };
        if !src_ready {
            return;
        }
        let (overlay_dc, src_dc, snap_w, snap_h) = {
            let snap = self.snapshot.as_ref().unwrap();
            let src_dc = snap.src_surface.as_ref().unwrap().dc();
            let Some(overlay) = self.overlays.get(&hwnd) else {
                return;
            };
            let Some(dc) = overlay.window.dc() else {
                return;
            };
            (dc, src_dc, snap.width, snap.height)
        };
        let rel_target = (target.0 - bounds.0, target.1 - bounds.1);
        let seg_h = snap_h as f32 / GENIE_SEGMENTS as f32;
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
            capture::stretch_blt(
                overlay_dc,
                (x as i32, y as i32, w.max(1.0) as i32, h.max(1.0) as i32),
                src_dc,
                (0, (i as f32 * seg_h) as i32, snap_w, seg_h.ceil() as i32),
            );
        }
        let alpha = genie_alpha(t);
        if let Some(overlay) = self.overlays.get(&hwnd) {
            overlay.window.present(bounds.0, bounds.1, alpha);
        }
    }

    pub fn overlay_hwnds(&self) -> Vec<isize> {
        self.overlays.keys().copied().collect()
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
                started_ms: now_ms(),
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
