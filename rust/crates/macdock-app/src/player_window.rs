use crate::island_window::{cover_glow_color, lyric_at};
use crate::widgets::Placement;
use macdock_core::{config::PlayerLook, Config};
use macdock_media::lyrics::{Line, LyricsCache, WinHttpLyricsFetcher};
use macdock_native::gdiplus::{BitmapImage, RectF};
use macdock_native::loopback::{self, Waveform};
use macdock_native::sys::NowPlaying;
use macdock_native::window::LayeredWindow;
use macdock_render::canvas::{Canvas, FontKind};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

const WIDTH: f32 = 264.0;
const HEIGHT: f32 = 306.0;
const CONTROLS: [(f32, u8, &str); 3] =
    [(64.0, 0xB1, "◀◀"), (132.0, 0xB3, "▶"), (200.0, 0xB0, "▶▶")];

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Surfaces {
    pub island: bool,
    pub center: bool,
    pub player: bool,
    size: i32,
    look: PlayerLook,
    pub visualizer: bool,
    pub online: bool,
    pub glass: macdock_core::glass::Optics,
    pub above: bool,
}

impl From<&Config> for Surfaces {
    fn from(cfg: &Config) -> Self {
        Self {
            island: cfg.isla_media,
            center: cfg.musica_centro,
            player: cfg.musica_ventana,
            size: cfg.musica_tamano,
            look: cfg.player_look,
            visualizer: cfg.musica_visualizador,
            online: cfg.musica_letras_en_linea,
            glass: crate::glass_engine::optics(cfg, macdock_core::glass::Surface::Player),
            above: cfg.widgets_above,
        }
    }
}

fn preset_percent(size: i32) -> i32 {
    match size {
        0 => 85,
        2 => 120,
        _ => 100,
    }
}

fn fitted_scale(dpi_scale: f32, percent: i32, work_w: i32, work_h: i32) -> f32 {
    (dpi_scale * (percent as f32 / 100.0))
        .min(work_w as f32 / (WIDTH + 24.0))
        .min(work_h as f32 / (HEIGHT + 32.0))
}

#[derive(Default)]
struct PlacementInput {
    resizing: Cell<bool>,
    requested: Cell<Option<f32>>,
    save: Cell<bool>,
}

#[derive(Default)]
enum Lyrics {
    #[default]
    Waiting,
    Loading(mpsc::Receiver<Vec<Line>>),
    Missing,
    Ready(Vec<Line>),
}

impl Lyrics {
    fn text(&self, position: Option<f64>, online: bool) -> &str {
        match self {
            Self::Waiting => "",
            Self::Loading(_) => "Buscando letras…",
            Self::Missing if online => "No se encontraron letras sincronizadas",
            Self::Missing => "Sin letras guardadas",
            Self::Ready(_) if position.is_none() => "La sesión no informa la posición",
            Self::Ready(lines) => lyric_at(lines, position.unwrap_or_default())
                .unwrap_or("Las letras aún no empiezan"),
        }
    }
}

thread_local! {
    static PLAYER: RefCell<Option<Player>> = const { RefCell::new(None) };
}

#[cfg(feature = "test-harness")]
#[derive(Default)]
struct RestProfile {
    legacy_repaint: bool,
    ticks: u64,
    requests: u64,
    waiting: u64,
    draws: u64,
    draw_time: Duration,
}

struct Player {
    canvas: Canvas,
    window: LayeredWindow,
    command: Rc<Cell<Option<u8>>>,
    appearance_changed: Rc<Cell<bool>>,
    scale: Rc<Cell<f32>>,
    dpi_scale: f32,
    placement: Placement,
    placement_input: Rc<PlacementInput>,
    pending_dpi: Rc<Cell<u16>>,
    sampled_at: Instant,
    next_read: Instant,
    draw_at: Option<Instant>,
    sample: Option<NowPlaying>,
    rx: Option<mpsc::Receiver<Option<NowPlaying>>>,
    art: Option<BitmapImage>,
    accent: u32,
    lyrics: Lyrics,
    permission: Arc<()>,
    data_dir: PathBuf,
    waveform_rx: Option<mpsc::Receiver<Waveform>>,
    metering: bool,
    waveform: Option<Waveform>,
    rotation: f32,
    options: Surfaces,
    hidden: bool,
    glass: Option<Box<crate::glass_engine::Layer>>,
    #[cfg(feature = "test-harness")]
    rest_profile: Option<RestProfile>,
}

