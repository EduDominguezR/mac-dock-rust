//! Selector de volumen del Dock y lista de aplicaciones del Centro clásico.

use crate::mixer::{self, CardStatus, Hit, Icons};
use macdock_core::Config;
use macdock_dock::animations::approach;
use macdock_media::volume::{group_sessions, AudioRow, RawSession};
use macdock_native::gdiplus::RectF;
use macdock_native::sys::AudioSessionInfo;
use macdock_native::window::{activate_window, LayeredWindow};
use macdock_native::Rect;
use macdock_render::canvas::Canvas;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

const WM_CLOSE: u32 = 0x0010;
const WM_KEYDOWN: u32 = 0x0100;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_CAPTURECHANGED: u32 = 0x0215;
const INACTIVITY: Duration = Duration::from_secs(3);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AppVolumeTarget {
    Path(String),
    Aumid(String),
    Pid(u32),
}

impl AppVolumeTarget {
    pub(crate) fn rows(&self, cfg: &Config, mut snapshot: Vec<AudioSessionInfo>) -> Vec<AudioRow> {
        if let Self::Pid(pid) = self {
            let mut rows = config_rows(cfg, raw_from_snapshot(snapshot));
            rows.retain(|row| row.pids.contains(pid));
            return rows;
        }
        snapshot.retain(|session| match self {
            Self::Path(path) => {
                !path.is_empty() && session.exe_path.trim().eq_ignore_ascii_case(path)
            }
            Self::Aumid(id) => !id.is_empty() && session.aumid.trim().eq_ignore_ascii_case(id),
            Self::Pid(_) => unreachable!(),
        });
        config_rows(cfg, raw_from_snapshot(snapshot))
    }

    pub(crate) fn apply(&self, row: &AudioRow, level: f32, muted: bool) {
        let (path, aumid) = match self {
            Self::Path(path) => (Some(path.clone()), None),
            Self::Aumid(id) => (None, Some(id.clone())),
            Self::Pid(_) => (None, None),
        };
        macdock_native::sys::set_matching_audio_volume(row.pids.clone(), path, aumid, level, muted);
    }
}

#[derive(Default)]
struct Interaction {
    move_from: Option<(i32, i32)>,
    manual_pos: Option<(i32, i32)>,
    activate: bool,
    capture: Option<bool>,
    snapshot_changed: bool,
}

struct VolState {
    app: Option<(AppVolumeTarget, String)>,
    rows: Vec<AudioRow>,
    generation: u64,
    status: CardStatus,
    deadline: Instant,
    selected: usize,
    scroll: usize,
    light: bool,
    focus: bool,
    closed: bool,
    dirty: bool,
    drag: Option<usize>,
    input: Interaction,
    icons: Icons,
    cfg: Config,
    _lease: Option<macdock_native::audio_service::AudioLease>,
}

fn apply_row(st: &VolState, row: AudioRow, volume: f32, muted: bool) {
    if let Some((target, _)) = &st.app {
        let target = target.clone();
        let _ = crate::ui_worker::submit(move || target.apply(&row, volume, muted));
    } else {
        let _ = crate::ui_worker::submit(move || {
            for pid in row.pids {
                macdock_native::sys::set_audio_session_volume(pid, volume, muted);
            }
        });
    }
}

fn config_rows(cfg: &Config, raw: Vec<RawSession>) -> Vec<AudioRow> {
    group_sessions(
        &raw,
        cfg.volumen_app_agrupar != 0,
        cfg.volumen_app_sistema,
        &cfg.volumen_app_ocultas,
    )
}

fn raw_from_snapshot(snapshot: Vec<macdock_native::sys::AudioSessionInfo>) -> Vec<RawSession> {
    snapshot
        .into_iter()
        .map(|s| RawSession {
            pid: s.pid,
            name: s.name,
            exe_path: s.exe_path,
            aumid: s.aumid,
            volume: s.volume,
            muted: s.muted,
            active: s.active,
        })
        .collect()
}

fn request_rows(st: &mut VolState) {
    st.generation = macdock_native::audio_service::refresh_snapshot();
    st.status = CardStatus::Loading;
    st.deadline = Instant::now() + Duration::from_secs(3);
    st.dirty = true;
}

fn poll_rows(
    st: &mut VolState,
    reply: Option<(u64, Option<Vec<macdock_native::sys::AudioSessionInfo>>)>,
    now: Instant,
) {
    if let Some((generation, rows)) = reply {
        st.generation = generation;
        st.status = if rows.is_some() {
            CardStatus::Ready
        } else {
            CardStatus::Unavailable
        };
        let rows = rows.unwrap_or_default();
        let next = match &st.app {
            Some((target, _)) => target.rows(&st.cfg, rows),
            None => config_rows(&st.cfg, raw_from_snapshot(rows)),
        };
        if let Some(index) = st.drag {
            let still_same = st
                .rows
                .get(index)
                .zip(next.get(index))
                .is_some_and(|(old, new)| old.key == new.key && old.pids == new.pids);
            if !still_same {
                st.drag = None;
                st.input.capture = Some(false);
            }
        }
        st.rows = next;
        st.selected = st.selected.min(st.rows.len().saturating_sub(1));
        ensure_visible(st);
        st.dirty = true;
    } else if st.status == CardStatus::Loading && now >= st.deadline {
        st.status = CardStatus::Unavailable;
        st.dirty = true;
    }
}

fn ensure_visible(st: &mut VolState) {
    mixer::ensure_visible(st.selected, &mut st.scroll, st.rows.len());
}

/// Aplica una tecla de navegación o ajuste sin tocar el hardware:
/// devuelve la fila y el nivel que el llamador debe aplicar.
fn handle_key(st: &mut VolState, key: usize) -> Option<(AudioRow, f32, bool)> {
    st.focus = true;
    if st.rows.is_empty() {
        return None;
    }
    let last = st.rows.len() - 1;
    let mut changed = None;
    match key {
        0x26 => st.selected = st.selected.saturating_sub(1),
        0x28 => st.selected = (st.selected + 1).min(last),
        0x24 => st.selected = 0,
        0x23 => st.selected = last,
        0x21 => st.selected = st.selected.saturating_sub(mixer::VISIBLE),
        0x22 => st.selected = (st.selected + mixer::VISIBLE).min(last),
        0x4D => {
            let row = &mut st.rows[st.selected];
            row.muted = !row.muted;
            changed = Some((row.clone(), row.volume, row.muted));
        }
        0x25 | 0x6D | 0x2D => {
            let row = &mut st.rows[st.selected];
            let v = (row.volume - 0.05).clamp(0.0, 1.0);
            row.volume = v;
            row.muted = false;
            changed = Some((row.clone(), v, false));
        }
        0x27 | 0x6B | 0x2B => {
            let row = &mut st.rows[st.selected];
            let v = (row.volume + 0.05).clamp(0.0, 1.0);
            row.volume = v;
            row.muted = false;
            changed = Some((row.clone(), v, false));
        }
        _ => {}
    }
    ensure_visible(st);
    changed
}

