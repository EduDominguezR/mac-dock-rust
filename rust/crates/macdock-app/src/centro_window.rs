//! Centro de Control (`MenuBar.cs:726+` clásico y
//! `ControlCenterCapsules.cs` cápsulas, Ola D): ventana opaca creada al
//! abrir y destruida al cerrar; `WM_PAINT` compone el fotograma en memoria
//! antes de copiarlo al DC de la ventana. Las cápsulas usan el
//! material Static neutro (sin captura trasera; el Live es la Ola K).
//! Cajones de conexiones y dispositivos dentro de la misma ventana.

use crate::centro_drawer::{Drawer, Hit as DrawerHit, Kind as DrawerKind};
use macdock_core::Config;
use macdock_native::gdiplus::RectF;
use macdock_native::win32;
use macdock_native::window::LayeredWindow;
use macdock_render::canvas::Canvas;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

const BOLD: &str = "Inter SemiBold";
const REG: &str = "Inter";
const ICON: &str = "Segoe MDL2 Assets";

// Piezas de cápsulas (índices de PieceNames en el original).
#[allow(dead_code)]
const P_WIFI: usize = 0;
const P_BLUETOOTH: usize = 1;
const P_MUSIC: usize = 2;
const P_DEVICES: usize = 3;
const P_PROJECT: usize = 4;
const P_THEME: usize = 5;
const P_SNIP: usize = 6;
#[allow(dead_code)]
const P_FOCUS: usize = 7;
const P_SCREEN: usize = 8;
const P_SOUND: usize = 9;
const PIECE_LABELS: [&str; 10] = [
    "Wi-Fi",
    "Bluetooth",
    "Música",
    "Dispositivos",
    "Proyectar",
    "Tema",
    "Captura",
    "Concentración",
    "Pantalla",
    "Sonido",
];
const EDIT_DONE: i32 = 100;
const EDIT_FIRST_PIECE: i32 = 200;
const OPEN_SETTINGS: i32 = 120;
const CLASSIC_MEDIA_TEXT: i32 = 121;
const PANEL_RADIUS: f32 = 16.0;

#[derive(Clone, Copy)]
struct R {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}
impl R {
    fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
    fn rectf(&self) -> RectF {
        RectF {
            x: self.x,
            y: self.y,
            width: self.w,
            height: self.h,
        }
    }
}

struct ClassicLayout {
    conn: R,
    wifi_row: R,
    bt_row: R,
    share_row: R,
    wifi_chev: R,
    bt_chev: R,
    dark: R,
    dnd: Option<R>,
    disp: R,
    bright: R,
    bright_track: R,
    sound: R,
    sound_track: R,
    mute_btn: R,
    audio_out: R,
    media: R,
    media_icon: R,
    prev_btn: R,
    play_btn: R,
    next_btn: R,
    foot_power: R,
    foot_snip: R,
    apps: R,
    settings: R,
}

struct CapsuleLayout {
    pieces: [Option<R>; 10],
    edit_pill: R,
    apps: Option<R>,
    settings: Option<R>,
    bright_track: Option<R>,
    sound_track: Option<R>,
    mute_btn: R,
    audio_out: R,
    media_icon: R,
    prev_btn: R,
    play_btn: R,
    next_btn: R,
    height: i32,
    width: i32,
    mixer: Option<R>,
}

struct CentroState {
    s: f32,
    light: bool,
    capsules: bool,
    width: i32,
    height: i32,
    classic: Option<ClassicLayout>,
    capsule_layout: Option<CapsuleLayout>,
    editing_pieces: bool,
    edit_mask: i32,
    edit_save_failed: bool,
    share_avail: bool,
    share_on: bool,
    // radios / red
    wifi_state: i32, // -2 ocupado, -1 no disponible, 0 apagado, 1 encendido
    wifi_name: Option<String>,
    is_ethernet: bool,
    net_on: bool,
    bt_state: i32,
    bt_name: Option<String>,
    // tema / enfoque / pantallas
    dnd_avail: bool,
    dnd_on: bool,
    // sliders
    brightness: f32,
    capsule_brightness: bool,
    volume: f32,
    muted: bool,
    // medios (sin GSMTC hasta la Ola H: valores por defecto del ctor)
    media_title: String,
    media_app: String,
    media_playing: bool,
    media_thumb: Option<std::sync::Arc<[u8]>>,
    media_accent: u32,
    open_volume: bool,
    glass_bg: Option<macdock_native::gdiplus::BitmapImage>,
    glass_small: Option<std::sync::Arc<crate::glass_engine::GlassFrame>>,
    glass_intensity: i32,
    media_art: Option<macdock_native::gdiplus::BitmapImage>,
    // pie
    has_battery: bool,
    battery_pct: f32,
    charging: bool,
    is_desktop: bool,
    high_perf: bool,
    cpu_pct: i32,
    ram_used_gb: f32,
    ram_total_gb: f32,
    // dispositivos (detalle de la pieza)
    devices_count: usize,
    peripherals: Vec<macdock_battery::PeripheralEntry>,
    drawer: Option<Drawer>,
    drawer_mixer: bool,
    // tema cambiado durante la sesión (para sincronizar el Dock)
    theme_changed: bool,
    hover_part: i32,
    pressed_part: Option<i32>,
    focus_part: Option<i32>,
    // Sin datos tras 3 s (Ola S/P2): se muestra aviso con reintento.
    data_failed: bool,
    mixer_open: bool,
    mixer_status: crate::mixer::CardStatus,
    mixer_rows: Vec<macdock_media::volume::AudioRow>,
    mixer_generation: u64,
    mixer_selected: usize,
    mixer_scroll: usize,
    mixer_focus: bool,
    mixer_icons: crate::mixer::Icons,
}

struct CentroUi {
    click: Option<i32>,
    drag_slider: i32,
    closed: bool,
    snip_at: Option<Instant>,
    media_at: Option<Instant>,
    retry_data: bool,
    mixer_rx: Option<std::sync::mpsc::Receiver<Vec<macdock_media::volume::RawSession>>>,
    mixer_started: Instant,
    mixer_lease: Option<macdock_native::audio_service::AudioLease>,
    mixer_drag: Option<usize>,
    mixer_down: bool,
}

/// Datos completos del Centro leídos fuera del hilo de UI (Ola S):
/// radios, brillo WMI/LCD/DDC, BT y medios pueden tardar; la ventana
/// se muestra primero con el esqueleto y estos datos se aplican al
/// llegar. `brightness=None` = sin panel legible (pieza desactivada).
#[derive(Clone)]
#[cfg_attr(feature = "test-harness", derive(Default))]
pub(crate) struct CentroData {
    wifi_state: i32,
    wifi_name: Option<String>,
    is_ethernet: bool,
    net_on: bool,
    bt_state: i32,
    bt_name: Option<String>,
    share_avail: bool,
    share_on: bool,
    brightness: Option<f32>,
    volume: f32,
    muted: bool,
    has_battery: bool,
    battery_pct: f32,
    charging: bool,
    high_perf: bool,
    cpu_pct: i32,
    ram_used_gb: f32,
    ram_total_gb: f32,
    dnd: Option<bool>,
    media: MediaData,
}

/// Medios (GSMTC) en plano, sin bitmap (se construye en la UI).
#[derive(Clone)]
#[cfg_attr(feature = "test-harness", derive(Default))]
pub(crate) struct MediaData {
    title: String,
    app: String,
    playing: bool,
    thumb: Option<std::sync::Arc<[u8]>>,
}

thread_local! {
    static LAST_CENTRO_DATA: std::cell::RefCell<Option<CentroData>> = const {
        std::cell::RefCell::new(None)
    };
}

/// Estado esqueleto para mostrar la ventana al instante (Ola S):
/// valores por defecto de las ramas «sin datos» de `read_state`.
fn skeleton_state(
    cfg: &Config,
    scale: f32,
    light: bool,
    capsules: bool,
    devices_count: usize,
) -> CentroState {
    CentroState {
        s: scale,
        light,
        capsules,
        width: 0,
        height: 0,
        classic: None,
        capsule_layout: None,
        editing_pieces: false,
        edit_mask: cfg.centro_piezas,
        edit_save_failed: false,
        wifi_state: -1,
        wifi_name: None,
        is_ethernet: false,
        net_on: false,
        bt_state: -1,
        bt_name: None,
        dnd_avail: false,
        dnd_on: false,
        brightness: 0.65,
        capsule_brightness: false,
        volume: 0.45,
        muted: false,
        media_title: String::new(),
        media_app: String::new(),
        media_playing: false,
        media_thumb: None,
        media_accent: 0,
        media_art: None,
        open_volume: false,
        glass_bg: None,
        glass_small: None,
        glass_intensity: cfg.centro_vidrio_intensidad,
        has_battery: false,
        battery_pct: 1.0,
        charging: false,
        is_desktop: true,
        high_perf: false,
        cpu_pct: 0,
        ram_used_gb: 0.0,
        ram_total_gb: 0.0,
        devices_count,
        peripherals: Vec::new(),
        drawer: None,
        drawer_mixer: cfg.volumen_app_centro,
        share_on: false,
        share_avail: false,
        theme_changed: false,
        hover_part: -1,
        pressed_part: None,
        focus_part: None,
        data_failed: false,
        mixer_open: false,
        mixer_status: crate::mixer::CardStatus::Ready,
        mixer_rows: Vec::new(),
        mixer_generation: 0,
        mixer_selected: 0,
        mixer_scroll: 0,
        mixer_focus: false,
        mixer_icons: crate::mixer::Icons::new(),
    }
}

fn load_centro_data(media_enabled: bool) -> CentroData {
    #[cfg(feature = "test-harness")]
    if crate::stability_fixture() {
        return CentroData {
            wifi_state: -1,
            bt_state: -1,
            ..Default::default()
        };
    }
    // Wi-Fi / Ethernet
    let (mut wifi_state, mut wifi_name, mut is_ethernet) = (-1i32, None, false);
    let net_on = win32::network_available();
    let wlan = macdock_native::sys::WlanHandle::open();
    if let Some(w) = &wlan {
        let ifaces = w.interfaces();
        if !ifaces.is_empty() {
            wifi_state = 0;
            for iface in &ifaces {
                if iface.state == 1 {
                    wifi_state = 1;
                    wifi_name = w.connected_ssid(&iface.guid);
                    break;
                }
            }
        }
    }
    if wifi_state < 0 && net_on {
        // Sin interfaz Wi-Fi pero con red: Ethernet (MenuBar.cs:1934).
        let any_wifi = wlan
            .as_ref()
            .map(|w| !w.interfaces().is_empty())
            .unwrap_or(false);
        if !any_wifi {
            is_ethernet = true;
        }
    }
    // Radios WinRT (estado real si está disponible).
    let (radio_wifi, radio_bt) = macdock_native::sys::radio_states().unwrap_or((None, None));
    if let Some(on) = radio_wifi {
        if wifi_state >= 0 {
            wifi_state = if on { 1 } else { 0 };
            if !on {
                wifi_name = None;
            }
        }
    }
    let (share_avail, share_on) = match macdock_native::sys::near_share() {
        Some(on) => (true, on),
        None => (false, false),
    };
    let mut bt_state = match radio_bt {
        Some(true) => 1,
        Some(false) => 0,
        None => -1,
    };
    if bt_state < 0 && !macdock_native::sys::paired_bluetooth_devices().is_empty() {
        bt_state = 0;
    }
    let bt_name = macdock_native::sys::paired_bluetooth_devices()
        .into_iter()
        .find(|d| d.connected)
        .map(|d| d.name);
    // Volumen / brillo / batería / DND / plan
    let (volume, muted) = macdock_native::sys::master_volume().unwrap_or((0.45, false));
    let hmon = win32::monitor_from_point(macdock_native::cursor_pos(), 2);
    let bright_read = macdock_native::sys::panel_brightness()
        .or_else(macdock_native::sys::lcd_brightness)
        .or_else(|| {
            macdock_native::sys::monitor_brightness(hmon)
                .into_iter()
                .next()
                .map(|(min, cur, max)| {
                    if max > min {
                        (cur.saturating_sub(min)) as f32 / (max - min) as f32
                    } else {
                        0.65
                    }
                })
        });
    let (battery_pct, charging, has_battery) = match macdock_native::sys::system_battery() {
        Some((pct, ch, present)) if present && pct >= 0 => (pct as f32 / 100.0, ch, true),
        _ => (1.0, false, false),
    };
    let dnd = macdock_native::sys::get_dnd();
    let high_perf = macdock_native::sys::power_active_scheme()
        .map(|g| {
            g.to_lowercase()
                .contains("8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c")
        })
        .unwrap_or(false);
    let (cpu_pct, ram_used_gb, ram_total_gb) = footer_stats();
    // Medios: GSMTC compartido con la Isla (T5). Sin sesión, los
    // valores por defecto del ctor del juez.
    let media = load_media_data(media_enabled);
    CentroData {
        wifi_state,
        wifi_name,
        is_ethernet,
        net_on,
        bt_state,
        bt_name,
        share_avail,
        share_on,
        brightness: bright_read,
        volume,
        muted,
        has_battery,
        battery_pct,
        charging,
        high_perf,
        cpu_pct,
        ram_used_gb,
        ram_total_gb,
        dnd,
        media,
    }
}

/// Medios GSMTC en plano (para el trabajador; sin construir bitmap).
fn load_media_data(enabled: bool) -> MediaData {
    match enabled.then(macdock_native::sys::now_playing).flatten() {
        Some(np) => MediaData {
            title: np.title,
            app: np.artist,
            playing: np.playing,
            thumb: np.thumb,
        },
        None => MediaData {
            title: String::new(),
            app: String::new(),
            playing: false,
            thumb: None,
        },
    }
}

fn media_label(st: &CentroState) -> &str {
    if !st.media_title.trim().is_empty() {
        &st.media_title
    } else if !st.media_app.trim().is_empty() {
        &st.media_app
    } else {
        "Nada en reproducción"
    }
}

fn media_available(st: &CentroState) -> bool {
    !st.media_title.trim().is_empty() || !st.media_app.trim().is_empty() || st.media_playing
}

fn apply_media(st: &mut CentroState, m: &MediaData) -> bool {
    let text_changed =
        st.media_title != m.title || st.media_app != m.app || st.media_playing != m.playing;
    let art_changed = !st.capsules && st.media_thumb != m.thumb;
    if !text_changed && !art_changed {
        return false;
    }
    st.media_title = m.title.clone();
    st.media_app = m.app.clone();
    st.media_playing = m.playing;
    if art_changed {
        st.media_thumb = m.thumb.clone();
        st.media_art = m
            .thumb
            .as_deref()
            .and_then(macdock_native::gdiplus::BitmapImage::from_image_bytes);
        st.media_accent = st
            .media_art
            .as_ref()
            .and_then(|art| {
                Some(crate::island_window::cover_glow_color(
                    &art.read_argb_pixels()?,
                    art.width as usize,
                    art.height as usize,
                ))
            })
            .unwrap_or(0);
    }
    true
}

fn apply_centro_data(st: &mut CentroState, d: &CentroData) {
    st.wifi_state = d.wifi_state;
    st.wifi_name = d.wifi_name.clone();
    st.is_ethernet = d.is_ethernet;
    st.net_on = d.net_on;
    st.bt_state = d.bt_state;
    st.bt_name = d.bt_name.clone();
    st.share_avail = d.share_avail;
    st.share_on = d.share_on;
    st.brightness = d.brightness.unwrap_or(0.65).clamp(0.10, 1.0);
    st.capsule_brightness = d.brightness.is_some();
    st.volume = d.volume;
    st.muted = d.muted;
    st.has_battery = d.has_battery;
    st.battery_pct = d.battery_pct;
    st.charging = d.charging;
    st.is_desktop = !d.has_battery;
    st.high_perf = d.high_perf;
    st.cpu_pct = d.cpu_pct;
    st.ram_used_gb = d.ram_used_gb;
    st.ram_total_gb = d.ram_total_gb;
    st.dnd_avail = d.dnd.is_some();
    st.dnd_on = d.dnd.unwrap_or(false);
    st.data_failed = false;
    apply_media(st, &d.media);
}

fn footer_stats() -> (i32, f32, f32) {
    // CPU como delta contra la muestra anterior (Ola S): sin dormir
    // 120 ms; la primera lectura devuelve 0 y la siguiente el delta
    // real desde la anterior apertura del Centro.
    static PREV: std::sync::Mutex<Option<(u64, u64, u64)>> = std::sync::Mutex::new(None);
    let now = win32::system_times();
    let cpu = {
        let mut prev = PREV.lock().unwrap_or_else(|e| e.into_inner());
        let cpu = match (*prev, now) {
            (Some((i0, k0, u0)), Some((i1, k1, u1))) => {
                let dt = (k1 + u1).saturating_sub(k0 + u0) as f64;
                let di = i1.saturating_sub(i0) as f64;
                if dt > 0.0 {
                    ((dt - di) / dt * 100.0).clamp(0.0, 100.0).round() as i32
                } else {
                    0
                }
            }
            _ => 0,
        };
        *prev = now;
        cpu
    };
    let (used, total) = win32::memory_status()
        .map(|m| {
            let total = m.total_phys() as f32 / 1_073_741_824.0;
            let used = (m.total_phys().saturating_sub(m.avail_phys())) as f32 / 1_073_741_824.0;
            (used, total)
        })
        .unwrap_or((0.0, 0.0));
    (cpu, used, total)
}