impl Player {
    fn create(options: Surfaces, data_dir: &str) -> Option<Self> {
        let placement = (!data_dir.is_empty())
            .then(|| {
                std::fs::read_to_string(PathBuf::from(data_dir).join("reproductor-posicion.txt"))
                    .ok()
            })
            .flatten()
            .and_then(|text| Placement::parse(&text))
            .unwrap_or(Placement {
                origin: None,
                size: preset_percent(options.size),
            });
        let (mut left, mut top, mut work_w, mut work_h, mut s) = crate::primary_work();
        if let Some((x, y)) = placement.origin {
            let monitors = macdock_native::monitors();
            if let Some(monitor) = crate::widgets::nearest_monitor(&monitors, x, y) {
                left = monitor.work.left;
                top = monitor.work.top;
                work_w = monitor.work.right - left;
                work_h = monitor.work.bottom - top;
                s = monitor.scale();
            }
        }
        let scale = fitted_scale(s, placement.size, work_w, work_h);
        let (w, h) = (
            (WIDTH * scale).round() as i32,
            (HEIGHT * scale).round() as i32,
        );
        let (x, y) = if let Some((x, y)) = placement.origin {
            (
                x.clamp(left, left + work_w - w),
                y.clamp(top, top + work_h - h),
            )
        } else {
            crate::widgets::default_origin(
                macdock_native::Rect {
                    left,
                    top,
                    right: left + work_w,
                    bottom: top + work_h,
                },
                w,
                h,
                s,
                &crate::widgets::desktop_rects(),
            )
        };
        let command = Rc::new(Cell::new(None));
        let input = Rc::clone(&command);
        let appearance_changed = Rc::new(Cell::new(false));
        let appearance_message = Rc::clone(&appearance_changed);
        let scale = Rc::new(Cell::new(scale));
        let input_scale = Rc::clone(&scale);
        let pending_dpi = Rc::new(Cell::new(0));
        let dpi_message = Rc::clone(&pending_dpi);
        let placement_input = Rc::new(PlacementInput::default());
        let layout = Rc::clone(&placement_input);
        let window = LayeredWindow::create_desktop(
            "MacDockPlayer",
            "Reproductor de EDRIONYX",
            macdock_native::Rect {
                left: x,
                top: y,
                right: x + w,
                bottom: y + h,
            },
            Box::new(move |hwnd, msg, key, l| match msg {
                0x0010 => Some(0),
                0x0021 => Some(3),
                0x001A | 0x031A | 0x0320 => {
                    appearance_message.set(true);
                    None
                }
                0x02E0 => {
                    dpi_message.set(key as u16);
                    Some(0)
                }
                0x0232 => {
                    layout.save.set(true);
                    if macdock_native::win32::get_window_long_ptr(hwnd, -20) & 8 == 0 {
                        macdock_native::win32::set_window_pos(hwnd, 1, 0, 0, 0, 0, 0x0013);
                    }
                    None
                }
                0x0201 => {
                    let scale = input_scale.get();
                    let x = f32::from(l as i16) / scale;
                    let y = f32::from((l >> 16) as i16) / scale;
                    if x >= WIDTH - 24.0 && y >= HEIGHT - 22.0 {
                        layout.resizing.set(true);
                        macdock_native::win32::set_capture(hwnd);
                        Some(0)
                    } else {
                        None
                    }
                }
                0x0200 if layout.resizing.get() => {
                    let x = f32::from(l as i16) / WIDTH;
                    let y = f32::from((l >> 16) as i16) / HEIGHT;
                    layout.requested.set(Some(x.max(y)));
                    Some(0)
                }
                0x0215 if layout.resizing.replace(false) => {
                    layout.save.set(true);
                    Some(0)
                }
                0x0084 => {
                    let sy = (l >> 16) as i16 as i32;
                    macdock_native::win32::get_window_rect(hwnd)
                        .filter(|r| sy < r.top + (26.0 * input_scale.get()) as i32)
                        .map(|_| 2)
                }
                0x0202 => {
                    if layout.resizing.replace(false) {
                        layout.save.set(true);
                        macdock_native::win32::release_capture();
                        return Some(0);
                    }
                    let scale = input_scale.get();
                    let x = f32::from(l as i16) / scale;
                    let y = f32::from((l >> 16) as i16) / scale;
                    if let Some(key) = click_command(x, y) {
                        input.set(Some(key));
                    }
                    Some(0)
                }
                0x0100 => {
                    if let Some(key) = match key {
                        0x25 => Some(0xB1),
                        0x20 => Some(0xB3),
                        0x27 => Some(0xB0),
                        _ => None,
                    } {
                        input.set(Some(key));
                    }
                    Some(0)
                }
                _ => None,
            }),
        )?;
        let canvas = Canvas::from_hdc(window.dc()?)?;
        let now = Instant::now();
        Some(Self {
            window,
            canvas,
            command,
            appearance_changed,
            scale,
            dpi_scale: s,
            placement,
            placement_input,
            pending_dpi,
            sampled_at: now,
            next_read: now,
            draw_at: Some(now),
            sample: None,
            rx: None,
            art: None,
            accent: 0,
            lyrics: Lyrics::Waiting,
            permission: Arc::new(()),
            data_dir: data_dir.into(),
            waveform_rx: None,
            metering: false,
            waveform: None,
            rotation: 0.0,
            options,
            hidden: true,
            glass: None,
            #[cfg(feature = "test-harness")]
            rest_profile: std::env::var("MACDOCK_TEST_PLAYER_PERFIL")
                .ok()
                .map(|mode| RestProfile {
                    legacy_repaint: mode == "antes",
                    ..RestProfile::default()
                }),
        })
    }

    fn stop(&mut self) {
        self.command.set(None);
        self.sample = None;
        self.art = None;
        self.accent = 0;
        self.rotation = 0.0;
        self.waveform_rx = None;
        self.metering = false;
        self.waveform = None;
        self.rx = None;
        self.permission = Arc::new(());
        self.lyrics = Lyrics::Waiting;
    }

    fn resize_for_dpi(&mut self) -> bool {
        let dpi = self.pending_dpi.replace(0);
        if dpi == 0 {
            return false;
        }
        self.resize(f32::from(dpi) / 96.0)
    }