fn card_rect(rows: usize, width: i32, s: f32) -> RectF {
    RectF {
        x: 0.0,
        y: 0.0,
        width: width as f32,
        height: mixer::card_height(rows, s),
    }
}

fn draw_popups(
    canvas: &Canvas,
    st: &VolState,
    size: (i32, i32),
    s: f32,
    glass: Option<&crate::glass_engine::Layer>,
    levels: &[f32],
    output: Option<mixer::OutputDetails<'_>>,
) {
    let (width, max_height) = size;
    canvas.clear(0, width, max_height);
    let card = card_rect(st.rows.len(), width, s);
    mixer::draw_card_for(
        canvas,
        card,
        s,
        st.light,
        &st.rows,
        st.selected,
        st.scroll,
        st.focus,
        st.status,
        &st.icons,
        st.app.as_ref().map(|(target, name)| {
            let (path, aumid) = match target {
                AppVolumeTarget::Path(path) => (path.as_str(), ""),
                AppVolumeTarget::Aumid(id) => ("", id.as_str()),
                AppVolumeTarget::Pid(_) => ("", ""),
            };
            mixer::AppCard {
                name,
                path,
                aumid,
                glass,
                levels,
            }
        }),
        output,
    );
}

pub(crate) fn run_volume_window(
    anchor: Rect,
    light: bool,
    cfg: &Config,
    owner_closed: &dyn Fn() -> bool,
    take_reopen: &dyn Fn() -> bool,
) -> i32 {
    let Some(mut popup) = VolumePopup::open_at(anchor.right, light, cfg, None, Some(anchor)) else {
        return 1;
    };
    loop {
        if owner_closed() {
            break;
        }
        if take_reopen() {
            popup.reopen();
            popup.window.activate();
        }
        if !popup.tick() || !crate::modal_loop::pump(popup.motion.wake().unwrap_or(100)) {
            break;
        }
    }
    0
}

pub(crate) struct VolumePopup {
    canvas: Canvas,
    window: LayeredWindow,
    state: Rc<RefCell<VolState>>,
    x: i32,
    y: i32,
    width: i32,
    max_height: i32,
    scale: f32,
    anchor: Option<Rect>,
    work: Rect,
    glass: Option<Box<crate::glass_engine::Layer>>,
    profile: crate::glass_engine::GlassProfile,
    inactive_at: Instant,
    was_down: bool,
    foreground: macdock_native::Hwnd,
    captured: bool,
    watch: Option<macdock_native::audio_service::SnapshotWatch>,
    motion_enabled: bool,
    motion: crate::panel_motion::PanelMotion,
    frame_at: Instant,
    shown: Option<(i32, i32, i32, u8)>,
    closing: bool,
    levels: Vec<f32>,
    smoothing: bool,
    active: bool,
    output: Option<String>,
    output_rx: Option<std::sync::mpsc::Receiver<Option<String>>>,
    peaks: Vec<u8>,
    peaks_rx: Option<std::sync::mpsc::Receiver<macdock_native::audio_service::SessionPeaks>>,
    peaks_at: Instant,
    #[cfg(feature = "test-harness")]
    hold_for_measurement: bool,
}

fn app_position(icon: Rect, work: Rect, width: i32, height: i32, scale: f32) -> (i32, i32) {
    let gap = (8.0 * scale).round_ties_even() as i32;
    let max_x = (work.right - width).max(work.left);
    let max_y = (work.bottom - height).max(work.top);
    let x = (icon.left + (icon.right - icon.left - width) / 2).clamp(work.left, max_x);
    let above = icon.top - gap - height;
    let below = icon.bottom + gap;
    if above >= work.top {
        (x, above.min(max_y))
    } else if below <= max_y {
        (x, below.max(work.top))
    } else {
        let left = icon.left - gap - width;
        let right = icon.right + gap;
        let side = if left >= work.left { left } else { right };
        (
            side.clamp(work.left, max_x),
            icon.top.clamp(work.top, max_y),
        )
    }
}

impl VolumePopup {
    pub(crate) fn open(
        anchor_x: i32,
        light: bool,
        cfg: &Config,
        app: Option<(AppVolumeTarget, String, Rect)>,
    ) -> Option<Self> {
        Self::open_at(anchor_x, light, cfg, app, None)
    }

