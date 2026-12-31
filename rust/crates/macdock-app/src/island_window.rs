//! Ventana de la Isla dinámica (Ola B): cápsula compacta con ojos o
//! reloj, expansión con resorte (rigidez 520, subpasos de 8 ms), paneles
//! Música/Dispositivos/Hoy/Sistema con fundido direccional de 240 ms,
//! carátula con asentado de escala y ecualizador. Sin `unsafe`.

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

use crate::anim_engine::now_ms;
use macdock_battery::ring::draw_ring;
use macdock_battery::PeripheralEntry;
use macdock_core::Config;
use macdock_dock::animations::{ease_in_out, timed_progress, ISLAND_PANEL_FADE_MS};
use macdock_island::model::{
    dimensions, place_bounds, spring, spring_steps, weather_condition, BlinkMachine, IslandEyes,
    IslandPanel, IslandStyle, PanelNav, PANEL_TITLES,
};
use macdock_native::gdiplus::RectF;
#[cfg(feature = "test-harness")]
use macdock_native::window::pump_for;
use macdock_native::window::LayeredWindow;
use macdock_native::{capture, win32};
use macdock_render::canvas::{Canvas, FontKind};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

const WEEKDAYS: [&str; 7] = [
    "Domingo",
    "Lunes",
    "Martes",
    "Miércoles",
    "Jueves",
    "Viernes",
    "Sábado",
];
const MONTHS: [&str; 12] = [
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

fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

struct Palette {
    fill: u32,
    edge: u32,
    text: u32,
    muted: u32,
    track: u32,
}

fn palette(style: &IslandStyle) -> Palette {
    if style.light {
        Palette {
            fill: argb(245, 250, 250, 252),
            edge: argb(255, 40, 40, 48),
            text: argb(255, 28, 28, 32),
            muted: argb(255, 78, 78, 88),
            track: argb(255, 196, 196, 204),
        }
    } else {
        Palette {
            fill: argb(245, 7, 7, 9),
            edge: argb(40, 255, 255, 255),
            text: argb(255, 255, 255, 255),
            muted: argb(255, 220, 220, 220),
            track: argb(255, 105, 105, 105),
        }
    }
}

fn eye_color(style: &IslandStyle) -> u32 {
    match style.eyes {
        1 => argb(255, 91, 227, 125),
        2 => argb(255, 111, 182, 255),
        3 => argb(255, 255, 194, 75),
        _ => {
            if style.light {
                argb(255, 38, 38, 44)
            } else {
                argb(255, 244, 246, 250)
            }
        }
    }
}

fn draw_eyes(
    canvas: &Canvas,
    bounds: (f32, f32, f32, f32),
    style: &IslandStyle,
    eyes: &IslandEyes,
) {
    let (_, _, bw, bh) = bounds;
    let eye_w = bh / 6.0;
    let eye_h = bh * (0.30 + 0.12 * eyes.wide);
    let gap = bh * 0.22;
    let center_x = bounds.0 + bw / 2.0 + bh * 0.12 * eyes.look;
    let center_y = bounds.1 + bh / 2.0;
    let color = eye_color(style);
    if eyes.happy {
        for cx in [center_x - gap, center_x + gap] {
            canvas.draw_arc(
                color,
                (bh * 0.065).max(1.0),
                (cx - eye_w / 2.0) as i32,
                (center_y - eye_h / 2.0) as i32,
                eye_w as i32,
                eye_h as i32,
                195.0,
                150.0,
            );
        }
        return;
    }
    for (cx, closed) in [(center_x - gap, eyes.left), (center_x + gap, eyes.right)] {
        let h = (eye_h * (1.0 - 0.82 * closed)).max(1.0);
        let x = cx - eye_w / 2.0;
        let y = center_y - h / 2.0;
        if closed >= 0.92 {
            canvas.fill_rect_f(color, x, y, eye_w, h);
        } else {
            canvas.fill_ellipse_f(color, x, y, eye_w, h);
        }
    }
}

fn draw_capsule(canvas: &Canvas, rect: RectF, radius: f32, style: &IslandStyle) {
    let pal = palette(style);
    canvas.fill_rounded_rect(pal.fill, rect, radius);
    if !style.no_shine {
        canvas.stroke_rounded_rect(pal.edge, 1.0, rect, radius);
    }
}

fn draw_weather_glyph(canvas: &Canvas, cx: f32, cy: f32, r: f32, code: i32, pal: &Palette) {
    if (51..=82).contains(&code) || code >= 95 {
        canvas.fill_ellipse(
            pal.muted,
            (cx - r * 1.5) as i32,
            (cy - r * 0.7) as i32,
            (r * 2.2) as i32,
            (r * 1.6) as i32,
        );
        canvas.fill_ellipse(
            pal.muted,
            (cx - r * 0.6) as i32,
            (cy - r * 1.3) as i32,
            (r * 1.9) as i32,
            (r * 1.7) as i32,
        );
        for i in 0..3 {
            let x = cx - r + i as f32 * r * 0.9;
            if (71..=77).contains(&code) {
                canvas.fill_ellipse(pal.text, x as i32, (cy + r * 0.9) as i32, 2, 2);
            } else {
                canvas.draw_line(
                    pal.muted,
                    1.2,
                    x as i32,
                    (cy + r * 0.7) as i32,
                    (cx - r * 0.8 + i as f32 * r * 0.9) as i32,
                    (cy + r * 1.5) as i32,
                );
            }
        }
    } else if code == 45 || code == 48 {
        for i in 0..3 {
            let y = cy - r * 0.8 + i as f32 * r * 0.8;
            canvas.draw_line(
                pal.muted,
                1.2,
                (cx - r * 1.6) as i32,
                y as i32,
                (cx + r * 1.6) as i32,
                y as i32,
            );
        }
    } else {
        canvas.fill_ellipse(
            pal.text,
            (cx - r) as i32,
            (cy - r) as i32,
            (r * 2.0) as i32,
            (r * 2.0) as i32,
        );
        for i in 0..4 {
            let a = i as f32 * std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_4;
            canvas.draw_line(
                pal.muted,
                1.2,
                (cx + a.cos() * r * 1.25) as i32,
                (cy + a.sin() * r * 1.25) as i32,
                (cx + a.cos() * r * 1.7) as i32,
                (cy + a.sin() * r * 1.7) as i32,
            );
        }
    }
}

/// Entradas del usuario en la ventana de la Isla (las recoge el handler
/// y las consume `tick`): clic para expandir/contraer, rueda para panel.
type MediaRx =
    std::sync::mpsc::Receiver<(Option<macdock_native::sys::NowPlaying>, Option<(f32, bool)>)>;
type WeatherRx = std::sync::mpsc::Receiver<Option<macdock_media::weather::CacheWeather>>;

pub struct IslandUi {
    toggle: bool,
    wheel: i32,
    arrow: i32,
    click: Option<(i32, i32)>,
    down: Option<(i32, i32)>,
    dragging: bool,
    motion_changed: bool,
    bounds: ((i32, i32), (i32, i32, i32, i32)),
}

struct Drag {
    start: macdock_native::Point,
    origin: (i32, i32),
    work: (i32, i32, i32, i32),
}

struct BatteryNotice {
    name: String,
    status: String,
    low: bool,
    until: i64,
}

fn crossed_battery_threshold(old: Option<i32>, percent: i32, threshold: i32) -> bool {
    percent <= threshold && old.is_none_or(|old| old > threshold)
}

#[cfg(test)]
#[test]
fn island_battery_notice_only_signals_a_low_threshold_crossing() {
    assert!(crossed_battery_threshold(Some(21), 20, 20));
    assert!(crossed_battery_threshold(None, 20, 20));
    assert!(!crossed_battery_threshold(Some(20), 19, 20));
    assert!(!crossed_battery_threshold(Some(31), 21, 20));
}

pub struct IslandRuntime {
    window: LayeredWindow,
    glass: Option<Box<crate::glass_engine::Layer>>,
    canvas: Canvas,
    style: IslandStyle,
    scale: f32,
    reduced_motion: bool,
    motion_options: (bool, bool),
    drag: Option<Drag>,
    offset: (i32, i32),
    persisted_offset: Option<(i32, i32)>,
    persisted_panel: Option<i32>,
    work: (i32, i32, i32, i32),
    bar_hidden: bool,
    bar_height_px: i32,
    hover_at: Option<i64>,
    pressed: bool,
    device_page: usize,
    motion: (i32, i32, i32, i32),
    compact: (i32, i32, i32, i32),
    expanded: (i32, i32, i32, i32),
    // Forma animada
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    vx: f32,
    vy: f32,
    vw: f32,
    vh: f32,
    vr: f32,
    expanded_flag: bool,
    blink: BlinkMachine,
    pointer_gaze: f32,
    gaze_target: f32,
    nav: PanelNav,
    // Buffer del fundido reutilizado (tamaño exacto de la superficie):
    // se captura una vez por transición y su imagen GDI+ vive durante
    // el fundido; al contraer se libera y se compacta el heap.
    fade_buf: Vec<u32>,
    fade_w: i32,
    fade_h: i32,
    fade_img: Option<macdock_native::gdiplus::BitmapImage>,
    was_expanded: bool,
    fade_start: Instant,
    fade_dir: i32,
    last_frame_ms: i64,
    last_draw_ms: i64,
    stats: macdock_render::FrameStats,
    // Datos de la prueba
    track_pos: f64,
    // Pista GSMTC (T5): la alimenta un hilo corto; el panel Música
    // solo se ofrece con título (HasMusic del juez).
    track_key: String,
    track_title: String,
    track_artist: String,
    track_playing: bool,
    track_duration: f64,
    track_pos_at: f64,
    track_poll_ms: i64,
    lyric_lines: Vec<macdock_media::lyrics::Line>,
    lyric_key: String,
    lyric_rx: Option<std::sync::mpsc::Receiver<(String, Vec<macdock_media::lyrics::Line>)>>,
    online_lyrics: Option<std::sync::Arc<()>>,
    data_dir: String,
    track_art: Option<macdock_native::gdiplus::BitmapImage>,
    cover_glow: u32,
    media_rx: Option<MediaRx>,
    media_due_ms: i64,
    vol_level: f32,
    vol_muted: bool,
    rect_prev: RectF,
    rect_play: RectF,
    rect_next: RectF,
    rect_volbar: RectF,
    peripherals: Vec<PeripheralEntry>,
    meter: Option<PeakMeter>,
    eq_running: bool,
    visualizer: bool,
    bars: [f32; 5],
    bar_vel: [f32; 5],
    last_beat_ms: i64,
    weather: Option<(i32, i32)>,
    weather_city: String,
    weather_due: Option<std::time::Instant>,
    weather_rx: Option<WeatherRx>,
    weather_network: bool,
    battery_notice: Option<BatteryNotice>,
    system_power: Option<(i32, bool)>,
    peripheral_low: std::collections::HashSet<String>,
    cpu_prev: Option<(u64, u64, u64)>,
    cpu_text: String,
    ui: Rc<RefCell<IslandUi>>,
    last_input_ms: i64,
    clock12: bool,
    pending_draw: bool,
}

/// `AudioSessions.PeakMeter` del juez (Saver.cs:359): trabajador que
/// muestrea el pico del endpoint cada 33 ms (reabre cada 90 muestras
/// para seguir el dispositivo por defecto); `stop` pone el pico a 0 y
/// el trabajador sale a los 0,5 s sin nuevos arranques.
pub(crate) struct PeakMeter {
    state: std::sync::Arc<std::sync::Mutex<PeakMeterState>>,
    peak: std::sync::Arc<std::sync::atomic::AtomicU32>,
}

struct PeakMeterState {
    active: bool,
    queued: bool,
    stop_at: std::time::Instant,
}

fn lock_peak(
    state: &std::sync::Mutex<PeakMeterState>,
) -> std::sync::MutexGuard<'_, PeakMeterState> {
    match state.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    }
}

impl PeakMeter {
    pub(crate) fn new() -> Self {
        Self {
            state: std::sync::Arc::new(std::sync::Mutex::new(PeakMeterState {
                active: false,
                queued: false,
                stop_at: std::time::Instant::now(),
            })),
            peak: std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0)),
        }
    }

    pub(crate) fn start(&self) {
        let mut spawn = false;
        {
            let mut st = lock_peak(&self.state);
            st.active = true;
            if !st.queued {
                st.queued = true;
                spawn = true;
            }
        }
        if spawn {
            let state = self.state.clone();
            let peak = self.peak.clone();
            std::thread::spawn(move || {
                win32::describe_current_worker("macdock-island-peak");
                peak_worker(state, peak);
            });
        }
    }

    pub(crate) fn stop(&self) {
        {
            let mut st = lock_peak(&self.state);
            st.active = false;
            st.stop_at = std::time::Instant::now() + std::time::Duration::from_millis(500);
        }
        self.peak
            .store(0.0f32.to_bits(), std::sync::atomic::Ordering::SeqCst);
    }

    pub(crate) fn peak(&self) -> f32 {
        f32::from_bits(self.peak.load(std::sync::atomic::Ordering::SeqCst))
    }
}

fn peak_worker(
    state: std::sync::Arc<std::sync::Mutex<PeakMeterState>>,
    peak: std::sync::Arc<std::sync::atomic::AtomicU32>,
) {
    use std::sync::atomic::Ordering;
    macdock_native::shell_com::ensure_com();
    let step = std::time::Duration::from_millis(33);
    'outer: loop {
        // WaitForPlayback: esperar activo o agotar el plazo tras stop.
        loop {
            let mut st = lock_peak(&state);
            if st.active {
                break;
            }
            if std::time::Instant::now() >= st.stop_at {
                st.queued = false;
                return;
            }
            drop(st);
            std::thread::sleep(step);
        }
        match macdock_native::sys::OutputPeakMeter::new() {
            Some(meter) => {
                for _ in 0..90 {
                    if !lock_peak(&state).active {
                        continue 'outer;
                    }
                    let v = meter.sample().unwrap_or(0.0);
                    peak.store(v.to_bits(), Ordering::SeqCst);
                    std::thread::sleep(step);
                }
            }
            None => {
                peak.store(0.0f32.to_bits(), Ordering::SeqCst);
                for _ in 0..15 {
                    if !lock_peak(&state).active {
                        break;
                    }
                    std::thread::sleep(step);
                }
            }
        }
    }
}