fn layout_classic(
    width: i32,
    s: f32,
    dnd_avail: bool,
    is_desktop: bool,
    media_enabled: bool,
) -> ClassicLayout {
    let p = 12.0 * s;
    let gap = 9.0 * s;
    let width_f = width as f32;
    let col_w = (width_f - p * 2.0 - gap) / 2.0;
    let top_h = 134.0 * s;
    let conn = R {
        x: p,
        y: p,
        w: col_w,
        h: top_h,
    };
    let rh = top_h / 3.0;
    let wifi_row = R {
        x: conn.x,
        y: conn.y,
        w: col_w,
        h: rh,
    };
    let bt_row = R {
        x: conn.x,
        y: conn.y + rh,
        w: col_w,
        h: rh,
    };
    let share_row = R {
        x: conn.x,
        y: conn.y + rh * 2.0,
        w: col_w,
        h: rh,
    };
    let wifi_chev = R {
        x: wifi_row.x + wifi_row.w - 24.0 * s,
        y: wifi_row.y,
        w: 24.0 * s,
        h: rh,
    };
    let bt_chev = R {
        x: bt_row.x + bt_row.w - 24.0 * s,
        y: bt_row.y,
        w: 24.0 * s,
        h: rh,
    };
    let rx = p + col_w + gap;
    let half_h = (top_h - gap) / 2.0;
    let dark = R {
        x: rx,
        y: p,
        w: col_w,
        h: half_h,
    };
    let (dnd, disp) = if dnd_avail {
        let mini_w = (col_w - gap) / 2.0;
        (
            Some(R {
                x: rx,
                y: p + half_h + gap,
                w: mini_w,
                h: half_h,
            }),
            R {
                x: rx + mini_w + gap,
                y: p + half_h + gap,
                w: mini_w,
                h: half_h,
            },
        )
    } else {
        (
            None,
            R {
                x: rx,
                y: p + half_h + gap,
                w: col_w,
                h: half_h,
            },
        )
    };
    let _ = is_desktop;
    let mut y = p + top_h + gap;
    let sl_h = 152.0 * s;
    let bright = R {
        x: p,
        y,
        w: col_w,
        h: sl_h,
    };
    let bright_track = vertical_track(bright, s);
    let sound = R {
        x: rx,
        y,
        w: col_w,
        h: sl_h,
    };
    let sound_track = vertical_track(sound, s);
    let mute_btn = R {
        x: sound.x + 8.0 * s,
        y: sound.y + sound.h - 34.0 * s,
        w: 26.0 * s,
        h: 26.0 * s,
    };
    let audio_out = R {
        x: sound.x + sound.w - 47.0 * s,
        y: mute_btn.y,
        w: 42.0 * s,
        h: 26.0 * s,
    };
    y += sl_h + gap;
    let media_h = if media_enabled { 58.0 * s } else { 0.0 };
    let media = R {
        x: p,
        y,
        w: width_f - p * 2.0,
        h: media_h,
    };
    let btn_sz = if media_enabled { 28.0 * s } else { 0.0 };
    let btn_y = media.y + (media_h - btn_sz) / 2.0;
    let next_btn = R {
        x: media.x + media.w - 10.0 * s - btn_sz,
        y: btn_y,
        w: btn_sz,
        h: btn_sz,
    };
    let play_btn = R {
        x: next_btn.x - 4.0 * s - btn_sz,
        y: btn_y,
        w: btn_sz,
        h: btn_sz,
    };
    let prev_btn = R {
        x: play_btn.x - 4.0 * s - btn_sz,
        y: btn_y,
        w: btn_sz,
        h: btn_sz,
    };
    let d = 36.0 * s;
    let media_icon = R {
        x: media.x + 11.0 * s,
        y: media.y + (media_h - d) / 2.0,
        w: d,
        h: d,
    };
    if media_enabled {
        y += media_h + gap;
    }
    let foot_power = R {
        x: width_f - p - 181.0 * s,
        y: y + 1.0 * s,
        w: 88.0 * s,
        h: 25.0 * s,
    };
    let foot_snip = R {
        x: width_f - p - 87.0 * s,
        y: y + 1.0 * s,
        w: 60.0 * s,
        h: 25.0 * s,
    };
    let settings = R {
        x: width_f - p - 25.0 * s,
        w: 25.0 * s,
        ..foot_snip
    };
    let apps = R {
        x: p,
        w: 105.0 * s,
        ..foot_snip
    };
    ClassicLayout {
        conn,
        wifi_row,
        bt_row,
        share_row,
        wifi_chev,
        bt_chev,
        dark,
        dnd,
        disp,
        bright,
        bright_track,
        sound,
        sound_track,
        mute_btn,
        audio_out,
        media,
        media_icon,
        prev_btn,
        play_btn,
        next_btn,
        foot_power,
        foot_snip,
        apps,
        settings,
    }
}

fn soft_color(light: bool, l: (u8, u8, u8, u8), d: (u8, u8, u8, u8)) -> u32 {
    let c = if light { l } else { d };
    argb(c.0, c.1, c.2, c.3)
}

struct Palette {
    card_bg: u32,
    card_border: u32,
    fg: u32,
    sub: u32,
    blue: u32,
    off: u32,
    hover: u32,
}

fn palette(light: bool) -> Palette {
    Palette {
        card_bg: soft_color(light, (255, 250, 250, 253), (255, 44, 44, 52)),
        card_border: soft_color(light, (22, 0, 0, 0), (32, 255, 255, 255)),
        fg: soft_color(light, (255, 24, 24, 28), (255, 242, 242, 246)),
        sub: soft_color(light, (255, 93, 93, 103), (255, 170, 170, 181)),
        blue: argb(255, 10, 132, 255),
        off: soft_color(light, (255, 220, 220, 228), (255, 68, 68, 78)),
        hover: macdock_core::tokens::hover(light).to_u32_argb(),
    }
}

fn draw_card(canvas: &Canvas, r: R, rad: f32, pal: &Palette, hov: bool, s: f32) {
    let _ = s;
    canvas.fill_rounded_rect(pal.card_bg, r.rectf(), rad);
    if hov {
        canvas.fill_rounded_rect(pal.hover, r.rectf(), rad);
    }
    canvas.stroke_rounded_rect(pal.card_border, 1.0, r.rectf(), rad);
}

fn draw_chevron(
    canvas: &Canvas,
    bounds: R,
    expanded: bool,
    hov: bool,
    pressed: bool,
    pal: &Palette,
    s: f32,
) {
    if hov || pressed {
        let inf = R {
            x: bounds.x + 3.0 * s,
            y: bounds.y + 9.0 * s,
            w: (bounds.w - 6.0 * s).max(0.0),
            h: (bounds.h - 18.0 * s).max(0.0),
        };
        canvas.fill_ellipse_f(
            if pressed { pal.off } else { pal.hover },
            inf.x,
            inf.y,
            inf.w,
            inf.h,
        );
    }
    let x = bounds.x + bounds.w / 2.0;
    let y = bounds.y + bounds.h / 2.0;
    let col = if true {
        soft_color(false, (255, 50, 50, 55), (255, 255, 255, 255))
    } else {
        pal.fg
    };
    let col = if pal_is_light(pal) {
        argb(255, 50, 50, 55)
    } else {
        col
    };
    if let Some(pen) = macdock_native::gdiplus::Pen::new(col, 1.0) {
        let g = canvas.graphics();
        if expanded {
            g.draw_line_f(&pen, x - 4.0 * s, y - 2.0 * s, x, y + 2.0 * s);
            g.draw_line_f(&pen, x, y + 2.0 * s, x + 4.0 * s, y - 2.0 * s);
        } else {
            g.draw_line_f(&pen, x - 2.0 * s, y - 4.0 * s, x + 2.0 * s, y);
            g.draw_line_f(&pen, x + 2.0 * s, y, x - 2.0 * s, y + 4.0 * s);
        }
    }
}

fn pal_is_light(pal: &Palette) -> bool {
    // El fondo de tarjeta claro es casi blanco; truco estable para el
    // color del chevron (el original usa `light` directamente).
    pal.card_bg == argb(255, 250, 250, 253)
}

#[allow(clippy::too_many_arguments)] // espejo de DrawConnRow/DrawMiniCard/DrawPillButton
fn draw_conn_row(
    canvas: &Canvas,
    r: R,
    hover_rect: R,
    glyph: &str,
    title: &str,
    status: &str,
    on: bool,
    enabled: bool,
    on_col: u32,
    hov: bool,
    pal: &Palette,
    s: f32,
    right_limit: f32,
) {
    if hov && enabled {
        canvas.fill_rounded_rect(pal.hover, hover_rect.rectf(), 8.0 * s);
    }
    let d = 28.0 * s;
    let cx = r.x + 10.0 * s;
    let cy = r.y + (r.h - d) / 2.0;
    let circle = if enabled {
        if on {
            on_col
        } else {
            pal.off
        }
    } else {
        pal.off
    };
    canvas.fill_ellipse_f(circle, cx, cy, d, d);
    let icon_col = if enabled {
        if on {
            argb(255, 255, 255, 255)
        } else {
            pal.fg
        }
    } else {
        pal.sub
    };
    canvas.draw_text_named_styled(
        glyph,
        ICON,
        13.5 * s,
        0,
        RectF {
            x: cx,
            y: cy,
            width: d,
            height: d,
        },
        icon_col,
        true,
        true,
    );
    let text_x = cx + d + 9.0 * s;
    canvas.draw_text_named_point(
        title,
        BOLD,
        12.0 * s,
        text_x,
        cy - 1.0 * s,
        if enabled { pal.fg } else { pal.sub },
    );
    canvas.draw_text_named_default(
        status,
        REG,
        10.5 * s,
        RectF {
            x: text_x,
            y: cy + 14.0 * s,
            width: (right_limit - text_x).max(1.0),
            height: 15.0 * s,
        },
        pal.sub,
        false,
        false,
        true,
    );
}

#[allow(clippy::too_many_arguments)] // espejo de DrawConnRow/DrawMiniCard/DrawPillButton
fn draw_mini_card(
    canvas: &Canvas,
    r: R,
    glyph: &str,
    label: &str,
    on: bool,
    active_col: u32,
    hov: bool,
    pal: &Palette,
    s: f32,
) {
    draw_card(canvas, r, 12.0 * s, pal, false, s);
    if on {
        canvas.fill_rounded_rect(active_col, r.rectf(), 12.0 * s);
        canvas.stroke_rounded_rect(pal.card_border, 1.0, r.rectf(), 12.0 * s);
        if hov {
            canvas.fill_rounded_rect(pal.hover, r.rectf(), 12.0 * s);
        }
    } else if hov {
        canvas.fill_rounded_rect(pal.hover, r.rectf(), 12.0 * s);
    }
    let col = if on { argb(255, 255, 255, 255) } else { pal.fg };
    canvas.draw_text_named_styled(
        glyph,
        ICON,
        13.5 * s,
        0,
        RectF {
            x: r.x,
            y: r.y + 6.0 * s,
            width: r.w,
            height: 24.0 * s,
        },
        col,
        true,
        true,
    );
    canvas.draw_text_named_styled(
        label,
        BOLD,
        10.5 * s,
        0,
        RectF {
            x: r.x,
            y: r.y + r.h - 22.0 * s,
            width: r.w,
            height: 18.0 * s,
        },
        col,
        true,
        true,
    );
}

fn vertical_track(card: R, s: f32) -> R {
    let w = (card.w * 0.34).clamp(38.0 * s, 48.0 * s).round_ties_even();
    R {
        x: (card.x + (card.w - w) / 2.0).round_ties_even(),
        y: (card.y + 28.0 * s).round_ties_even(),
        w,
        h: (card.h - 36.0 * s).round_ties_even(),
    }
}

fn draw_pill_slider(canvas: &Canvas, track: R, val: f32, glyph: &str, light: bool, s: f32) {
    let rad = track.w / 2.0;
    let (rail, fill) = if light {
        (0xffd9d9d9, 0xff464646)
    } else {
        (0xff444444, 0xffe6e6e6)
    };
    canvas.fill_rounded_rect(rail, track.rectf(), rad);
    let level = (1.0 - val.clamp(0.0, 1.0)) * track.h + track.y;
    if let Some(path) = canvas.rounded_rect_path(track.rectf(), rad) {
        let saved = canvas.save();
        canvas.clip_path_intersect(&path);
        canvas.fill_rect_f(fill, track.x, level, track.w, track.y + track.h - level);
        canvas.restore(saved);
    }
    // A solid disc keeps the glyph readable even when the fill crosses it.
    let d = 22.0 * s;
    let icon = R {
        x: track.x + (track.w - d) / 2.0,
        y: track.y + track.h - d - 5.0 * s,
        w: d,
        h: d,
    };
    canvas.fill_ellipse_f(rail, icon.x, icon.y, d, d);
    canvas.draw_text_named_styled(glyph, ICON, 13.5 * s, 0, icon.rectf(), fill, true, true);
}

#[allow(clippy::too_many_arguments)] // espejo de DrawConnRow/DrawMiniCard/DrawPillButton
fn draw_pill_button(
    canvas: &Canvas,
    r: R,
    text: &str,
    bg: u32,
    border: u32,
    fg: u32,
    hov: bool,
    pal: &Palette,
    s: f32,
) {
    let rad = r.h / 2.0;
    canvas.fill_rounded_rect(bg, r.rectf(), rad);
    if hov {
        canvas.fill_rounded_rect(pal.hover, r.rectf(), rad);
    }
    canvas.stroke_rounded_rect(border, 1.0, r.rectf(), rad);
    canvas.draw_text_named_styled(text, REG, 10.5 * s, 0, r.rectf(), fg, true, true);
}

fn draw_circle_btn(canvas: &Canvas, r: R, glyph: &str, hov: bool, pal: &Palette, s: f32) {
    if hov {
        canvas.fill_ellipse_f(pal.hover, r.x, r.y, r.w, r.h);
    }
    canvas.draw_text_named_styled(glyph, ICON, 13.5 * s, 0, r.rectf(), pal.fg, true, true);
}