    fn open_at(
        anchor_x: i32,
        light: bool,
        cfg: &Config,
        app: Option<(AppVolumeTarget, String, Rect)>,
        panel_anchor: Option<Rect>,
    ) -> Option<Self> {
        let (wl, wt, ww, wh, fallback_scale) = crate::primary_work();
        let fallback = Rect {
            left: wl,
            top: wt,
            right: wl + ww,
            bottom: wt + wh,
        };
        let anchor = app.as_ref().map(|(_, _, anchor)| *anchor);
        let monitor = anchor.or(panel_anchor).and_then(|icon| {
            let x = icon.left + (icon.right - icon.left) / 2;
            let y = icon.top + (icon.bottom - icon.top) / 2;
            macdock_native::monitors().into_iter().find(|m| {
                x >= m.bounds.left && x < m.bounds.right && y >= m.bounds.top && y < m.bounds.bottom
            })
        });
        let (work, scale) = monitor.map_or((fallback, fallback_scale), |m| (m.work, m.scale()));
        let lease =
            (!crate::stability_fixture()).then(macdock_native::audio_service::AudioLease::new);
        let profile = crate::glass_engine::center_profile(cfg);
        let cfg = cfg.clone();
        let generation = if lease.is_some() {
            macdock_native::audio_service::refresh_snapshot()
        } else {
            0
        };
        let status = if lease.is_some() {
            CardStatus::Loading
        } else {
            CardStatus::Ready
        };
        let width = (if app.is_some() { 270.0 } else { 380.0 } * scale) as i32;
        let width = width.min(work.right - work.left);
        let max_height = (mixer::card_height(mixer::VISIBLE, scale).ceil() as i32).max(1);
        let mut x = anchor_x - width;
        let mut y = wt + 8;
        if x < wl + 4 {
            x = wl + 4;
        }
        if x + width > wl + ww - 4 {
            x = wl + ww - width - 4;
        }
        if let Some(icon) = anchor.or(panel_anchor) {
            let height = if panel_anchor.is_some() {
                max_height
            } else {
                mixer::card_height(1, scale).ceil() as i32
            };
            (x, y) = app_position(icon, work, width, height, scale);
        }
        let state = Rc::new(RefCell::new(VolState {
            app: app.map(|(target, name, _)| (target, name)),
            rows: Vec::new(),
            generation,
            status,
            deadline: Instant::now() + Duration::from_secs(3),
            selected: 0,
            scroll: 0,
            light,
            focus: false,
            closed: false,
            dirty: true,
            drag: None,
            input: Interaction::default(),
            icons: Icons::new(),
            cfg,
            _lease: lease,
        }));
        let handler_state = state.clone();
        let window = LayeredWindow::create(
            if anchor.is_some() {
                "MacDockAppVolume"
            } else {
                "MacDockVolume"
            },
            "Volumen por aplicación de EDRIONYX",
            x,
            y,
            width,
            max_height,
            Box::new(move |_, msg, w, l| {
                let mut st = handler_state.try_borrow_mut().ok()?;
                if st.closed
                    && matches!(
                        msg,
                        WM_CLOSE
                            | WM_KEYDOWN
                            | WM_MOUSEMOVE
                            | WM_LBUTTONDOWN
                            | WM_LBUTTONUP
                            | WM_MOUSEWHEEL
                            | macdock_native::audio_service::WM_AUDIO_SNAPSHOT
                    )
                {
                    return Some(0);
                }
                let px = (l & 0xFFFF) as i16 as i32 as f32;
                let py = ((l >> 16) & 0xFFFF) as i16 as i32 as f32;
                match msg {
                    WM_CLOSE => {
                        st.closed = true;
                        Some(0)
                    }
                    0x0006 if st.app.is_none() && w & 0xffff == 0 => {
                        st.closed = true;
                        Some(0)
                    }
                    macdock_native::audio_service::WM_AUDIO_SNAPSHOT => {
                        st.input.snapshot_changed = true;
                        Some(0)
                    }
                    WM_LBUTTONDOWN => {
                        st.dirty = true;
                        let card = card_rect(st.rows.len(), width, scale);
                        if !mixer::inside(card, px, py) {
                            st.closed = true;
                            return Some(0);
                        }
                        st.input.activate = true;
                        st.focus = true;
                        if st.status == CardStatus::Unavailable
                            && mixer::inside(mixer::retry_rect(card, scale), px, py)
                        {
                            request_rows(&mut st);
                            return Some(0);
                        }
                        let hit = mixer::hit(card, px, py, scale, st.rows.len(), st.scroll);
                        match hit {
                            Some(Hit::Close) => st.closed = true,
                            Some(Hit::Mute(idx)) => {
                                st.selected = idx;
                                let row = &mut st.rows[idx];
                                row.muted = !row.muted;
                                let (row, v, m) = (row.clone(), row.volume, row.muted);
                                apply_row(&st, row, v, m);
                            }
                            Some(Hit::Volume(idx, v)) => {
                                st.selected = idx;
                                st.drag = Some(idx);
                                st.input.capture = Some(true);
                                let row = &mut st.rows[idx];
                                row.volume = v;
                                row.muted = false;
                                let row = row.clone();
                                apply_row(&st, row, v, false);
                            }
                            Some(Hit::Row(idx)) => st.selected = idx,
                            None if st.app.is_some() && py < mixer::HEADER_H * scale => {
                                st.input.move_from = Some((px as i32, py as i32));
                                st.input.capture = Some(true);
                            }
                            None => {}
                        }
                        ensure_visible(&mut st);
                        Some(0)
                    }
                    WM_MOUSEMOVE => {
                        if let Some((dx, dy)) = st.input.move_from {
                            let cursor = macdock_native::cursor_pos();
                            st.input.manual_pos = Some((cursor.x - dx, cursor.y - dy));
                            st.dirty = true;
                        }
                        if let Some(idx) = st.drag {
                            if idx >= st.scroll
                                && idx < st.scroll + mixer::VISIBLE
                                && idx < st.rows.len()
                            {
                                let card = card_rect(st.rows.len(), width, scale);
                                let slot = idx - st.scroll;
                                let v = mixer::slider_value(card, slot, px, scale);
                                st.selected = idx;
                                let row = &mut st.rows[idx];
                                row.volume = v;
                                row.muted = false;
                                let row = row.clone();
                                apply_row(&st, row, v, false);
                                st.dirty = true;
                            }
                        }
                        Some(0)
                    }
                    WM_LBUTTONUP => {
                        let slider = st.drag.take().is_some();
                        let card = st.input.move_from.take().is_some();
                        if slider || card {
                            st.input.capture = Some(false);
                        }
                        Some(0)
                    }
                    WM_CAPTURECHANGED => {
                        st.drag = None;
                        st.input.move_from = None;
                        Some(0)
                    }
                    WM_MOUSEWHEEL => {
                        let delta = ((w >> 16) as i16) as i32;
                        st.focus = true;
                        if delta > 0 {
                            st.selected = st.selected.saturating_sub(1);
                        } else if delta < 0 && st.selected + 1 < st.rows.len() {
                            st.selected += 1;
                        }
                        ensure_visible(&mut st);
                        st.dirty = true;
                        Some(0)
                    }
                    WM_KEYDOWN => {
                        st.dirty = true;
                        if w == 0x1B {
                            st.closed = true;
                        } else if w == 0x0D && st.status == CardStatus::Unavailable {
                            request_rows(&mut st);
                        } else if let Some((row, v, m)) = handle_key(&mut st, w) {
                            apply_row(&st, row, v, m);
                        }
                        Some(0)
                    }
                    _ => None,
                }
            }),
        )?;
        let canvas = Canvas::from_hdc(window.dc()?)?;
        let st = state.borrow();
        let classic = st.app.is_none();
        let watch = st
            ._lease
            .is_some()
            .then(|| macdock_native::audio_service::SnapshotWatch::new(window.hwnd()));
        let output_rx = (classic && st._lease.is_some()).then(|| {
            crate::ui_worker::submit(|| {
                macdock_native::sys::audio_outputs()
                    .into_iter()
                    .find(|output| output.default)
                    .map(|output| output.name)
            })
        });
        let motion_enabled = crate::panel_motion::allowed(&st.cfg);
        let mut glass = None;
        if !classic {
            crate::glass_engine::Layer::apply(
                &mut glass,
                &st.cfg,
                macdock_core::glass::Surface::Center,
                window.hwnd(),
            );
        }
        drop(st);
        let now = Instant::now();
        let mut popup = Self {
            canvas,
            window,
            state,
            x,
            y,
            width,
            max_height,
            scale,
            anchor,
            work,
            glass,
            profile,
            inactive_at: Instant::now() + INACTIVITY,
            was_down: mouse_down(),
            foreground: macdock_native::win32::foreground_window(),
            captured: false,
            watch,
            motion_enabled,
            motion: crate::panel_motion::PanelMotion::opening(motion_enabled, 6.0 * scale),
            frame_at: now,
            shown: None,
            closing: false,
            levels: Vec::new(),
            smoothing: false,
            active: false,
            output: classic.then(|| "Salida predeterminada".into()),
            output_rx,
            peaks: Vec::new(),
            peaks_rx: None,
            peaks_at: now,
            #[cfg(feature = "test-harness")]
            hold_for_measurement: anchor.is_some()
                && std::env::var("MACDOCK_TEST_REPOSO").as_deref() == Ok("medicion-selector"),
        };
        popup.tick();
        popup.window.show_no_activate();
        if classic {
            popup.window.activate();
        } else {
            popup.tick();
        }
        Some(popup)
    }