/// Nivel de barras del juez: raíz del pico (`AdvanceBars`, Island.cs:1794).
fn bars_level(peak: f32) -> f32 {
    peak.max(0.0).sqrt()
}

/// Subpaso de barras: `Min(0,04 s, elapsed)/4` (Island.cs:1792).
fn bars_dt_ms(elapsed_ms: i64) -> f32 {
    ((elapsed_ms.clamp(0, 40)) as f32 / 1000.0) / 4.0
}

/// Objetivos de las 5 barras para un nivel y 4 pasos de resorte por barra.
fn advance_bars_state(bars: &mut [f32; 5], vel: &mut [f32; 5], level: f32, dt: f32) {
    for i in 0..5 {
        let target = level * 14.0 * (1.0 - (i as f32 - 2.0).abs() * 0.18);
        for _ in 0..4 {
            spring(&mut bars[i], &mut vel[i], target, dt, 31.0);
        }
    }
}

/// Rect de la carátula compacta (`DrawCompactMusic`, Island.cs:2046):
/// lado 0,70·h junto al borde derecho, con 0,58·h de margen.
fn compact_cover_rect(boxr: RectF) -> RectF {
    let h = boxr.height;
    let cover = h * 0.70;
    RectF {
        x: boxr.x + boxr.width - h * 0.58 - cover,
        y: boxr.y + (h - cover) / 2.0,
        width: cover,
        height: cover,
    }
}

/// Línea LRC vigente para una posición (la última con `at <= pos`).
pub(crate) fn lyric_at(lines: &[macdock_media::lyrics::Line], pos: f64) -> Option<&str> {
    lines
        .iter()
        .rev()
        .find(|l| l.at <= pos)
        .map(|l| l.text.as_str())
}

/// Palabra karaoke vigente: la última con `at <= pos` (Island.cs:1881).
fn lyric_word_at(words: &[macdock_media::lyrics::LyricWord], pos: f64) -> Option<usize> {
    words.iter().rposition(|w| w.at <= pos)
}

/// Índice UTF-16 (como en C#) a índice de byte en `text`; un índice
/// dentro de un par sustituto cae al final del carácter.
fn utf16_to_byte(text: &str, utf16_index: usize) -> usize {
    let mut units = 0usize;
    for (byte, ch) in text.char_indices() {
        if units >= utf16_index {
            return byte;
        }
        units += ch.len_utf16();
        if units > utf16_index {
            return byte + ch.len_utf8();
        }
    }
    text.len()
}

/// Desplazamiento vertical de la línea activa al cambiar (Island.cs:1885):
/// entra desde abajo durante 0,24 s, solo animando y desde la segunda línea.
fn lyric_slide(animations: i32, index: usize, pos: f64, active_at: f64, h: f32) -> f32 {
    if animations != 0 && index > 1 {
        ((1.0 - (pos - active_at) / 0.24).max(0.0) as f32) * h * 0.38
    } else {
        0.0
    }
}

/// Color de resplandor de la carátula (Island.cs:1944): media
/// ponderada por saturación sobre una rejilla de hasta 8×8, alfa 45.
pub(crate) fn cover_glow_color(pixels: &[u32], width: usize, height: usize) -> u32 {
    if width == 0
        || height == 0
        || width
            .checked_mul(height)
            .is_none_or(|size| pixels.len() < size)
    {
        return 0;
    }
    let (mut r, mut g, mut b, mut total) = (0u64, 0u64, 0u64, 0u64);
    let step_x = (width / 8).max(1);
    let step_y = (height / 8).max(1);
    let mut y = step_y / 2;
    while y < height {
        let mut x = step_x / 2;
        while x < width {
            let c = pixels[y * width + x];
            let a = ((c >> 24) & 0xFF) as u64;
            let cr = ((c >> 16) & 0xFF) as u64;
            let cg = ((c >> 8) & 0xFF) as u64;
            let cb = (c & 0xFF) as u64;
            let hi = cr.max(cg).max(cb);
            let lo = cr.min(cg).min(cb);
            let weight = a * (32 + hi - lo);
            r += cr * weight;
            g += cg * weight;
            b += cb * weight;
            total += weight;
            x += step_x;
        }
        y += step_y;
    }
    match (
        r.checked_div(total),
        g.checked_div(total),
        b.checked_div(total),
    ) {
        (Some(rr), Some(gg), Some(bb)) => argb(45, rr as u8, gg as u8, bb as u8),
        _ => 0,
    }
}

impl IslandRuntime {
    #[cfg(feature = "test-harness")]
    pub(crate) fn hwnd(&self) -> macdock_native::Hwnd {
        self.window.hwnd()
    }

    fn target_rect(&self) -> (f32, f32, f32, f32, f32) {
        if self.expanded_flag {
            (
                self.expanded.0 as f32,
                self.expanded.1 as f32,
                self.expanded.2 as f32,
                self.expanded.3 as f32,
                26.0 * self.scale,
            )
        } else if self.battery_in_front() {
            let width = 228.0 * self.scale;
            let height = 40.0 * self.scale;
            (
                self.compact.0 as f32 + (self.compact.2 as f32 - width) / 2.0,
                self.compact.1 as f32,
                width,
                height,
                (height - 1.0) / 2.0,
            )
        } else {
            (
                self.compact.0 as f32,
                self.compact.1 as f32,
                self.compact.2 as f32,
                self.compact.3 as f32,
                (self.compact.3 as f32 - 1.0) / 2.0,
            )
        }
    }

    fn snap(&mut self) {
        let (x, y, w, h, r) = self.target_rect();
        self.x = x;
        self.y = y;
        self.w = w;
        self.h = h;
        self.radius = r;
        self.vx = 0.0;
        self.vy = 0.0;
        self.vw = 0.0;
        self.vh = 0.0;
        self.vr = 0.0;
    }

    /// Un paso de resorte con el tiempo real (subpasos de 8 ms).
    fn advance_spring(&mut self, now: i64) -> bool {
        let elapsed = ((now - self.last_frame_ms) as f32 / 1000.0).clamp(0.0, 0.064);
        self.last_frame_ms = now;
        let (steps, dt) = spring_steps(elapsed);
        let (tx, ty, tw, th, tr) = self.target_rect();
        let mut done = true;
        for _ in 0..steps {
            let a = spring(&mut self.x, &mut self.vx, tx, dt, 31.0);
            let b = spring(&mut self.y, &mut self.vy, ty, dt, 31.0);
            let c = spring(&mut self.w, &mut self.vw, tw, dt, 31.0);
            let d = spring(&mut self.h, &mut self.vh, th, dt, 31.0);
            let e = spring(&mut self.radius, &mut self.vr, tr, dt, 31.0);
            done = a && b && c && d && e;
        }
        done
    }

    fn box_rel(&self) -> RectF {
        let inset = if self.pressed && !self.reduced_motion {
            1.5 * self.scale
        } else {
            0.0
        };
        RectF {
            x: self.x - self.motion.0 as f32 + inset,
            y: self.y - self.motion.1 as f32 + inset,
            width: (self.w - 2.0 * inset).max(2.0),
            height: (self.h - 2.0 * inset).max(2.0),
        }
    }

    fn draw(&mut self, now: i64) {
        let pal = palette(&self.style);
        let s = self.scale;
        let boxr = self.box_rel();
        self.canvas.clear(0, self.motion.2, self.motion.3);
        draw_capsule(&self.canvas, boxr, self.radius, &self.style);
        if let Some(glass) = &self.glass {
            glass.draw(&self.canvas, boxr, self.radius, pal.fill);
        }
        if !self.expanded_flag {
            if let Some(notice) = self
                .battery_notice
                .as_ref()
                .filter(|_| self.battery_in_front())
            {
                self.canvas.draw_text(
                    &notice.name,
                    FontKind::SemiBold,
                    12.0 * s,
                    RectF {
                        y: boxr.y + 4.0 * s,
                        height: 16.0 * s,
                        ..boxr
                    },
                    pal.text,
                    true,
                );
                self.canvas.draw_text(
                    &notice.status,
                    FontKind::Regular,
                    11.0 * s,
                    RectF {
                        y: boxr.y + 19.0 * s,
                        height: 16.0 * s,
                        ..boxr
                    },
                    if notice.low { 0xFFFF6961 } else { pal.muted },
                    true,
                );
            } else if self.compact_lyrics_visible() {
                self.draw_compact_lyrics(boxr);
            } else if self.compact_media_visible() {
                self.draw_compact_music(boxr);
            } else if self.style.clock {
                let (_, _, _, _, hh, mm, _) = win32::local_time();
                let time = format!("{hh:02}:{mm:02}");
                self.canvas.draw_text(
                    &time,
                    FontKind::SemiBold,
                    boxr.height * 0.37,
                    RectF {
                        height: boxr.height,
                        ..boxr
                    },
                    pal.text,
                    true,
                );
                if let Some((pct, charging, present)) = macdock_native::sys::system_battery() {
                    if present && pct >= 0 {
                        let bh = boxr.height;
                        let bx = boxr.x + boxr.width - bh * 1.47;
                        // Pastilla de batería simplificada (DrawBattery).
                        self.canvas.draw_text(
                            &format!("{pct}%"),
                            FontKind::SemiBold,
                            bh * 0.30,
                            RectF {
                                x: bx + bh * 0.46,
                                y: boxr.y,
                                width: bh * 0.82,
                                height: bh,
                            },
                            pal.text,
                            true,
                        );
                        let _ = charging;
                    }
                }
            } else {
                draw_eyes(
                    &self.canvas,
                    (boxr.x, boxr.y, boxr.width, boxr.height),
                    &self.style,
                    &self.eye_pose(),
                );
            }
            if let Some((temp, code)) = if self.battery_in_front()
                || self.compact_media_visible()
                || self.compact_lyrics_visible()
            {
                None
            } else {
                self.weather
            } {
                let h = boxr.height;
                draw_weather_glyph(
                    &self.canvas,
                    boxr.x + 4.0 * s + h * 0.45,
                    boxr.y + h * 0.5,
                    h * 0.11,
                    code,
                    &pal,
                );
                self.canvas.draw_text(
                    &format!("{temp}°"),
                    FontKind::SemiBold,
                    h * 0.30,
                    RectF {
                        x: boxr.x + 4.0 * s,
                        y: boxr.y,
                        width: 38.0 * s,
                        height: h,
                    },
                    pal.muted,
                    true,
                );
            }
        } else {
            self.draw_expanded(boxr, now);
        }
        // Fundido direccional: la copia saliente (capturada una vez al
        // cambiar de panel) se desliza encima sin asignar por fotograma.
        if let Some(img) = self.fade_img.as_ref() {
            let p = ease_in_out(timed_progress(
                self.fade_start.elapsed().as_millis(),
                ISLAND_PANEL_FADE_MS,
            ));
            if p < 1.0 {
                let state = self.canvas.save();
                if let Some(path) = self.canvas.rounded_rect_path(boxr, self.radius) {
                    self.canvas.clip_path_intersect(&path);
                    let dx = (-self.fade_dir as f32 * p * boxr.width) as i32;
                    self.canvas
                        .graphics()
                        .draw_image_full(img, (dx, 0, self.fade_w, self.fade_h));
                }
                self.canvas.restore(state);
            }
        }
        self.window.present(self.motion.0, self.motion.1, 255);
    }

    fn fmt_hm(&self, hh: i32, mm: i32) -> String {
        if self.clock12 {
            let h12 = if hh % 12 == 0 { 12 } else { hh % 12 };
            let suf = if hh < 12 { "a. m." } else { "p. m." };
            format!("{h12}:{mm:02} {suf}")
        } else {
            format!("{hh:02}:{mm:02}")
        }
    }

    fn fmt_hms(&self, hh: i32, mm: i32, ss: i32) -> String {
        if self.clock12 {
            let h12 = if hh % 12 == 0 { 12 } else { hh % 12 };
            let suf = if hh < 12 { "a. m." } else { "p. m." };
            format!("{h12}:{mm:02}:{ss:02} {suf}")
        } else {
            format!("{hh:02}:{mm:02}:{ss:02}")
        }
    }

    /// Reloj u ojos en una cabecera pequeña (DrawClock/DrawEyes).
    fn draw_header_clock(&self, header: RectF, pal: &Palette) {
        if self.style.clock {
            let (_, _, _, _, hh, mm, _) = win32::local_time();
            let txt = self.fmt_hm(hh as i32, mm as i32);
            self.canvas.draw_text_named_styled(
                &txt,
                "Inter SemiBold",
                header.height * 0.37,
                0,
                header,
                pal.text,
                true,
                true,
            );
        } else {
            draw_eyes(
                &self.canvas,
                (header.x, header.y, header.width, header.height),
                &self.style,
                &self.eye_pose(),
            );
        }
    }

    /// Chevron de navegación (DrawPanelArrow, Island.cs:2124).
    fn draw_panel_arrow(&self, area: RectF, dir: f32) {
        let color = if self.style.light {
            argb(140, 0, 0, 0)
        } else {
            argb(140, 255, 255, 255)
        };
        if let Some(pen) = macdock_native::gdiplus::Pen::new(color, 1.35 * self.scale) {
            let px = area.x + area.width / 2.0;
            let py = area.y + area.height / 2.0;
            let dx = dir * 2.5 * self.scale;
            let dy = 4.5 * self.scale;
            self.canvas
                .graphics()
                .draw_line_f(&pen, px - dx, py - dy, px + dx, py);
            self.canvas
                .graphics()
                .draw_line_f(&pen, px + dx, py, px - dx, py + dy);
        }
    }