    fn resize(&mut self, dpi_scale: f32) -> bool {
        let hwnd = self.window.hwnd();
        let Some(rect) = macdock_native::win32::get_window_rect(hwnd) else {
            return false;
        };
        let monitors = macdock_native::monitors();
        let Some(monitor) = crate::widgets::nearest_monitor(
            &monitors,
            rect.left + (rect.right - rect.left) / 2,
            rect.top + (rect.bottom - rect.top) / 2,
        ) else {
            return false;
        };
        let area = monitor.work;
        let scale = fitted_scale(
            dpi_scale,
            self.placement.size,
            area.right - area.left,
            area.bottom - area.top,
        );
        if scale == self.scale.get() {
            self.dpi_scale = dpi_scale;
            return false;
        }
        let width = (WIDTH * scale).round() as i32;
        let height = (HEIGHT * scale).round() as i32;
        let Some(surface) = macdock_native::LayeredSurface::create(hwnd, width, height) else {
            return false;
        };
        let Some(canvas) = Canvas::from_hdc(surface.dc()) else {
            return false;
        };
        self.canvas = canvas;
        self.window.surface = Some(surface);
        self.scale.set(scale);
        self.dpi_scale = dpi_scale;
        let x = rect.left.clamp(area.left, area.right - width);
        let y = rect.top.clamp(area.top, area.bottom - height);
        if (x, y) != (rect.left, rect.top) {
            macdock_native::win32::set_window_pos(hwnd, 0, x, y, 0, 0, 0x0015);
        }
        true
    }

    fn update_placement(&mut self) -> bool {
        let resized = if let Some(scale) = self.placement_input.requested.take() {
            let percent = ((scale / self.dpi_scale * 100.0).round() as i32).clamp(80, 160);
            if percent == self.placement.size {
                false
            } else {
                self.placement.size = percent;
                self.resize(self.dpi_scale)
            }
        } else {
            false
        };
        if self.placement_input.save.replace(false) && !self.data_dir.as_os_str().is_empty() {
            if let Some(rect) = macdock_native::win32::get_window_rect(self.window.hwnd()) {
                self.placement.origin = Some((rect.left, rect.top));
                self.placement
                    .save(&self.data_dir.join("reproductor-posicion.txt"));
            }
        }
        resized
    }