    fn reopen(&mut self) {
        let mut st = self.state.borrow_mut();
        self.inactive_at = Instant::now() + INACTIVITY;
        st.closed = false;
        if self.closing {
            st._lease =
                (!crate::stability_fixture()).then(macdock_native::audio_service::AudioLease::new);
            self.watch = st
                ._lease
                .as_ref()
                .map(|_| macdock_native::audio_service::SnapshotWatch::new(self.window.hwnd()));
            self.motion.target(true);
            self.closing = false;
            self.foreground = macdock_native::win32::foreground_window();
            if let Some(glass) = &mut self.glass {
                glass.restart_live_capture();
            }
        }
    }

    pub(crate) fn retarget(&mut self, target: AppVolumeTarget, name: String, anchor: Rect) {
        self.reopen();
        let mut st = self.state.borrow_mut();
        let now = Instant::now();
        st.dirty |= self.anchor != Some(anchor);
        self.anchor = Some(anchor);
        if st
            .app
            .as_ref()
            .is_some_and(|(current, label)| *current == target && *label == name)
        {
            return;
        }
        st.app = Some((target, name));
        st.rows.clear();
        st.drag = None;
        st.input = Interaction {
            capture: Some(false),
            snapshot_changed: true,
            ..Interaction::default()
        };
        self.levels.clear();
        st.selected = 0;
        st.scroll = 0;
        let latest = st
            ._lease
            .as_ref()
            .map(|_| macdock_native::audio_service::snapshot_current())
            .filter(|(_, rows)| rows.is_some() || st.status != CardStatus::Loading);
        poll_rows(&mut st, latest, now);
        st.dirty = true;
    }