fn draw_classic(canvas: &Canvas, st: &CentroState) {
    let s = st.s;
    let pal = palette(st.light);
    let Some(l) = st.classic.as_ref() else {
        return;
    };
    if let Some(img) = &st.glass_bg {
        // Cristal vivo (K): fondo capturado al abrir, ya
        // difuminado; se amplía con bicúbico bajo las piezas.
        canvas.graphics().set_interpolation_high_quality_bicubic();
        canvas
            .graphics()
            .draw_image_full(img, (0, 0, st.width, st.height));
        canvas.set_interpolation_high_quality_bilinear();
    } else {
        let bg = if st.light {
            argb(255, 236, 236, 242)
        } else {
            argb(255, 30, 30, 36)
        };
        canvas.fill_rect(bg, 0, 0, st.width, st.height);
    }
    canvas.fill_rect_f(
        if st.light {
            argb(18, 255, 255, 255)
        } else {
            argb(10, 255, 255, 255)
        },
        0.0,
        0.0,
        st.width as f32,
        64.0 * s,
    );
    // 1) conectividad
    draw_card(canvas, l.conn, 12.0 * s, &pal, false, s);
    let show_eth = st.wifi_state == -1 && st.is_ethernet;
    let (conn_title, conn_glyph) = if show_eth {
        ("Ethernet", "\u{E839}")
    } else {
        ("Wi-Fi", "\u{E701}")
    };
    let wifi_sub = if show_eth {
        "Conectado".to_string()
    } else if st.wifi_state == -2 {
        "...".into()
    } else if st.wifi_state == -1 {
        "No disponible".into()
    } else if st.wifi_state == 0 {
        "Desactivado".into()
    } else {
        st.wifi_name
            .clone()
            .unwrap_or_else(|| "Activado, sin conexion".into())
    };
    let wifi_on = if show_eth {
        st.net_on
    } else {
        st.wifi_state == 1
    };
    let wifi_enabled = st.wifi_state >= 0 || show_eth;
    let infl = |r: &R| R {
        x: r.x + 4.0 * s,
        y: r.y + 2.0 * s,
        w: (r.w - 8.0 * s).max(0.0),
        h: (r.h - 4.0 * s).max(0.0),
    };
    draw_conn_row(
        canvas,
        l.wifi_row,
        infl(&l.wifi_row),
        conn_glyph,
        conn_title,
        &wifi_sub,
        wifi_on,
        wifi_enabled,
        pal.blue,
        st.hover_part == 1,
        &pal,
        s,
        l.wifi_chev.x,
    );
    draw_chevron(
        canvas,
        l.wifi_chev,
        false,
        st.hover_part == 13,
        false,
        &pal,
        s,
    );
    let bt_sub_owned: String = if st.bt_state == -2 {
        "...".into()
    } else if st.bt_state == -1 {
        "No disponible".into()
    } else if st.bt_state == 0 {
        "Desactivado".into()
    } else {
        st.bt_name.clone().unwrap_or_else(|| "Activado".into())
    };
    let bt_sub: &str = &bt_sub_owned;
    draw_conn_row(
        canvas,
        l.bt_row,
        infl(&l.bt_row),
        "\u{E702}",
        "Bluetooth",
        bt_sub,
        st.bt_state == 1,
        st.bt_state >= 0,
        pal.blue,
        st.hover_part == 2,
        &pal,
        s,
        l.bt_chev.x,
    );
    draw_chevron(
        canvas,
        l.bt_chev,
        false,
        st.hover_part == 14,
        false,
        &pal,
        s,
    );
    let share_sub = if !st.share_avail {
        "No disponible"
    } else if st.share_on {
        "Mis dispositivos"
    } else {
        "Desactivado"
    };
    draw_conn_row(
        canvas,
        l.share_row,
        infl(&l.share_row),
        "\u{E72D}",
        "Compartir",
        share_sub,
        st.share_on,
        st.share_avail,
        pal.blue,
        st.hover_part == 3,
        &pal,
        s,
        l.share_row.x + l.share_row.w - 4.0 * s,
    );
    // 2) tema
    draw_card(canvas, l.dark, 12.0 * s, &pal, st.hover_part == 7, s);
    {
        let d = 30.0 * s;
        let cx = l.dark.x + 12.0 * s;
        let cy = l.dark.y + (l.dark.h - d) / 2.0;
        canvas.fill_ellipse_f(
            if st.light {
                argb(255, 255, 159, 10)
            } else {
                pal.blue
            },
            cx,
            cy,
            d,
            d,
        );
        canvas.draw_text_named_styled(
            if st.light { "\u{E706}" } else { "\u{E708}" },
            ICON,
            13.5 * s,
            0,
            RectF {
                x: cx,
                y: cy,
                width: d,
                height: d,
            },
            if st.light {
                pal.fg
            } else {
                argb(255, 255, 255, 255)
            },
            true,
            true,
        );
        canvas.draw_text_named_point(
            if st.light {
                "Modo claro"
            } else {
                "Modo oscuro"
            },
            BOLD,
            12.0 * s,
            cx + d + 10.0 * s,
            cy + 1.0 * s,
            pal.fg,
        );
        canvas.draw_text_named_point(
            "Cambiar tema",
            REG,
            10.5 * s,
            cx + d + 10.0 * s,
            cy + 16.0 * s,
            pal.sub,
        );
    }
    // 3) mini tarjetas
    if let Some(dnd) = l.dnd {
        draw_mini_card(
            canvas,
            dnd,
            "\u{E708}",
            "Enfoque",
            st.dnd_on,
            argb(255, 94, 92, 230),
            st.hover_part == 8,
            &pal,
            s,
        );
    }
    draw_mini_card(
        canvas,
        l.disp,
        "\u{E7F4}",
        "Pantallas",
        false,
        pal.blue,
        st.hover_part == 9,
        &pal,
        s,
    );
    // 4) brillo
    draw_card(canvas, l.bright, 12.0 * s, &pal, false, s);
    canvas.draw_text_named_point(
        "Brillo",
        BOLD,
        12.0 * s,
        l.bright.x + 12.0 * s,
        l.bright.y + 8.0 * s,
        pal.fg,
    );
    let bpct = format!("{}%", (st.brightness * 100.0).round() as i32);
    canvas.draw_text_named_point(
        &bpct,
        REG,
        10.5 * s,
        l.bright.x + l.bright.w - 42.0 * s,
        l.bright.y + 9.0 * s,
        pal.sub,
    );
    draw_pill_slider(
        canvas,
        l.bright_track,
        st.brightness,
        "\u{E706}",
        st.light,
        s,
    );
    // 5) sonido
    draw_card(canvas, l.sound, 12.0 * s, &pal, false, s);
    canvas.draw_text_named_point(
        "Sonido",
        BOLD,
        12.0 * s,
        l.sound.x + 12.0 * s,
        l.sound.y + 8.0 * s,
        pal.fg,
    );
    let vtxt = if st.muted {
        "Silenciado".to_string()
    } else {
        format!("{}%", (st.volume * 100.0).round() as i32)
    };
    canvas.draw_text_named_point(
        &vtxt,
        REG,
        10.5 * s,
        l.sound.x + l.sound.w - if st.muted { 68.0 } else { 42.0 } * s,
        l.sound.y + 9.0 * s,
        pal.sub,
    );
    let v_glyph = if st.muted || st.volume <= 0.01 {
        "\u{E74F}"
    } else if st.volume < 0.45 {
        "\u{E993}"
    } else {
        "\u{E767}"
    };
    draw_pill_slider(
        canvas,
        l.sound_track,
        if st.muted { 0.0 } else { st.volume },
        v_glyph,
        st.light,
        s,
    );
    if st.muted {
        canvas.fill_ellipse_f(
            pal.hover,
            l.mute_btn.x,
            l.mute_btn.y,
            l.mute_btn.w,
            l.mute_btn.h,
        );
    }
    draw_circle_btn(canvas, l.mute_btn, v_glyph, st.hover_part == 20, &pal, s);
    draw_pill_button(
        canvas,
        l.audio_out,
        "Salida",
        pal.card_bg,
        pal.card_border,
        pal.fg,
        st.hover_part == 10,
        &pal,
        s,
    );
    // 6) ahora suena (GSMTC de T5; carátula o icono, como el juez)
    if l.media.h > 0.0 {
        draw_card(canvas, l.media, 12.0 * s, &pal, false, s);
        if let Some(art) = &st.media_art {
            canvas.fill_rounded_rect(
                st.media_accent,
                R {
                    x: l.media_icon.x - 3.0 * s,
                    y: l.media_icon.y - 3.0 * s,
                    w: l.media_icon.w + 6.0 * s,
                    h: l.media_icon.h + 6.0 * s,
                }
                .rectf(),
                9.0 * s,
            );
            canvas.draw_image_rect_f(art, l.media_icon.rectf());
        } else {
            canvas.fill_rounded_rect(
                if st.media_playing {
                    argb(255, 255, 55, 95)
                } else {
                    pal.off
                },
                l.media_icon.rectf(),
                8.0 * s,
            );
            canvas.draw_text_named_styled(
                "\u{EC4F}",
                ICON,
                13.5 * s,
                0,
                l.media_icon.rectf(),
                if st.media_playing {
                    argb(255, 255, 255, 255)
                } else {
                    pal.fg
                },
                true,
                true,
            );
        }
        let tx = l.media_icon.x + l.media_icon.w + 10.0 * s;
        let max_tw = (l.prev_btn.x - tx - 6.0 * s).max(40.0 * s);
        canvas.draw_text_named_default(
            media_label(st),
            BOLD,
            12.0 * s,
            RectF {
                x: tx,
                y: l.media_icon.y + 2.0 * s,
                width: max_tw,
                height: 18.0 * s,
            },
            pal.fg,
            false,
            false,
            true,
        );
        if !st.media_title.is_empty() && !st.media_app.is_empty() {
            canvas.draw_text_named_default(
                &st.media_app,
                REG,
                10.5 * s,
                RectF {
                    x: tx,
                    y: l.media_icon.y + 19.0 * s,
                    width: max_tw,
                    height: 16.0 * s,
                },
                pal.sub,
                false,
                false,
                true,
            );
        }
        draw_circle_btn(canvas, l.prev_btn, "\u{E892}", st.hover_part == 4, &pal, s);
        draw_circle_btn(
            canvas,
            l.play_btn,
            if st.media_playing {
                "\u{E769}"
            } else {
                "\u{E768}"
            },
            st.hover_part == 5,
            &pal,
            s,
        );
        draw_circle_btn(canvas, l.next_btn, "\u{E893}", st.hover_part == 6, &pal, s);
    }
    // 7) pie
    if st.is_desktop {
        let foot = format!(
            "CPU {}% · RAM {:.1}/{} GB",
            st.cpu_pct,
            st.ram_used_gb,
            st.ram_total_gb.round() as i32
        );
        canvas.draw_text_named_default(
            &foot,
            REG,
            10.5 * s,
            R {
                x: 14.0 * s,
                y: l.foot_snip.y + l.foot_snip.h + 3.0 * s,
                w: st.width as f32 - 28.0 * s,
                h: 16.0 * s,
            }
            .rectf(),
            pal.sub,
            false,
            true,
            true,
        );
        draw_pill_button(
            canvas,
            l.foot_power,
            if st.high_perf {
                "⚡ Turbo ON"
            } else {
                "Equilibrado"
            },
            if st.high_perf {
                argb(255, 48, 209, 88)
            } else {
                pal.card_bg
            },
            pal.card_border,
            if st.high_perf {
                argb(255, 19, 34, 25)
            } else {
                pal.fg
            },
            st.hover_part == 11,
            &pal,
            s,
        );
    } else {
        let bat_txt = if st.has_battery {
            format!(
                "Batería {}% · {}",
                (st.battery_pct * 100.0).round() as i32,
                if st.charging { "Cargando" } else { "Batería" }
            )
        } else {
            "Modo Laptop".into()
        };
        canvas.draw_text_named_default(
            &bat_txt,
            REG,
            10.5 * s,
            R {
                x: 14.0 * s,
                y: l.foot_snip.y + l.foot_snip.h + 3.0 * s,
                w: st.width as f32 - 28.0 * s,
                h: 16.0 * s,
            }
            .rectf(),
            pal.sub,
            false,
            true,
            true,
        );
        draw_pill_button(
            canvas,
            l.foot_power,
            "Win + A",
            pal.card_bg,
            pal.card_border,
            pal.fg,
            st.hover_part == 11,
            &pal,
            s,
        );
    }
    if st.drawer_mixer {
        draw_pill_button(
            canvas,
            l.apps,
            "Aplicaciones",
            pal.card_bg,
            pal.card_border,
            pal.fg,
            st.hover_part == 110,
            &pal,
            s,
        );
    }
    draw_pill_button(
        canvas,
        l.foot_snip,
        "Captura",
        pal.card_bg,
        pal.card_border,
        pal.fg,
        st.hover_part == 12,
        &pal,
        s,
    );
    draw_circle_btn(
        canvas,
        l.settings,
        crate::settings_window::SHORTCUT_GLYPH,
        st.hover_part == OPEN_SETTINGS,
        &pal,
        s,
    );
    if st.data_failed {
        if let Some(r) = failed_rect(st) {
            draw_pill_button(
                canvas,
                r,
                "Sin datos · Reintentar",
                pal.card_bg,
                pal.card_border,
                pal.fg,
                st.hover_part == 30,
                &pal,
                s,
            );
        }
    }
    let tooltip = match st.hover_part {
        1 => Some((
            wifi_sub.as_str(),
            l.wifi_row,
            (l.wifi_chev.x - l.wifi_row.x - 47.0 * s).max(0.0),
        )),
        2 => Some((
            bt_sub,
            l.bt_row,
            (l.bt_chev.x - l.bt_row.x - 47.0 * s).max(0.0),
        )),
        10 => Some(("Elegir salida de audio", l.audio_out, 0.0)),
        20 => Some((
            if st.muted {
                "Activar sonido"
            } else {
                "Silenciar"
            },
            l.mute_btn,
            0.0,
        )),
        CLASSIC_MEDIA_TEXT => Some((
            media_label(st),
            l.media,
            l.prev_btn.x - l.media_icon.x - l.media_icon.w - 16.0 * s,
        )),
        _ => None,
    };
    if let Some((text, control, available)) = tooltip {
        let font = if st.hover_part == CLASSIC_MEDIA_TEXT {
            BOLD
        } else {
            REG
        };
        let size = if st.hover_part == CLASSIC_MEDIA_TEXT {
            12.0
        } else {
            10.5
        };
        if !text.is_empty() && canvas.measure_text_named(text, font, size * s).0 > available {
            let text_width = canvas.measure_text_named(text, REG, 10.5 * s).0;
            let w = (text_width + 16.0 * s).min(st.width as f32 - 16.0 * s);
            let r = R {
                x: control.x.clamp(8.0 * s, st.width as f32 - w - 8.0 * s),
                y: (control.y + control.h + 3.0 * s).min(st.height as f32 - 28.0 * s),
                w,
                h: 22.0 * s,
            };
            draw_pill_button(
                canvas,
                r,
                text,
                pal.card_bg,
                pal.card_border,
                pal.fg,
                false,
                &pal,
                s,
            );
        }
    }
}

fn radio_label(state: i32) -> &'static str {
    match state {
        -2 => "...",
        -1 => "No disponible",
        0 => "Desactivado",
        _ => "Activado",
    }
}

fn layout_capsules(
    cfg: &Config,
    s: f32,
    screen: (i32, i32),
    capsule_brightness: bool,
    editing: bool,
    mixer_open: bool,
    mixer_rows: usize,
) -> CapsuleLayout {
    let pad = 10.0 * s;
    let gap = 8.0 * s;
    let row = 58.0 * s;
    let width = (screen.0 as f32).min((388.0 * s).round_ties_even());
    let full = width - 2.0 * pad;
    let col = (full - 3.0 * gap) / 4.0;
    let half = 2.0 * col + gap;
    let mut pieces: [Option<R>; 10] = [None; 10];
    let enabled = |i: usize| {
        !editing && cfg.centro_piezas & (1 << i) != 0 && (i != P_MUSIC || cfg.musica_centro)
    };
    let mut y = pad;
    let top: Vec<_> = [P_WIFI, P_MUSIC]
        .into_iter()
        .filter(|&i| enabled(i))
        .collect();
    for (column, &i) in top.iter().enumerate() {
        pieces[i] = Some(R {
            x: pad + column as f32 * (half + gap),
            y,
            w: if top.len() == 1 { full } else { half },
            h: 120.0 * s,
        });
    }
    if !top.is_empty() {
        y += 120.0 * s + gap;
    }
    let middle_h = 2.0 * row + gap;
    let tile = |column: usize, row_index: usize, h| R {
        x: pad + column as f32 * (col + gap),
        y: y + row_index as f32 * (row + gap),
        w: col,
        h,
    };
    for (column, i) in [(0, P_SCREEN), (1, P_SOUND)] {
        if enabled(i) {
            pieces[i] = Some(tile(column, 0, middle_h));
        }
    }
    for (column, row_index, i) in [(2, 0, P_SNIP), (2, 1, P_BLUETOOTH)] {
        if enabled(i) {
            pieces[i] = Some(tile(column, row_index, row));
        }
    }
    let mute = enabled(P_SOUND).then(|| tile(3, 0, row));
    let settings = (!editing).then(|| tile(3, 1, row));
    if settings.is_some() {
        y += middle_h + gap;
    }
    let mut slot = 0usize;
    for i in cfg
        .centro_orden
        .bytes()
        .filter_map(|c| c.checked_sub(b'0'))
        .map(usize::from)
    {
        if !matches!(i, P_DEVICES | P_PROJECT | P_THEME | P_FOCUS) || !enabled(i) {
            continue;
        }
        let span = if cfg.centro_tamanos.as_bytes().get(i) == Some(&b'1') {
            2
        } else {
            1
        };
        if slot % 4 + span > 4 {
            slot = slot.next_multiple_of(4);
        }
        pieces[i] = Some(R {
            x: pad + (slot % 4) as f32 * (col + gap),
            y: y + (slot / 4) as f32 * (row + gap),
            w: if span == 2 { half } else { col },
            h: row,
        });
        slot += span;
    }
    let foot_y = y + slot.div_ceil(4) as f32 * (row + gap);
    let apps = (cfg.volumen_app_centro && !mixer_open && !editing).then_some(R {
        x: pad,
        y: foot_y,
        w: full,
        h: 32.0 * s,
    });
    let mixer = if mixer_open && !editing {
        let available = screen.1 as f32 - foot_y - gap - 25.0 * s - pad;
        let rows = crate::mixer::rows_at_height(available, s).min(mixer_rows);
        Some(R {
            x: pad,
            y: foot_y,
            w: width - 2.0 * pad,
            h: crate::mixer::card_height(rows, s),
        })
    } else {
        None
    };
    let footer_y = if editing {
        220.0 * s
    } else {
        mixer.or(apps).map_or(foot_y, |m| m.y + m.h + gap)
    };
    let foot_w = if editing { 90.0 * s } else { 143.0 * s };
    let edit_pill = R {
        x: if editing { pad } else { (width - foot_w) / 2.0 },
        y: footer_y,
        w: foot_w,
        h: 25.0 * s,
    };
    let height = (edit_pill.y + edit_pill.h + pad).ceil() as i32;
    let bright_track = if capsule_brightness {
        pieces[P_SCREEN].map(|r| vertical_track(r, s))
    } else {
        None
    };
    let sound_track = pieces[P_SOUND].map(|r| {
        let mut track = vertical_track(r, s);
        track.h -= 24.0 * s;
        track
    });
    let empty = R {
        x: 0.0,
        y: 0.0,
        w: 0.0,
        h: 0.0,
    };
    let mute_btn = mute.unwrap_or(empty);
    let audio_out = pieces[P_SOUND].map_or(empty, |r| R {
        x: r.x + 4.0 * s,
        y: r.y + r.h - 28.0 * s,
        w: r.w - 8.0 * s,
        h: 24.0 * s,
    });
    let music = pieces[P_MUSIC];
    let (media_icon, prev_btn, play_btn, next_btn) = match music {
        Some(m) => {
            let d = (43.0 * s).min(m.w - 16.0 * s);
            let mid = m.x + m.w / 2.0;
            let y = m.y + m.h - 31.0 * s;
            (
                R {
                    x: m.x + 8.0 * s,
                    y: m.y + 8.0 * s,
                    w: d,
                    h: d,
                },
                R {
                    x: mid - 43.0 * s,
                    y,
                    w: 27.0 * s,
                    h: 27.0 * s,
                },
                R {
                    x: mid - 13.0 * s,
                    y,
                    w: 27.0 * s,
                    h: 27.0 * s,
                },
                R {
                    x: mid + 17.0 * s,
                    y,
                    w: 27.0 * s,
                    h: 27.0 * s,
                },
            )
        }
        None => {
            let z = R {
                x: 0.0,
                y: 0.0,
                w: 0.0,
                h: 0.0,
            };
            (z, z, z, z)
        }
    };
    CapsuleLayout {
        pieces,
        edit_pill,
        apps,
        settings,
        bright_track,
        sound_track,
        mute_btn,
        audio_out,
        media_icon,
        prev_btn,
        play_btn,
        next_btn,
        height,
        width: width as i32,
        mixer,
    }
}

fn capsule_tint(light: bool, material: u32, intensity: i32) -> (u32, u32) {
    // Material neutro sin captura (glassBlur == null en el original):
    // tono medio (1) de las tablas de PrepareGlassMaterial.
    let a: u8 = if light {
        (174 + intensity * 40 / 100 + 8).clamp(0, 255) as u8
    } else {
        (199 + intensity * 32 / 100 + 8).clamp(0, 255) as u8
    };
    let (top, bottom) = match (material, light) {
        (0, true) => (255, 241),
        (1, true) => (252, 236),
        (2, true) => (248, 238),
        (_, true) => (247, 234),
        (0, false) => (26, 14),
        (1, false) => (36, 24),
        (2, false) => (34, 28),
        _ => (32, 21),
    };
    (argb(a, top, top, top), argb(a, bottom, bottom, bottom))
}

fn draw_glass_rect(
    canvas: &Canvas,
    r: R,
    top: u32,
    bottom: u32,
    border: u32,
    s: f32,
    reflect_alpha: u8,
) {
    let path = match canvas.rounded_rect_path(r.rectf(), 16.0 * s) {
        Some(p) => p,
        None => return,
    };
    let saved = canvas.save();
    canvas.clip_path_intersect(&path);
    canvas.fill_rect_gradient_v(
        r.x.floor() as i32,
        r.y.floor() as i32,
        r.w.ceil() as i32,
        r.h.ceil() as i32,
        top,
        bottom,
    );
    if reflect_alpha > 0 {
        // Reflejo superior del juez (glassReflection, fundido 0/.29/1:
        // aquí aproximado por degradado lineal completo).
        canvas.fill_rect_gradient_v(
            r.x.floor() as i32,
            r.y.floor() as i32,
            r.w.ceil() as i32,
            r.h.ceil() as i32,
            argb(reflect_alpha, 255, 255, 255),
            argb(0, 255, 255, 255),
        );
    }
    canvas.restore(saved);
    canvas.stroke_rounded_rect(border, 1.0, r.rectf(), 16.0 * s);
}