    fn draw_expanded(&mut self, boxr: RectF, _now: i64) {
        let s = self.scale;
        let pal = palette(&self.style);
        let header_h = (26.0 * s).round_ties_even().min(boxr.height);
        let header = RectF {
            x: boxr.x,
            y: boxr.y,
            width: boxr.width,
            height: header_h,
        };
        if !self.settled() {
            // En movimiento (Island.cs:1287): barras si hay música en
            // el panel; si no, ojos.
            if self.nav.current == IslandPanel::Music && self.has_music() {
                self.draw_bars(
                    header.x + header_h * 0.65,
                    header.y + header_h / 2.0,
                    header_h / 40.0,
                );
            } else {
                draw_eyes(
                    &self.canvas,
                    (header.x, header.y, header.width, header.height),
                    &self.style,
                    &self.eye_pose(),
                );
            }
            return;
        }
        let has_music = self.has_music();
        let has_dev = !self.peripherals.is_empty();
        let panel_count = self.nav.count(has_music, has_dev, &self.style);
        if boxr.height < 106.0 * s || panel_count == 0 {
            self.draw_header_clock(header, &pal);
            return;
        }
        let caption = self.compact.3 as f32 * 0.26;
        let navigation = panel_count > 1;
        let side_arrows = navigation && boxr.width >= 280.0 * s;
        let title = PANEL_TITLES[self.nav.current.index()];
        if side_arrows {
            self.canvas.draw_text_named_styled(
                title,
                "Inter SemiBold",
                caption,
                0,
                header,
                pal.text,
                true,
                true,
            );
            if self.nav.current != IslandPanel::Today {
                let time_area = RectF {
                    x: header.x + header.width * 3.0 / 4.0,
                    y: header.y,
                    width: header.width / 4.0,
                    height: header.height,
                };
                self.draw_header_clock(time_area, &pal);
            }
        } else {
            if self.nav.current != IslandPanel::Today {
                self.draw_header_clock(header, &pal);
            }
            self.canvas.draw_text_named_styled(
                title,
                "Inter SemiBold",
                caption,
                0,
                RectF {
                    x: header.x + 32.0 * s,
                    y: header.y + 7.0 * s,
                    width: header.width / 3.0,
                    height: 17.0 * s,
                },
                pal.muted,
                false,
                false,
            );
        }
        let mut content = RectF {
            x: boxr.x,
            y: header.y + header.height,
            width: boxr.width,
            height: (boxr.y + boxr.height) - (header.y + header.height),
        };
        let mut left_arrow: Option<RectF> = None;
        let mut right_arrow: Option<RectF> = None;
        if side_arrows {
            let gutter = (26.0 * s).round_ties_even();
            let ah = content.height.min((36.0 * s).round_ties_even());
            let top = content.y + (content.height - ah) / 2.0;
            left_arrow = Some(RectF {
                x: boxr.x,
                y: top,
                width: gutter,
                height: ah,
            });
            right_arrow = Some(RectF {
                x: boxr.x + boxr.width - gutter,
                y: top,
                width: gutter,
                height: ah,
            });
            content.x += gutter;
            content.width -= 2.0 * gutter;
        }
        match self.nav.current {
            IslandPanel::Music => self.draw_music(content),
            IslandPanel::Devices => self.draw_devices(content),
            _ => self.draw_status(content),
        }
        if let Some(a) = left_arrow {
            self.draw_panel_arrow(a, -1.0);
        }
        if let Some(a) = right_arrow {
            self.draw_panel_arrow(a, 1.0);
        }
    }

    fn fill_tri(&self, cx: f32, cy: f32, dir: f32, hw: f32, hh: f32, color: u32) {
        if let Some(path) = macdock_native::gdiplus::Path::new() {
            let pts = [
                macdock_native::gdiplus::PointF {
                    x: cx - dir * hw,
                    y: cy - hh,
                },
                macdock_native::gdiplus::PointF {
                    x: cx - dir * hw,
                    y: cy + hh,
                },
                macdock_native::gdiplus::PointF {
                    x: cx + dir * hw,
                    y: cy,
                },
            ];
            path.add_polygon_f(&pts);
            self.canvas.fill_path(&path, color);
        }
    }

    /// Panel Música (DrawMusicPanel): carátula, ecualizador
    /// (PeakMeter), título/artista o letra, transporte y volumen.
    fn draw_music(&mut self, content: RectF) {
        let s = (content.width / 350.0).min(content.height / 106.0);
        if s <= 0.0 {
            return;
        }
        let pal = palette(&self.style);
        if !self.has_music() {
            self.rect_prev = RectF::default();
            self.rect_play = RectF::default();
            self.rect_next = RectF::default();
            self.canvas.draw_text_named_styled(
                "Nada en reproducción",
                "Inter",
                15.0 * s,
                0,
                content,
                pal.muted,
                true,
                true,
            );
            return;
        }
        let ox = content.x + (content.width - 350.0 * s) / 2.0;
        let oy = content.y + (content.height - 106.0 * s) / 2.0;
        // Carátula (sin ella, el juez no dibuja nada en ese hueco).
        let cover = RectF {
            x: ox + 17.0 * s,
            y: oy + 8.0 * s,
            width: 84.0 * s,
            height: 84.0 * s,
        };
        if let Some(art) = &self.track_art {
            self.canvas.draw_image_rect_f(art, cover);
        }
        self.draw_bars(ox + 306.0 * s, oy + 15.0 * s, s);
        self.canvas.draw_text_named_styled(
            &self.track_title.clone(),
            "Inter SemiBold",
            17.0 * s,
            1,
            RectF {
                x: ox + 114.0 * s,
                y: oy + 1.0 * s,
                width: 188.0 * s,
                height: 23.0 * s,
            },
            pal.text,
            false,
            false,
        );
        let lyric_now = self.lyric_now();
        let artist_shown = if !lyric_now.is_empty() {
            lyric_now
        } else {
            self.track_artist.clone()
        };
        if !artist_shown.is_empty() {
            self.canvas.draw_text_named_styled(
                &artist_shown,
                "Inter",
                13.0 * s,
                0,
                RectF {
                    x: ox + 114.0 * s,
                    y: oy + 23.0 * s,
                    width: 220.0 * s,
                    height: 19.0 * s,
                },
                pal.muted,
                false,
                false,
            );
        }
        self.rect_prev = RectF {
            x: ox + 114.0 * s,
            y: oy + 42.0 * s,
            width: 63.0 * s,
            height: 33.0 * s,
        };
        self.rect_play = RectF {
            x: ox + 186.0 * s,
            y: oy + 42.0 * s,
            width: 76.0 * s,
            height: 33.0 * s,
        };
        self.rect_next = RectF {
            x: ox + 270.0 * s,
            y: oy + 42.0 * s,
            width: 64.0 * s,
            height: 33.0 * s,
        };
        let cy = oy + 59.0 * s;
        self.fill_tri(ox + 142.0 * s, cy, -1.0, 7.0 * s, 8.0 * s, pal.text);
        self.fill_tri(ox + 153.0 * s, cy, -1.0, 7.0 * s, 8.0 * s, pal.text);
        if self.track_playing {
            self.canvas.fill_rect(
                pal.text,
                (ox + 216.0 * s) as i32,
                (cy - 10.0 * s) as i32,
                (5.0 * s) as i32,
                (20.0 * s) as i32,
            );
            self.canvas.fill_rect(
                pal.text,
                (ox + 227.0 * s) as i32,
                (cy - 10.0 * s) as i32,
                (5.0 * s) as i32,
                (20.0 * s) as i32,
            );
        } else {
            self.fill_tri(ox + 224.0 * s, cy, 1.0, 10.0 * s, 11.0 * s, pal.text);
        }
        self.fill_tri(ox + 291.0 * s, cy, 1.0, 7.0 * s, 8.0 * s, pal.text);
        self.fill_tri(ox + 302.0 * s, cy, 1.0, 7.0 * s, 8.0 * s, pal.text);
        // Volumen: altavoz + pista rellenada al nivel maestro.
        self.canvas.draw_text_named_styled(
            "\u{E992}",
            "Segoe MDL2 Assets",
            13.0 * s,
            0,
            RectF {
                x: ox + 113.0 * s,
                y: oy + 81.0 * s,
                width: 20.0 * s,
                height: 18.0 * s,
            },
            pal.muted,
            false,
            false,
        );
        self.rect_volbar = RectF {
            x: ox + 135.0 * s,
            y: oy + 76.0 * s,
            width: 171.0 * s,
            height: 24.0 * s,
        };
        let bar_y = oy + 86.0 * s;
        self.canvas.fill_rounded_rect(
            pal.track,
            RectF {
                x: ox + 135.0 * s,
                y: bar_y,
                width: 171.0 * s,
                height: 5.0 * s,
            },
            2.0 * s,
        );
        if self.vol_level > 0.0 {
            self.canvas.fill_rounded_rect(
                pal.text,
                RectF {
                    x: ox + 135.0 * s,
                    y: bar_y,
                    width: 171.0 * s * self.vol_level,
                    height: 5.0 * s,
                },
                2.0 * s,
            );
        }
    }

    /// Panel Hoy/Sistema (DrawStatusPanel): hora con segundos y fecha
    /// centradas; o tres columnas CPU/Memoria/Batería.
    fn draw_status(&mut self, content: RectF) {
        let s = self.scale;
        let pal = palette(&self.style);
        let caption = self.compact.3 as f32 * 0.26;
        if self.nav.current == IslandPanel::Today {
            let (year, month, day, dow, hh, mm, ss) = win32::local_time();
            let time = self.fmt_hms(hh as i32, mm as i32, ss as i32);
            self.canvas.draw_text_named_styled(
                &time,
                "Inter SemiBold",
                28.0 * s,
                0,
                RectF {
                    x: content.x,
                    y: content.y + 6.0 * s,
                    width: content.width,
                    height: 41.0 * s,
                },
                pal.text,
                true,
                true,
            );
            let month_name = MONTHS
                .get((month as usize).saturating_sub(1))
                .copied()
                .unwrap_or("");
            let weekday = WEEKDAYS.get(dow as usize).copied().unwrap_or("");
            let mut wd = weekday.to_string();
            if let Some(first) = wd.get_mut(0..1) {
                first.make_ascii_lowercase();
            }
            let date = format!("{wd}, {day} de {month_name} de {year}");
            self.canvas.draw_text_named_styled(
                &date,
                "Inter SemiBold",
                caption,
                0,
                RectF {
                    x: content.x,
                    y: content.y + 48.0 * s,
                    width: content.width,
                    height: 21.0 * s,
                },
                pal.muted,
                true,
                true,
            );
            if let Some((temp, code)) = self.weather {
                let label = format!("{temp} °C · {}", weather_condition(code));
                self.canvas.draw_text_named_styled(
                    &label,
                    "Inter SemiBold",
                    caption,
                    0,
                    RectF {
                        x: content.x,
                        y: content.y + 71.0 * s,
                        width: content.width,
                        height: 21.0 * s,
                    },
                    pal.muted,
                    true,
                    true,
                );
            }
            return;
        }
        // CPU por delta de GetSystemTimes, RAM por GlobalMemoryStatusEx.
        let sample = win32::system_times();
        let previous = std::mem::replace(&mut self.cpu_prev, sample);
        self.cpu_text = previous
            .zip(sample)
            .and_then(|(before, after)| cpu_percent(before, after))
            .map_or_else(|| "—".into(), |percent| format!("{percent:.0}%"));
        let ram = win32::memory_status()
            .map(|m| {
                if m.total_phys() > 0 {
                    format!(
                        "{:.0}%",
                        (1.0 - m.avail_phys() as f64 / m.total_phys() as f64) * 100.0
                    )
                } else {
                    "—".into()
                }
            })
            .unwrap_or_else(|| "—".into());
        let batt = macdock_native::sys::system_battery()
            .and_then(|(pct, _charging, present)| {
                if present && pct >= 0 {
                    Some(format!("{pct}%"))
                } else {
                    None
                }
            })
            .unwrap_or_else(|| "—".into());
        let values = [
            ("CPU", self.cpu_text.clone()),
            ("Memoria", ram),
            ("Batería", batt),
        ];
        let col_w = content.width / 3.0;
        for (i, (label, value)) in values.iter().enumerate() {
            let x = content.x + i as f32 * col_w;
            self.canvas.draw_text_named_styled(
                label,
                "Inter SemiBold",
                caption,
                0,
                RectF {
                    x,
                    y: content.y + 16.0 * s,
                    width: col_w,
                    height: 21.0 * s,
                },
                pal.muted,
                true,
                true,
            );
            self.canvas.draw_text_named_styled(
                value,
                "Inter SemiBold",
                28.0 * s,
                0,
                RectF {
                    x,
                    y: content.y + 39.0 * s,
                    width: col_w,
                    height: 40.0 * s,
                },
                pal.text,
                true,
                true,
            );
        }
    }

    fn draw_devices(&self, content: RectF) {
        if self.peripherals.is_empty() {
            return; // DrawDevices vacío pinta en blanco (Island.cs:2141)
        }
        let s = self.scale;
        let pal = palette(&self.style);
        let caption = self.compact.3 as f32 * 0.26;
        let now = now_ms();
        let margin = 14.0 * s;
        let cell = (content.width - margin * 2.0) / 4.0;
        let ring = ((cell - 4.0 * s).min(content.height - 22.0 * s)).max(18.0 * s);
        let block = ring + 17.0 * s;
        let top = content.y + ((content.height - block) / 2.0).max(0.0);
        for (i, entry) in self
            .peripherals
            .iter()
            .skip(self.device_page * 4)
            .take(4)
            .enumerate()
        {
            let x = content.x + margin + i as f32 * cell;
            draw_ring(
                &self.canvas,
                x + (cell - ring) / 2.0,
                top,
                ring,
                entry,
                now,
                self.style.light,
                self.style.eyes,
                0,
                false,
            );
            let level = entry
                .percent
                .map(|p| format!("{p}%"))
                .unwrap_or_else(|| "—".into());
            self.canvas.draw_text_named_styled(
                &level,
                "Inter SemiBold",
                caption,
                0,
                RectF {
                    x,
                    y: top + ring + 1.0 * s,
                    width: cell,
                    height: 16.0 * s,
                },
                pal.text,
                true,
                true,
            );
        }
    }

    /// ¿La forma animada ya está asentada en su destino?
    pub fn settled(&self) -> bool {
        let (tx, ty, tw, th, _) = self.target_rect();
        (self.x - tx).abs() < 0.01
            && (self.y - ty).abs() < 0.01
            && (self.w - tw).abs() < 0.01
            && (self.h - th).abs() < 0.01
            && self.vx.abs() < 0.01
    }