    pub(crate) fn tick(&mut self) -> bool {
        use macdock_native::win32;
        let now = Instant::now();
        let (activate, capture) = {
            let mut st = self.state.borrow_mut();
            (
                std::mem::take(&mut st.input.activate),
                st.input.capture.take(),
            )
        };
        if activate {
            activate_window(self.window.hwnd());
            self.foreground = win32::foreground_window();
        }
        match capture {
            Some(true) if win32::key_down(0x01) => {
                win32::set_capture(self.window.hwnd());
                self.captured = true;
            }
            Some(false) if self.captured => {
                self.captured = false;
                win32::release_capture_for(self.window.hwnd());
            }
            _ => {}
        }
        let mut st = self.state.borrow_mut();
        if let Some(rx) = &self.output_rx {
            match rx.try_recv() {
                Ok(output) => {
                    self.output = Some(output.unwrap_or_else(|| "Sin salida activa".into()));
                    self.output_rx = None;
                    st.dirty = true;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.output_rx = None,
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        let notified = std::mem::take(&mut st.input.snapshot_changed);
        let reply = (notified && st._lease.is_some())
            .then(|| macdock_native::audio_service::snapshot_since(st.generation))
            .flatten();
        let previous_keys: Vec<_> = if reply.is_some() {
            st.rows.iter().map(|row| row.key.clone()).collect()
        } else {
            Vec::new()
        };
        let replaced = reply.is_some();
        poll_rows(&mut st, reply, now);
        if replaced && !st.rows.iter().map(|r| &r.key).eq(previous_keys.iter()) {
            self.levels.clear();
            self.peaks.clear();
            self.peaks_rx = None;
        }
        if self.output.is_some()
            && st._lease.is_some()
            && !st.closed
            && !crate::game_mode::effects().pause_updates
            && st.rows.iter().any(|row| row.active)
        {
            if let Some(rx) = &self.peaks_rx {
                match rx.try_recv() {
                    Ok(levels) => {
                        let peaks: Vec<_> =
                            st.rows.iter().map(|row| row_peak(row, &levels)).collect();
                        st.dirty |= self.peaks != peaks;
                        self.peaks = peaks;
                        self.peaks_rx = None;
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => self.peaks_rx = None,
                    Err(std::sync::mpsc::TryRecvError::Empty) => {}
                }
            }
            if self.peaks_rx.is_none() && now >= self.peaks_at {
                self.peaks_rx = Some(macdock_native::audio_service::request_session_peaks());
                self.peaks_at = now + Duration::from_millis(100);
            }
        } else {
            st.dirty |= !self.peaks.is_empty();
            self.peaks.clear();
            self.peaks_rx = None;
        }
        let height = (card_rect(st.rows.len(), self.width, self.scale)
            .height
            .ceil() as i32)
            .min(self.work.bottom - self.work.top);
        let mut close = st.closed;
        if let Some(anchor) = self.anchor {
            let cursor = macdock_native::cursor_pos();
            let hovering = win32::window_from_point(cursor) == self.window.hwnd();
            if !win32::key_down(0x01) {
                st.drag = None;
                st.input.move_from = None;
            }
            let dragging = st.drag.is_some() || st.input.move_from.is_some();
            self.active = hovering || dragging || activate || self.captured;
            let down = mouse_down();
            let outside = down && !self.was_down && !hovering && !dragging;
            self.was_down = down;
            if hovering || dragging || activate {
                self.inactive_at = now + INACTIVITY;
            }
            #[cfg(feature = "test-harness")]
            if self.hold_for_measurement {
                self.inactive_at = now + INACTIVITY;
            }
            close |=
                outside || now >= self.inactive_at || win32::foreground_window() != self.foreground;
            let (x, y) = st.input.manual_pos.map_or_else(
                || app_position(anchor, self.work, self.width, height, self.scale),
                |(x, y)| {
                    (
                        x.clamp(self.work.left, self.work.right - self.width),
                        y.clamp(self.work.top, self.work.bottom - height),
                    )
                },
            );
            (self.x, self.y) = (x, y);
            if let Some(glass) = self.glass.as_mut().filter(|_| {
                !close
                    && (self.profile.mode == crate::glass_engine::GlassMode::Live
                        || self.motion.wake().is_none())
                    && win32::is_window_visible(self.window.hwnd())
            }) {
                let rect = Rect {
                    left: x,
                    top: y,
                    right: x + self.width,
                    bottom: y + height,
                };
                st.dirty |= glass.tick_profile(Some(rect), self.profile);
            }
            let dt = now.duration_since(self.frame_at).as_secs_f32();
            self.smoothing = false;
            if self.levels.len() != st.rows.len() {
                self.levels = st.rows.iter().map(|row| row.volume).collect();
            }
            let smooth =
                self.motion_enabled && !crate::game_mode::effects().active && st.drag.is_none();
            let mut moved = false;
            for (shown, row) in self.levels.iter_mut().zip(&st.rows) {
                let next = approach(*shown, row.volume, dt, 0.045, 0.002, smooth);
                moved |= next != *shown;
                *shown = next;
                self.smoothing |= next != row.volume;
            }
            st.dirty |= moved;
            self.frame_at = now;
        }
        if close && !self.closing {
            if !self.motion_enabled || !crate::panel_motion::allowed(&st.cfg) {
                return false;
            }
            self.closing = true;
            st.closed = true;
            st._lease = None;
            self.watch = None;
            st.input.capture = Some(false);
            self.motion.target(false);
        }
        if self.motion.wake().is_some() && !crate::panel_motion::allowed(&st.cfg) {
            if self.closing {
                return false;
            }
            self.motion.finish_open();
        }
        let frame = self.motion.frame();
        if self.closing && frame.alpha == 0 {
            return false;
        }
        let shown_y = (self.y + frame.dy).min(self.work.bottom - height);
        let placement = (self.x, shown_y, height, frame.alpha);
        let redraw = std::mem::take(&mut st.dirty);
        if redraw {
            #[cfg(feature = "test-harness")]
            let paint_started = Instant::now();
            draw_popups(
                &self.canvas,
                &st,
                (self.width, self.max_height),
                self.scale,
                self.glass.as_deref(),
                &self.levels,
                self.output.as_deref().map(|name| mixer::OutputDetails {
                    name,
                    peaks: &self.peaks,
                }),
            );
            #[cfg(feature = "test-harness")]
            crate::glass_panel_probe::painted(paint_started);
        }
        drop(st);
        if redraw || self.shown != Some(placement) {
            self.shown = Some(placement);
            if self.anchor.is_some() {
                if let Some(surface) = &self.window.surface {
                    surface.present_height(self.x, shown_y, height, frame.alpha);
                }
            } else {
                self.window.present(self.x, shown_y, frame.alpha);
            }
        }
        true
    }

    pub(crate) fn wake(&self) -> u64 {
        let alpha = self.motion.wake();
        let glass = self.glass.as_ref().and_then(|glass| glass.wake());
        let deadline = self
            .inactive_at
            .saturating_duration_since(Instant::now())
            .as_millis() as u64;
        wake_delay(
            self.active,
            self.smoothing,
            alpha.map(u64::from),
            glass,
            deadline,
        )
    }

    pub(crate) fn close(&self) {
        self.state.borrow_mut().closed = true;
    }
}

fn row_peak(row: &AudioRow, samples: &[(u32, u8)]) -> u8 {
    samples
        .iter()
        .filter(|(pid, _)| row.pids.contains(pid))
        .map(|(_, peak)| *peak)
        .max()
        .unwrap_or(0)
}

impl Drop for VolumePopup {
    fn drop(&mut self) {
        self.watch = None;
        self.glass = None;
        if self.captured {
            macdock_native::win32::release_capture_for(self.window.hwnd());
        }
    }
}

fn mouse_down() -> bool {
    [0x01, 0x02, 0x04, 0x05, 0x06]
        .into_iter()
        .any(macdock_native::win32::key_down)
}

fn wake_delay(
    active: bool,
    smoothing: bool,
    alpha: Option<u64>,
    glass: Option<u64>,
    deadline_ms: u64,
) -> u64 {
    if smoothing || alpha.is_some() {
        return 16;
    }
    let poll = if active { 40 } else { 1000 };
    glass
        .map_or(poll, |ms| ms.min(poll))
        .min(deadline_ms.max(1))
}

#[cfg(feature = "test-harness")]
pub(crate) fn run_glass_hover(cfg: &Config, light: bool, done: &std::sync::atomic::AtomicBool) {
    let (x, y, w, h, _) = crate::primary_work();
    let icon = Rect {
        left: x + w / 2,
        right: x + w / 2 + 48,
        top: y + h - 48,
        bottom: y + h,
    };
    let Some(mut popup) = VolumePopup::open(
        0,
        light,
        cfg,
        Some((AppVolumeTarget::Pid(u32::MAX), "Prueba".into(), icon)),
    ) else {
        return;
    };
    popup.hold_for_measurement = true;
    while !done.load(std::sync::atomic::Ordering::Relaxed) && popup.tick() {
        macdock_native::window::pump_for(16, &mut || {});
    }
}

#[cfg(feature = "test-harness")]
pub(crate) fn live_warmups(cfg: &Config, light: bool, data_dir: &str) -> bool {
    let (x, y, w, h, _) = crate::primary_work();
    let icon = Rect {
        left: x + w / 2,
        right: x + w / 2 + 48,
        top: y + h - 48,
        bottom: y + h,
    };
    let mut rows = String::new();
    for cycle in 1..=10 {
        let Some(mut popup) = VolumePopup::open(
            0,
            light,
            cfg,
            Some((AppVolumeTarget::Pid(u32::MAX), "Prueba".into(), icon)),
        ) else {
            return false;
        };
        popup.hold_for_measurement = true;
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(800) && popup.tick() {
            if popup.glass.as_ref().is_some_and(|glass| glass.has_frame()) {
                break;
            }
            macdock_native::window::pump_for(popup.wake().clamp(1, 50) as u32, &mut || {});
        }
        let captured = popup.glass.as_ref().is_some_and(|glass| glass.has_frame());
        let warmup_ms = start.elapsed().as_millis();
        let hwnd = popup.window.hwnd();
        popup.close();
        let closing = Instant::now();
        while closing.elapsed() < Duration::from_millis(400) && popup.tick() {
            macdock_native::window::pump_for(16, &mut || {});
        }
        let completed_close = closing.elapsed() < Duration::from_millis(400);
        drop(popup);
        let closed = completed_close && !macdock_native::win32::is_window(hwnd);
        use std::fmt::Write as _;
        let _ = writeln!(rows, "{cycle},{captured},{closed},{warmup_ms}");
        // Cada apertura mide una solicitud urgente con cupo disponible.
        macdock_native::window::pump_for(300, &mut || {});
    }
    let report = format!("Ciclo,Captura,Cierre,Ms\n{rows}");
    std::fs::write(
        std::path::Path::new(data_dir).join("mezclador-vivo.csv"),
        report,
    )
    .is_ok()
        && rows.lines().all(|line| line.contains(",true,true,"))
}

#[cfg(feature = "test-harness")]
pub(crate) fn stability_cycles(cycles: usize, light: bool, emit: &dyn Fn(&str)) -> bool {
    use macdock_native::win32::{process_gdi_count, process_handle_count, process_private_bytes};
    let (x, y, w, h, scale) = crate::primary_work();
    let size = (48.0 * scale) as i32;
    let icon = Rect {
        left: x + w / 2,
        right: x + w / 2 + size,
        top: y + h - size,
        bottom: y + h,
    };
    let cfg = Config {
        centro_vidrio: false,
        ..Config::default()
    };
    let sample = || {
        (
            process_handle_count(),
            process_gdi_count(),
            process_private_bytes(),
        )
    };
    let open = |name: &str| {
        VolumePopup::open(
            0,
            light,
            &cfg,
            Some((AppVolumeTarget::Pid(u32::MAX - 1), name.to_owned(), icon)),
        )
    };
    drop(open("Prueba"));
    let first = sample();
    emit(&format!(
        "STABILITY selector 0 handles={} gdi={} private={}",
        first.0, first.1, first.2
    ));
    let mut ok = true;
    for i in 1..=cycles {
        let foreground = macdock_native::win32::foreground_window();
        let Some(mut popup) = open("Primera app") else {
            return false;
        };
        let hwnd = popup.window.hwnd();
        popup.retarget(AppVolumeTarget::Pid(u32::MAX), "Segunda app".into(), icon);
        ok &= popup.tick() && popup.window.hwnd() == hwnd;
        let (visible, nonzero, drawn) = crate::verify_window_surface(hwnd);
        ok &= visible && nonzero && drawn;
        ok &= macdock_native::win32::foreground_window() == foreground;
        popup.close();
        ok &= !popup.tick();
        drop(popup);
        if i % 10 == 0 || i == cycles {
            let (handles, gdi, private) = sample();
            emit(&format!(
                "STABILITY selector {i} handles={handles} gdi={gdi} private={private}"
            ));
            ok &= handles <= first.0 + 1 && gdi <= first.1 && private <= first.2 + 3 * 1024 * 1024;
        }
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grouped_peak_uses_only_processes_in_the_row() {
        let mut grouped = row("Arnés", 41);
        grouped.pids.push(42);
        assert_eq!(row_peak(&grouped, &[(41, 12), (42, 70), (43, 99)]), 70);
        assert_eq!(row_peak(&grouped, &[(43, 99)]), 0);
    }

    #[test]
    fn idle_wake_keeps_glass_deadline_and_caps_idle_poll() {
        assert_eq!(wake_delay(false, false, None, None, 3000), 1000);
        assert_eq!(wake_delay(false, false, None, Some(5000), 3000), 1000);
        assert_eq!(wake_delay(false, false, None, Some(250), 3000), 250);
        assert_eq!(wake_delay(true, false, None, Some(5000), 3000), 40);
        assert_eq!(wake_delay(false, true, None, None, 3000), 16);
        assert_eq!(wake_delay(false, false, Some(12), None, 3000), 16);
        assert_eq!(wake_delay(false, false, None, None, 30), 30);
        assert_eq!(wake_delay(false, false, None, None, 0), 1);
    }

    #[test]
    fn app_card_stays_inside_work_area_and_outside_icon() {
        let work = Rect {
            left: -1600,
            top: -80,
            right: -40,
            bottom: 820,
        };
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let width = (270.0 * scale) as i32;
            let height = (mixer::card_height(1, scale).ceil()) as i32;
            for left in [work.left, work.right - 64] {
                for top in [work.top, work.bottom - 64] {
                    let icon = Rect {
                        left,
                        top,
                        right: left + 64,
                        bottom: top + 64,
                    };
                    let (x, y) = app_position(icon, work, width, height, scale);
                    assert!(x >= work.left && x + width <= work.right);
                    assert!(y >= work.top && y + height <= work.bottom);
                    assert!(y + height < icon.top || y > icon.bottom);
                }
            }
        }
    }

    #[test]
    fn app_identity_filters_before_grouping() {
        let session = |pid, path: &str, aumid: &str| AudioSessionInfo {
            pid,
            name: "Mismo nombre".into(),
            exe_path: path.into(),
            aumid: aumid.into(),
            volume: 0.4,
            muted: false,
            active: true,
        };
        let sessions = vec![
            session(10, r"C:\Host.exe", "Demo!App"),
            session(11, r"C:\Host.exe", "Demo!App"),
            session(12, r"C:\Host.exe", "Other!App"),
            session(13, r"D:\Host.exe", ""),
        ];
        let target = AppVolumeTarget::Aumid("demo!app".into());
        let mut cfg = Config::default();
        let rows = target.rows(&cfg, sessions.clone());
        assert_eq!(rows[0].pids, [10, 11]);
        assert_eq!(rows.len(), 1);
        cfg.volumen_app_agrupar = 1;
        assert_eq!(target.rows(&cfg, sessions.clone()).len(), 2);
        let sibling = AppVolumeTarget::Path(r"D:\Host.exe".into());
        assert_eq!(sibling.rows(&cfg, sessions.clone())[0].pids, [13]);
        assert!(target.rows(&cfg, sessions[2..].to_vec()).is_empty());
    }

    fn row(key: &str, pid: u32) -> AudioRow {
        AudioRow {
            key: key.into(),
            name: key.into(),
            exe_path: format!("C:\\{key}.exe"),
            aumid: String::new(),
            pids: vec![pid],
            volume: 0.4,
            muted: false,
            active: false,
        }
    }

    #[test]
    fn popup_rows_honour_grouping_hidden_and_system_settings() {
        let raw = vec![
            RawSession {
                pid: 0,
                name: "Sistema".into(),
                exe_path: String::new(),
                aumid: String::new(),
                volume: 0.2,
                muted: false,
                active: false,
            },
            RawSession {
                pid: 4,
                name: "Juego".into(),
                exe_path: "C:\\Juego.exe".into(),
                aumid: String::new(),
                volume: 0.2,
                muted: false,
                active: false,
            },
            RawSession {
                pid: 5,
                name: "Juego".into(),
                exe_path: "C:\\Juego.exe".into(),
                aumid: String::new(),
                volume: 0.6,
                muted: false,
                active: true,
            },
            RawSession {
                pid: 6,
                name: "Oculta".into(),
                exe_path: "C:\\Oculta.exe".into(),
                aumid: String::new(),
                volume: 0.4,
                muted: false,
                active: true,
            },
        ];
        let mut cfg = Config::default();
        assert_eq!(config_rows(&cfg, raw.clone()).len(), 2);
        cfg.volumen_app_agrupar = 1;
        assert_eq!(config_rows(&cfg, raw.clone()).len(), 3);
        cfg.volumen_app_sistema = true;
        assert_eq!(config_rows(&cfg, raw.clone()).len(), 4);
        cfg.volumen_app_ocultas = vec!["oculta".into()];
        let rows = config_rows(&cfg, raw);
        assert_eq!(rows.len(), 3);
        assert!(rows.iter().all(|r| r.name != "Oculta"));
    }

    #[test]
    fn selection_scrolls_after_six_and_keys_adjust_focus() {
        let cfg = Config::default();
        let lease = None;
        let mut st = VolState {
            app: None,
            rows: (0..8)
                .map(|i| row(&format!("app{i}"), i as u32 + 1))
                .collect(),
            generation: 0,
            status: CardStatus::Ready,
            deadline: Instant::now(),
            selected: 0,
            scroll: 0,
            light: true,
            focus: false,
            closed: false,
            dirty: true,
            drag: None,
            input: Interaction::default(),
            icons: Icons::new(),
            cfg,
            _lease: lease,
        };
        for _ in 0..7 {
            let _ = handle_key(&mut st, 0x28);
        }
        assert_eq!(st.selected, 7);
        assert_eq!(st.scroll, 2);
        assert!(st.focus);
        let _ = handle_key(&mut st, 0x25);
        assert!((st.rows[7].volume - 0.35).abs() < 1e-6);
        let _ = handle_key(&mut st, 0x27);
        let _ = handle_key(&mut st, 0x27);
        assert!((st.rows[7].volume - 0.45).abs() < 1e-6);
        let _ = handle_key(&mut st, 0x4D);
        assert!(st.rows[7].muted);
        let _ = handle_key(&mut st, 0x26);
        assert_eq!(st.selected, 6);
        let _ = handle_key(&mut st, 0x24);
        assert_eq!(st.selected, 0);
        assert_eq!(st.scroll, 0);
        let _ = handle_key(&mut st, 0x23);
        assert_eq!(st.selected, 7);
        assert_eq!(st.scroll, 2);
    }

    #[test]
    fn popup_renders_same_card_in_both_themes_and_scales() {
        for light in [true, false] {
            for (dpi, s) in [("100%", 1.0), ("125%", 1.25), ("150%", 1.5)] {
                let width = (380.0 * s) as i32;
                let max_height = (mixer::card_height(mixer::VISIBLE, s).ceil() as i32).max(1);
                let surface = macdock_native::LayeredSurface::create(0, width, max_height).unwrap();
                let rows: Vec<AudioRow> = (0..8)
                    .map(|i| AudioRow {
                        key: format!("a{i}"),
                        name: format!("App {i}"),
                        exe_path: format!("C:\\NoExiste\\App{i}.exe"),
                        aumid: String::new(),
                        pids: vec![i + 1],
                        volume: 0.5,
                        muted: i == 2,
                        active: false,
                    })
                    .collect();
                let st = VolState {
                    app: None,
                    rows,
                    generation: 0,
                    status: CardStatus::Ready,
                    deadline: Instant::now(),
                    selected: 7,
                    scroll: 2,
                    light,
                    focus: true,
                    closed: false,
                    dirty: false,
                    drag: None,
                    input: Interaction::default(),
                    icons: Icons::new(),
                    cfg: Config::default(),
                    _lease: None,
                };
                {
                    let canvas = Canvas::from_hdc(surface.dc()).unwrap();
                    draw_popups(&canvas, &st, (width, max_height), s, None, &[], None);
                }
                let (_, _, px) =
                    macdock_native::capture::bitmap_to_argb(surface.dib_handle()).unwrap();
                let card = card_rect(st.rows.len(), width, s);
                let probe_x = width / 2;
                let probe_y = ((mixer::HEADER_H * s) * 0.5) as i32;
                let inside = probe_y * width + probe_x;
                assert_ne!(px[inside as usize] >> 24, 0);
                // Bajo la tarjeta (solo cuando hay menos de 6 filas) queda transparente.
                if st.rows.len() < mixer::VISIBLE {
                    let below = ((card.height as i32) + 2) * width + 4;
                    if below < px.len() as i32 {
                        assert_eq!(px[below as usize] >> 24, 0);
                    }
                }
                for p in px.iter().take((card.height as i32 * width) as usize) {
                    let r = (*p >> 16) & 0xff;
                    let g = (*p >> 8) & 0xff;
                    let b = *p & 0xff;
                    let spread = r.max(g).max(b) - r.min(g).min(b);
                    assert!(spread <= 12, "color no neutro {p:08x} dpi={dpi}");
                }
            }
        }
    }

    #[test]
    fn popup_empty_loading_focus_and_scroll_states_paint() {
        let s = 1.25;
        let width = (380.0 * s) as i32;
        let max_height = (mixer::card_height(mixer::VISIBLE, s).ceil() as i32).max(1);
        let surface = macdock_native::LayeredSurface::create(0, width, max_height).unwrap();
        let mut st = VolState {
            app: None,
            rows: Vec::new(),
            generation: 0,
            status: CardStatus::Loading,
            deadline: Instant::now(),
            selected: 0,
            scroll: 0,
            light: false,
            focus: true,
            closed: false,
            dirty: false,
            drag: None,
            input: Interaction::default(),
            icons: Icons::new(),
            cfg: Config::default(),
            _lease: None,
        };
        use mixer::CardStatus::{Loading, Ready, Unavailable};
        let deadline = st.deadline;
        poll_rows(&mut st, None, deadline);
        assert!(st.status == Unavailable);
        poll_rows(&mut st, Some((1, Some(Vec::new()))), deadline);
        assert!(st.status == Ready);
        poll_rows(&mut st, Some((2, None)), deadline);
        assert!(st.status == Unavailable);
        let pixels = |state: &VolState, status| {
            let canvas = Canvas::from_hdc(surface.dc()).unwrap();
            canvas.clear(0, width, max_height);
            let card = card_rect(state.rows.len(), width, s);
            mixer::draw_card(
                &canvas,
                card,
                s,
                state.light,
                &state.rows,
                state.selected,
                state.scroll,
                state.focus,
                status,
                &state.icons,
            );
            drop(canvas);
            let (_, _, px) = macdock_native::capture::bitmap_to_argb(surface.dib_handle()).unwrap();
            px
        };
        let empty = pixels(&st, Ready);
        let loading = pixels(&st, Loading);
        assert!(
            empty.iter().any(|p| *p >> 24 != 0),
            "estado vacío sin pintar"
        );
        assert_ne!(empty, loading, "Cargando… debe distinguirse del vacío");
        assert_ne!(loading, pixels(&st, Unavailable));
        st.rows = (0..9)
            .map(|i| row(&format!("app{i}"), i as u32 + 1))
            .collect();
        st.selected = 8;
        ensure_visible(&mut st);
        assert_eq!(st.scroll, 3);
        let focused = pixels(&st, Ready);
        st.focus = false;
        let unfocused = pixels(&st, Ready);
        assert_ne!(focused, unfocused, "el foco visible debe notarse");
        assert!(st.rows[7].key == "app7" && st.selected == 8 && st.scroll == 3);

        let target = AppVolumeTarget::Path(r"C:\A.exe".into());
        st.app = Some((target, "A".into()));
        let session = AudioSessionInfo {
            pid: 9,
            name: "A".into(),
            exe_path: r"C:\A.exe".into(),
            aumid: String::new(),
            volume: 0.4,
            muted: false,
            active: true,
        };
        poll_rows(&mut st, Some((3, Some(vec![session.clone()]))), deadline);
        assert_eq!(st.rows[0].pids, [9]);
        st.drag = Some(0);
        let mut sibling = session.clone();
        sibling.exe_path = r"D:\A.exe".into();
        sibling.pid = 10;
        poll_rows(&mut st, Some((4, Some(vec![sibling.clone()]))), deadline);
        assert!(st.rows.is_empty() && st.drag.is_none() && st.status == Ready);
        st.app = Some((AppVolumeTarget::Path(sibling.exe_path.clone()), "B".into()));
        poll_rows(&mut st, Some((5, Some(vec![session, sibling]))), deadline);
        assert_eq!(st.rows[0].pids, [10]);
    }

    #[test]
    fn app_card_uses_the_center_controls_at_each_dpi() {
        for light in [false, true] {
            for scale in [1.0, 1.25, 1.5, 2.0] {
                let width = (270.0 * scale) as i32;
                let card = card_rect(1, width, scale);
                let height = card.height.ceil() as i32;
                let surface = macdock_native::LayeredSurface::create(0, width, height).unwrap();
                let mut data = row("Sin ruta", 42);
                data.exe_path.clear();
                data.key = "name:sin ruta".into();
                data.volume = 0.0;
                let icons = Icons::new();
                let render = |app| {
                    let canvas = Canvas::from_hdc(surface.dc()).unwrap();
                    canvas.clear(0, width, height);
                    mixer::draw_card_for(
                        &canvas,
                        card,
                        scale,
                        light,
                        std::slice::from_ref(&data),
                        0,
                        0,
                        true,
                        CardStatus::Ready,
                        &icons,
                        app,
                        None,
                    );
                    drop(canvas);
                    macdock_native::capture::bitmap_to_argb(surface.dib_handle())
                        .unwrap()
                        .2
                };
                let center = render(None);
                let flyout = render(Some(mixer::AppCard {
                    name: "Sin ruta",
                    path: "",
                    aumid: "",
                    glass: None,
                    levels: &[],
                }));
                let controls = (mixer::HEADER_H * scale).ceil() as usize * width as usize;
                assert_ne!(center[..controls], flyout[..controls]);
                assert_eq!(center[controls..], flyout[controls..]);
            }
        }
    }
}