fn draw_glass_icon_btn(
    canvas: &Canvas,
    r: R,
    glyph: &str,
    active: bool,
    hov: bool,
    light: bool,
    s: f32,
) {
    let back = if active {
        soft_color(light, (255, 30, 30, 34), (255, 238, 238, 242))
    } else if hov {
        argb(95, 245, 245, 248)
    } else {
        argb(44, 245, 245, 248)
    };
    canvas.fill_ellipse_f(back, r.x, r.y, r.w, r.h);
    let ink = if active {
        soft_color(light, (255, 255, 255, 255), (255, 20, 20, 22))
    } else {
        soft_color(light, (255, 24, 24, 28), (255, 242, 242, 246))
    };
    canvas.draw_text_named_styled(glyph, ICON, 13.5 * s, 0, r.rectf(), ink, true, true);
}

/// Tono de una pieza según la luminancia lineal del fondo
/// difuminado en su área (GlassTone del juez, umbrales 1.44/3.78).
fn glass_tone(st: &CentroState, r: R) -> i32 {
    let Some(frame) = &st.glass_small else {
        return 1;
    };
    let fx = frame.w as f32 / st.width.max(1) as f32;
    let fy = frame.h as f32 / st.height.max(1) as f32;
    let (ax, ay, aw, ah) = (r.x * fx, r.y * fy, r.w * fx, r.h * fy);
    if aw <= 0.0 || ah <= 0.0 {
        return 1;
    }
    let lin = |v: u32| -> f64 {
        let n = ((v >> 16) & 0xFF) as f64 / 255.0;
        if n <= 0.04045 {
            n / 12.92
        } else {
            ((n + 0.055) / 1.055).powf(2.4)
        }
        // (los canales G/B ponderan igual salvo el coeficiente;
        // aquí solo importa el orden de magnitud del tono)
    };
    let _ = lin;
    let mut lum = 0.0f64;
    for yi in 1..=3 {
        for xi in 1..=3 {
            let x = (ax + aw * xi as f32 / 4.0) as i32;
            let y = (ay + ah * yi as f32 / 4.0) as i32;
            if x < 0 || y < 0 || x >= frame.w || y >= frame.h {
                continue;
            }
            let c = frame.px[(y * frame.w + x) as usize];
            let chan = |v: u32, shift: u32, wgt: f64| -> f64 {
                let n = ((v >> shift) & 0xFF) as f64 / 255.0;
                let l = if n <= 0.04045 {
                    n / 12.92
                } else {
                    ((n + 0.055) / 1.055).powf(2.4)
                };
                l * wgt
            };
            lum += chan(c, 16, 0.2126) + chan(c, 8, 0.7152) + chan(c, 0, 0.0722);
        }
    }
    if lum < 9.0 * 0.16 {
        0
    } else if lum > 9.0 * 0.42 {
        2
    } else {
        1
    }
}

/// Degradado vivo del juez (`GlassVeil`): blanco translúcido
/// según tono e intensidad, sobre el fondo difuminado.
fn glass_veil(tone: i32, intensity: i32) -> (u32, u32) {
    let veil = if tone == 0 {
        7 + intensity * 31 / 100
    } else {
        17 + intensity * 56 / 100
    };
    (
        argb((veil + 4).clamp(0, 255) as u8, 255, 255, 255),
        argb((veil - 4).clamp(0, 255) as u8, 255, 255, 255),
    )
}

fn draw_capsules(canvas: &Canvas, st: &CentroState) {
    let s = st.s;
    let Some(l) = st.capsule_layout.as_ref() else {
        return;
    };
    let pal = palette(st.light);
    let ink = pal.fg;
    let bg = if st.light {
        argb(255, 236, 236, 236)
    } else {
        argb(255, 30, 30, 30)
    };
    canvas.fill_rect(bg, 0, 0, st.width, st.height);
    if let Some(img) = &st.glass_bg {
        canvas
            .graphics()
            .draw_image_full(img, (0, 0, st.width, st.height));
        canvas.fill_rect(
            if st.light { 0xccec_ecec } else { 0xe61e_1e1e },
            0,
            0,
            st.width,
            st.height,
        );
    }
    if st.editing_pieces {
        for (i, label) in PIECE_LABELS.iter().enumerate() {
            let r = edit_rect(st, i);
            let label = format!(
                "{}  {label}",
                if st.edit_mask & (1 << i) == 0 {
                    "□"
                } else {
                    "✓"
                }
            );
            draw_pill_button(
                canvas,
                r,
                &label,
                pal.card_bg,
                pal.card_border,
                ink,
                st.hover_part == EDIT_FIRST_PIECE + i as i32,
                &pal,
                s,
            );
        }
        if st.edit_save_failed {
            canvas.draw_text_named_point(
                "No se guardaron los cambios",
                REG,
                11.0 * s,
                12.0 * s,
                194.0 * s,
                ink,
            );
        }
    }
    for (i, piece) in l.pieces.iter().enumerate() {
        let Some(r) = *piece else { continue };
        let disabled = (i == P_SCREEN && !st.capsule_brightness)
            || (i == P_WIFI && st.wifi_state == -1)
            || (i == P_BLUETOOTH && st.bt_state == -1);
        let material = if disabled {
            2
        } else if i >= P_SCREEN {
            3
        } else if (i == P_WIFI && st.wifi_state == 1) || (i == P_BLUETOOTH && st.bt_state == 1) {
            1
        } else {
            0
        };
        let (top, bottom) = if st.light && st.glass_bg.is_some() {
            glass_veil(glass_tone(st, r), st.glass_intensity)
        } else {
            capsule_tint(st.light, material, st.glass_intensity)
        };
        let border = if st.light {
            argb(40, 44, 44, 44)
        } else {
            argb(53, 255, 255, 255)
        };
        draw_glass_rect(
            canvas,
            r,
            top,
            bottom,
            border,
            s,
            (7 + st.glass_intensity * 17 / 100).clamp(0, 255) as u8,
        );
        if st.hover_part == i as i32 {
            canvas.fill_rounded_rect(pal.hover, r.rectf(), 16.0 * s);
        }
        draw_piece(canvas, st, l, i, r, ink);
    }
    if l.mute_btn.w > 0.0 {
        draw_action_tile(
            canvas,
            st,
            l.mute_btn,
            if st.muted { "\u{E74F}" } else { "\u{E767}" },
            if st.muted {
                "Activar sonido"
            } else {
                "Silenciar"
            },
            20,
        );
    }
    if let Some(r) = l.settings {
        draw_action_tile(
            canvas,
            st,
            r,
            crate::settings_window::SHORTCUT_GLYPH,
            "Ajustes",
            OPEN_SETTINGS,
        );
    }
    if let Some(r) = l.apps {
        let (top, bottom) = capsule_tint(st.light, 0, st.glass_intensity);
        draw_glass_rect(canvas, r, top, bottom, pal.card_border, s, 0);
        if st.hover_part == 110 {
            canvas.fill_rounded_rect(pal.hover, r.rectf(), 16.0 * s);
        }
        canvas.draw_text_named_styled(
            "Aplicaciones  ›",
            BOLD,
            12.0 * s,
            0,
            r.rectf(),
            ink,
            true,
            true,
        );
    }
    if st.data_failed {
        if let Some(r) = failed_rect(st) {
            draw_pill_button(
                canvas,
                r,
                "Sin datos · Reintentar",
                if st.light {
                    argb(255, 250, 250, 252)
                } else {
                    argb(255, 48, 48, 56)
                },
                if st.light {
                    argb(40, 44, 44, 48)
                } else {
                    argb(53, 255, 255, 255)
                },
                ink,
                st.hover_part == 30,
                &pal,
                s,
            );
        }
    }
    // Píldora de pie: Editar controles / Listo.
    let (top, bottom) = if st.glass_bg.is_some() {
        glass_veil(glass_tone(st, l.edit_pill), st.glass_intensity)
    } else {
        capsule_tint(st.light, 0, st.glass_intensity)
    };
    draw_glass_rect(
        canvas,
        l.edit_pill,
        top,
        bottom,
        if st.light {
            argb(40, 44, 44, 48)
        } else {
            argb(53, 255, 255, 255)
        },
        s,
        (7 + st.glass_intensity * 17 / 100).clamp(0, 255) as u8,
    );
    canvas.draw_text_named_styled(
        if st.editing_pieces {
            "Listo"
        } else {
            "Editar controles"
        },
        BOLD,
        10.5 * s,
        0,
        l.edit_pill.rectf(),
        ink,
        true,
        true,
    );
}

fn draw_action_tile(canvas: &Canvas, st: &CentroState, r: R, glyph: &str, label: &str, part: i32) {
    let s = st.s;
    let pal = palette(st.light);
    let (top, bottom) = capsule_tint(st.light, 0, st.glass_intensity);
    draw_glass_rect(canvas, r, top, bottom, pal.card_border, s, 0);
    if st.hover_part == part {
        canvas.fill_rounded_rect(pal.hover, r.rectf(), 16.0 * s);
    }
    draw_tile_content(canvas, r, glyph, label, pal.fg, s);
}

fn draw_tile_content(canvas: &Canvas, r: R, glyph: &str, label: &str, ink: u32, s: f32) {
    let icon = R {
        y: r.y + 5.0 * s,
        h: 25.0 * s,
        ..r
    };
    let text = R {
        x: r.x + 4.0 * s,
        y: r.y + 31.0 * s,
        w: r.w - 8.0 * s,
        h: 20.0 * s,
    };
    canvas.draw_text_named_styled(glyph, ICON, 16.0 * s, 0, icon.rectf(), ink, true, true);
    canvas.draw_text_named_default(label, REG, 10.5 * s, text.rectf(), ink, true, true, true);
}

fn draw_piece(canvas: &Canvas, st: &CentroState, l: &CapsuleLayout, i: usize, r: R, ink: u32) {
    let s = st.s;
    match i {
        P_MUSIC => {
            draw_glass_icon_btn(
                canvas,
                l.media_icon,
                "\u{EC4F}",
                st.media_playing,
                false,
                st.light,
                s,
            );
            let status = if st.media_playing {
                "Reproduciendo"
            } else if media_available(st) {
                "En pausa"
            } else {
                "Sin sesión multimedia"
            };
            canvas.draw_text_named_default(
                status,
                REG,
                10.5 * s,
                R {
                    x: l.media_icon.x + l.media_icon.w + 6.0 * s,
                    y: l.media_icon.y,
                    w: r.w - l.media_icon.w - 22.0 * s,
                    h: l.media_icon.h,
                }
                .rectf(),
                ink,
                false,
                true,
                true,
            );
            canvas.draw_text_named_default(
                media_label(st),
                BOLD,
                12.0 * s,
                RectF {
                    x: r.x + 8.0 * s,
                    y: l.media_icon.y + l.media_icon.h + 4.0 * s,
                    width: r.w - 16.0 * s,
                    height: 17.0 * s,
                },
                ink,
                false,
                false,
                true,
            );
            if !media_available(st) {
                return;
            }
            draw_glass_icon_btn(
                canvas,
                l.prev_btn,
                "\u{E892}",
                false,
                st.hover_part == 104,
                st.light,
                s,
            );
            draw_glass_icon_btn(
                canvas,
                l.play_btn,
                if st.media_playing {
                    "\u{E769}"
                } else {
                    "\u{E768}"
                },
                st.media_playing,
                st.hover_part == 105,
                st.light,
                s,
            );
            draw_glass_icon_btn(
                canvas,
                l.next_btn,
                "\u{E893}",
                false,
                st.hover_part == 106,
                st.light,
                s,
            );
        }
        P_SCREEN | P_SOUND => {
            let (track, label, value, glyph) = if i == P_SCREEN {
                (l.bright_track, "Brillo", st.brightness, "\u{E706}")
            } else {
                (
                    l.sound_track,
                    "Volumen",
                    st.volume,
                    if st.muted { "\u{E74F}" } else { "\u{E767}" },
                )
            };
            let label = if track.is_some() {
                format!("{label} {}%", (value * 100.0).round() as i32)
            } else {
                "Sin brillo".into()
            };
            canvas.draw_text_named_styled(
                &label,
                BOLD,
                10.5 * s,
                0,
                R { h: 27.0 * s, ..r }.rectf(),
                ink,
                true,
                true,
            );
            if let Some(track) = track {
                draw_pill_slider(
                    canvas,
                    track,
                    if i == P_SOUND && st.muted { 0.0 } else { value },
                    glyph,
                    st.light,
                    s,
                );
            }
            if i == P_SOUND {
                draw_pill_button(
                    canvas,
                    l.audio_out,
                    "Salidas",
                    st_off(st),
                    0,
                    ink,
                    st.hover_part == 10,
                    &palette(st.light),
                    s,
                );
            }
        }
        P_DEVICES => draw_tile_content(
            canvas,
            r,
            "\u{E772}",
            if st.devices_count > 0 {
                "Periféricos"
            } else {
                "Dispositivos"
            },
            ink,
            s,
        ),
        P_PROJECT => draw_tile_content(canvas, r, "\u{E7F4}", "Proyectar", ink, s),
        P_THEME => draw_tile_content(
            canvas,
            r,
            if st.light { "\u{E706}" } else { "\u{E708}" },
            "Tema",
            ink,
            s,
        ),
        P_SNIP => draw_tile_content(canvas, r, "\u{E722}", "Captura", ink, s),
        P_FOCUS => draw_tile_content(canvas, r, "\u{E708}", "Concentración", ink, s),
        P_WIFI | P_BLUETOOTH => {
            let wifi = i == P_WIFI;
            let (glyph, state, name) = if wifi {
                ("\u{E701}", st.wifi_state, st.wifi_name.as_deref())
            } else {
                ("\u{E702}", st.bt_state, None)
            };
            let d = if wifi { 40.0 } else { 23.0 } * s;
            let disc = R {
                x: r.x + if wifi { 12.0 * s } else { (r.w - d) / 2.0 },
                y: r.y + 8.0 * s,
                w: d,
                h: d,
            };
            draw_glass_icon_btn(canvas, disc, glyph, state == 1, false, st.light, s);
            let text = R {
                x: r.x + 5.0 * s,
                y: disc.y + d + 1.0 * s,
                w: r.w - if wifi { 30.0 } else { 10.0 } * s,
                h: 13.0 * s,
            };
            canvas.draw_text_named_default(
                PIECE_LABELS[i],
                BOLD,
                11.0 * s,
                text.rectf(),
                ink,
                !wifi,
                true,
                true,
            );
            let detail = if state == 1 {
                name.unwrap_or("Activado")
            } else {
                radio_label(state)
            };
            canvas.draw_text_named_default(
                detail,
                REG,
                if wifi { 12.0 } else { 8.5 } * s,
                R {
                    y: text.y + text.h,
                    ..text
                }
                .rectf(),
                ink,
                !wifi,
                true,
                true,
            );
            let arrow = R {
                x: r.x + r.w - 24.0 * s,
                y: r.y + 4.0 * s,
                w: 24.0 * s,
                h: 25.0 * s,
            };
            canvas.draw_text_named_styled("›", BOLD, 16.0 * s, 0, arrow.rectf(), ink, true, true);
        }
        _ => {}
    }
}

fn st_off(st: &CentroState) -> u32 {
    soft_color(st.light, (255, 220, 220, 228), (255, 68, 68, 78))
}