    /// Ms máximos a bloquear esperando mensaje sin perder el siguiente
    /// cambio visible: un disparo, sin timer fijo. Animando (resorte,
    /// fundido, ecualizador) = pasos de 16 ms hasta asentar; en reposo,
    /// el mínimo entre el plazo del parpadeo, el siguiente minuto del
    /// reloj (si se muestra reloj o el panel Hoy) y la auto-contracción.
    /// ¿Hay pista con título? (`HasMusic` del juez).
    fn has_music(&self) -> bool {
        self.style.media
            && (!self.track_title.trim().is_empty() || !self.track_artist.trim().is_empty())
    }

    /// Posición estimada de la pista (reloj de la línea de letra).
    fn lyric_pos(&self) -> f64 {
        if self.track_playing && self.track_poll_ms > 0 {
            self.track_pos_at + ((now_ms() - self.track_poll_ms).max(0) as f64) / 1000.0
        } else {
            self.track_pos_at
        }
    }

    /// Línea de letra vigente según la posición estimada.
    fn lyric_now(&self) -> String {
        lyric_at(&self.lyric_lines, self.lyric_pos())
            .unwrap_or_default()
            .to_string()
    }

    /// Línea vigente no vacía (frente compacto de letras del juez).
    fn lyric_line_now(&self) -> Option<&str> {
        lyric_at(&self.lyric_lines, self.lyric_pos()).filter(|t| !t.is_empty())
    }

    /// ¿Se muestran las letras compactas? (`PresentLyrics`, Island.cs:1868).
    fn compact_lyrics_visible(&self) -> bool {
        self.has_music() && self.lyric_line_now().is_some()
    }

    /// ¿Se muestra la pastilla compacta con música? (juez:
    /// `HasMusic && track` sin letras al frente).
    fn compact_media_visible(&self) -> bool {
        self.has_music() && self.lyric_line_now().is_none()
    }

    pub(crate) fn set_online_lyrics(&mut self, enabled: bool) {
        let enabled = enabled && self.style.media;
        if self.online_lyrics.is_some() == enabled {
            return;
        }
        self.online_lyrics = enabled.then(|| std::sync::Arc::new(()));
        self.lyric_rx = None;
        self.lyric_key.clear();
        self.media_due_ms = now_ms();
    }

    pub(crate) fn apply_config(&mut self, cfg: &Config, light: bool) {
        self.style = IslandStyle::from_config(cfg, light, self.style.dpi_scale);
        self.motion_options = (cfg.anim_ventanas, cfg.app_nap);
        self.sync_motion_policy();
        self.clock12 = cfg.clock12h;
        self.visualizer = cfg.musica_visualizador;
        self.configure_weather(cfg);
        if !cfg.isla_bateria || !cfg.battery_hub {
            self.battery_notice = None;
            self.system_power = None;
            self.peripheral_low.clear();
        }
        self.set_glass(cfg);
        let rest = dimensions(&self.style, self.scale);
        let (compact, expanded, motion) = place_bounds(
            &self.style,
            self.scale,
            self.work,
            self.bar_hidden,
            self.bar_height_px,
            false,
            rest,
        );
        let (base, _, _) = place_bounds(
            &IslandStyle {
                offset: (0, 0),
                ..self.style
            },
            self.scale,
            self.work,
            self.bar_hidden,
            self.bar_height_px,
            false,
            rest,
        );
        self.compact = compact;
        self.expanded = expanded;
        self.motion = motion;
        self.offset = (compact.0 - base.0, compact.1 - base.1);
        self.x = compact.0 as f32;
        self.y = compact.1 as f32;
        self.w = compact.2 as f32;
        self.h = compact.3 as f32;
        self.radius = (compact.3 as f32 - 1.0) / 2.0;
        self.ui.borrow_mut().bounds = ((motion.0, motion.1), expanded);
        self.snap();
        self.media_due_ms = now_ms();
        self.pending_draw = true;
    }

    fn configure_weather(&mut self, cfg: &Config) {
        let city = if cfg.isla_clima {
            cfg.isla_ciudad.as_str()
        } else {
            ""
        };
        if self.weather_city == city {
            return;
        }
        self.weather_city = city.to_owned();
        self.weather_rx = None;
        self.weather_due = None;
        self.weather = if city.is_empty() {
            None
        } else {
            use macdock_media::weather::{cache_path, now_ticks, read_cache, TICKS_PER_MINUTE};
            let ticks = now_ticks();
            let cache = read_cache(&cache_path(std::path::Path::new(&self.data_dir)))
                .filter(|(cached_city, _, _, stamp)| {
                    city.eq_ignore_ascii_case(cached_city) && *stamp <= ticks
                })
                .filter(|(_, _, _, stamp)| *stamp > ticks - 30 * TICKS_PER_MINUTE);
            if self.weather_network {
                let remaining = cache.as_ref().map_or(0, |(_, _, _, stamp)| {
                    (stamp + 30 * TICKS_PER_MINUTE - ticks) as u64
                });
                self.weather_due = Some(
                    std::time::Instant::now()
                        + std::time::Duration::from_millis(remaining / 10_000),
                );
            }
            cache.map(|(_, temperature, code, _)| (temperature, code))
        };
    }