    fn tick(&mut self) -> u64 {
        if self.hidden {
            return 1000;
        }
        let now = Instant::now();
        #[cfg(feature = "test-harness")]
        if let Some(profile) = &mut self.rest_profile {
            profile.ticks += 1;
            profile.waiting += u64::from(self.rx.is_some());
        }
        let resized = self.resize_for_dpi() | self.update_placement();
        if self.appearance_changed.replace(false) || resized {
            self.draw_at = Some(now);
        }
        if let Some(glass) = &mut self.glass {
            if glass.tick(macdock_native::win32::get_window_rect(self.window.hwnd())) {
                self.draw_at = Some(now);
            }
        }
        if let Some(key) = self.command.take() {
            if self.options.look.controls && self.sample.is_some() {
                macdock_native::sys::media_key(&[key]);
                self.next_read = now;
            }
        }
        if let Some(rx) = &self.rx {
            match rx.try_recv() {
                Ok(track) => {
                    let repaint = track_changed(self.sample.as_ref(), track.as_ref());
                    #[cfg(feature = "test-harness")]
                    let repaint = if self
                        .rest_profile
                        .as_ref()
                        .is_some_and(|profile| profile.legacy_repaint)
                    {
                        self.sample.is_some() || track.is_some()
                    } else {
                        repaint
                    };
                    if repaint {
                        self.draw_at = Some(now);
                    }
                    if self.sample.as_ref().map(|t| &t.key) != track.as_ref().map(|t| &t.key) {
                        self.permission = Arc::new(());
                        self.lyrics = Lyrics::Waiting;
                        self.art = track
                            .as_ref()
                            .and_then(|t| t.thumb.as_deref())
                            .and_then(BitmapImage::from_image_bytes);
                        self.accent = self
                            .art
                            .as_ref()
                            .and_then(|a| {
                                Some(cover_glow_color(
                                    &a.read_argb_pixels()?,
                                    a.width as usize,
                                    a.height as usize,
                                ))
                            })
                            .unwrap_or(0);
                    }
                    self.sampled_at = now;
                    self.sample = track;
                    self.rx = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.rx = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if self.rx.is_none() && now >= self.next_read {
            #[cfg(feature = "test-harness")]
            if let Some(profile) = &mut self.rest_profile {
                profile.requests += 1;
            }
            if !crate::stability_fixture() {
                self.rx = macdock_native::sys::request_now_playing();
            }
            self.next_read = now + Duration::from_secs(2);
        }
        if let Lyrics::Loading(rx) = &self.lyrics {
            match rx.try_recv() {
                Ok(lines) if !lines.is_empty() => {
                    self.lyrics = Lyrics::Ready(lines);
                    self.draw_at = Some(now);
                }
                Ok(_) | Err(mpsc::TryRecvError::Disconnected) => {
                    self.lyrics = Lyrics::Missing;
                    self.draw_at = Some(now);
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(track) = self.sample.as_ref().filter(|_| self.options.look.lyrics) {
            if matches!(self.lyrics, Lyrics::Waiting) {
                let (tx, rx) = mpsc::channel();
                let (title, artist, dir, online) = (
                    track.title.clone(),
                    track.artist.clone(),
                    self.data_dir.clone(),
                    self.options.online,
                );
                let permission = Arc::downgrade(&self.permission);
                std::thread::spawn(move || {
                    macdock_native::win32::describe_current_worker("macdock-player-lyrics");
                    let lines = LyricsCache::new().load(
                        &dir,
                        &title,
                        &artist,
                        &|| !online || permission.upgrade().is_none(),
                        &WinHttpLyricsFetcher,
                    );
                    let _ = tx.send(lines);
                });
                self.lyrics = Lyrics::Loading(rx);
            }
        }
        let playing = self.sample.as_ref().is_some_and(|t| t.playing);
        #[cfg(feature = "test-harness")]
        if playing && std::env::var_os("MACDOCK_TEST_REPOSO").is_some() {
            crate::out("REPOSO_INVALIDO: reproducción activa");
            std::process::exit(3);
        }
        let metering = playing && self.options.visualizer;
        if metering != self.metering {
            if metering {
                self.waveform_rx = loopback::start();
            } else {
                self.waveform_rx = None;
                self.waveform = None;
            }
            self.metering = metering;
        }
        let delay = if playing {
            50
        } else if self.rx.is_some() || matches!(self.lyrics, Lyrics::Loading(_)) {
            150
        } else {
            (self.next_read.saturating_duration_since(now).as_millis() as u64).max(1)
        };
        if self.draw_at.is_some_and(|at| now >= at) {
            if playing {
                self.rotation = (self.rotation + 0.12) % std::f32::consts::TAU;
            }
            if let Some(rx) = &self.waveform_rx {
                match rx.try_recv() {
                    Ok(waveform) => self.waveform = Some(waveform),
                    Err(mpsc::TryRecvError::Disconnected) => {
                        self.waveform_rx = None;
                        self.waveform = None;
                    }
                    Err(mpsc::TryRecvError::Empty) => {}
                }
            }
            #[cfg(feature = "test-harness")]
            let started = self.rest_profile.as_ref().map(|_| Instant::now());
            self.draw(now);
            #[cfg(feature = "test-harness")]
            if let (Some(profile), Some(started)) = (&mut self.rest_profile, started) {
                profile.draws += 1;
                profile.draw_time += started.elapsed();
            }
            self.draw_at = playing.then(|| now + Duration::from_millis(delay));
        }
        self.glass
            .as_ref()
            .and_then(|layer| layer.wake())
            .map_or(delay, |wake| delay.min(wake))
    }

    fn draw(&self, now: Instant) {
        let Some(rect) = macdock_native::win32::get_window_rect(self.window.hwnd()) else {
            return;
        };
        let Some(surface) = &self.window.surface else {
            return;
        };
        let (w, h) = (surface.width(), surface.height());
        let light = macdock_native::registry::system_uses_light_theme();
        self.canvas.clear(0, w, h);
        let time = self.sample.as_ref().map(|track| {
            let mut time = track.clone();
            time.advance(now.duration_since(self.sampled_at));
            time
        });
        let position = time
            .as_ref()
            .and_then(|t| (t.position >= 0.0 && t.duration > 0.0).then_some(t.position));
        PlayerFrame {
            sample: time.as_ref(),
            art: self.art.as_ref(),
            accent: self.accent,
            rotation: self.rotation,
            waveform: self.waveform.as_ref(),
            lyric: self.lyrics.text(position, self.options.online),
            glass: self.glass.as_deref(),
            look: self.options.look,
        }
        .draw(&self.canvas, self.scale.get(), light);
        let opacity = (self.options.look.opacity * 255 + 50) / 100;
        self.window.present(rect.left, rect.top, opacity as u8);
    }
}

#[derive(Default)]
struct PlayerFrame<'a> {
    sample: Option<&'a NowPlaying>,
    art: Option<&'a BitmapImage>,
    accent: u32,
    rotation: f32,
    waveform: Option<&'a Waveform>,
    lyric: &'a str,
    glass: Option<&'a crate::glass_engine::Layer>,
    look: PlayerLook,
}

impl PlayerFrame<'_> {
    fn draw(&self, c: &Canvas, s: f32, light: bool) {
        let card = RectF {
            x: 0.0,
            y: 0.0,
            width: WIDTH * s,
            height: HEIGHT * s,
        };
        let radius = self.look.radius as f32 * s;
        let bg = if light { 0xFFFAFAFA } else { 0xFF242424 };
        c.fill_rounded_rect(bg, card, radius);
        if let Some(glass) = self.glass {
            glass.draw(c, card, radius, bg);
        }
        let saved = c.save();
        if let Some(path) = c.rounded_rect_path(card, radius) {
            c.clip_path_intersect(&path);
            self.draw_content(c, s, light);
            c.draw_line(
                if light { 0xff666666 } else { 0xffb5b5b5 },
                s,
                ((WIDTH - 24.0) * s) as i32,
                ((HEIGHT - 13.0) * s) as i32,
                ((WIDTH - 15.0) * s) as i32,
                ((HEIGHT - 22.0) * s) as i32,
            );
        }
        c.restore(saved);
    }

    fn draw_content(&self, c: &Canvas, s: f32, light: bool) {
        let r = |x, y, width, height| RectF {
            x: x * s,
            y: y * s,
            width: width * s,
            height: height * s,
        };
        let ink = if light { 0xFF191919 } else { 0xFFF5F5F5 };
        let Some(track) = self.sample else {
            c.draw_text(
                "Nada en reproducción",
                FontKind::SemiBold,
                18.0 * s,
                r(22.0, 160.0, 220.0, 23.0),
                ink,
                true,
            );
            if self.look.controls {
                c.draw_text(
                    "▶",
                    FontKind::SemiBold,
                    16.0 * s,
                    r(108.0, 239.0, 48.0, 52.0),
                    if light { 0xff565b60 } else { 0xffa9adb0 },
                    true,
                );
            }
            return;
        };
        if self.look.disc {
            self.draw_disc(c, s);
        }
        let muted = if light { 0xff565b60 } else { 0xffa9adb0 };
        let (title, artist) = (track.title.as_str(), track.artist.as_str());
        for (text, size, y, color, bold) in [
            (title, 18.0, 156.0, ink, true),
            (artist, 14.0, 180.0, muted, false),
        ] {
            if bold || self.look.artist {
                c.draw_text_named_default(
                    text,
                    "Segoe UI",
                    size * s,
                    r(22.0, y, 220.0, 23.0),
                    color,
                    bold,
                    false,
                    true,
                );
            }
        }
        if self.look.progress && track.position >= 0.0 && track.duration > 0.0 {
            let progress = 220.0 * (track.position / track.duration).clamp(0.0, 1.0) as f32;
            c.fill_rect_f(muted, 22.0 * s, 223.0 * s, 220.0 * s, 2.0 * s);
            c.fill_rect_f(ink, 22.0 * s, 223.0 * s, progress * s, 2.0 * s);
            c.fill_ellipse_f(ink, (17.0 + progress) * s, 219.0 * s, 10.0 * s, 10.0 * s);
        }
        if self.look.controls {
            self.draw_controls(c, s, light, track.playing, ink);
        }
        if self.look.lyrics {
            c.draw_text(
                self.lyric,
                FontKind::Medium,
                12.0 * s,
                r(22.0, 204.0, 220.0, 15.0),
                ink,
                true,
            );
        }
        if let Some(waveform) = self.waveform.filter(|_| track.playing) {
            if self.look.mix_label {
                c.draw_text(
                    "Mezcla del sistema",
                    FontKind::Regular,
                    10.0 * s,
                    r(146.0, 119.0, 105.0, 18.0),
                    muted,
                    true,
                );
            }
            for (i, pair) in waveform.windows(2).enumerate() {
                let x = 158.0 + i as f32 * 3.5;
                c.draw_line(
                    ink,
                    s,
                    (x * s) as i32,
                    ((82.0 - pair[0] * 30.0) * s) as i32,
                    ((x + 3.5) * s) as i32,
                    ((82.0 - pair[1] * 30.0) * s) as i32,
                );
            }
        }
    }

    fn draw_disc(&self, c: &Canvas, s: f32) {
        let accent = match self.look.accent {
            1 => 0xffd84035,
            2 => 0xff2869bd,
            3 => 0xff228050,
            4 => 0xff8750ad,
            _ if self.accent != 0 => self.accent | 0xff000000,
            _ => 0xffd84035,
        };
        if self.look.disc_style == 2 {
            let rect = RectF {
                x: 26.0 * s,
                y: 26.0 * s,
                width: 116.0 * s,
                height: 116.0 * s,
            };
            c.fill_rounded_rect(accent, rect, 6.0 * s);
            if let Some(art) = self.art {
                c.draw_image_rect_f(art, rect);
            }
            return;
        }
        if self.look.disc_style == 1 {
            c.stroke_ellipse(
                accent,
                5.0 * s,
                (28.0 * s) as i32,
                (28.0 * s) as i32,
                (112.0 * s) as i32,
                (112.0 * s) as i32,
            );
            return;
        }
        c.fill_ellipse_f(0xff121417, 26.0 * s, 26.0 * s, 116.0 * s, 116.0 * s);
        for radius in (24..58).step_by(4) {
            let d = 2 * radius;
            c.stroke_ellipse(
                0xff3f4246,
                s,
                ((84 - radius) as f32 * s) as i32,
                ((84 - radius) as f32 * s) as i32,
                (d as f32 * s) as i32,
                (d as f32 * s) as i32,
            );
        }
        c.fill_ellipse_f(accent, 63.0 * s, 63.0 * s, 42.0 * s, 42.0 * s);
        if let Some(art) = self.art {
            c.draw_image_rect_f(
                art,
                RectF {
                    x: 73.0 * s,
                    y: 73.0 * s,
                    width: 22.0 * s,
                    height: 22.0 * s,
                },
            );
        }
        c.fill_ellipse_f(0xff121417, 81.0 * s, 81.0 * s, 6.0 * s, 6.0 * s);
        c.fill_ellipse_f(
            0xfffafafa,
            (82.0 + self.rotation.cos() * 16.0) * s,
            (82.0 + self.rotation.sin() * 16.0) * s,
            4.0 * s,
            4.0 * s,
        );
    }

    fn draw_controls(&self, c: &Canvas, s: f32, light: bool, playing: bool, ink: u32) {
        c.fill_ellipse_f(
            if light { 0xffdedfe1 } else { 0xff41474d },
            105.0 * s,
            238.0 * s,
            54.0 * s,
            54.0 * s,
        );
        for (x, key, label) in CONTROLS {
            let label = if key == 0xB3 && playing { "Ⅱ" } else { label };
            c.draw_text(
                label,
                FontKind::SemiBold,
                16.0 * s,
                RectF {
                    x: (x - 24.0) * s,
                    y: 239.0 * s,
                    width: 48.0 * s,
                    height: 52.0 * s,
                },
                ink,
                true,
            );
        }
    }
}

pub(crate) fn draw_preview(canvas: &Canvas, dst: RectF, cfg: &Config, light: bool) {
    let scale = (dst.width / WIDTH).min(dst.height / HEIGHT);
    let width = (WIDTH * scale).round() as i32;
    let height = (HEIGHT * scale).round() as i32;
    let Some(surface) = macdock_native::LayeredSurface::create(0, width, height) else {
        return;
    };
    let Some(preview) = Canvas::from_hdc(surface.dc()) else {
        return;
    };
    let sample = NowPlaying {
        title: "Pista de muestra".into(),
        artist: "Artista de muestra".into(),
        playing: true,
        position: 41.0,
        duration: 100.0,
        ..Default::default()
    };
    let wave = std::array::from_fn(|i| (i as f32 * 0.7).sin() * 0.56);
    let options = Surfaces::from(cfg);
    let glass = crate::glass_engine::Layer::preview(options.glass);
    preview.clear(0, width, height);
    PlayerFrame {
        sample: Some(&sample),
        waveform: options.visualizer.then_some(&wave),
        lyric: "Ejemplo de letra sincronizada",
        glass: glass.as_ref(),
        look: options.look,
        ..Default::default()
    }
    .draw(&preview, scale, light);
    drop(preview);
    if let Some((_, _, mut pixels)) = macdock_native::capture::bitmap_to_argb(surface.dib_handle())
    {
        let opacity = options.look.opacity as u32;
        for px in &mut pixels {
            *px = (*px & 0x00ff_ffff) | (((*px >> 24) * opacity / 100) << 24);
        }
        if let Some(image) = BitmapImage::from_argb_pixels(width, height, &pixels) {
            canvas.draw_image_rect_f(
                &image,
                RectF {
                    x: dst.x + (dst.width - width as f32) / 2.0,
                    y: dst.y,
                    width: width as f32,
                    height: height as f32,
                },
            );
        }
    }
}

fn track_changed(previous: Option<&NowPlaying>, current: Option<&NowPlaying>) -> bool {
    match (previous, current) {
        (Some(previous), Some(current)) => {
            previous.key != current.key
                || previous.playing != current.playing
                || previous.position.to_bits() != current.position.to_bits()
                || previous.duration.to_bits() != current.duration.to_bits()
        }
        (None, None) => false,
        _ => true,
    }
}

fn click_command(x: f32, y: f32) -> Option<u8> {
    if !(239.0..291.0).contains(&y) {
        return None;
    }
    CONTROLS.into_iter().find_map(|(center, key, _)| {
        ((center - 24.0)..(center + 24.0))
            .contains(&x)
            .then_some(key)
    })
}

pub(crate) fn apply(options: Surfaces, dir: &str, hidden: bool) {
    PLAYER.with_borrow_mut(|slot| {
        if !options.player {
            *slot = None;
            return;
        }
        if slot.is_none() {
            *slot = Player::create(options, dir);
        }
        let Some(player) = slot else { return };
        if player.options.online != options.online
            || player.options.look.lyrics != options.look.lyrics
        {
            player.permission = Arc::new(());
            player.lyrics = Lyrics::Waiting;
        }
        if player.options.above != options.above && !player.hidden {
            player.window.place_desktop(options.above, false);
        }
        if player.options != options {
            player.draw_at = Some(Instant::now());
        }
        let size_changed = player.options.size != options.size;
        player.options = options;
        if size_changed {
            player.placement.size = preset_percent(options.size);
            player.resize(player.dpi_scale);
            if player.placement.origin.is_some() {
                player.placement_input.save.set(true);
                player.update_placement();
            }
        }
        crate::glass_engine::Layer::apply_style(
            &mut player.glass,
            options.glass,
            player.window.hwnd(),
        );
        if player.hidden != hidden {
            player.hidden = hidden;
            if hidden {
                player.stop();
                if let Some(glass) = &mut player.glass {
                    glass.tick(None);
                }
                macdock_native::win32::show_window(player.window.hwnd(), 0);
            } else {
                let now = Instant::now();
                player.resize_for_dpi();
                player.draw(now);
                player.window.place_desktop(options.above, true);
                player.next_read = now;
                player.draw_at = None;
            }
        }
    });
}

pub(crate) fn reassert_desktop() {
    PLAYER.with_borrow(|slot| {
        if let Some(player) = slot
            .as_ref()
            .filter(|player| !player.hidden && !player.options.above)
        {
            player.window.place_desktop(false, true);
        }
    });
}

pub(crate) fn set_game_pause(paused: bool) {
    PLAYER.with_borrow_mut(|slot| {
        if let Some(player) = slot.as_mut() {
            if paused {
                player.waveform_rx = None;
                player.metering = false;
                player.rx = None;
            } else {
                player.next_read = Instant::now();
            }
        }
    });
}

pub(crate) fn tick() -> Option<u64> {
    PLAYER.with_borrow_mut(|slot| {
        slot.as_mut()
            .filter(|player| !player.hidden)
            .map(Player::tick)
    })
}

pub(crate) fn close() {
    PLAYER.with_borrow_mut(|slot| {
        #[cfg(feature = "test-harness")]
        if let Some(player) = slot.as_ref() {
            if let Some(p) = &player.rest_profile {
                crate::log_error(
                    &player.data_dir.to_string_lossy(),
                    &format!(
                        "reproductor hilo_ui={} hilo_gsmtc={} ticks={} solicitudes={} espera={} repintados={} pintura_us={}",
                        macdock_native::window::current_thread_id(),
                        macdock_native::sys::media_owner_thread_id(),
                        p.ticks,
                        p.requests,
                        p.waiting,
                        p.draws,
                        p.draw_time.as_micros()
                    ),
                );
            }
        }
        *slot = None;
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn dpi_message_resizes_player_canvas_and_input_scale() {
        use super::*;

        let options = Surfaces::from(&Config::default());
        let mut player = Player::create(options, "").unwrap();
        for dpi in [96u16, 120, 144, 96] {
            macdock_native::win32::send_message(player.window.hwnd(), 0x02E0, usize::from(dpi), 0);
            assert_eq!(player.pending_dpi.get(), dpi);
            player.resize_for_dpi();
            let scale = f32::from(dpi) / 96.0;
            let surface = player.window.surface.as_ref().unwrap();
            assert_eq!(player.scale.get(), scale);
            assert_eq!(surface.width(), (WIDTH * scale).round() as i32);
            assert_eq!(surface.height(), (HEIGHT * scale).round() as i32);
            player.draw(Instant::now());
        }
    }

    use super::*;

    #[test]
    fn player_preferences_roundtrip_and_limit_geometry() {
        let cfg = Config::parse(
            "MusicaDisco=0\nMusicaLetras=0\nMusicaArtista=0\nMusicaProgreso=0\n\
             MusicaControles=0\nMusicaEtiquetaMezcla=0\nMusicaEstiloDisco=2\n\
             MusicaAcento=4\nMusicaOpacidad=40\nMusicaRadio=90\n",
        );
        let look = cfg.player_look;
        assert!(!look.disc && !look.lyrics && !look.artist && !look.progress);
        assert!(!look.controls && !look.mix_label);
        assert_eq!(
            (look.disc_style, look.accent, look.opacity, look.radius),
            (2, 4, 80, 40)
        );
        assert_eq!(Config::parse(&cfg.to_ini_text()).player_look, look);
    }

    #[test]
    fn free_player_size_and_position_survive_reopening() {
        let dir = std::env::temp_dir().join(format!("reproductor-posicion-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let data = dir.to_str().unwrap();
        let options = Surfaces::from(&Config::default());
        let mut player = Player::create(options, data).unwrap();
        player
            .placement_input
            .requested
            .set(Some(player.dpi_scale * 1.37));
        player.placement_input.save.set(true);
        player.update_placement();
        let saved = player.placement;
        assert_eq!(saved.size, 137);
        assert!(saved.origin.is_some());
        drop(player);
        let reopened = Player::create(options, data).unwrap();
        assert_eq!(reopened.placement, saved);
        assert_eq!(
            reopened.window.surface.as_ref().unwrap().width(),
            (WIDTH * reopened.scale.get()).round() as i32
        );
        std::fs::remove_file(dir.join("reproductor-posicion.txt")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn player_mix_label_requires_a_live_wave_and_card_corners_stay_clear() {
        let width = WIDTH as i32;
        let height = HEIGHT as i32;
        let surface = macdock_native::LayeredSurface::create(0, width, height).unwrap();
        let canvas = Canvas::from_hdc(surface.dc()).unwrap();
        let wave = [0.25; loopback::WAVE_POINTS];
        let render = |playing, mix_label, with_wave| {
            let track = NowPlaying {
                playing,
                ..Default::default()
            };
            canvas.clear(0, width, height);
            PlayerFrame {
                sample: Some(&track),
                waveform: if with_wave { Some(&wave) } else { None },
                look: PlayerLook {
                    radius: 40,
                    mix_label,
                    ..Default::default()
                },
                ..Default::default()
            }
            .draw(&canvas, 1.0, false);
            macdock_native::capture::bitmap_to_argb(surface.dib_handle())
                .unwrap()
                .2
        };
        let active = render(true, true, true);
        assert_ne!(active, render(true, false, true));
        assert_eq!(render(true, true, false), render(true, false, false));
        assert_eq!(render(false, true, true), render(false, false, true));
        canvas.clear(0, width, height);
        canvas.fill_rounded_rect(
            0xff242424,
            RectF {
                x: 0.0,
                y: 0.0,
                width: WIDTH,
                height: HEIGHT,
            },
            40.0,
        );
        let mask = macdock_native::capture::bitmap_to_argb(surface.dib_handle())
            .unwrap()
            .2;
        for (pixel, base) in active.into_iter().zip(mask) {
            if base >> 24 == 0 {
                assert_eq!(pixel >> 24, 0);
            }
        }
    }

    #[test]
    fn player_size_roundtrips_and_reallocates_without_recreating_the_window() {
        let mut cfg = Config::parse("MusicaVentana=1\n");
        assert_eq!(cfg.musica_tamano, 1);
        apply((&cfg).into(), "", true);
        let current_window = || PLAYER.with_borrow(|slot| slot.as_ref().unwrap().window.hwnd());
        let hwnd = current_window();
        let (_, _, work_w, work_h, dpi_scale) = crate::primary_work();
        for size in [0, 2, 1] {
            cfg.musica_tamano = size;
            assert_eq!(Config::parse(&cfg.to_ini_text()).musica_tamano, size);
            apply((&cfg).into(), "", true);
            assert_eq!(current_window(), hwnd);
            PLAYER.with_borrow(|slot| {
                let player = slot.as_ref().unwrap();
                let scale = fitted_scale(dpi_scale, preset_percent(size), work_w, work_h);
                let surface = player.window.surface.as_ref().unwrap();
                assert_eq!(
                    (surface.width(), surface.height()),
                    (
                        (WIDTH * scale).round() as i32,
                        (HEIGHT * scale).round() as i32,
                    )
                );
                let x = (132.0 * scale).round() as isize;
                let y = (265.0 * scale).round() as isize;
                macdock_native::win32::send_message(hwnd, 0x0202, 0, x | (y << 16));
                assert_eq!(player.command.take(), Some(0xB3));
            });
        }
        close();
        assert_eq!(fitted_scale(1.0, 85, 1920, 1080), 0.85);
        assert_eq!(fitted_scale(1.0, 120, 1920, 1080), 1.20);
        assert!(HEIGHT * fitted_scale(2.0, 120, 640, 480) < 480.0);
    }

    #[test]
    fn repeated_paused_sample_does_not_request_repaint() {
        let paused = NowPlaying {
            key: "pista de prueba".to_string(),
            position: 12.0,
            duration: 60.0,
            ..NowPlaying::default()
        };
        assert!(!track_changed(Some(&paused), Some(&paused.clone())));
        assert!(track_changed(None, Some(&paused)));
        assert!(track_changed(Some(&paused), None));
        let mut changed = paused.clone();
        changed.position += 1.0;
        assert!(track_changed(Some(&paused), Some(&changed)));
        changed.position = paused.position;
        changed.playing = true;
        assert!(track_changed(Some(&paused), Some(&changed)));
    }

    #[test]
    fn idle_player_does_not_schedule_repaints_without_changes() {
        let config = macdock_core::Config::default();
        let mut player = Player::create((&config).into(), "").unwrap();
        player.hidden = false;
        player.next_read = Instant::now() + Duration::from_secs(2);
        assert!(player.tick() > 1000);
        assert!(player.draw_at.is_none());
        player.appearance_changed.set(true);
        player.tick();
        assert!(!player.appearance_changed.get());
        assert!(player.draw_at.is_none());
    }

    #[test]
    fn offscreen_player_reference_geometry() {
        use macdock_native::{capture, LayeredSurface};
        let output = std::env::var_os("MACDOCK_TEST_WIDGET_DIR").map(PathBuf::from);
        if let Some(dir) = &output {
            std::fs::create_dir_all(dir).unwrap();
            assert!(dir.canonicalize().unwrap().starts_with(
                std::env::temp_dir()
                    .join("opencode")
                    .canonicalize()
                    .unwrap()
            ));
        }
        for light in [true, false] {
            for scale in [1.0, 1.25, 1.5] {
                for (state, playing) in [
                    ("vacio", None),
                    ("pausa", Some(false)),
                    ("en-curso", Some(true)),
                ] {
                    let (w, h) = ((WIDTH * scale) as i32, (HEIGHT * scale) as i32);
                    let surface = LayeredSurface::create(0, w, h).unwrap();
                    let track = NowPlaying {
                        title: "Pista de prueba".into(),
                        artist: "Artista de prueba".into(),
                        playing: playing.unwrap_or(false),
                        position: 30.0,
                        duration: 100.0,
                        ..Default::default()
                    };
                    let frame = PlayerFrame {
                        sample: playing.map(|_| &track),
                        waveform: track.playing.then_some(&[0.0; loopback::WAVE_POINTS]),
                        ..Default::default()
                    };
                    {
                        let canvas = Canvas::from_hdc(surface.dc()).unwrap();
                        canvas.clear(0, w, h);
                        frame.draw(&canvas, scale, light);
                    }
                    let (_, _, pixels) = capture::bitmap_to_argb(surface.dib_handle()).unwrap();
                    let radius = 26.0 * scale;
                    for (i, argb) in pixels.iter().copied().enumerate() {
                        let x = (i % w as usize) as f32;
                        let y = (i / w as usize) as f32;
                        let nearest_x = (radius - x - 1.0).max(x - (w as f32 - radius)).max(0.0);
                        let nearest_y = (radius - y - 1.0).max(y - (h as f32 - radius)).max(0.0);
                        if nearest_x.hypot(nearest_y) > radius + 1.0 {
                            assert_eq!(argb >> 24, 0, "Alfa fuera de la tarjeta en ({x}, {y})");
                        }
                    }
                    let pixel = |x: f32, y: f32| {
                        pixels[(y * scale) as usize * w as usize + (x * scale) as usize] & 0xffffff
                    };
                    if playing.is_some() {
                        assert_eq!(pixel(84.0, 84.0), 0x121417);
                        assert_eq!(pixel(72.0, 84.0), 0xd84035);
                        assert_eq!(pixel(84.0, 42.0), 0x121417);
                        assert_eq!(pixel(88.0, 224.0), if light { 0x191919 } else { 0xf5f5f5 });
                    } else {
                        assert_eq!(pixel(84.0, 84.0), if light { 0xfafafa } else { 0x242424 });
                        assert_eq!(pixel(88.0, 224.0), if light { 0xfafafa } else { 0x242424 });
                    }
                    if let Some(dir) = &output {
                        let theme = if light { "claro" } else { "oscuro" };
                        let file = dir.join(format!(
                            "reproductor-{theme}-{}-{state}.bmp",
                            (scale * 100.0) as i32
                        ));
                        std::fs::write(file, capture::encode_bmp_argb(w, h, &pixels)).unwrap();
                    }
                }
            }
        }
    }

    #[test]
    fn button_gaps_and_unavailable_timeline_do_not_fabricate_a_lyric() {
        assert_eq!(click_command(64.0, 265.0), Some(0xB1));
        assert_eq!(click_command(98.0, 265.0), None);
        assert_eq!(click_command(132.0, 265.0), Some(0xB3));
        assert_eq!(click_command(200.0, 265.0), Some(0xB0));
        assert_eq!(click_command(200.0, 295.0), None);
        let lines = Lyrics::Ready(vec![Line {
            at: 2.0,
            text: "Primera línea".into(),
            words: None,
        }]);
        assert_eq!(lines.text(None, false), "La sesión no informa la posición");
        assert_eq!(lines.text(Some(3.0), false), "Primera línea");
    }
}