fn raw_from_audio_service() -> Vec<macdock_media::volume::RawSession> {
    macdock_native::audio_service::query_sessions()
        .into_iter()
        .map(|s| macdock_media::volume::RawSession {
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

fn grouped_rows(
    cfg: &Config,
    raw: Vec<macdock_media::volume::RawSession>,
) -> Vec<macdock_media::volume::AudioRow> {
    macdock_media::volume::group_sessions(
        &raw,
        cfg.volumen_app_agrupar != 0,
        cfg.volumen_app_sistema,
        &cfg.volumen_app_ocultas,
    )
}

fn apply_mixer_row(row: &macdock_media::volume::AudioRow, volume: f32, muted: bool) {
    let pids = row.pids.clone();
    let _ = crate::ui_worker::submit(move || {
        for pid in pids {
            macdock_native::sys::set_audio_session_volume(pid, volume, muted);
        }
    });
}

fn ensure_mixer_visible(st: &mut CentroState) {
    let visible = mixer_visible(st);
    crate::mixer::ensure_visible_rows(
        st.mixer_selected,
        &mut st.mixer_scroll,
        st.mixer_rows.len(),
        visible,
    );
}

fn mixer_visible(st: &CentroState) -> usize {
    mixer_card_rect(st).map_or(crate::mixer::VISIBLE, |card| {
        crate::mixer::rows_at_height(card.h, st.s)
    })
}

fn mixer_card_rect(st: &CentroState) -> Option<R> {
    st.capsule_layout.as_ref().and_then(|l| l.mixer)
}

fn close_mixer_window(st: &mut CentroState, ui: &mut CentroUi) {
    st.mixer_open = false;
    st.mixer_status = crate::mixer::CardStatus::Ready;
    st.mixer_focus = false;
    st.mixer_rows.clear();
    st.mixer_selected = 0;
    st.mixer_scroll = 0;
    ui.mixer_rx = None;
    ui.mixer_lease = None;
    ui.mixer_drag = None;
    ui.mixer_down = false;
}

fn open_mixer_window(st: &mut CentroState, ui: &mut CentroUi) {
    st.mixer_open = true;
    st.mixer_status = crate::mixer::CardStatus::Loading;
    st.mixer_rows.clear();
    st.mixer_selected = 0;
    st.mixer_scroll = 0;
    st.mixer_focus = false;
    #[cfg(feature = "test-harness")]
    if crate::stability_fixture() {
        st.mixer_status = crate::mixer::CardStatus::Ready;
        return;
    }
    st.mixer_generation = macdock_native::audio_service::snapshot().0;
    ui.mixer_lease
        .get_or_insert_with(macdock_native::audio_service::AudioLease::new);
    ui.mixer_started = Instant::now();
    ui.mixer_rx = Some(crate::ui_worker::submit(raw_from_audio_service));
}

fn draw_centro(canvas: &Canvas, st: &CentroState) {
    canvas.clear(0, st.width, st.height);
    let bounds = R {
        x: 0.0,
        y: 0.0,
        w: st.width as f32,
        h: st.height as f32,
    };
    let saved = canvas.save();
    if let Some(path) = canvas.rounded_rect_path(bounds.rectf(), PANEL_RADIUS * st.s) {
        canvas.clip_path_intersect(&path);
    }
    draw_centro_contents(canvas, st);
    canvas.restore(saved);
}

#[cfg(feature = "test-harness")]
pub(crate) fn run_corner_probe(data_dir: &std::path::Path) -> i32 {
    use macdock_native::{gdiplus::BitmapImage, LayeredSurface};
    use std::fmt::Write;

    fn matrix(data_dir: &std::path::Path) -> Option<bool> {
        let cfg = Config {
            musica_centro: true,
            ..Config::default()
        };
        let mut report = String::from("estilo;tema;modo;escala;fuera_antes;fuera_despues\n");
        let mut passed = true;
        for (dpi, s) in [(100, 1.0), (125, 1.25), (150, 1.5), (200, 2.0)] {
            for (style, capsules) in [("clasico", false), ("capsulas", true)] {
                for (theme, light) in [("claro", true), ("oscuro", false)] {
                    let mut st = skeleton_state(&cfg, s, light, capsules, 0);
                    st.capsule_brightness = true;
                    st.wifi_state = 1;
                    st.wifi_name = Some("Red de prueba del Centro".into());
                    st.media_title = "Sesión multimedia de prueba".into();
                    st.media_app = "Arnés".into();
                    if capsules {
                        let layout = layout_capsules(&cfg, s, (1920, 1200), true, false, false, 0);
                        st.width = layout.width;
                        st.height = layout.height;
                        st.capsule_layout = Some(layout);
                    } else {
                        st.width = (332.0 * s) as i32;
                        st.height = (441.0 * s) as i32;
                        st.classic = Some(layout_classic(st.width, s, false, true, true));
                    }
                    let surface = LayeredSurface::create(0, st.width, st.height)?;
                    for (mode, pixel) in [
                        ("static", None),
                        ("frosted", Some(0xff8f8f8f)),
                        ("live", Some(0xff9b9b9b)),
                    ] {
                        st.glass_bg = match pixel {
                            Some(pixel) => Some(BitmapImage::from_argb_pixels(4, 4, &[pixel; 16])?),
                            None => None,
                        };
                        let render = |clipped: bool, tag: &str| {
                            {
                                let canvas = Canvas::from_hdc(surface.dc())?;
                                if clipped {
                                    draw_centro(&canvas, &st);
                                } else {
                                    draw_centro_contents(&canvas, &st);
                                }
                            }
                            let (w, h, px) =
                                macdock_native::capture::bitmap_to_argb(surface.dib_handle())?;
                            if [100, 150].contains(&dpi) {
                                let name = format!("{style}-{theme}-{mode}-{dpi}-{tag}.png");
                                BitmapImage::from_argb_pixels(w, h, &px)?
                                    .save_png(&data_dir.join(name))
                                    .then_some(())?;
                            }
                            let radius = PANEL_RADIUS * s;
                            let mut outside = 0;
                            for y in 0..h {
                                for x in 0..w {
                                    let dx = (radius - x.min(w - 1 - x) as f32 - 0.5).max(0.0);
                                    let dy = (radius - y.min(h - 1 - y) as f32 - 0.5).max(0.0);
                                    if dx * dx + dy * dy > (radius + 1.5).powi(2)
                                        && px[(y * w + x) as usize] != 0
                                    {
                                        outside += 1;
                                    }
                                }
                            }
                            Some(outside)
                        };
                        let before = render(false, "sin-mascara")?;
                        let after = render(true, "con-mascara")?;
                        passed &= before > 0 && after == 0;
                        writeln!(report, "{style};{theme};{mode};{dpi};{before};{after}").ok()?;
                    }
                }
            }
        }
        std::fs::write(data_dir.join("centro-esquinas.csv"), report).ok()?;
        Some(passed)
    }

    i32::from(matrix(data_dir) != Some(true))
}

fn draw_centro_contents(canvas: &Canvas, st: &CentroState) {
    if let Some(drawer) = &st.drawer {
        drawer.draw(
            canvas,
            (st.width, st.height),
            st.s,
            st.light,
            st.drawer_mixer,
        );
        return;
    }
    canvas.graphics().set_text_rendering_hint(5);
    if st.capsules {
        draw_capsules(canvas, st);
        if st.mixer_open {
            if let Some(r) = st.capsule_layout.as_ref().and_then(|l| l.mixer) {
                crate::mixer::draw_card(
                    canvas,
                    r.rectf(),
                    st.s,
                    st.light,
                    &st.mixer_rows,
                    st.mixer_selected,
                    st.mixer_scroll,
                    st.mixer_focus,
                    st.mixer_status,
                    &st.mixer_icons,
                );
            }
        }
    } else {
        draw_classic(canvas, st);
    }
    if let Some(part) = st.focus_part {
        if let Some((_, r)) = focus_controls(st).into_iter().find(|(id, _)| *id == part) {
            canvas.stroke_rounded_rect(palette(st.light).fg, 2.0 * st.s, r.rectf(), 6.0 * st.s);
        }
    }
    if st.hover_part == OPEN_SETTINGS || st.focus_part == Some(OPEN_SETTINGS) {
        let button = st
            .classic
            .as_ref()
            .map(|l| l.settings)
            .or_else(|| st.capsule_layout.as_ref().and_then(|l| l.settings));
        if let Some(r) = button {
            crate::settings_window::draw_shortcut_hint(canvas, r.rectf(), st.width, st.s, st.light);
        }
    }
    if let Some(part) = st.pressed_part.filter(|part| *part == st.hover_part) {
        if let Some((_, r)) = focus_controls(st).into_iter().find(|(id, _)| *id == part) {
            canvas.stroke_rounded_rect(palette(st.light).sub, st.s.max(1.0), r.rectf(), 8.0 * st.s);
        }
    }
}

fn focus_controls(st: &CentroState) -> Vec<(i32, R)> {
    let mut controls = Vec::new();
    if let Some(l) = &st.capsule_layout {
        if st.editing_pieces {
            controls.extend(
                (0..PIECE_LABELS.len()).map(|i| (EDIT_FIRST_PIECE + i as i32, edit_rect(st, i))),
            );
            controls.push((EDIT_DONE, l.edit_pill));
            return controls;
        }
        controls.extend(l.pieces.iter().enumerate().filter_map(|(i, r)| {
            (!matches!(i, P_MUSIC | P_SCREEN | P_SOUND)).then_some((i as i32, (*r)?))
        }));
        for (piece, part) in [(P_WIFI, 111), (P_BLUETOOTH, 112)] {
            if let Some(r) = l.pieces[piece] {
                controls.push((
                    part,
                    R {
                        x: r.x + r.w - 24.0 * st.s,
                        w: 24.0 * st.s,
                        ..r
                    },
                ));
            }
        }
        controls.extend([(20, l.mute_btn), (10, l.audio_out), (100, l.edit_pill)]);
        controls.extend(l.apps.map(|r| (110, r)));
        controls.extend(l.settings.map(|r| (OPEN_SETTINGS, r)));
        if media_available(st) {
            controls.extend([(104, l.prev_btn), (105, l.play_btn), (106, l.next_btn)]);
        }
    } else if let Some(l) = &st.classic {
        controls.extend([
            (1, l.wifi_row),
            (13, l.wifi_chev),
            (2, l.bt_row),
            (14, l.bt_chev),
            (3, l.share_row),
            (7, l.dark),
            (9, l.disp),
            (20, l.mute_btn),
            (10, l.audio_out),
            (11, l.foot_power),
            (12, l.foot_snip),
            (OPEN_SETTINGS, l.settings),
        ]);
        controls.extend(l.dnd.map(|r| (8, r)));
        if st.drawer_mixer {
            controls.push((110, l.apps));
        }
        if media_available(st) {
            controls.extend([(4, l.prev_btn), (5, l.play_btn), (6, l.next_btn)]);
        }
    }
    let (bright, sound) = slider_tracks(st);
    controls.extend(bright.map(|r| (101, r)));
    controls.extend(sound.map(|r| (102, r)));
    if st.data_failed {
        controls.extend(failed_rect(st).map(|r| (30, r)));
    }
    controls.retain(|(_, r)| r.w > 0.0 && r.h > 0.0);
    controls.sort_by(|a, b| a.1.y.total_cmp(&b.1.y).then(a.1.x.total_cmp(&b.1.x)));
    controls
}

fn move_focus(st: &mut CentroState, backwards: bool) -> bool {
    let controls = focus_controls(st);
    let mixer = st.mixer_open && !st.editing_pieces;
    let count = controls.len() + usize::from(mixer);
    if count == 0 {
        return false;
    }
    let current = if st.mixer_focus && mixer {
        Some(controls.len())
    } else {
        controls
            .iter()
            .position(|(id, _)| Some(*id) == st.focus_part)
    };
    let next = match (current, backwards) {
        (Some(i), true) => (i + count - 1) % count,
        (Some(i), false) => (i + 1) % count,
        (None, true) => count - 1,
        (None, false) => 0,
    };
    st.focus_part = controls.get(next).map(|(id, _)| *id);
    st.mixer_focus = next == controls.len();
    true
}

/// Rectángulo del aviso «Sin datos» (clásico: sobre la tarjeta de
/// medios; cápsulas: sobre la pieza de música).
fn failed_rect(st: &CentroState) -> Option<R> {
    let s = st.s;
    let host = if st.capsules {
        st.capsule_layout.as_ref().and_then(|l| l.pieces[P_MUSIC])
    } else {
        st.classic.as_ref().map(|l| l.media)
    }?;
    Some(R {
        x: host.x + 8.0 * s,
        y: host.y + host.h / 2.0 - 13.0 * s,
        w: (host.w - 16.0 * s).max(0.0),
        h: 26.0 * s,
    })
}

fn classic_hit(st: &CentroState, px: f32, py: f32) -> i32 {
    let Some(l) = &st.classic else { return -1 };
    if l.settings.contains(px, py) {
        return OPEN_SETTINGS;
    }
    if st.data_failed {
        if let Some(r) = failed_rect(st) {
            if r.contains(px, py) {
                return 30;
            }
        }
    }
    if l.wifi_chev.contains(px, py) {
        return 13;
    }
    if l.bt_chev.contains(px, py) {
        return 14;
    }
    if l.wifi_row.contains(px, py) {
        return 1;
    }
    if l.bt_row.contains(px, py) {
        return 2;
    }
    if l.share_row.contains(px, py) {
        return 3;
    }
    if l.prev_btn.contains(px, py) {
        return 4;
    }
    if l.play_btn.contains(px, py) {
        return 5;
    }
    if l.next_btn.contains(px, py) {
        return 6;
    }
    if l.media.contains(px, py) {
        return CLASSIC_MEDIA_TEXT;
    }
    if l.dark.contains(px, py) {
        return 7;
    }
    if let Some(dnd) = l.dnd {
        if dnd.contains(px, py) {
            return 8;
        }
    }
    if l.disp.contains(px, py) {
        return 9;
    }
    if l.audio_out.contains(px, py) {
        return 10;
    }
    if l.mute_btn.contains(px, py) {
        return 20;
    }
    if l.foot_power.contains(px, py) {
        return 11;
    }
    if l.foot_snip.contains(px, py) {
        return 12;
    }
    if st.drawer_mixer && l.apps.contains(px, py) {
        return 110;
    }
    -1
}

fn edit_rect(st: &CentroState, i: usize) -> R {
    let s = st.s;
    let col = (st.width as f32 - 28.0 * s) / 2.0;
    R {
        x: 10.0 * s + (i % 2) as f32 * (col + 8.0 * s),
        y: (10.0 + (i / 2) as f32 * 36.0) * s,
        w: col,
        h: 30.0 * s,
    }
}

fn capsule_hit(st: &CentroState, px: f32, py: f32) -> i32 {
    let Some(l) = &st.capsule_layout else {
        return -1;
    };
    if l.edit_pill.contains(px, py) {
        return EDIT_DONE;
    }
    if st.editing_pieces {
        return (0..PIECE_LABELS.len())
            .find(|&i| edit_rect(st, i).contains(px, py))
            .map_or(-1, |i| EDIT_FIRST_PIECE + i as i32);
    }
    if l.apps.is_some_and(|r| r.contains(px, py)) {
        return 110;
    }
    if l.settings.is_some_and(|r| r.contains(px, py)) {
        return OPEN_SETTINGS;
    }
    if l.mute_btn.contains(px, py) {
        return 20;
    }
    if l.audio_out.contains(px, py) {
        return 10;
    }
    // Transporte dentro de la pieza de música (antes que la pieza).
    if media_available(st) && l.prev_btn.contains(px, py) {
        return 104;
    }
    if media_available(st) && l.play_btn.contains(px, py) {
        return 105;
    }
    if media_available(st) && l.next_btn.contains(px, py) {
        return 106;
    }
    if st.data_failed {
        if let Some(r) = failed_rect(st) {
            if r.contains(px, py) {
                return 30;
            }
        }
    }
    for (i, piece) in l.pieces.iter().enumerate() {
        if let Some(r) = piece {
            if r.contains(px, py) {
                if matches!(i, P_WIFI | P_BLUETOOTH) && px >= r.x + r.w - 24.0 * st.s {
                    return if i == P_WIFI { 111 } else { 112 };
                }
                return i as i32;
            }
        }
    }
    -1
}

fn slider_value_at(track: R, y: f32) -> f32 {
    ((track.y + track.h - y) / track.h.max(1.0)).clamp(0.0, 1.0)
}

/// Ventana del Centro en el runtime (Ola D). Devuelve true si el tema
/// cambió durante la sesión (el Dock debe resincronizar su `light`).
#[allow(clippy::too_many_arguments)] // espejo del ctor de ControlCenter
pub fn run_centro_window(
    cfg: &mut Config,
    scale: f32,
    light: bool,
    anchor: (i32, i32),
    from_top: bool,
    screen: (i32, i32, i32, i32),
    peripherals: &[macdock_battery::PeripheralEntry],
    dock_closed: &dyn Fn() -> bool,
    data_dir: &str,
    other_open: &dyn Fn() -> bool,
    request_settings: &dyn Fn(),
    take_reopen: &dyn Fn() -> bool,
) -> bool {
    use macdock_native::window::{begin_paint, end_paint};
    let opened_at = Instant::now();
    let s = scale;
    let capsules = cfg.centro_estilo == 1;
    let media_enabled = cfg.musica_centro;
    // Esqueleto inmediato (Ola S): los datos reales llegan del
    // trabajador único; la ventana se muestra sin esperar a WMI/DDC/BT.
    let mut state = skeleton_state(cfg, scale, light, capsules, peripherals.len());
    state.peripherals = peripherals.to_vec();
    state.mixer_open = capsules && cfg.volumen_app_centro;
    #[cfg(feature = "test-harness")]
    if std::env::var_os("MACDOCK_TEST_CENTRO_MIXER").is_some() {
        state.mixer_open = true;
    }
    #[cfg(feature = "test-harness")]
    let measure_classic_mixer = !capsules
        && std::env::var("MACDOCK_TEST_REPOSO").as_deref() == Ok("centro")
        && std::env::var_os("MACDOCK_TEST_CENTRO_MIXER").is_some();
    #[cfg(feature = "test-harness")]
    if measure_classic_mixer {
        state.open_volume = true;
    }
    let (sw, sh) = (screen.2, screen.3);
    let (mut width, mut height) = if capsules {
        let l = layout_capsules(
            cfg,
            s,
            (sw, sh),
            state.capsule_brightness,
            false,
            state.mixer_open,
            state.mixer_rows.len(),
        );
        let (w2, h2) = (l.width, l.height);
        state.capsule_layout = Some(l);
        (w2, h2)
    } else {
        let w2 = sw.min((332.0 * s) as i32);
        let h2 = sh.min(((if media_enabled { 441.0 } else { 374.0 }) * s) as i32);
        state.classic = Some(layout_classic(
            w2,
            s,
            state.dnd_avail,
            state.is_desktop,
            media_enabled,
        ));
        (w2, h2)
    };
    state.width = width;
    state.height = height;
    let (sx, sy, _, _) = screen;
    let x = if from_top {
        (sx + sw - width - (10.0 * s) as i32).min((anchor.0 - width).max(sx + (10.0 * s) as i32))
    } else {
        (sx + sw - width - (10.0 * s) as i32)
            .min((anchor.0 - width / 2).max(sx + (10.0 * s) as i32))
    };
    let mut y = if from_top {
        anchor.1
    } else {
        (anchor.1 - height - (8.0 * s) as i32).max(sy + (10.0 * s) as i32)
    };
    let x = x.clamp(sx, (sx + sw - width).max(sx));
    y = y.clamp(sy, (sy + sh - height).max(sy));
    let shared = Rc::new(RefCell::new(state));
    let ui = Rc::new(RefCell::new(CentroUi {
        #[cfg(not(feature = "test-harness"))]
        click: None,
        #[cfg(feature = "test-harness")]
        click: measure_classic_mixer.then_some(-1),
        drag_slider: 0,
        closed: false,
        snip_at: None,
        media_at: media_enabled.then(|| Instant::now() + std::time::Duration::from_secs(2)),
        retry_data: false,
        mixer_rx: None,
        mixer_started: Instant::now(),
        mixer_lease: None,
        mixer_drag: None,
        mixer_down: false,
    }));
    let shared_h = shared.clone();
    let ui_h = ui.clone();
    let paints = cfg.diagnostico.then(|| Rc::new(Cell::new(0u32)));
    let invalidations = cfg.diagnostico.then(|| Rc::new(Cell::new(0u32)));
    let paints_h = paints.clone();
    let invalidations_h = invalidations.clone();
    let invalidate = move |hwnd| {
        if let Some(count) = &invalidations_h {
            count.set(count.get().saturating_add(1));
        }
        macdock_native::window::invalidate(hwnd);
    };
    let invalidate_h = invalidate.clone();
    let paint_size = Rc::new(Cell::new((width.max(1), height.max(1))));
    let paint_size_h = paint_size.clone();
    let buffer = Rc::new(RefCell::new(macdock_native::LayeredSurface::create(
        0,
        width.max(1),
        height.max(1),
    )));
    let buffer_h = buffer.clone();
    let Some(mut window) = LayeredWindow::create_opaque(
        "MacDockCentro",
        "Centro de Control de EDRIONYX",
        x,
        y,
        width.max(1),
        height.max(1),
        Box::new(move |hwnd, msg, w, l| {
            drop(shared_h.try_borrow_mut().ok()?);
            drop(ui_h.try_borrow_mut().ok()?);
            if msg == macdock_native::window::WM_PAINT {
                #[cfg(feature = "test-harness")]
                let paint_started = Instant::now();
                if let Some(count) = &paints_h {
                    count.set(count.get().saturating_add(1));
                }
                let (dc, ps) = begin_paint(hwnd);
                if dc != 0 {
                    let (cw, ch) = paint_size_h.get();
                    let b = buffer_h.borrow();
                    let paint_dc = b.as_ref().map_or(dc, |surface| surface.dc());
                    if let Some(canvas) = Canvas::from_hdc(paint_dc) {
                        let st = shared_h.borrow();
                        draw_centro(&canvas, &st);
                        drop(canvas);
                        if b.is_some() {
                            macdock_native::capture::blit(dc, paint_dc, cw, ch);
                        }
                    }
                    end_paint(hwnd, &ps);
                }
                #[cfg(feature = "test-harness")]
                crate::glass_panel_probe::painted(paint_started);
                return Some(0);
            }
            if msg == 0x0014 {
                return Some(0);
            }
            let px = (l & 0xFFFF) as i16 as i32 as f32;
            let py = ((l >> 16) & 0xFFFF) as i16 as i32 as f32;
            match msg {
                macdock_native::window::WM_CLOSE => {
                    ui_h.borrow_mut().closed = true;
                    Some(0)
                }
                0x0100 | 0x0200 | 0x0201 | 0x0202 | 0x020A
                    if shared_h.borrow().drawer.is_some() =>
                {
                    let mut st = shared_h.borrow_mut();
                    let s = st.s;
                    let width = st.width as f32 / s;
                    let height = st.height as f32 / s;
                    let mixer = st.drawer_mixer;
                    let mut drawer = st.drawer.take().unwrap();
                    let hit = match msg {
                        0x0100 => drawer.key(w, win32::key_down(0x10), height, mixer),
                        0x0202 => drawer.hit(px / s, py / s, width, height, mixer),
                        0x020A => {
                            drawer.scroll(if (w >> 16) as i16 > 0 { -1 } else { 1 }, height);
                            None
                        }
                        _ => {
                            st.drawer = Some(drawer);
                            return Some(0);
                        }
                    };
                    match hit {
                        Some(DrawerHit::Back) => {}
                        Some(DrawerHit::Apps) => {
                            ui_h.borrow_mut().click = Some(110);
                        }
                        _ => {
                            if let Some(hit) = hit {
                                drawer.activate(hit, &st.peripherals);
                            }
                            st.drawer = Some(drawer);
                        }
                    }
                    drop(st);
                    invalidate_h(hwnd);
                    Some(0)
                }
                0x0100 => {
                    let focused = shared_h.borrow().focus_part;
                    if w == 9 {
                        move_focus(&mut shared_h.borrow_mut(), win32::key_down(0x10));
                        invalidate_h(hwnd);
                    } else if let Some(part) = focused
                        .filter(|_| matches!(w, 13 | 32))
                        .filter(|part| !matches!(part, 101 | 102))
                    {
                        ui_h.borrow_mut().click = Some(part);
                    } else if matches!(w, 0x23..=0x28)
                        && focused.is_some_and(|part| matches!(part, 101 | 102))
                    {
                        let mut st = shared_h.borrow_mut();
                        let which = st.focus_part.unwrap() - 100;
                        let current = if which == 1 { st.brightness } else { st.volume };
                        let value = match w {
                            0x23 => 1.0,
                            0x24 => 0.0,
                            0x26 | 0x27 => current + 0.05,
                            _ => current - 0.05,
                        };
                        if slider_track(&st, which).is_some() {
                            update_slider(&mut st, which, value, queue_slider);
                        }
                        drop(st);
                        invalidate_h(hwnd);
                    } else if w == 0x1B && shared_h.borrow().editing_pieces {
                        let mut st = shared_h.borrow_mut();
                        st.editing_pieces = false;
                        st.focus_part = Some(EDIT_DONE);
                        drop(st);
                        invalidate_h(hwnd);
                    } else if w == 0x1B && shared_h.borrow().mixer_focus {
                        let mut st = shared_h.borrow_mut();
                        let mut u = ui_h.borrow_mut();
                        close_mixer_window(&mut st, &mut u);
                    } else if w == 0x1B {
                        ui_h.borrow_mut().closed = true;
                    } else if shared_h.borrow().mixer_open
                        && (shared_h.borrow().mixer_focus || shared_h.borrow().focus_part.is_none())
                    {
                        let mut st = shared_h.borrow_mut();
                        if w == 0x0D && st.mixer_status == crate::mixer::CardStatus::Unavailable {
                            open_mixer_window(&mut st, &mut ui_h.borrow_mut());
                        } else if !st.mixer_rows.is_empty() {
                            st.mixer_focus = true;
                            let last = st.mixer_rows.len() - 1;
                            let mut changed = None;
                            match w {
                                0x26 => st.mixer_selected = st.mixer_selected.saturating_sub(1),
                                0x28 => st.mixer_selected = (st.mixer_selected + 1).min(last),
                                0x24 => st.mixer_selected = 0,
                                0x23 => st.mixer_selected = last,
                                0x21 => {
                                    st.mixer_selected =
                                        st.mixer_selected.saturating_sub(mixer_visible(&st))
                                }
                                0x22 => {
                                    st.mixer_selected =
                                        (st.mixer_selected + mixer_visible(&st)).min(last)
                                }
                                0x4D => {
                                    let idx = st.mixer_selected;
                                    if let Some(row) = st.mixer_rows.get_mut(idx) {
                                        row.muted = !row.muted;
                                        changed = Some((row.clone(), row.volume, row.muted));
                                    }
                                }
                                0x25 => {
                                    let idx = st.mixer_selected;
                                    if let Some(row) = st.mixer_rows.get_mut(idx) {
                                        let v = (row.volume - 0.05).clamp(0.0, 1.0);
                                        row.volume = v;
                                        row.muted = false;
                                        changed = Some((row.clone(), v, false));
                                    }
                                }
                                0x27 => {
                                    let idx = st.mixer_selected;
                                    if let Some(row) = st.mixer_rows.get_mut(idx) {
                                        let v = (row.volume + 0.05).clamp(0.0, 1.0);
                                        row.volume = v;
                                        row.muted = false;
                                        changed = Some((row.clone(), v, false));
                                    }
                                }
                                _ => {}
                            }
                            ensure_mixer_visible(&mut st);
                            if let Some((row, v, m)) = changed {
                                apply_mixer_row(&row, v, m);
                            }
                        }
                        drop(st);
                        invalidate_h(hwnd);
                    }
                    Some(0)
                }
                0x020A if mixer_card_rect(&shared_h.borrow()).is_some() => {
                    let delta = ((w >> 16) as i16) as i32;
                    let mut st = shared_h.borrow_mut();
                    st.mixer_focus = true;
                    if delta > 0 {
                        st.mixer_selected = st.mixer_selected.saturating_sub(1);
                    } else if delta < 0 && st.mixer_selected + 1 < st.mixer_rows.len() {
                        st.mixer_selected += 1;
                    }
                    ensure_mixer_visible(&mut st);
                    drop(st);
                    invalidate_h(hwnd);
                    Some(0)
                }
                0x0200 => {
                    macdock_native::window::track_mouse_leave(hwnd);
                    let mut st = shared_h.borrow_mut();
                    let mix_drag = ui_h.borrow().mixer_drag;
                    if let Some(idx) = mix_drag {
                        if let Some(card) = mixer_card_rect(&st) {
                            if idx >= st.mixer_scroll
                                && idx < st.mixer_scroll + mixer_visible(&st)
                                && idx < st.mixer_rows.len()
                            {
                                let slot = idx - st.mixer_scroll;
                                let v = crate::mixer::slider_value(card.rectf(), slot, px, st.s);
                                st.mixer_selected = idx;
                                {
                                    let row = &mut st.mixer_rows[idx];
                                    row.volume = v;
                                    row.muted = false;
                                }
                                let row = st.mixer_rows[idx].clone();
                                apply_mixer_row(&row, v, false);
                                drop(st);
                                invalidate_h(hwnd);
                                return Some(0);
                            }
                        }
                    }
                    let part = if st.capsules {
                        capsule_hit(&st, px, py)
                    } else {
                        classic_hit(&st, px, py)
                    };
                    let hover_changed = st.hover_part != part;
                    st.hover_part = part;
                    // Arrastre de sliders (brillo/sonido).
                    let drag = ui_h.borrow().drag_slider;
                    let changed = (drag != 0)
                        && slider_track(&st, drag).is_some_and(|track| {
                            update_slider(&mut st, drag, slider_value_at(track, py), queue_slider)
                        });
                    drop(st);
                    if hover_changed || changed {
                        invalidate_h(hwnd);
                    }
                    Some(0)
                }
                0x02A3 => {
                    shared_h.borrow_mut().hover_part = -1;
                    invalidate_h(hwnd);
                    Some(0)
                }
                0x0201 => {
                    shared_h.borrow_mut().focus_part = None;
                    if shared_h.borrow().mixer_open {
                        let mut st = shared_h.borrow_mut();
                        if let Some(card) = mixer_card_rect(&st) {
                            let card_r = card.rectf();
                            if crate::mixer::inside(card_r, px, py) {
                                ui_h.borrow_mut().mixer_down = true;
                                if st.mixer_status == crate::mixer::CardStatus::Unavailable
                                    && crate::mixer::inside(
                                        crate::mixer::retry_rect(card_r, st.s),
                                        px,
                                        py,
                                    )
                                {
                                    open_mixer_window(&mut st, &mut ui_h.borrow_mut());
                                    drop(st);
                                    invalidate_h(hwnd);
                                    return Some(0);
                                }
                                let hit = crate::mixer::hit(
                                    card_r,
                                    px,
                                    py,
                                    st.s,
                                    st.mixer_rows.len(),
                                    st.mixer_scroll,
                                );
                                let mut changed = None;
                                let mut close = false;
                                match hit {
                                    Some(crate::mixer::Hit::Close) => close = true,
                                    Some(crate::mixer::Hit::Mute(idx)) => {
                                        st.mixer_focus = true;
                                        st.mixer_selected = idx;
                                        let row = &mut st.mixer_rows[idx];
                                        row.muted = !row.muted;
                                        changed = Some((row.clone(), row.volume, row.muted));
                                    }
                                    Some(crate::mixer::Hit::Volume(idx, v)) => {
                                        st.mixer_focus = true;
                                        st.mixer_selected = idx;
                                        ui_h.borrow_mut().mixer_drag = Some(idx);
                                        let row = &mut st.mixer_rows[idx];
                                        row.volume = v;
                                        row.muted = false;
                                        changed = Some((row.clone(), v, false));
                                    }
                                    Some(crate::mixer::Hit::Row(idx)) => {
                                        st.mixer_focus = true;
                                        st.mixer_selected = idx;
                                    }
                                    None => {}
                                }
                                if close {
                                    let mut u = ui_h.borrow_mut();
                                    close_mixer_window(&mut st, &mut u);
                                } else {
                                    ensure_mixer_visible(&mut st);
                                }
                                drop(st);
                                if let Some((row, v, m)) = changed {
                                    apply_mixer_row(&row, v, m);
                                }
                                invalidate_h(hwnd);
                                return Some(0);
                            }
                        }
                    }
                    let mut st = shared_h.borrow_mut();
                    st.mixer_focus = false;
                    let (track_b, track_s) = slider_tracks(&st);
                    for (part, track) in [(1, track_b), (2, track_s)] {
                        if let Some(track) = track.filter(|r| r.contains(px, py)) {
                            ui_h.borrow_mut().drag_slider = part;
                            update_slider(&mut st, part, slider_value_at(track, py), queue_slider);
                            drop(st);
                            win32::set_capture(hwnd);
                            invalidate_h(hwnd);
                            return Some(0);
                        }
                    }
                    let part = if st.capsules {
                        capsule_hit(&st, px, py)
                    } else {
                        classic_hit(&st, px, py)
                    };
                    st.pressed_part = (part >= 0).then_some(part);
                    drop(st);
                    invalidate_h(hwnd);
                    Some(0)
                }
                0x0215 => {
                    ui_h.borrow_mut().drag_slider = 0;
                    shared_h.borrow_mut().pressed_part = None;
                    invalidate_h(hwnd);
                    Some(0)
                }
                0x0202 => {
                    if shared_h.borrow_mut().pressed_part.take().is_some() {
                        invalidate_h(hwnd);
                    }
                    if ui_h.borrow().mixer_down {
                        let mut u = ui_h.borrow_mut();
                        u.mixer_down = false;
                        u.mixer_drag = None;
                        return Some(0);
                    }
                    let mut u = ui_h.borrow_mut();
                    if u.drag_slider != 0 {
                        let drag = std::mem::take(&mut u.drag_slider);
                        drop(u);
                        let mut st = shared_h.borrow_mut();
                        if let Some(track) = slider_track(&st, drag) {
                            update_slider(&mut st, drag, slider_value_at(track, py), queue_slider);
                        }
                        drop(st);
                        win32::release_capture_for(hwnd);
                        invalidate_h(hwnd);
                        return Some(0);
                    }
                    let st = shared_h.borrow();
                    let part = if st.capsules {
                        capsule_hit(&st, px, py)
                    } else {
                        classic_hit(&st, px, py)
                    };
                    if part >= 0 {
                        u.click = Some(part);
                    }
                    Some(0)
                }
                _ => None,
            }
        }),
    ) else {
        if cfg.diagnostico {
            crate::log_error(data_dir, "centro: fallo al crear la ventana");
        }
        return false;
    };
    use crate::glass_engine::GlassMode;
    let profile = crate::glass_engine::center_profile(cfg);
    let mode = profile.mode;
    let optics = profile.optics;
    let hwnd = window.hwnd();
    let panel_diameter = (2.0 * PANEL_RADIUS * s).round_ties_even() as i32;
    macdock_native::window::round_window(hwnd, width, height, panel_diameter);
    let mut animate = false;
    if crate::panel_motion::allowed(cfg) {
        let style = win32::get_window_long_ptr(hwnd, -20);
        win32::set_window_long_ptr(hwnd, -20, style | 0x0008_0000);
        animate = win32::set_layered_window_attributes(hwnd, 0, 0, 2);
        if !animate {
            win32::set_window_long_ptr(hwnd, -20, style);
        }
    }
    let glass_wda = (capsules || optics.mode.is_some())
        && mode != GlassMode::Static
        && win32::set_window_display_affinity(window.hwnd(), 0x11);
    let mut glass_rect = macdock_native::Rect {
        left: x,
        top: y,
        right: x + width,
        bottom: y + height,
    };
    let mut capture = crate::glass_engine::CaptureStream::default();
    window.show_no_activate();
    invalidate(hwnd);
    macdock_native::window::paint_now(hwnd);
    let shift = if from_top { -8.0 * s } else { 8.0 * s };
    let mut motion = crate::panel_motion::PanelMotion::opening(animate, shift);
    let mut shown = crate::panel_motion::Frame {
        alpha: if animate { 0 } else { 255 },
        dy: 0,
    };
    let last_y = Cell::new(y);
    let present = |frame: crate::panel_motion::Frame, y: i32, h: i32| {
        let top = (y + frame.dy).clamp(sy, (sy + sh - h).max(sy));
        if last_y.replace(top) != top {
            win32::set_window_pos(hwnd, 0, x, top, 0, 0, 0x0001 | 0x0004 | 0x0010);
        }
        win32::set_layered_window_attributes(hwnd, 0, frame.alpha, 2);
    };
    let mut glass_rx = glass_wda.then(|| capture.request(window.hwnd(), glass_rect, profile));
    let _ = win32::set_foreground_window(window.hwnd());
    #[cfg(feature = "test-harness")]
    if std::env::var_os("MACDOCK_TEST_GLASS_PANELS").is_some() {
        window.activate();
    }
    invalidate(window.hwnd());
    if cfg.diagnostico {
        crate::log_error(
            data_dir,
            &format!(
                "centro paso mostrar {} ms: rect=({x},{y},{width},{height}) visible={}",
                opened_at.elapsed().as_millis(),
                win32::is_window_visible(window.hwnd()),
            ),
        );
    }
    // Datos al trabajador único (Ola S); el bucle sondea sin bloquear.
    let mut gen_data = 0u64;
    let mut gen_media = 0u64;
    gen_data += 1;
    let gd = gen_data;
    if cfg.diagnostico {
        crate::log_error(data_dir, "centro: solicitud de datos a ui_worker");
    }
    let mut was_paused = crate::game_mode::effects().pause_updates;
    if was_paused {
        LAST_CENTRO_DATA.with_borrow(|cached| {
            if let Some(data) = cached {
                apply_centro_data(&mut shared.borrow_mut(), data);
            }
        });
    }
    let mut data_rx = (!was_paused)
        .then(|| crate::ui_worker::submit(move || (gd, load_centro_data(media_enabled))));
    if shared.borrow().mixer_open {
        open_mixer_window(&mut shared.borrow_mut(), &mut ui.borrow_mut());
    }
    let mut glass_at = Instant::now() + std::time::Duration::from_secs(1);
    let mut data_at = Instant::now();
    let mut retried_data = false;
    let mut paint_sample_at = cfg.diagnostico.then(Instant::now);
    let mut media_rx: Option<std::sync::mpsc::Receiver<(u64, MediaData)>> = None;
    let mut was_down = false;
    let mut open_settings = false;
    let mut layout_sig = {
        let st = shared.borrow();
        (
            st.mixer_open,
            st.mixer_rows.len().clamp(1, crate::mixer::VISIBLE),
            st.capsule_brightness,
            st.editing_pieces,
        )
    };
    let mut faded = false;
    loop {
        motion.advance(cfg, &mut shown, |frame| present(frame, y, height));
        if let (Some(at), Some(paints), Some(invalidations)) =
            (&mut paint_sample_at, &paints, &invalidations)
        {
            let elapsed = at.elapsed();
            if elapsed.as_secs() >= 1 {
                let st = shared.borrow();
                crate::log_error(
                    data_dir,
                    &format!(
                        "centro pintura: desde_apertura_ms={} ms={} pinturas={} invalidaciones={} capsulas={} aplicaciones={} vivo={}",
                        opened_at.elapsed().as_millis(),
                        elapsed.as_millis(),
                        paints.replace(0),
                        invalidations.replace(0),
                        capsules,
                        st.mixer_open,
                        mode == GlassMode::Live,
                    ),
                );
                *at = Instant::now();
            }
        }
        // Snip diferido (180 ms como el original).
        let snip_due = ui
            .borrow()
            .snip_at
            .map(|t| t.elapsed().as_millis() >= 180)
            .unwrap_or(false);
        if snip_due {
            ui.borrow_mut().snip_at = None;
            ui.borrow_mut().closed = true;
            macdock_native::shell_execute_open(std::path::Path::new("ms-screenclip:"));
        }
        // Otra ventana modal pidió paso (Ola S): cerrar y dejar que
        // el Dock abra la que espera (una sola abierta a la vez).
        if other_open() {
            if cfg.diagnostico {
                crate::log_error(data_dir, "centro: cede el paso a otra ventana");
            }
            break;
        }
        // Plazo de 3 s sin datos (P2): aviso, un reintento automático
        // y luego el aviso queda con reintento manual. La ventana
        // sigue respondiendo y cerrando con normalidad.
        let want_retry = {
            let mut u = ui.borrow_mut();
            let v = u.retry_data;
            u.retry_data = false;
            v
        };
        let paused = crate::game_mode::effects().pause_updates;
        if paused {
            data_rx = None;
            media_rx = None;
        } else if want_retry || was_paused {
            shared.borrow_mut().data_failed = false;
            retried_data = false;
            gen_data += 1;
            let gd = gen_data;
            data_rx = Some(crate::ui_worker::submit(move || {
                (gd, load_centro_data(media_enabled))
            }));
            data_at = Instant::now();
        }
        was_paused = paused;
        if data_rx.is_some()
            && crate::ui_worker::expired(data_at, std::time::Duration::from_secs(3))
        {
            shared.borrow_mut().data_failed = true;
            if !retried_data {
                retried_data = true;
                gen_data += 1;
                let gd = gen_data;
                data_rx = Some(crate::ui_worker::submit(move || {
                    (gd, load_centro_data(media_enabled))
                }));
                data_at = Instant::now();
            } else {
                data_rx = None;
            }
            invalidate(window.hwnd());
        }
        // Datos del trabajador (Ola S): aplicar y repintar al llegar.
        if let Some(rx) = &data_rx {
            match rx.try_recv() {
                Ok((g, d)) => {
                    if g == gen_data {
                        LAST_CENTRO_DATA.with_borrow_mut(|cached| *cached = Some(d.clone()));
                        let mut st = shared.borrow_mut();
                        apply_centro_data(&mut st, &d);
                        if !st.capsules {
                            st.classic = Some(layout_classic(
                                width,
                                s,
                                st.dnd_avail,
                                st.is_desktop,
                                media_enabled,
                            ));
                        }
                        if cfg.diagnostico {
                            crate::log_error(
                                data_dir,
                                &format!(
                                    "centro paso datos {} ms",
                                    opened_at.elapsed().as_millis()
                                ),
                            );
                        }
                    }
                    data_rx = None;
                    invalidate(window.hwnd());
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => data_rx = None,
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(rx) = &glass_rx {
            match rx.try_recv() {
                Ok(Some(frame)) => {
                    glass_at = Instant::now() + rx.interval();
                    let mut st = shared.borrow_mut();
                    let changed = st
                        .glass_small
                        .as_ref()
                        .map(|old| {
                            !std::sync::Arc::ptr_eq(old, &frame)
                                && (old.w != frame.w || old.h != frame.h || old.px != frame.px)
                        })
                        .unwrap_or(true);
                    if changed {
                        if let Some(image) = macdock_native::gdiplus::BitmapImage::from_argb_pixels(
                            frame.w, frame.h, &frame.px,
                        ) {
                            st.glass_bg = Some(image);
                            st.glass_small = Some(frame);
                            drop(st);
                            invalidate(window.hwnd());
                        } else {
                            glass_at = Instant::now() + crate::glass_engine::CAPTURE_RETRY;
                        }
                    }
                    glass_rx = None;
                }
                Ok(None) | Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    glass_rx = None;
                    glass_at = Instant::now() + crate::glass_engine::CAPTURE_RETRY;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        let glass_due = glass_wda
            && motion.wake().is_none()
            && (mode == GlassMode::Live || shared.borrow().glass_bg.is_none())
            && win32::is_window_visible(window.hwnd())
            && glass_rx.is_none()
            && (mode == GlassMode::Live && capture.hinted() || Instant::now() >= glass_at);
        if glass_due {
            glass_rx = Some(capture.request(window.hwnd(), glass_rect, profile));
            glass_at = Instant::now() + std::time::Duration::from_secs(1);
        }
        // Refresco de medios programado (tecla de transporte).
        let media_due = ui
            .borrow()
            .media_at
            .map(|t| Instant::now() >= t)
            .unwrap_or(false);
        if !paused && media_due && media_enabled && media_rx.is_none() && data_rx.is_none() {
            ui.borrow_mut().media_at = None;
            gen_media += 1;
            let gm = gen_media;
            media_rx = Some(crate::ui_worker::submit(move || {
                (gm, load_media_data(media_enabled))
            }));
        }
        if let Some(rx) = &media_rx {
            match rx.try_recv() {
                Ok((g, m)) => {
                    if g == gen_media {
                        let changed = apply_media(&mut shared.borrow_mut(), &m);
                        let refresh = if m.playing { 2 } else { 5 };
                        let mut u = ui.borrow_mut();
                        if u.media_at.is_none() {
                            u.media_at =
                                Some(Instant::now() + std::time::Duration::from_secs(refresh));
                        }
                        if changed {
                            invalidate(window.hwnd());
                        }
                    }
                    media_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => media_rx = None,
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if dock_closed() {
            break;
        }
        let closed = ui.borrow().closed;
        if closed {
            let reopened = animate
                && motion.close_or_reopen(
                    || !dock_closed() && !other_open() && crate::panel_motion::allowed(cfg),
                    take_reopen,
                    |frame| present(frame, y, height),
                );
            if !reopened {
                faded = true;
                break;
            }
            ui.borrow_mut().closed = false;
            window.activate();
        } else if take_reopen() {
            window.activate();
        }
        // Drenar acciones.
        let click = ui.borrow_mut().click.take();
        if let Some(part) = click {
            if part == OPEN_SETTINGS {
                open_settings = true;
                ui.borrow_mut().closed = true;
                break;
            }
            if capsules && part == EDIT_DONE {
                let mut st = shared.borrow_mut();
                if !st.editing_pieces {
                    st.edit_mask = cfg.centro_piezas;
                    st.edit_save_failed = false;
                    st.editing_pieces = true;
                    st.mixer_focus = false;
                } else {
                    let mut updated = cfg.clone();
                    updated.centro_piezas = st.edit_mask;
                    let path = std::path::Path::new(data_dir).join("config.ini");
                    st.edit_save_failed = updated.centro_piezas != cfg.centro_piezas && {
                        let pending = path.with_extension("centro.tmp");
                        let saved = std::fs::write(&pending, updated.to_ini_text())
                            .and_then(|()| std::fs::rename(&pending, &path));
                        if saved.is_err() {
                            let _ = std::fs::remove_file(&pending);
                        }
                        saved.is_err()
                    };
                    if !st.edit_save_failed {
                        cfg.centro_piezas = updated.centro_piezas;
                        st.editing_pieces = false;
                    }
                }
                st.focus_part = Some(EDIT_DONE);
            } else if (EDIT_FIRST_PIECE..EDIT_FIRST_PIECE + PIECE_LABELS.len() as i32)
                .contains(&part)
            {
                shared.borrow_mut().edit_mask ^= 1 << (part - EDIT_FIRST_PIECE);
            }
            if capsules && part == P_DEVICES as i32 {
                let (entries, light) = {
                    let st = shared.borrow();
                    (st.peripherals.clone(), st.light)
                };
                crate::battery_popup::run_peripherals_window(
                    &entries,
                    s,
                    light,
                    (x + width / 2, y),
                    cfg,
                    &|| dock_closed() || other_open() || ui.borrow().closed,
                    &|| {
                        let mut ui = ui.borrow_mut();
                        if ui.click != Some(P_DEVICES as i32) {
                            return false;
                        }
                        ui.click = None;
                        true
                    },
                );
                window.activate();
                continue;
            }
            let theme_changed = apply_click(&shared, part, &ui, &window, cfg, width);
            if shared.borrow().open_volume {
                shared.borrow_mut().open_volume = false;
                let light_v = shared.borrow().light;
                let button = {
                    let st = shared.borrow();
                    st.capsule_layout
                        .as_ref()
                        .and_then(|l| l.apps)
                        .or_else(|| st.classic.as_ref().map(|l| l.apps))
                };
                let anchor = button.map_or(
                    macdock_native::Rect {
                        left: x,
                        top: y,
                        right: x + width,
                        bottom: y + height,
                    },
                    |button| macdock_native::Rect {
                        left: x + button.x.round_ties_even() as i32,
                        top: y + button.y.round_ties_even() as i32,
                        right: x + (button.x + button.w).round_ties_even() as i32,
                        bottom: y + (button.y + button.h).round_ties_even() as i32,
                    },
                );
                crate::volume_popup::run_volume_window(
                    anchor,
                    light_v,
                    cfg,
                    &|| dock_closed() || other_open() || ui.borrow().closed,
                    &|| {
                        let mut ui = ui.borrow_mut();
                        if ui.click != Some(110) {
                            return false;
                        }
                        ui.click = None;
                        true
                    },
                );
                window.activate();
                if ui.borrow().closed {
                    continue;
                }
                invalidate(window.hwnd());
                continue;
            }
            if theme_changed {
                shared.borrow_mut().light = !shared.borrow().light;
                shared.borrow_mut().theme_changed = true;
            }
            if ui.borrow().closed {
                continue;
            }
            invalidate(window.hwnd());
        }
        // Clic fuera cierra.
        let cursor = macdock_native::cursor_pos();
        let down_now = win32::key_down(0x01);
        let shown_y = (y + shown.dy).clamp(sy, (sy + sh - height).max(sy));
        let outside = down_now
            && !was_down
            && !(cursor.x >= x
                && cursor.x < x + width
                && cursor.y >= shown_y
                && cursor.y < shown_y + height);
        was_down = down_now;
        if outside {
            ui.borrow_mut().closed = true;
            continue;
        }
        // Cajón Aplicaciones (Cápsulas): instantánea inicial en el
        // trabajador y actualizaciones por generación publicada.
        let mixer_rx_result = {
            let mut u = ui.borrow_mut();
            match u.mixer_rx.as_ref().map(|rx| rx.try_recv()) {
                Some(Ok(raw)) => {
                    u.mixer_rx = None;
                    Some(Ok(raw))
                }
                Some(Err(std::sync::mpsc::TryRecvError::Empty))
                    if !crate::ui_worker::expired(
                        u.mixer_started,
                        std::time::Duration::from_secs(3),
                    ) =>
                {
                    None
                }
                Some(Err(_)) => {
                    u.mixer_rx = None;
                    Some(Err(()))
                }
                _ => None,
            }
        };
        if let Some(raw) = mixer_rx_result {
            let mut st = shared.borrow_mut();
            st.mixer_status = if let Ok(raw) = raw {
                st.mixer_rows = grouped_rows(cfg, raw);
                crate::mixer::CardStatus::Ready
            } else {
                crate::mixer::CardStatus::Unavailable
            };
            st.mixer_generation = macdock_native::audio_service::snapshot().0;
            if st.mixer_selected >= st.mixer_rows.len() {
                st.mixer_selected = st.mixer_rows.len().saturating_sub(1);
            }
            ensure_mixer_visible(&mut st);
            drop(st);
            invalidate(window.hwnd());
        }
        if shared.borrow().mixer_open
            && shared.borrow().mixer_status == crate::mixer::CardStatus::Ready
        {
            let (gen, snap) = macdock_native::audio_service::snapshot();
            if gen != shared.borrow().mixer_generation {
                let raw: Vec<macdock_media::volume::RawSession> = snap
                    .into_iter()
                    .map(|s| macdock_media::volume::RawSession {
                        pid: s.pid,
                        name: s.name,
                        exe_path: s.exe_path,
                        aumid: s.aumid,
                        volume: s.volume,
                        muted: s.muted,
                        active: s.active,
                    })
                    .collect();
                let mut st = shared.borrow_mut();
                st.mixer_generation = gen;
                st.mixer_rows = grouped_rows(cfg, raw);
                if st.mixer_selected >= st.mixer_rows.len() {
                    st.mixer_selected = st.mixer_rows.len().saturating_sub(1);
                }
                ensure_mixer_visible(&mut st);
                drop(st);
                invalidate(window.hwnd());
            }
        }
        let (drawer_changed, drawer_pending) = {
            let mut state = shared.borrow_mut();
            state
                .drawer
                .as_mut()
                .map(|drawer| (drawer.poll(), drawer.pending()))
                .unwrap_or_default()
        };
        if drawer_changed {
            invalidate(window.hwnd());
        }
        if capsules {
            let sig = {
                let st = shared.borrow();
                (
                    st.mixer_open,
                    st.mixer_rows.len().clamp(1, crate::mixer::VISIBLE),
                    st.capsule_brightness,
                    st.editing_pieces,
                )
            };
            if sig != layout_sig {
                layout_sig = sig;
                let (nw, nh) = {
                    let mut st = shared.borrow_mut();
                    let l = layout_capsules(
                        cfg,
                        s,
                        (sw, sh),
                        st.capsule_brightness,
                        st.editing_pieces,
                        st.mixer_open,
                        st.mixer_rows.len(),
                    );
                    let dims = (l.width, l.height);
                    st.capsule_layout = Some(l);
                    ensure_mixer_visible(&mut st);
                    st.width = dims.0;
                    st.height = dims.1;
                    dims
                };
                if nw != width || nh != height {
                    width = nw;
                    height = nh;
                    if !from_top {
                        y = (anchor.1 - height - (8.0 * s) as i32).max(sy + (10.0 * s) as i32);
                    } else {
                        y = anchor.1;
                    }
                    y = y.clamp(sy, (sy + sh - height).max(sy));
                    let shown_y = (y + shown.dy).clamp(sy, (sy + sh - height).max(sy));
                    last_y.set(shown_y);
                    win32::set_window_pos(
                        window.hwnd(),
                        0,
                        x,
                        shown_y,
                        width,
                        height,
                        0x0004 | 0x0010,
                    );
                    macdock_native::window::round_window(hwnd, width, height, panel_diameter);
                    *buffer.borrow_mut() =
                        macdock_native::LayeredSurface::create(0, width.max(1), height.max(1));
                    paint_size.set((width, height));
                    glass_rect = macdock_native::Rect {
                        left: x,
                        top: y,
                        right: x + width,
                        bottom: y + height,
                    };
                    {
                        let mut st = shared.borrow_mut();
                        st.glass_bg = None;
                        st.glass_small = None;
                    }
                    if glass_wda {
                        glass_rx = Some(capture.request(window.hwnd(), glass_rect, profile));
                        glass_at = Instant::now() + std::time::Duration::from_secs(1);
                    }
                    invalidate(window.hwnd());
                }
            }
        }
        let pending = drawer_pending
            || data_rx.is_some()
            || media_rx.is_some()
            || glass_rx.is_some()
            || ui.borrow().mixer_rx.is_some();
        let wake0 = ui
            .borrow()
            .snip_at
            .map(|t| (180u128.saturating_sub(t.elapsed().as_millis())) as u32)
            .unwrap_or(250);
        let wake = motion
            .wake()
            .unwrap_or(if pending { wake0.min(50) } else { wake0 });
        if !crate::modal_loop::pump(wake.max(16)) {
            if !dock_closed() && !other_open() && take_reopen() {
                window.activate();
                continue;
            }
            break;
        }
    }
    let changed = shared.borrow().theme_changed;
    if animate && !faded {
        motion.close(
            || !dock_closed() && crate::panel_motion::allowed(cfg),
            |frame| present(frame, y, height),
        );
    }
    win32::release_capture_for(window.hwnd());
    window.destroy();
    if open_settings {
        request_settings();
    }
    changed
}

fn slider_tracks(st: &CentroState) -> (Option<R>, Option<R>) {
    if st.capsules {
        match &st.capsule_layout {
            Some(l) => {
                let b = if st.capsule_brightness {
                    l.bright_track
                } else {
                    None
                };
                (b, l.sound_track)
            }
            None => (None, None),
        }
    } else {
        match &st.classic {
            Some(l) => (Some(l.bright_track), Some(l.sound_track)),
            None => (None, None),
        }
    }
}

fn slider_track(st: &CentroState, which: i32) -> Option<R> {
    let (b, s) = slider_tracks(st);
    if which == 1 {
        b
    } else {
        s
    }
}

fn update_slider(
    st: &mut CentroState,
    which: i32,
    value: f32,
    queue: impl FnOnce(i32, f32, bool),
) -> bool {
    let value = value.clamp(0.0, 1.0);
    if which == 1 {
        let value = value.max(0.10);
        if st.brightness == value {
            return false;
        }
        st.brightness = value;
        queue(which, value, st.capsules);
    } else {
        let muted = value <= 0.005;
        if st.volume == value && st.muted == muted {
            return false;
        }
        st.volume = value;
        st.muted = muted;
        queue(which, value, muted);
    }
    true
}

fn queue_slider(which: i32, value: f32, flag: bool) {
    if which == 1 {
        macdock_native::sys::queue_brightness(value, flag);
    } else {
        macdock_native::sys::queue_master_volume(value, Some(flag));
    }
}

/// Aplica la acción de un clic (parte clásica, pieza de cápsula o
/// especial de slider). Devuelve true si cambió el tema.
fn apply_click(
    shared: &Rc<RefCell<CentroState>>,
    part: i32,
    ui: &Rc<RefCell<CentroUi>>,
    window: &LayeredWindow,
    cfg: &Config,
    _width: i32,
) -> bool {
    let mut theme_changed = false;
    let mut close_after = false;
    let mut snip = false;
    {
        let mut st = shared.borrow_mut();
        let kind = match part {
            111 | 13 if part == 111 || !st.capsules => Some(DrawerKind::Wifi),
            112 | 14 if part == 112 || !st.capsules => Some(DrawerKind::Bluetooth),
            10 => Some(DrawerKind::Audio),
            _ => None,
        };
        if let Some(kind) = kind {
            if st.mixer_open {
                let mut u = ui.borrow_mut();
                close_mixer_window(&mut st, &mut u);
            }
            st.drawer = Some(Drawer::new(kind, &st.peripherals));
            drop(st);
            macdock_native::window::invalidate(window.hwnd());
            return false;
        }
        match part {
            30 => {
                // Aviso «Sin datos»: reintentar la lectura (P2).
                ui.borrow_mut().retry_data = true;
            }
            20 => {
                // Botón de silencio (track de sonido clásico).
                st.muted = !st.muted;
                macdock_native::sys::queue_master_volume(st.volume, Some(st.muted));
            }
            4 | 5 | 6 | 104 | 105 | 106 if media_available(&st) => {
                use macdock_native::sys::MediaTransport;
                let command = match part {
                    4 | 104 => MediaTransport::Previous,
                    6 | 106 => MediaTransport::Next,
                    _ => MediaTransport::Toggle,
                };
                drop(st);
                macdock_native::sys::queue_media_transport(command);
                // Refresco a los 300 ms sin dormir la UI (Ola S): el
                // bucle lo lanza al trabajador cuando vence el plazo.
                ui.borrow_mut().media_at =
                    Some(Instant::now() + std::time::Duration::from_millis(300));
                return theme_changed;
            }
            110 if cfg.volumen_app_centro => st.open_volume = true,
            1 if !st.capsules => {
                if st.wifi_state == -1 && st.is_ethernet {
                    close_after = true;
                    macdock_native::shell_execute_open(std::path::Path::new(
                        "ms-settings:network-ethernet",
                    ));
                } else if st.wifi_state == -1 {
                    close_after = true;
                    macdock_native::shell_execute_open(std::path::Path::new(
                        "ms-settings:network-wifi",
                    ));
                } else if st.wifi_state >= 0 {
                    let want = st.wifi_state != 1;
                    st.wifi_state = -2;
                    drop(st);
                    let ok = macdock_native::sys::radio_set(true, want);
                    let mut st = shared.borrow_mut();
                    if ok {
                        st.wifi_state = if want { 1 } else { 0 };
                        if !want {
                            st.wifi_name = None;
                        }
                    } else {
                        st.wifi_state = if want { 0 } else { 1 };
                    }
                    return theme_changed;
                }
            }
            2 if !st.capsules => {
                if st.bt_state == -1 {
                    close_after = true;
                    macdock_native::shell_execute_open(std::path::Path::new(
                        "ms-settings:bluetooth",
                    ));
                } else if st.bt_state >= 0 {
                    let want = st.bt_state != 1;
                    st.bt_state = -2;
                    drop(st);
                    let ok = macdock_native::sys::radio_set(false, want);
                    let mut st = shared.borrow_mut();
                    st.bt_state = if ok {
                        if want {
                            1
                        } else {
                            0
                        }
                    } else if want {
                        0
                    } else {
                        1
                    };
                    return theme_changed;
                }
            }
            3 if !st.capsules => {
                if st.share_avail {
                    let want = !st.share_on;
                    if macdock_native::sys::set_near_share(want) {
                        st.share_on = want;
                    }
                }
            }
            7 if !st.capsules => {
                theme_changed = true;
            }
            8 if !st.capsules => {
                if st.dnd_on || true {
                    let want = !st.dnd_on;
                    if macdock_native::sys::set_dnd(want) {
                        st.dnd_on = want;
                    } else if let Some(now) = macdock_native::sys::get_dnd() {
                        st.dnd_avail = true;
                        st.dnd_on = now;
                    }
                }
            }
            9 if !st.capsules => {
                close_after = true;
                if !macdock_native::shell_execute_open(std::path::Path::new("DisplaySwitch.exe")) {
                    macdock_native::shell_execute_open(std::path::Path::new("ms-settings:display"));
                }
            }
            11 if !st.capsules => {
                if st.is_desktop {
                    let want = !st.high_perf;
                    let guid = if want {
                        "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c"
                    } else {
                        "381b4222-f694-41f0-9685-ff5bb260df2e"
                    };
                    if macdock_native::sys::power_set_active_scheme(guid) {
                        st.high_perf = want;
                    }
                } else {
                    close_after = true;
                    win32::press_keys(&[0x5B, 0x41]);
                }
            }
            12 if !st.capsules => {
                snip = true;
            }
            _ if st.capsules => {
                // Piezas de cápsula (0..9): mismas acciones que el clásico.
                match part {
                    0 => {
                        // Wi-Fi: alterna radio (sin cajón por ahora).
                        if st.wifi_state >= 0 {
                            let want = st.wifi_state != 1;
                            st.wifi_state = -2;
                            drop(st);
                            let ok = macdock_native::sys::radio_set(true, want);
                            let mut st = shared.borrow_mut();
                            st.wifi_state = if ok {
                                if want {
                                    1
                                } else {
                                    0
                                }
                            } else if want {
                                0
                            } else {
                                1
                            };
                            if !want {
                                st.wifi_name = None;
                            }
                            return theme_changed;
                        }
                    }
                    1 => {
                        if st.bt_state >= 0 {
                            let want = st.bt_state != 1;
                            st.bt_state = -2;
                            drop(st);
                            let ok = macdock_native::sys::radio_set(false, want);
                            let mut st = shared.borrow_mut();
                            st.bt_state = if ok {
                                if want {
                                    1
                                } else {
                                    0
                                }
                            } else if want {
                                0
                            } else {
                                1
                            };
                            return theme_changed;
                        }
                    }
                    5 => {
                        theme_changed = true;
                    }
                    6 => {
                        snip = true;
                    }
                    4 => {
                        close_after = true;
                        if !macdock_native::shell_execute_open(std::path::Path::new(
                            "DisplaySwitch.exe",
                        )) {
                            macdock_native::shell_execute_open(std::path::Path::new(
                                "ms-settings:display",
                            ));
                        }
                    }
                    7 => {
                        close_after = true;
                        macdock_native::shell_execute_open(std::path::Path::new(
                            "ms-settings:quietmomentshome",
                        ));
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    if theme_changed {
        // ToggleTheme del Dock: ambas claves + broadcast (Dock.cs:1778).
        let current = macdock_native::registry::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "SystemUsesLightTheme",
        ) == Some(1);
        let next = if current { 0 } else { 1 };
        let sub = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
        macdock_native::registry::write_hkcu_dword(sub, "SystemUsesLightTheme", next);
        macdock_native::registry::write_hkcu_dword(sub, "AppsUseLightTheme", next);
        win32::broadcast_setting_change("ImmersiveColorSet");
        let _ = cfg;
    }
    if snip {
        win32::show_window(window.hwnd(), 0);
        ui.borrow_mut().snip_at = Some(Instant::now());
    }
    if close_after {
        ui.borrow_mut().closed = true;
    }
    theme_changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vertical_sliders_queue_only_changed_values() {
        for capsules in [false, true] {
            let mut st = skeleton_state(&Config::default(), 2.0, true, capsules, 0);
            let track = R {
                x: 0.0,
                y: 20.0,
                w: 40.0,
                h: 100.0,
            };
            let mut writes = Vec::new();
            let mut fake = |kind, value, flag| writes.push((kind, value, flag));
            assert_eq!(slider_value_at(track, 19.0), 1.0);
            assert_eq!(slider_value_at(track, 70.0), 0.5);
            assert_eq!(slider_value_at(track, 121.0), 0.0);
            st.brightness = 0.7;
            st.volume = 0.5;
            assert!(update_slider(&mut st, 1, 0.0, &mut fake));
            assert!(!update_slider(&mut st, 1, 0.05, &mut fake));
            assert!(update_slider(&mut st, 2, 0.0, &mut fake));
            assert!(update_slider(&mut st, 2, 0.5, &mut fake));
            assert_eq!(
                writes,
                [(1, 0.1, capsules), (2, 0.0, true), (2, 0.5, false)]
            );
        }
    }

    #[test]
    fn centro_media_refresh_only_repaints_visible_changes() {
        for capsules in [false, true] {
            let mut state = skeleton_state(&Config::default(), 1.25, true, capsules, 0);
            let mut sample = MediaData {
                title: "Prueba".into(),
                app: "EDRIONYX".into(),
                playing: false,
                thumb: None,
            };
            assert!(apply_media(&mut state, &sample));
            for _ in 0..10 {
                assert!(!apply_media(&mut state, &sample));
            }
            sample.playing = true;
            assert!(apply_media(&mut state, &sample));
            assert!(!apply_media(&mut state, &sample));
        }
    }

    #[test]
    fn classic_layout_rows_stack() {
        let l = layout_classic(415, 1.25, true, true, true);
        assert!((l.conn.h - 167.5).abs() < 0.01);
        assert!((l.wifi_row.y - l.conn.y).abs() < 0.01);
        assert!((l.bt_row.y - (l.conn.y + l.conn.h / 3.0)).abs() < 0.01);
        assert!(l.foot_snip.y > l.media.y);
        assert!(l.dnd.is_some());
        let l2 = layout_classic(415, 1.25, false, true, true);
        assert!(l2.dnd.is_none());
        assert!(l2.disp.w > l.disp.w);
    }

    #[test]
    fn load_centro_data_completes_off_ui_thread() {
        // Las lecturas pesadas (WMI/DDC/BT) terminan en el trabajador
        // sin bloquear a quien sondea; aquí se espera con plazo.
        let rx = crate::ui_worker::submit(|| load_centro_data(false));
        let data = rx
            .recv_timeout(std::time::Duration::from_secs(30))
            .expect("datos del Centro sin entregar en 30 s");
        assert!(data.volume >= 0.0 && data.volume <= 1.0);
        assert!(data.battery_pct >= 0.0 && data.battery_pct <= 1.0);
    }

    #[test]
    fn capsule_layout_grid_and_music_depth() {
        let cfg = Config::default();
        let l = layout_capsules(&cfg, 1.25, (1920, 1080), true, false, false, 0);
        assert!(l.pieces[P_WIFI].is_some());
        assert!(l.pieces[P_MUSIC].is_some());
        let music = l.pieces[P_MUSIC].unwrap();
        assert!(music.h > 70.0 * 1.25, "la música ocupa 2 filas");
        assert!(l.height > 0);
    }

    #[test]
    fn capsule_focus_and_mixer_fit_at_200_percent() {
        let cfg = Config::default();
        let mut st = skeleton_state(&cfg, 2.0, false, true, 0);
        st.capsule_brightness = true;
        st.mixer_open = true;
        let l = layout_capsules(&cfg, 2.0, (1920, 1040), true, false, true, 12);
        let card = l.mixer.unwrap();
        assert!(l.height <= 1040);
        let visible = crate::mixer::rows_at_height(card.h, 2.0);
        assert!(visible < crate::mixer::VISIBLE);
        st.width = l.width;
        st.height = l.height;
        st.capsule_layout = Some(l);
        st.mixer_rows = mixer_rows(12);
        st.mixer_selected = 11;
        ensure_mixer_visible(&mut st);
        assert_eq!(st.mixer_scroll, 12 - visible);
        assert!(move_focus(&mut st, true));
        assert!(st.mixer_focus);
        assert!(move_focus(&mut st, false));
        assert!(!st.mixer_focus);
        let controls = focus_controls(&st);
        assert!(controls.iter().any(|(part, _)| *part == 101));
        assert!(controls.iter().any(|(part, _)| *part == 102));
        assert!(!controls.iter().any(|(part, _)| *part == 105));
    }

    #[test]
    fn settings_is_hit_and_focusable_in_both_styles() {
        let cfg = Config {
            centro_piezas: 0,
            ..Config::default()
        };
        for s in [1.0, 1.25, 1.5, 2.0] {
            for capsules in [false, true] {
                let mut st = skeleton_state(&cfg, s, true, capsules, 0);
                let (r, hit) = if capsules {
                    let l = layout_capsules(&cfg, s, (1920, 1040), false, false, false, 0);
                    let r = l.settings.unwrap();
                    st.capsule_layout = Some(l);
                    (r, capsule_hit as fn(&CentroState, f32, f32) -> i32)
                } else {
                    let l = layout_classic((332.0 * s) as i32, s, true, true, true);
                    let r = l.settings;
                    st.classic = Some(l);
                    (r, classic_hit as fn(&CentroState, f32, f32) -> i32)
                };
                assert_eq!(hit(&st, r.x + r.w / 2.0, r.y + r.h / 2.0), OPEN_SETTINGS);
                let count = focus_controls(&st).len();
                assert!((0..count).any(|_| {
                    move_focus(&mut st, false);
                    st.focus_part == Some(OPEN_SETTINGS)
                }));
            }
        }
    }

    fn mixer_rows(n: usize) -> Vec<macdock_media::volume::AudioRow> {
        (0..n)
            .map(|i| macdock_media::volume::AudioRow {
                key: format!("a{i}"),
                name: format!("App {i}"),
                exe_path: format!("C:\\NoExiste\\App{i}.exe"),
                aumid: String::new(),
                pids: vec![i as u32 + 1],
                volume: 0.5,
                muted: i == 2,
                active: false,
            })
            .collect()
    }

    #[test]
    fn capsule_apps_layout_is_an_in_window_accordion() {
        use macdock_media::volume::{group_sessions, RawSession};
        let cfg = Config::default();
        let closed = layout_capsules(&cfg, 1.0, (1920, 1080), false, false, false, 0);
        let open = layout_capsules(&cfg, 1.0, (1920, 1080), false, false, true, 9);
        let card = open.mixer.expect("tarjeta de Aplicaciones");
        assert!(open.height > closed.height);
        assert!(open.edit_pill.y >= card.y + card.h);
        for piece in open.pieces.iter().flatten() {
            assert!(card.y >= piece.y + piece.h - 0.01);
        }
        let three = layout_capsules(&cfg, 1.0, (1920, 1080), false, false, true, 3)
            .mixer
            .expect("tarjeta de tres filas");
        assert!(card.h > three.h);
        let mut st = skeleton_state(&cfg, 1.0, false, true, 0);
        st.mixer_rows = mixer_rows(9);
        st.mixer_selected = 8;
        ensure_mixer_visible(&mut st);
        assert_eq!(st.mixer_scroll, 3);
        let raw = vec![
            RawSession {
                pid: 1,
                name: "A".into(),
                exe_path: "C:\\a.exe".into(),
                aumid: String::new(),
                volume: 0.2,
                muted: false,
                active: false,
            },
            RawSession {
                pid: 2,
                name: "A".into(),
                exe_path: "C:\\a.exe".into(),
                aumid: String::new(),
                volume: 0.8,
                muted: false,
                active: true,
            },
        ];
        let grouped = group_sessions(&raw, false, false, &[]);
        let separate = group_sessions(&raw, true, false, &[]);
        assert_eq!(grouped.len(), 1);
        assert_eq!(separate.len(), 2);
        assert_eq!(grouped_rows(&cfg, raw).len(), 1);
    }

    #[test]
    fn capsules_mixer_renders_in_both_themes_and_four_scales() {
        let cfg = Config::default();
        for light in [true, false] {
            for (dpi, s) in [("100%", 1.0), ("125%", 1.25), ("150%", 1.5), ("200%", 2.0)] {
                let mut st = skeleton_state(&cfg, s, light, true, 0);
                st.mixer_open = true;
                st.mixer_rows = mixer_rows(8);
                st.mixer_selected = 7;
                st.mixer_focus = true;
                ensure_mixer_visible(&mut st);
                let l = layout_capsules(
                    &cfg,
                    s,
                    (1920, 1080),
                    st.capsule_brightness,
                    false,
                    st.mixer_open,
                    st.mixer_rows.len(),
                );
                let card = l.mixer.expect("tarjeta visible");
                st.width = l.width;
                st.height = l.height;
                st.capsule_layout = Some(l);
                assert!(card.y + card.h <= st.height as f32);
                let surface =
                    macdock_native::LayeredSurface::create(0, st.width.max(1), st.height.max(1))
                        .unwrap();
                {
                    let canvas = Canvas::from_hdc(surface.dc()).unwrap();
                    draw_centro(&canvas, &st);
                }
                let (_, _, px) =
                    macdock_native::capture::bitmap_to_argb(surface.dib_handle()).unwrap();
                assert_eq!(px[2 * st.width as usize + 2], 0);
                let background = px[2 * st.width as usize + st.width as usize / 2];
                assert_eq!(background, if light { 0xffec_ecec } else { 0xff1e_1e1e });
                for material in 0..=3 {
                    let (top, bottom) = capsule_tint(light, material, st.glass_intensity);
                    for pixel in [top, bottom] {
                        let [_, r, g, b] = pixel.to_be_bytes();
                        assert_eq!([r, g, b], [r; 3]);
                    }
                }
                let mut colored = 0usize;
                for y in card.y as i32..(card.y + card.h) as i32 {
                    for x in card.x as i32..(card.x + card.w) as i32 {
                        if x >= 0 && y >= 0 && x < st.width && y < st.height {
                            let p = px[(y * st.width + x) as usize];
                            if p >> 24 != 0 {
                                colored += 1;
                            }
                        }
                    }
                }
                assert!(
                    colored > (card.w * card.h * 0.8) as usize,
                    "tarjeta sin pintar light={light} dpi={dpi}"
                );
            }
        }
    }
}