    fn poll_weather(&mut self) {
        use macdock_media::weather::{
            cache_path, fetch_weather, now_ticks, write_cache, WinHttpWeatherFetcher,
        };
        let now = std::time::Instant::now();
        if let Some(rx) = &self.weather_rx {
            match rx.try_recv() {
                Ok(result) => {
                    let interval = if result.is_some() { 30 * 60 } else { 5 * 60 };
                    self.weather = result.map(|value| (value.temperature, value.code));
                    if let Some((temperature, code)) = self.weather {
                        let path = cache_path(std::path::Path::new(&self.data_dir));
                        write_cache(&path, &self.weather_city, temperature, code, now_ticks());
                    }
                    self.last_draw_ms = 0;
                    self.weather_due = Some(now + std::time::Duration::from_secs(interval));
                    self.weather_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.weather_due = Some(now + std::time::Duration::from_secs(5 * 60));
                    self.weather_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if self.weather_due.is_some_and(|at| now >= at) {
            self.weather_due = None;
            let city = self.weather_city.clone();
            let (tx, rx) = std::sync::mpsc::channel();
            self.weather_rx = Some(rx);
            std::thread::spawn(move || {
                win32::describe_current_worker("macdock-island-weather");
                let result = fetch_weather(&city, &WinHttpWeatherFetcher::new());
                let _ = tx.send(result);
            });
        }
    }

    pub(crate) fn apply_music(&mut self, options: crate::player_window::Surfaces) {
        self.pending_draw = true;
        self.style.media = options.island;
        self.visualizer = options.visualizer;
        self.set_online_lyrics(options.online);
        if !options.island {
            self.media_rx = None;
            self.clear_track();
        }
        self.media_due_ms = now_ms();
    }

    fn clear_track(&mut self) {
        self.track_key.clear();
        self.track_title.clear();
        self.track_artist.clear();
        self.track_playing = false;
        self.track_duration = -1.0;
        self.track_pos_at = 0.0;
        self.track_poll_ms = 0;
        self.track_art = None;
        self.cover_glow = 0;
        self.lyric_lines.clear();
        self.lyric_rx = None;
        self.lyric_key.clear();
    }

    /// Sondeo GSMTC en hilo corto (como el ThreadPool del juez):
    /// al vencer el plazo lanza una lectura y recoge la anterior.
    /// Intervalo: 2 s reproduciendo, 5 s en pausa/sin pista.
    fn poll_media(&mut self, now: i64) {
        if !self.style.media {
            return;
        }
        if let Some(rx) = &self.lyric_rx {
            if let Ok((key, lines)) = rx.try_recv() {
                self.lyric_rx = None;
                if key == self.track_key {
                    self.lyric_key = key;
                    self.lyric_lines = lines;
                }
            }
        }
        if let Some(rx) = &self.media_rx {
            if let Ok((np, vol)) = rx.try_recv() {
                self.media_rx = None;
                if let Some((v, m)) = vol {
                    self.vol_level = v;
                    self.vol_muted = m;
                }
                match np {
                    Some(np) => {
                        if np.key != self.track_key {
                            if self.style.event_expand
                                && np.playing
                                && !self.track_key.is_empty()
                                && !self.expanded_flag
                            {
                                self.expanded_flag = true;
                                self.nav.current = IslandPanel::Music;
                                self.last_input_ms = now;
                            }
                            self.track_key = np.key.clone();
                            self.lyric_lines.clear();
                            self.track_art = np
                                .thumb
                                .as_deref()
                                .and_then(macdock_native::gdiplus::BitmapImage::from_image_bytes);
                            self.cover_glow = self
                                .track_art
                                .as_ref()
                                .and_then(|art| {
                                    let px = art.read_argb_pixels()?;
                                    Some(cover_glow_color(
                                        &px,
                                        art.width.max(0) as usize,
                                        art.height.max(0) as usize,
                                    ))
                                })
                                .unwrap_or(0);
                        }
                        self.track_title = np.title.clone();
                        self.track_artist = np.artist.clone();
                        self.track_playing = np.playing;
                        self.track_duration = np.duration;
                        self.track_pos_at = np.position;
                        self.track_poll_ms = now;
                        if np.key != self.lyric_key && self.lyric_rx.is_none() {
                            let key = np.key.clone();
                            let dir = std::path::PathBuf::from(self.data_dir.clone());
                            let (title, artist) = (np.title.clone(), np.artist.clone());
                            let permission =
                                self.online_lyrics.as_ref().map(std::sync::Arc::downgrade);
                            self.lyric_rx = Some(crate::ui_worker::submit(move || {
                                let cache = macdock_media::lyrics::LyricsCache::new();
                                let lines = cache.load(
                                    &dir,
                                    &title,
                                    &artist,
                                    &|| {
                                        permission
                                            .as_ref()
                                            .and_then(std::sync::Weak::upgrade)
                                            .is_none()
                                    },
                                    &macdock_media::lyrics::WinHttpLyricsFetcher,
                                );
                                (key, lines)
                            }));
                        }
                        self.media_due_ms = now + if np.playing { 2000 } else { 5000 };
                    }
                    None => {
                        self.clear_track();
                        self.media_due_ms = now + 5000;
                    }
                }
            }
        }
        if self.media_rx.is_none() && now >= self.media_due_ms {
            let (tx, rx) = std::sync::mpsc::channel();
            self.media_rx = Some(rx);
            std::thread::spawn(move || {
                win32::describe_current_worker("macdock-island-media");
                let _ = tx.send((
                    macdock_native::sys::now_playing(),
                    macdock_native::sys::master_volume(),
                ));
            });
        }
    }

    pub fn wake_ms(&self) -> Option<u64> {
        let paused = crate::game_mode::effects().pause_updates;
        [
            self.wake_ms_at(now_ms()),
            self.pending_draw
                .then(|| (16 - (now_ms() - self.last_draw_ms)).clamp(1, 16) as u64),
            self.glass.as_ref().and_then(|f| f.wake()),
            self.weather_rx.as_ref().filter(|_| !paused).map(|_| 100),
            self.weather_due.filter(|_| !paused).map(|at| {
                at.saturating_duration_since(std::time::Instant::now())
                    .as_millis() as u64
            }),
            self.battery_notice
                .as_ref()
                .map(|notice| (notice.until - now_ms()).max(1) as u64),
        ]
        .into_iter()
        .flatten()
        .min()
    }

    fn can_animate_eyes(&self) -> bool {
        !self.style.clock && !self.expanded_flag && !self.reduced_motion
    }

    fn eye_pose(&self) -> IslandEyes {
        let mut eyes = self.blink.eyes;
        if self.hover_at.is_some() || self.pointer_gaze != 0.0 {
            eyes.look = self.pointer_gaze;
        }
        eyes
    }

    pub fn wake_ms_at(&self, now: i64) -> Option<u64> {
        let animate_eyes = self.can_animate_eyes();
        let animating = self.drag.is_some()
            || (!self.reduced_motion
                && (!self.settled()
                    || self.nav.fading
                    || self.eq_running
                    || animate_eyes
                        && (self.blink.active() || self.pointer_gaze != self.gaze_target)));
        let mut blink_in: Option<u64> = None;
        if animate_eyes && self.style.blink {
            if let Some(d) = self.blink.deadline_ms() {
                blink_in = Some(((d - now).max(16)) as u64);
            }
        }
        let clock_visible = (!self.expanded_flag && self.style.clock)
            || (self.expanded_flag && self.nav.current == IslandPanel::Today);
        let clock_in = if clock_visible {
            let (sec, ms) = clock_parts();
            Some(ms_to_next_minute(sec, ms))
        } else {
            None
        };
        let paused = crate::game_mode::effects().pause_updates;
        let media_in = if self.style.media && !paused {
            Some(if self.media_rx.is_some() || self.lyric_rx.is_some() {
                50
            } else {
                ((self.media_due_ms - now).max(16)) as u64
            })
        } else {
            None
        };
        let auto_in = if self.expanded_flag && self.style.auto_contract {
            Some(
                ((self.last_input_ms + self.style.auto_contract_seconds.max(0) as i64 * 1000 - now)
                    .max(16)) as u64,
            )
        } else {
            None
        };
        [
            wake_from_parts(animating, blink_in, clock_in, auto_in, media_in),
            self.hover_at.map(|_| 120),
            (self.track_playing && self.expanded_flag && !paused).then_some(250),
        ]
        .into_iter()
        .flatten()
        .min()
    }

    /// `--trim`: soltar la captura retenida del fundido.
    pub fn trim(&mut self) {
        self.fade_img = None;
        self.fade_buf.clear();
        self.fade_buf.shrink_to_fit();
    }

    /// Actualiza los periféricos del panel (`Isla.SetPeripherals` del
    /// juez, al cambiar el snapshot de BatteryHub).
    pub fn set_peripherals(&mut self, entries: Vec<PeripheralEntry>) {
        self.peripherals = entries;
        self.device_page = self
            .device_page
            .min(self.peripherals.len().div_ceil(4).saturating_sub(1));
    }

    fn battery_in_front(&self) -> bool {
        self.battery_notice.is_some() && (!self.style.media_first || !self.has_music())
    }

    fn show_battery(
        &mut self,
        name: &str,
        percent: Option<i32>,
        charging: Option<bool>,
        low: bool,
    ) {
        let level = percent.map_or_else(|| "Sin lectura".to_owned(), |pct| format!("{pct}%"));
        let status = if low {
            format!("Batería baja · {level}")
        } else {
            match charging {
                Some(true) => format!("Conectada · {level}"),
                Some(false) => format!("Desconectada · {level}"),
                None => level,
            }
        };
        self.battery_notice = Some(BatteryNotice {
            name: name.to_owned(),
            status,
            low,
            until: now_ms() + i64::from(self.style.notice_seconds) * 1000,
        });
        self.last_draw_ms = 0;
    }

    pub fn update_peripheral_notice(
        &mut self,
        cfg: &Config,
        old: &[PeripheralEntry],
        new: &[PeripheralEntry],
    ) {
        if !cfg.isla_bateria || !cfg.battery_hub {
            return;
        }
        let mut notice = None;
        for device in new.iter().filter(|d| d.connected) {
            let previous = old
                .iter()
                .find(|old| old.id.eq_ignore_ascii_case(&device.id) && old.connected);
            let id = device.id.to_lowercase();
            if device.charging == Some(true)
                || device
                    .percent
                    .is_some_and(|pct| pct > cfg.isla_umbral_bateria + 5)
            {
                self.peripheral_low.remove(&id);
            }
            let low = device.charging != Some(true)
                && device.percent.is_some_and(|pct| {
                    crossed_battery_threshold(
                        previous.and_then(|p| p.percent),
                        pct,
                        cfg.isla_umbral_bateria,
                    )
                })
                && self.peripheral_low.insert(id);
            let charging_changed = previous
                .and_then(|p| p.charging)
                .zip(device.charging)
                .is_some_and(|(old, new)| old != new);
            if notice.is_none() && (low || charging_changed || previous.is_none()) {
                notice = Some((device, low));
            }
        }
        if let Some((device, low)) = notice {
            self.show_battery(&device.name, device.percent, device.charging, low);
        }
    }

    pub fn update_system_notice(&mut self, cfg: &Config) {
        if !cfg.isla_bateria || !cfg.battery_hub {
            self.system_power = None;
            return;
        }
        let sample = macdock_native::sys::system_battery()
            .filter(|&(pct, _, present)| present && pct >= 0)
            .map(|(pct, plugged, _)| (pct, plugged));
        let old = std::mem::replace(&mut self.system_power, sample);
        if let Some(((before, was_plugged), (percent, plugged))) = old.zip(sample) {
            let low = !plugged
                && crossed_battery_threshold(Some(before), percent, cfg.isla_umbral_bateria);
            if low || was_plugged != plugged {
                self.show_battery("Batería del equipo", Some(percent), Some(plugged), low);
            }
        }
    }

    /// `SyncPlayback` del juez (Island.cs:1773): en el panel Música
    /// expandido o en la pastilla compacta con música, reproduciendo,
    /// arranca el PeakMeter y avanza las barras; al salir para y limpia.
    fn sync_equalizer(&mut self, now: i64) {
        let in_view = if self.expanded_flag {
            self.nav.current == IslandPanel::Music
        } else {
            // Juez: sin temporizador de letras activo (`inView` compacto).
            self.compact_media_visible() && self.lyric_lines.is_empty()
        };
        let animate = !crate::game_mode::effects().pause_updates
            && !self.reduced_motion
            && self.visualizer
            && self.style.media
            && self.has_music()
            && self.track_playing
            && in_view
            && self.style.animations != 0;
        if animate {
            #[cfg(feature = "test-harness")]
            if std::env::var_os("MACDOCK_TEST_REPOSO").is_some() {
                crate::out("REPOSO_INVALIDO: ecualizador con reproducción activa");
                std::process::exit(3);
            }
            let meter = self.meter.get_or_insert_with(PeakMeter::new);
            if !self.eq_running {
                meter.start();
                self.eq_running = true;
                self.last_beat_ms = now;
            }
            let level = bars_level(meter.peak());
            let dt = bars_dt_ms(now - self.last_beat_ms);
            self.last_beat_ms = now;
            advance_bars_state(&mut self.bars, &mut self.bar_vel, level, dt);
        } else if self.eq_running {
            if let Some(m) = &self.meter {
                m.stop();
            }
            self.eq_running = false;
            self.bars = [0.0; 5];
            self.bar_vel = [0.0; 5];
        }
    }

    /// Barras del ecualizador (`DrawBars`, Island.cs:2029): altura
    /// `(2,5 + barra)·s`, centradas en `y`.
    fn draw_bars(&self, x: f32, y: f32, s: f32) {
        let pal = palette(&self.style);
        for i in 0..5 {
            let bar = (2.5 + self.bars[i].max(0.0)) * s;
            self.canvas.fill_rect(
                pal.text,
                (x + i as f32 * 5.0 * s) as i32,
                (y - bar / 2.0) as i32,
                (2.7 * s) as i32,
                bar as i32,
            );
        }
    }

    /// Letras compactas (`PresentLyrics`, Island.cs:1868): línea
    /// anterior y siguiente atenuadas, activa con desplazamiento de
    /// entrada y palabra karaoke en acento (medida por prefijos; el
    /// juez usa rangos de caracteres de GDI).
    fn draw_compact_lyrics(&mut self, boxr: RectF) {
        let pos = self.lyric_pos();
        let index = self.lyric_lines.partition_point(|l| l.at <= pos);
        if index == 0 {
            return;
        }
        let Some(active) = self.lyric_lines.get(index - 1) else {
            return;
        };
        if active.text.is_empty() {
            return;
        }
        let active_text = active.text.clone();
        let active_words = active.words.clone();
        let active_at = active.at;
        let prev_text = if index > 1 {
            self.lyric_lines.get(index - 2).map(|l| l.text.clone())
        } else {
            None
        };
        let next_text = self.lyric_lines.get(index).map(|l| l.text.clone());
        let h = boxr.height;
        let x = boxr.x + h * 0.35;
        let width = (boxr.width - 2.0 * h * 0.35).max(1.0);
        let slide = lyric_slide(self.style.animations, index, pos, active_at, h);
        let pal = palette(&self.style);
        let size = h * 0.26;
        let line_h = h * 0.38;
        let viewport = RectF {
            x,
            y: boxr.y + h * 0.10,
            width,
            height: h * 0.8,
        };
        let Some(clip) = self.canvas.rounded_rect_path(viewport, 0.0) else {
            return;
        };
        let state = self.canvas.save();
        self.canvas.clip_path_intersect(&clip);
        let draw_line = |canvas: &Canvas, text: &str, y: f32, color: u32| {
            canvas.draw_text_named_styled(
                text,
                "Inter SemiBold",
                size,
                0,
                RectF {
                    x,
                    y,
                    width,
                    height: line_h,
                },
                color,
                false,
                false,
            );
        };
        let line_y = boxr.y + h * 0.13 + slide;
        if slide > 0.0 {
            if let Some(prev) = &prev_text {
                draw_line(
                    &self.canvas,
                    prev,
                    boxr.y + h * 0.13 + slide - line_h,
                    pal.muted,
                );
            }
        }
        draw_line(&self.canvas, &active_text, line_y, pal.text);
        if let Some(words) = &active_words {
            if let Some(w) = lyric_word_at(words, pos) {
                let start_b = utf16_to_byte(&active_text, words[w].start);
                let stop_u16 = if w + 1 < words.len() {
                    words[w + 1].start
                } else {
                    active_text.encode_utf16().count()
                };
                let stop_b = utf16_to_byte(&active_text, stop_u16);
                if stop_b > start_b {
                    let (w0, _) = self.canvas.measure_text_named(
                        &active_text[..start_b],
                        "Inter SemiBold",
                        size,
                    );
                    let (w1, _) = self.canvas.measure_text_named(
                        &active_text[..stop_b],
                        "Inter SemiBold",
                        size,
                    );
                    let accent = if self.style.light {
                        argb(255, 148, 94, 0)
                    } else {
                        argb(255, 255, 194, 75)
                    };
                    if let Some(hl) = self.canvas.rounded_rect_path(
                        RectF {
                            x: x + w0,
                            y: line_y,
                            width: (w1 - w0).max(0.0),
                            height: line_h,
                        },
                        0.0,
                    ) {
                        self.canvas.clip_path_intersect(&hl);
                        draw_line(&self.canvas, &active_text, line_y, accent);
                    }
                }
            }
        }
        if let Some(next) = &next_text {
            draw_line(&self.canvas, next, boxr.y + h * 0.51 + slide, pal.muted);
        }
        self.canvas.restore(state);
    }

    /// Pastilla compacta con música (`DrawCompactMusic`,
    /// Island.cs:2046): barras, reloj u ojos felices y carátula con
    /// resplandor a la derecha. Sin el cruce animado de carátula.
    fn draw_compact_music(&mut self, boxr: RectF) {
        let h = boxr.height;
        self.draw_bars(boxr.x + h * 0.65, boxr.y + h / 2.0, h / 40.0);
        if self.style.clock {
            let (_, _, _, _, hh, mm, _) = win32::local_time();
            let time = format!("{hh:02}:{mm:02}");
            self.canvas.draw_text(
                &time,
                FontKind::SemiBold,
                h * 0.37,
                boxr,
                palette(&self.style).text,
                true,
            );
        } else if self.style.animations == 2 {
            draw_eyes(
                &self.canvas,
                (boxr.x, boxr.y, boxr.width, boxr.height),
                &self.style,
                &IslandEyes {
                    happy: true,
                    ..Default::default()
                },
            );
        }
        if let Some(art) = &self.track_art {
            let cover = compact_cover_rect(boxr);
            let corner = h * 0.14;
            if !self.style.no_cover_glow && self.cover_glow != 0 {
                let g = self.cover_glow;
                self.canvas.fill_ellipse(
                    g,
                    (cover.x - corner * 1.6) as i32,
                    (cover.y - corner) as i32,
                    (cover.width + corner * 3.2) as i32,
                    (cover.height + corner * 2.0) as i32,
                );
                self.canvas.fill_ellipse(
                    g,
                    (cover.x - corner * 0.85) as i32,
                    (cover.y - corner * 0.55) as i32,
                    (cover.width + corner * 1.7) as i32,
                    (cover.height + corner * 1.1) as i32,
                );
            }
            if let Some(path) = self.canvas.rounded_rect_path(cover, corner) {
                let state = self.canvas.save();
                self.canvas.clip_path_intersect(&path);
                self.canvas.draw_image_rect_f(art, cover);
                self.canvas.restore(state);
            } else {
                self.canvas.draw_image_rect_f(art, cover);
            }
        }
    }

    pub fn set_game_no_activate(&self, enabled: bool) {
        self.window.set_game_no_activate(enabled);
    }

    pub fn destroy(&mut self) {
        self.window.destroy();
    }

    /// Un paso del runtime: consume clic/rueda, resorte, parpadeo,
    /// fundido y dibuja (máx. cada 16 ms). Lo llaman el bucle del Dock
    /// (runtime real) y el arnés de prueba.
    pub fn tick(&mut self) {
        let mut dirty = !self.settled()
            || self.nav.fading
            || self.eq_running
            || self.blink.active()
            || self.drag.is_some();
        let was_hover = self.hover_at;
        let was_pressed = self.pressed;
        let was_reduced_motion = self.reduced_motion;
        let was_expanded_flag = self.expanded_flag;
        let had_music = self.has_music();
        let paused = crate::game_mode::effects().pause_updates;
        if !paused {
            self.poll_weather();
        }
        if self
            .battery_notice
            .as_ref()
            .is_some_and(|notice| notice.until <= now_ms())
        {
            self.battery_notice = None;
            self.last_draw_ms = 0;
            dirty = true;
        }
        let now = now_ms();
        let hover_x = self.pointer(now);
        if was_hover != self.hover_at
            || was_pressed != self.pressed
            || was_reduced_motion != self.reduced_motion
            || self.drag.is_some()
        {
            dirty = true;
        }
        if self.glass.is_some() {
            let (x, y, w, h, _) = self.target_rect();
            let rect =
                win32::is_window_visible(self.window.hwnd()).then_some(macdock_native::Rect {
                    left: x as i32,
                    top: y as i32,
                    right: (x + w) as i32,
                    bottom: (y + h) as i32,
                });
            if self.glass.as_mut().is_some_and(|glass| glass.tick(rect)) {
                self.draw(now);
            }
        }
        if !paused {
            self.poll_media(now);
        }
        self.sync_equalizer(now);
        let (mut toggle, wheel, arrow, click) = {
            let mut u = self.ui.borrow_mut();
            let v = (u.toggle, u.wheel, u.arrow, u.click.take());
            u.toggle = false;
            u.wheel = 0;
            u.arrow = 0;
            v
        };
        // Clic en transporte/volumen del panel Música (Island.cs):
        // teclas multimedia y volumen maestro; no expande/contrae.
        if let Some((cx, cy)) = click {
            if self.expanded_flag
                && self.nav.current == IslandPanel::Music
                && self.has_music()
                && self.settled()
            {
                let (px, py) = (cx as f32, cy as f32);
                let inr =
                    |r: RectF| px >= r.x && px < r.x + r.width && py >= r.y && py < r.y + r.height;
                let vk = if inr(self.rect_prev) {
                    Some(0xB1u8)
                } else if inr(self.rect_play) {
                    Some(0xB3u8)
                } else if inr(self.rect_next) {
                    Some(0xB0u8)
                } else {
                    None
                };
                if let Some(vk) = vk {
                    macdock_native::sys::media_key(&[vk]);
                    self.media_due_ms = now + 300;
                    toggle = false;
                } else if inr(self.rect_volbar) {
                    let v = ((px - self.rect_volbar.x) / self.rect_volbar.width.max(1.0))
                        .clamp(0.0, 1.0);
                    macdock_native::sys::queue_master_volume(v, Some(false));
                    self.vol_level = v;
                    self.vol_muted = false;
                    toggle = false;
                }
            }
        }
        if arrow != 0 {
            self.last_input_ms = now;
            if self.expanded_flag {
                // ArrowAt exige la forma asentada (Island.cs:698).
                if self.settled() {
                    let fading = std::mem::take(&mut self.nav.fading);
                    if let Some((_from, to)) = self.nav.switch(
                        arrow,
                        self.has_music(),
                        !self.peripherals.is_empty(),
                        &self.style,
                    ) {
                        self.begin_fade_to(to, arrow);
                    } else {
                        self.nav.fading = fading;
                    }
                }
            } else {
                toggle = true;
            }
        }
        if toggle {
            if self.expanded_flag {
                self.expanded_flag = false;
            } else if self
                .nav
                .count(self.has_music(), !self.peripherals.is_empty(), &self.style)
                > 0
            {
                self.expanded_flag = true;
                if self.style.forget_panel {
                    self.nav.current = IslandPanel::Music;
                    if !self.nav.available(
                        IslandPanel::Music,
                        self.has_music(),
                        !self.peripherals.is_empty(),
                        &self.style,
                    ) {
                        self.nav.current = self.nav.current_available(
                            false,
                            !self.peripherals.is_empty(),
                            &self.style,
                        );
                    }
                }
            }
            self.last_input_ms = now;
        }
        if wheel != 0 && self.expanded_flag && self.nav.current == IslandPanel::Devices {
            let pages = self.peripherals.len().div_ceil(4).max(1);
            self.device_page = (self.device_page as i32 - wheel).rem_euclid(pages as i32) as usize;
            self.last_input_ms = now;
        }
        if auto_contract_due(
            self.expanded_flag,
            self.style.auto_contract,
            self.style.auto_contract_seconds,
            self.last_input_ms,
            now,
        ) {
            self.expanded_flag = false;
        }
        if toggle || wheel != 0 || arrow != 0 || click.is_some() {
            dirty = true;
        }
        if auto_contract_due(
            self.expanded_flag,
            self.style.auto_contract,
            self.style.auto_contract_seconds,
            self.last_input_ms,
            now,
        ) {
            self.expanded_flag = false;
            dirty = true;
        }
        if self.expanded_flag != was_expanded_flag {
            dirty = true;
        }
        if self.reduced_motion {
            self.snap();
        } else if !self.settled() {
            self.advance_spring(now);
        }
        let eye_seed = now as u64 ^ self.window.hwnd() as u64;
        let random01 = (eye_seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 40) as f32 / 16_777_216.0;
        let animate_eyes = self.can_animate_eyes();
        let old_gaze_target = self.gaze_target;
        let old_pointer_gaze = self.pointer_gaze;
        dirty |= self
            .blink
            .update(now, animate_eyes, self.style.blink, random01);
        self.gaze_target = hover_x.filter(|_| animate_eyes).map_or(0.0, |x| {
            macdock_island::model::gaze(x as f32, self.x, self.w)
        });
        if self.gaze_target != old_gaze_target {
            dirty = true;
        }
        if !animate_eyes {
            self.pointer_gaze = 0.0;
        }
        if self.pointer_gaze != old_pointer_gaze {
            dirty = true;
        }
        if self.nav.fading
            && (!self.expanded_flag
                || self.reduced_motion
                || self.fade_start.elapsed().as_millis() >= ISLAND_PANEL_FADE_MS)
        {
            self.fade_img = None;
            self.nav.fading = false;
            dirty = true;
        }
        if self.expanded_flag {
            self.was_expanded = true;
        } else if self.was_expanded && self.settled() {
            // Contraída y asentada: soltar el buffer del fundido y
            // devolver el heap para volver al reposo (±0,2 MiB).
            self.was_expanded = false;
            self.fade_img = None;
            self.fade_buf.clear();
            self.fade_buf.shrink_to_fit();
            win32::heap_compact_process();
        }
        self.pending_draw |= dirty || self.last_draw_ms == 0 || had_music != self.has_music();
        if now - self.last_draw_ms >= 16 {
            let next_gaze = step_gaze(self.pointer_gaze, self.gaze_target);
            self.pending_draw |= next_gaze != self.pointer_gaze;
            self.pointer_gaze = next_gaze;
            // El reloj, los medios y los paneles conservan su ritmo de dibujo.
            if self.pending_draw || self.expanded_flag || self.style.clock || self.has_music() {
                let started = std::time::Instant::now();
                if self.expanded_flag && self.nav.current == IslandPanel::Music {
                    self.track_pos += 0.016;
                }
                self.draw(now);
                self.stats.push(started.elapsed().as_secs_f64() * 1000.0);
                self.last_draw_ms = now;
                self.pending_draw = false;
            }
        }
    }

    pub fn set_glass(&mut self, cfg: &Config) {
        crate::glass_engine::Layer::apply(
            &mut self.glass,
            cfg,
            macdock_core::glass::Surface::Island,
            self.window.hwnd(),
        );
    }

    pub fn take_offset(&mut self) -> Option<(i32, i32)> {
        self.persisted_offset.take()
    }

    pub fn take_panel(&mut self) -> Option<i32> {
        self.persisted_panel.take()
    }

    fn sync_motion_policy(&mut self) {
        let (animations, app_nap) = self.motion_options;
        self.reduced_motion = self.style.animations == 0
            || !crate::anim_engine::motion_allowed_for(animations, app_nap);
    }

    fn pointer(&mut self, now: i64) -> Option<i32> {
        let (down, motion_changed) = {
            let mut ui = self.ui.borrow_mut();
            (ui.down.take(), std::mem::take(&mut ui.motion_changed))
        };
        if motion_changed {
            self.sync_motion_policy();
        }
        let cursor = macdock_native::cursor_pos();
        let button_down = win32::key_down(1);
        if let Some((_, py)) = down {
            let header = py as f32 <= self.box_rel().y + 26.0 * self.scale;
            self.pressed = !self.expanded_flag || header;
            if self.pressed && self.style.movable && button_down {
                let work = macdock_native::monitors()
                    .into_iter()
                    .find(|m| {
                        cursor.x >= m.bounds.left
                            && cursor.x < m.bounds.right
                            && cursor.y >= m.bounds.top
                            && cursor.y < m.bounds.bottom
                    })
                    .map(|m| {
                        (
                            m.work.left,
                            m.work.top,
                            m.work.right - m.work.left,
                            m.work.bottom - m.work.top,
                        )
                    })
                    .unwrap_or(self.work);
                self.drag = Some(Drag {
                    start: cursor,
                    origin: self.offset,
                    work,
                });
            }
            if self.can_animate_eyes() {
                self.blink
                    .start(macdock_island::model::Gesture::Wink, now, 0.3);
            }
        }
        if let Some(drag) = self.drag.take() {
            let (dx, dy) = (cursor.x - drag.start.x, cursor.y - drag.start.y);
            let mut ui = self.ui.borrow_mut();
            if ui.dragging || (dx as f32).hypot(dy as f32) >= 5.0 * self.style.dpi_scale {
                ui.dragging = true;
                ui.toggle = false;
                ui.click = None;
                drop(ui);
                let next = macdock_island::model::drag_offset(
                    self.offset,
                    (drag.origin.0 + dx, drag.origin.1 + dy),
                    drag.work,
                    self.compact,
                    self.expanded,
                );
                let (dx, dy) = (next.0 - self.offset.0, next.1 - self.offset.1);
                for bounds in [&mut self.compact, &mut self.expanded, &mut self.motion] {
                    bounds.0 += dx;
                    bounds.1 += dy;
                }
                self.offset = next;
                self.snap();
                self.ui.borrow_mut().bounds = ((self.motion.0, self.motion.1), self.expanded);
                self.last_input_ms = now;
                if !button_down {
                    self.persisted_offset = Some((
                        (next.0 as f32 / self.style.dpi_scale).round_ties_even() as i32,
                        (next.1 as f32 / self.style.dpi_scale).round_ties_even() as i32,
                    ));
                }
            }
            if button_down {
                self.drag = Some(drag);
            }
        }
        if !button_down {
            self.pressed = false;
            self.ui.borrow_mut().dragging = false;
        }
        let inside = cursor.x as f32 >= self.x
            && (cursor.x as f32) < self.x + self.w
            && cursor.y as f32 >= self.y
            && (cursor.y as f32) < self.y + self.h
            && win32::window_from_point(cursor) == self.window.hwnd();
        if inside {
            let at = *self.hover_at.get_or_insert(now);
            if self.style.hover_expand
                && !self.expanded_flag
                && !button_down
                && now - at >= i64::from(self.style.hover_ms)
                && self
                    .nav
                    .count(self.has_music(), !self.peripherals.is_empty(), &self.style)
                    > 0
            {
                self.expanded_flag = true;
                self.last_input_ms = now;
            }
        } else {
            self.hover_at = None;
        }
        inside.then_some(cursor.x)
    }

    fn begin_fade_to(&mut self, target: IslandPanel, dir: i32) {
        if !self.style.forget_panel {
            match target {
                IslandPanel::Music => self.persisted_panel = Some(0),
                IslandPanel::Devices => self.persisted_panel = Some(1),
                _ => {}
            }
        }
        if self.reduced_motion {
            self.nav.current = target;
            self.nav.fading = false;
            self.fade_img = None;
            return;
        }
        self.fade_img = None;
        if let Some(surf) = self.window.surface.as_ref() {
            if let Some((w, h)) =
                capture::bitmap_to_argb_into(surf.dib_handle(), &mut self.fade_buf)
            {
                self.fade_w = w;
                self.fade_h = h;
                self.fade_img =
                    macdock_native::gdiplus::BitmapImage::from_argb_pixels(w, h, &self.fade_buf);
            }
        }
        self.nav.current = target;
        self.nav.fading = self.fade_img.is_some();
        self.fade_dir = dir;
        self.fade_start = Instant::now();
    }
}

/// Isla del runtime real (Ola B): cápsula compacta visible junto al Dock;
/// clic = expandir/contraer, rueda = cambiar de panel, auto-contracción
/// según `IslaAutoContraer`. La pista GSMTC (T5) alimenta el panel
/// Música en runtime; Hoy/Sistema/Dispositivos también son reales.
#[allow(clippy::too_many_arguments)] // espejo de los parámetros de colocación
pub fn create_runtime(
    cfg: &Config,
    scale: f32,
    light: bool,
    work: (i32, i32, i32, i32),
    peripherals: Vec<PeripheralEntry>,
    weather_network: bool,
    bar_hidden: bool,
    bar_height_px: i32,
    data_dir: &str,
) -> Option<IslandRuntime> {
    let style = IslandStyle::from_config(cfg, light, scale);
    let scale = scale * cfg.isla_escala.clamp(80, 130) as f32 / 100.0;
    let rest = dimensions(&style, scale);
    let (compact, expanded, motion) =
        place_bounds(&style, scale, work, bar_hidden, bar_height_px, false, rest);
    let (base, _, _) = place_bounds(
        &IslandStyle {
            offset: (0, 0),
            ..style
        },
        scale,
        work,
        bar_hidden,
        bar_height_px,
        false,
        rest,
    );
    let ui = Rc::new(RefCell::new(IslandUi {
        toggle: false,
        wheel: 0,
        arrow: 0,
        click: None,
        down: None,
        dragging: false,
        motion_changed: false,
        bounds: ((motion.0, motion.1), expanded),
    }));
    let ui_handler = ui.clone();
    let cap_scale = scale;
    let window = LayeredWindow::create(
        "MacDockIsland",
        "Isla dinámica de EDRIONYX",
        motion.0,
        motion.1,
        motion.2,
        motion.3,
        Box::new(move |_hwnd, msg, w, l| match msg {
            0x0201 => {
                ui_handler.try_borrow_mut().ok()?.down =
                    Some((l as i16 as i32, (l >> 16) as i16 as i32));
                Some(0)
            }
            0x001A => {
                ui_handler.try_borrow_mut().ok()?.motion_changed = true;
                Some(0)
            }
            0x0202 => {
                // WM_LBUTTONUP: en las zonas de flecha manda la flecha
                // (ArrowAt, Island.cs:698); fuera, expandir/contraer.
                let px = (l & 0xFFFF) as i16 as i32;
                let py = ((l >> 16) & 0xFFFF) as i16 as i32;
                let mut ui = ui_handler.try_borrow_mut().ok()?;
                if ui.dragging {
                    return Some(0);
                }
                let (cap_motion, cap_expanded) = ui.bounds;
                let sx = px + cap_motion.0;
                let sy = py + cap_motion.1;
                let gutter = (26.0 * cap_scale).round_ties_even() as i32;
                let header_h = (26.0 * cap_scale).round_ties_even() as i32;
                let content_h = cap_expanded.3 - header_h;
                let ah = content_h.min((36.0 * cap_scale).round_ties_even() as i32);
                let atop = cap_expanded.1 + header_h + (content_h - ah) / 2;
                if sy >= atop && sy < atop + ah && sx < cap_expanded.0 + gutter {
                    ui.arrow = -1;
                } else if sy >= atop
                    && sy < atop + ah
                    && sx >= cap_expanded.0 + cap_expanded.2 - gutter
                {
                    ui.arrow = 1;
                } else {
                    ui.click = Some((px, py));
                    ui.toggle = true;
                }
                Some(0)
            }
            0x020A => {
                // WM_MOUSEWHEEL
                let d = ((w >> 16) & 0xFFFF) as i16 as i32;
                ui_handler.try_borrow_mut().ok()?.wheel += d.signum();
                Some(0)
            }
            _ => None,
        }),
    )?;
    let dc = window.dc()?;
    let canvas = Canvas::from_hdc(dc)?;
    let mut nav = PanelNav::default();
    nav.restore(cfg.isla_ultimo_panel == 1, &style);
    nav.current = nav.current_available(false, !peripherals.is_empty(), &style);
    let mut blink = BlinkMachine::default();
    if style.blink && !style.clock {
        blink.arm(now_ms(), 3000);
    }
    let mut rt = IslandRuntime {
        glass: None,
        window,
        canvas,
        style,
        scale,
        reduced_motion: style.animations == 0 || !crate::anim_engine::motion_allowed(cfg),
        motion_options: (cfg.anim_ventanas, cfg.app_nap),
        drag: None,
        offset: (compact.0 - base.0, compact.1 - base.1),
        persisted_offset: None,
        persisted_panel: None,
        work,
        bar_hidden,
        bar_height_px,
        hover_at: None,
        pressed: false,
        device_page: 0,
        motion,
        compact,
        expanded,
        x: compact.0 as f32,
        y: compact.1 as f32,
        w: compact.2 as f32,
        h: compact.3 as f32,
        radius: (compact.3 as f32 - 1.0) / 2.0,
        vx: 0.0,
        vy: 0.0,
        vw: 0.0,
        vh: 0.0,
        vr: 0.0,
        expanded_flag: false,
        blink,
        pointer_gaze: 0.0,
        gaze_target: 0.0,
        nav,
        fade_buf: Vec::new(),
        fade_w: 0,
        fade_h: 0,
        fade_img: None,
        was_expanded: false,
        fade_start: Instant::now(),
        fade_dir: 0,
        last_frame_ms: now_ms(),
        last_draw_ms: 0,
        stats: macdock_render::FrameStats::default(),
        track_pos: 42.0,
        track_key: String::new(),
        track_title: String::new(),
        track_artist: String::new(),
        track_playing: false,
        track_duration: -1.0,
        track_pos_at: 0.0,
        track_poll_ms: 0,
        lyric_lines: Vec::new(),
        lyric_key: String::new(),
        lyric_rx: None,
        online_lyrics: (cfg.isla_media && cfg.musica_letras_en_linea)
            .then(|| std::sync::Arc::new(())),
        data_dir: data_dir.to_string(),
        track_art: None,
        cover_glow: 0,
        media_rx: None,
        media_due_ms: 0,
        vol_level: 0.0,
        vol_muted: false,
        rect_prev: RectF::default(),
        rect_play: RectF::default(),
        rect_next: RectF::default(),
        rect_volbar: RectF::default(),
        peripherals,
        meter: None,
        eq_running: false,
        visualizer: cfg.musica_visualizador,
        bars: [0.0; 5],
        bar_vel: [0.0; 5],
        last_beat_ms: 0,
        weather: None,
        weather_city: String::new(),
        weather_due: None,
        weather_rx: None,
        weather_network,
        battery_notice: None,
        system_power: None,
        peripheral_low: Default::default(),
        cpu_prev: None,
        cpu_text: "—".into(),
        ui,
        last_input_ms: now_ms(),
        clock12: cfg.clock12h,
        pending_draw: false,
    };
    rt.configure_weather(cfg);
    rt.update_system_notice(cfg);
    rt.set_game_no_activate(crate::game_mode::effects().active);
    rt.window.show_no_activate();
    rt.draw(now_ms());
    Some(rt)
}

fn synthetic_peripherals(now: i64) -> Vec<PeripheralEntry> {
    let mk = |id: &str, name: &str, tipo: &str, pct: Option<i32>, charging: Option<bool>| {
        PeripheralEntry {
            id: id.into(),
            name: name.into(),
            device_type: tipo.into(),
            glyph: macdock_battery::glyph_for(tipo, name),
            percent: pct,
            charging,
            last_seen_ms: now,
            connected: true,
        }
    };
    vec![
        mk("raton-1", "Ratón MX", "Ratón", Some(66), Some(true)),
        mk("teclado-1", "Teclado K", "Teclado", Some(30), None),
        mk("auris-1", "Auriculares BT", "Auriculares", Some(82), None),
        mk("mando-1", "Mando Xbox", "Mando", Some(9), None),
    ]
}

/// Ola B: secuencia compacta → parpadeo → expansión → paneles → contracción.
#[cfg(feature = "test-harness")]
pub fn run_island_test(data_dir: &str, cycles: usize) -> i32 {
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let _ = std::fs::create_dir_all(data_dir);
    let cfg: Config = crate::load_or_create_config(data_dir);
    let (wl, wt, ww, wh, scale) = crate::primary_work();
    let mut style = IslandStyle::from_config(&cfg, false, scale);
    style.media = true;
    style.lyrics = cfg.isla_letras;
    let rest = dimensions(&style, scale);
    let weather = macdock_media::weather::read_cache(&macdock_media::weather::cache_path(
        std::path::Path::new(data_dir),
    ))
    .map(|(_, t, c, _)| (t, c))
    .or(Some((21, 2)));
    let (compact, expanded, motion) =
        place_bounds(&style, scale, (wl, wt, ww, wh), false, 0, false, rest);
    let Some(window) = LayeredWindow::create(
        "MacDockIslandTest",
        "Isla dinámica",
        motion.0,
        motion.1,
        motion.2,
        motion.3,
        Box::new(|_, _, _, _| None),
    ) else {
        crate::out("ISLA_FAIL crear ventana");
        return 1;
    };
    let Some(dc) = window.dc() else {
        crate::out("ISLA_FAIL sin DC");
        return 1;
    };
    let Some(canvas) = Canvas::from_hdc(dc) else {
        crate::out("ISLA_FAIL sin canvas");
        return 1;
    };
    let mut rt = IslandRuntime {
        glass: None,
        window,
        canvas,
        style,
        scale,
        reduced_motion: false,
        motion_options: (true, false),
        drag: None,
        offset: (0, 0),
        persisted_offset: None,
        persisted_panel: None,
        work: (wl, wt, ww, wh),
        bar_hidden: false,
        bar_height_px: 0,
        hover_at: None,
        pressed: false,
        device_page: 0,
        motion,
        compact,
        expanded,
        x: compact.0 as f32,
        y: compact.1 as f32,
        w: compact.2 as f32,
        h: compact.3 as f32,
        radius: (compact.3 as f32 - 1.0) / 2.0,
        vx: 0.0,
        vy: 0.0,
        vw: 0.0,
        vh: 0.0,
        vr: 0.0,
        expanded_flag: false,
        blink: BlinkMachine::default(),
        pointer_gaze: 0.0,
        gaze_target: 0.0,
        nav: PanelNav::default(),
        fade_buf: Vec::new(),
        fade_w: 0,
        fade_h: 0,
        fade_img: None,
        was_expanded: false,
        fade_start: Instant::now(),
        fade_dir: 0,
        last_frame_ms: now_ms(),
        last_draw_ms: 0,
        stats: macdock_render::FrameStats::default(),
        track_pos: 42.0,
        track_key: String::new(),
        track_title: String::new(),
        track_artist: String::new(),
        track_playing: false,
        track_duration: -1.0,
        track_pos_at: 0.0,
        track_poll_ms: 0,
        lyric_lines: Vec::new(),
        lyric_key: String::new(),
        lyric_rx: None,
        online_lyrics: None,
        data_dir: data_dir.to_string(),
        track_art: None,
        cover_glow: 0,
        media_rx: None,
        media_due_ms: i64::MAX,
        vol_level: 0.0,
        vol_muted: false,
        rect_prev: RectF::default(),
        rect_play: RectF::default(),
        rect_next: RectF::default(),
        rect_volbar: RectF::default(),
        peripherals: synthetic_peripherals(now_ms()),
        meter: None,
        eq_running: false,
        visualizer: cfg.musica_visualizador,
        bars: [0.0; 5],
        bar_vel: [0.0; 5],
        last_beat_ms: 0,
        weather,
        weather_city: String::new(),
        weather_due: None,
        weather_rx: None,
        weather_network: false,
        battery_notice: None,
        system_power: None,
        peripheral_low: Default::default(),
        cpu_prev: None,
        cpu_text: "—".into(),
        ui: Rc::new(RefCell::new(IslandUi {
            toggle: false,
            wheel: 0,
            arrow: 0,
            click: None,
            down: None,
            dragging: false,
            motion_changed: false,
            bounds: ((motion.0, motion.1), expanded),
        })),
        last_input_ms: now_ms(),
        clock12: false,
        pending_draw: false,
    };
    rt.nav.current = IslandPanel::Music;
    rt.window.show_no_activate();
    let dir = std::path::Path::new(data_dir);
    let mut captures: Vec<String> = Vec::new();
    let mut timings = Vec::new();
    let mut frames = 0;
    let dpi = (scale * 96.0).round() as u32;
    let mut record = |label: &str, rt: &mut IslandRuntime| {
        let stats = std::mem::take(&mut rt.stats);
        frames += stats.len();
        timings.push(format!(
            "{label}: {}",
            stats.summary_line(scale as f64, dpi)
        ));
    };
    let tick_draw = |rt: &mut IslandRuntime| {
        rt.tick();
    };

    let sample = macdock_native::sys::NowPlaying {
        key: "pista aislada".into(),
        title: "Pista de prueba".into(),
        position: 24.0,
        duration: 90.0,
        ..Default::default()
    };
    rt.lyric_key.clone_from(&sample.key);
    let (tx, rx) = std::sync::mpsc::channel();
    rt.media_rx = Some(rx);
    if tx.send((Some(sample), None)).is_err() {
        return 1;
    }
    rt.poll_media(now_ms());
    let showed_track = rt.compact_media_visible();
    let (tx, rx) = std::sync::mpsc::channel();
    rt.media_rx = Some(rx);
    if tx.send((None, None)).is_err() {
        return 1;
    }
    rt.poll_media(now_ms());
    rt.media_due_ms = i64::MAX;
    let fallback_ok = showed_track
        && !rt.compact_media_visible()
        && !rt.compact_lyrics_visible()
        && rt.lyric_pos() == 0.0;

    rt.blink
        .start(macdock_island::model::Gesture::DoubleBlink, now_ms(), 0.05);
    let t0 = std::time::Instant::now();
    let mut closures = 0;
    let mut closed = false;
    while t0.elapsed().as_millis() < 700 {
        pump_for(2, &mut || tick_draw(&mut rt));
        let now_closed = rt.blink.eyes.left >= 0.85;
        closures += usize::from(now_closed && !closed);
        closed = now_closed;
    }
    record("ojos", &mut rt);
    captures.push(capture_named(&rt, dir, "isla-compacta.bmp"));
    // 2) Expansión con resorte a Música.
    rt.expanded_flag = true;
    let t0 = std::time::Instant::now();
    while t0.elapsed().as_millis() < 2500 {
        pump_for(2, &mut || tick_draw(&mut rt));
        if rt.settled() {
            break;
        }
    }
    let expanded_settled = rt.settled();
    if cycles != 0 {
        if !expanded_settled {
            crate::out("ISLA_FAIL expansión inicial");
            return 1;
        }
        for cycle in 1..=cycles {
            for (target, direction) in [
                (IslandPanel::System, 1),
                (IslandPanel::Devices, -1),
                (IslandPanel::Music, -1),
            ] {
                rt.begin_fade_to(target, direction);
                let started = Instant::now();
                while (rt.nav.fading || rt.fade_img.is_some())
                    && started.elapsed() < std::time::Duration::from_millis(1200)
                {
                    pump_for(2, &mut || rt.tick());
                }
                if rt.nav.current != target || rt.nav.fading || rt.fade_img.is_some() {
                    crate::out(&format!("ISLA_FAIL ciclo {cycle}, dirección {direction}"));
                    return 1;
                }
            }
            if cycle % 25 == 0 || cycle == cycles {
                crate::out(&format!("ISLA ciclos {cycle}/{cycles}"));
            }
        }
        return i32::from(!fallback_ok || closures != 2);
    }
    record("expansion", &mut rt);
    rt.snap();
    rt.draw(now_ms());
    pump_for(60, &mut || {});
    captures.push(capture_named(&rt, dir, "isla-musica.bmp"));
    // 3) Fundido direccional a Sistema, con captura intermedia.
    rt.begin_fade_to(IslandPanel::System, 1);
    let t0 = std::time::Instant::now();
    let mut mid_done = false;
    while t0.elapsed().as_millis() < 1200 {
        pump_for(2, &mut || tick_draw(&mut rt));
        if !mid_done && t0.elapsed().as_millis() > 110 {
            captures.push(capture_named(&rt, dir, "isla-panel-mid.bmp"));
            mid_done = true;
        }
        if !rt.nav.fading && rt.fade_img.is_none() {
            break;
        }
    }
    let system_settled = !rt.nav.fading;
    record("panel-sistema", &mut rt);
    captures.push(capture_named(&rt, dir, "isla-sistema.bmp"));
    // 4) Dispositivos (anillos).
    rt.begin_fade_to(IslandPanel::Devices, -1);
    let t0 = std::time::Instant::now();
    while t0.elapsed().as_millis() < 1200 && rt.nav.fading {
        pump_for(2, &mut || tick_draw(&mut rt));
    }
    let devices_settled = !rt.nav.fading;
    record("panel-dispositivos", &mut rt);
    rt.nav.fading = false;
    rt.fade_img = None;
    rt.draw(now_ms());
    pump_for(60, &mut || {});
    captures.push(capture_named(&rt, dir, "isla-dispositivos.bmp"));
    // 5) Contracción.
    rt.expanded_flag = false;
    let t0 = std::time::Instant::now();
    while t0.elapsed().as_millis() < 2500 {
        pump_for(2, &mut || tick_draw(&mut rt));
        if rt.settled() {
            break;
        }
    }
    let compact_settled = rt.settled();
    record("contraccion", &mut rt);
    rt.snap();
    rt.draw(now_ms());
    pump_for(60, &mut || {});
    captures.push(capture_named(&rt, dir, "isla-compacta2.bmp"));

    rt.style.media = false;
    rt.style.blink = false;
    rt.style.clock = false;
    rt.hover_at = None;
    rt.pointer_gaze = 0.0;
    rt.gaze_target = 0.0;
    rt.reduced_motion = true;
    rt.begin_fade_to(IslandPanel::Today, 1);
    let idle = rt.nav.current == IslandPanel::Today
        && !rt.nav.fading
        && rt.fade_img.is_none()
        && rt.wake_ms_at(now_ms()).is_none();
    let summary = timings.join("\n");
    crate::out(&format!("Fotogramas (prueba): {summary}"));
    let ok = fallback_ok
        && closures == 2
        && expanded_settled
        && system_settled
        && devices_settled
        && compact_settled
        && idle
        && captures.iter().all(|p| pathlib_exists(p));
    let _ = std::fs::write(
        dir.join("isla-frames.txt"),
        format!(
            "{summary}\nframes={frames}\ncierres={closures}\ncompacta_sin_pista={fallback_ok}\n\
             asentadas={expanded_settled},{system_settled},{devices_settled},{compact_settled}\n\
             reposo_sin_plazo={idle}\ncapturas={}\n",
            captures.join(",")
        ),
    );
    rt.window.destroy();
    if ok && frames != 0 {
        crate::out("ISLA_WINDOW_OK");
        0
    } else {
        crate::out("ISLA_WINDOW_FAIL");
        1
    }
}

fn pathlib_exists(p: &str) -> bool {
    std::path::Path::new(p).exists()
}

fn capture_named(rt: &IslandRuntime, dir: &std::path::Path, name: &str) -> String {
    let path = dir.join(name);
    if let Some((w, h, pixels)) = capture::capture_window(rt.window.hwnd()) {
        let bmp = capture::encode_bmp_argb(w, h, &pixels);
        let _ = std::fs::write(&path, bmp);
    }
    path.to_string_lossy().into_owned()
}

/// (segundo, milisegundo) de la hora local ahora.
fn clock_parts() -> (i32, u32) {
    let (_, _, _, _, _, sec, _) = win32::local_time();
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_millis())
        .unwrap_or(0);
    (sec as i32, ms)
}

/// Ms hasta el siguiente minuto (con 30 ms de margen tras el límite).
pub(crate) fn ms_to_next_minute(sec: i32, ms: u32) -> u64 {
    let into = (sec.clamp(0, 59) as u64) * 1000 + ms as u64;
    (60_000 - into % 60_000 + 30).max(16)
}

/// ¿Toca auto-contraer? (puro, para probar sin ventana).
fn auto_contract_due(
    expanded: bool,
    enabled: bool,
    secs: i32,
    last_input_ms: i64,
    now: i64,
) -> bool {
    expanded && enabled && secs > 0 && now - last_input_ms > secs as i64 * 1000
}

/// Despertar único: 16 ms animando; si no, el menor plazo pendiente.
fn step_gaze(current: f32, target: f32) -> f32 {
    let delta = target - current;
    if delta.abs() <= 0.16 {
        target
    } else {
        current + delta.signum() * 0.16
    }
}

fn wake_from_parts(
    animating: bool,
    blink_in: Option<u64>,
    clock_in: Option<u64>,
    auto_in: Option<u64>,
    media_in: Option<u64>,
) -> Option<u64> {
    if animating {
        return Some(16);
    }
    [blink_in, clock_in, auto_in, media_in]
        .into_iter()
        .flatten()
        .min()
        .map(|ms| ms.max(1))
}

fn cpu_percent(before: (u64, u64, u64), after: (u64, u64, u64)) -> Option<f64> {
    let idle = after.0.checked_sub(before.0)?;
    let kernel = after.1.checked_sub(before.1)?;
    let user = after.2.checked_sub(before.2)?;
    let total = kernel.checked_add(user)?;
    let busy = total.checked_sub(idle)?;
    (total != 0).then(|| busy as f64 / total as f64 * 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_rejects_backwards_or_inconsistent_system_times() {
        let first = (100, 200, 300);
        assert_eq!(cpu_percent(first, (101, 199, 299)), None);
        assert_eq!(cpu_percent(first, (99, 201, 301)), None);
        assert_eq!(cpu_percent(first, (111, 205, 305)), None);
        assert_eq!(cpu_percent(first, first), None);
        assert_eq!(cpu_percent(first, (105, 205, 305)), Some(50.0));
    }

    #[test]
    fn minute_alignment() {
        assert_eq!(ms_to_next_minute(0, 0), 60_030);
        assert_eq!(ms_to_next_minute(59, 500), 530);
        assert_eq!(ms_to_next_minute(30, 0), 30_030);
    }

    #[test]
    fn pointer_gaze_moves_in_steps_and_reaches_each_target() {
        let first = step_gaze(0.0, 1.0);
        assert!((0.0..1.0).contains(&first));
        let settled = (0..7).fold(first, |look, _| step_gaze(look, 1.0));
        assert_eq!(settled, 1.0);
        let returning = step_gaze(settled, 0.0);
        assert!((0.0..1.0).contains(&returning));
        assert_eq!((0..7).fold(returning, |look, _| step_gaze(look, 0.0)), 0.0);
    }

    #[test]
    fn eye_render_coverage_decreases_as_each_lid_closes() {
        let cfg = Config {
            isla_tema: 2,
            ..Config::default()
        };
        for light in [false, true] {
            for scale in [1.0, 1.25, 1.5] {
                let style = IslandStyle::from_config(&cfg, light, scale);
                assert_eq!(style.light, light);
                let width = (96.0 * scale) as i32;
                let height = (32.0 * scale) as i32;
                let surface = macdock_native::LayeredSurface::create(0, width, height).unwrap();
                let canvas = Canvas::from_hdc(surface.dc()).unwrap();
                let coverage = |left, right| {
                    canvas.clear(0, width, height);
                    draw_eyes(
                        &canvas,
                        (0.0, 0.0, width as f32, height as f32),
                        &style,
                        &IslandEyes {
                            left,
                            right,
                            ..Default::default()
                        },
                    );
                    let (_, _, pixels) = capture::bitmap_to_argb(surface.dib_handle()).unwrap();
                    let mut halves = [0u32; 2];
                    for (i, pixel) in pixels.into_iter().enumerate() {
                        let half = usize::from(i % width as usize >= width as usize / 2);
                        halves[half] += pixel >> 24;
                    }
                    halves
                };
                let open = coverage(0.0, 0.0);
                let half = coverage(0.5, 0.5);
                let closed = coverage(1.0, 1.0);
                let wink = coverage(1.0, 0.0);
                for eye in 0..2 {
                    assert!(0 < closed[eye] && closed[eye] < half[eye] && half[eye] < open[eye]);
                }
                assert_eq!(wink, [closed[0], open[1]]);
            }
        }
    }

    #[test]
    fn wake_prefers_nearest_deadline() {
        assert_eq!(
            wake_from_parts(true, Some(5000), Some(1000), None, None),
            Some(16)
        );
        assert_eq!(
            wake_from_parts(false, Some(5000), Some(1000), None, None),
            Some(1000)
        );
        assert_eq!(wake_from_parts(false, None, None, Some(42), None), Some(42));
        assert_eq!(wake_from_parts(false, None, None, None, None), None);
        assert_eq!(
            wake_from_parts(false, None, None, None, Some(2000)),
            Some(2000)
        );
    }

    #[test]
    fn auto_contract_timing() {
        assert!(!auto_contract_due(false, true, 5, 0, 100_000));
        assert!(!auto_contract_due(true, false, 5, 0, 100_000));
        assert!(!auto_contract_due(true, true, 0, 0, 100_000));
        assert!(!auto_contract_due(true, true, 5, 1_000, 6_000));
        assert!(auto_contract_due(true, true, 5, 1_000, 6_001));
    }

    #[test]
    fn spring_settles_to_target() {
        let (mut x, mut v) = (0.0f32, 0.0f32);
        let mut done = false;
        for _ in 0..400 {
            done = spring(&mut x, &mut v, 100.0, 0.008, 31.0);
            if done {
                break;
            }
        }
        assert!(done, "el resorte debe asentar");
        assert!((x - 100.0).abs() < 0.5, "x={x}");
    }

    #[test]
    fn fade_capture_reuses_buffer() {
        let surface = macdock_native::LayeredSurface::create(0, 24, 12).expect("DIBSection");
        let canvas = Canvas::from_hdc(surface.dc()).expect("canvas GDI+");
        canvas.fill_rect(0xFF336699, 0, 0, 24, 12);
        let mut buf: Vec<u32> = Vec::new();
        let (w, h) = capture::bitmap_to_argb_into(surface.dib_handle(), &mut buf).unwrap();
        assert_eq!((w, h), (24, 12));
        let cap = buf.capacity();
        let first = buf.clone();
        canvas.fill_rect(0xFF000000, 0, 0, 24, 12);
        capture::bitmap_to_argb_into(surface.dib_handle(), &mut buf).unwrap();
        assert_eq!(buf.capacity(), cap, "misma superficie = mismo buffer");
        assert_eq!(buf.len(), first.len());
        assert_ne!(buf, first);
    }

    #[test]
    fn bars_advance_toward_level_shape() {
        let mut bars = [0.0; 5];
        let mut vel = [0.0; 5];
        advance_bars_state(&mut bars, &mut vel, 1.0, 0.008);
        assert!(bars[2] > bars[1] && bars[1] >= bars[0]);
        assert!(bars[2] > bars[3] && bars[3] >= bars[4]);
        assert!(bars.iter().all(|b| *b >= 0.0));
        // Sin nivel, las barras vuelven hacia cero.
        advance_bars_state(&mut bars, &mut vel, 0.0, 0.008);
        assert!(bars[2] < 14.0);
    }

    #[test]
    fn bars_level_and_dt_helpers() {
        assert_eq!(bars_level(0.25), 0.5);
        assert_eq!(bars_level(-1.0), 0.0);
        assert_eq!(bars_dt_ms(0), 0.0);
        assert!((bars_dt_ms(33) - 0.00825).abs() < 1e-9);
        assert_eq!(bars_dt_ms(10_000), 0.01);
    }

    #[test]
    fn peak_meter_stop_clears_synthetic_sample() {
        let meter = PeakMeter::new();
        lock_peak(&meter.state).active = true;
        meter
            .peak
            .store(0.625f32.to_bits(), std::sync::atomic::Ordering::SeqCst);
        assert_eq!(meter.peak(), 0.625);
        meter.stop();
        assert_eq!(meter.peak(), 0.0);
        assert!(!lock_peak(&meter.state).active);
    }

    #[test]
    fn lyric_tracks_boundaries_and_backward_seek() {
        let lines = [
            macdock_media::lyrics::Line {
                at: 2.0,
                text: "Primera".into(),
                words: None,
            },
            macdock_media::lyrics::Line {
                at: 5.0,
                text: "Segunda".into(),
                words: None,
            },
        ];
        assert_eq!(lyric_at(&lines, 1.99), None);
        assert_eq!(lyric_at(&lines, 2.0), Some("Primera"));
        assert_eq!(lyric_at(&lines, 5.0), Some("Segunda"));
        assert_eq!(lyric_at(&lines, 4.5), Some("Primera"));
    }

    #[test]
    fn compact_cover_rect_matches_judge() {
        let r = compact_cover_rect(RectF {
            x: 10.0,
            y: 20.0,
            width: 200.0,
            height: 40.0,
        });
        assert!((r.width - 28.0).abs() < 1e-4 && (r.height - 28.0).abs() < 1e-4);
        assert!((r.x - (10.0 + 200.0 - 40.0 * 0.58 - 28.0)).abs() < 1e-4);
        assert!((r.y - 26.0).abs() < 1e-4);
    }

    #[test]
    fn lyric_at_picks_current_line() {
        let lines = vec![
            macdock_media::lyrics::Line {
                at: 0.0,
                text: "uno".into(),
                words: None,
            },
            macdock_media::lyrics::Line {
                at: 10.0,
                text: "dos".into(),
                words: None,
            },
        ];
        assert_eq!(lyric_at(&lines, -1.0), None);
        assert_eq!(lyric_at(&lines, 0.0), Some("uno"));
        assert_eq!(lyric_at(&lines, 15.0), Some("dos"));
        assert_eq!(lyric_at(&[], 5.0), None);
    }

    #[test]
    fn lyric_word_slide_and_utf16_helpers() {
        let words = vec![
            macdock_media::lyrics::LyricWord { at: 1.0, start: 0 },
            macdock_media::lyrics::LyricWord { at: 2.0, start: 4 },
            macdock_media::lyrics::LyricWord { at: 3.0, start: 9 },
        ];
        assert_eq!(lyric_word_at(&words, 0.5), None);
        assert_eq!(lyric_word_at(&words, 1.0), Some(0));
        assert_eq!(lyric_word_at(&words, 2.5), Some(1));
        assert_eq!(lyric_word_at(&words, 99.0), Some(2));

        let text = "a\u{1F600}b";
        assert_eq!(utf16_to_byte(text, 0), 0);
        assert_eq!(utf16_to_byte(text, 1), 1);
        assert_eq!(utf16_to_byte(text, 2), 5);
        assert_eq!(utf16_to_byte(text, 3), 5);
        assert_eq!(utf16_to_byte(text, 4), 6);
        assert_eq!(utf16_to_byte(text, 99), 6);

        assert_eq!(lyric_slide(0, 3, 10.0, 10.0, 40.0), 0.0);
        assert_eq!(lyric_slide(1, 1, 10.0, 10.0, 40.0), 0.0);
        assert!((lyric_slide(1, 3, 10.0, 10.0, 40.0) - 15.2).abs() < 1e-4);
        assert!((lyric_slide(1, 3, 10.12, 10.0, 40.0) - 7.6).abs() < 1e-3);
        assert_eq!(lyric_slide(1, 3, 10.24, 10.0, 40.0), 0.0);
        assert_eq!(lyric_slide(1, 3, 11.0, 10.0, 40.0), 0.0);
    }

    #[test]
    fn cover_glow_color_weights_saturation() {
        let mut px = vec![argb(255, 200, 0, 0); 32];
        px.extend(vec![argb(255, 128, 128, 128); 32]);
        let c = cover_glow_color(&px, 8, 8);
        assert_eq!(c >> 24, 45);
        assert!(((c >> 16) & 0xFF) > (c & 0xFF));
        assert_eq!(cover_glow_color(&[], 0, 0), 0);
        assert_eq!(cover_glow_color(&[argb(0, 255, 0, 0)], 1, 1), 0);
    }

    #[test]
    fn idle_external_wakes_do_not_redraw_island() {
        let cfg = Config {
            isla_media: false,
            isla_parpadeo: false,
            isla_clima: false,
            ..Config::default()
        };
        let mut rt = create_runtime(
            &cfg,
            1.0,
            false,
            (0, 0, 1920, 1080),
            Vec::new(),
            false,
            false,
            0,
            "",
        )
        .unwrap();
        win32::show_window(rt.window.hwnd(), 0);
        rt.reduced_motion = true;
        rt.hover_at = None;
        rt.blink.dispose();
        rt.stats = macdock_render::FrameStats::default();
        for _ in 0..1200 {
            rt.last_draw_ms = now_ms() - 1000;
            rt.tick();
        }
        assert_eq!(rt.stats.len(), 0, "redibujados en reposo durante un minuto");
        assert!(!rt.pending_draw);
        rt.apply_config(&cfg, true);
        assert!(rt.wake_ms().is_some());
        rt.tick();
        assert_eq!(rt.stats.len(), 1);
        rt.window.destroy();
    }
}
