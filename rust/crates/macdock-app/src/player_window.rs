use crate::island_window::{cover_glow_color, lyric_at, PeakMeter};
use macdock_core::Config;
use macdock_media::lyrics::{Line, LyricsCache, WinHttpLyricsFetcher};
use macdock_native::gdiplus::{BitmapImage, RectF};
use macdock_native::sys::NowPlaying;
use macdock_native::window::LayeredWindow;
use macdock_render::canvas::{Canvas, FontKind};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Surfaces {
    pub island: bool,
    pub center: bool,
    pub player: bool,
    pub visualizer: bool,
    pub online: bool,
    pub glass: macdock_core::glass::Optics,
}

impl From<&Config> for Surfaces {
    fn from(cfg: &Config) -> Self {
        Self {
            island: cfg.isla_media,
            center: cfg.musica_centro,
            player: cfg.musica_ventana,
            visualizer: cfg.musica_visualizador,
            online: cfg.musica_letras_en_linea,
            glass: crate::glass_engine::optics(cfg, macdock_core::glass::Surface::Player),
        }
    }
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

struct Player {
    canvas: Canvas,
    window: LayeredWindow,
    command: Rc<Cell<Option<u8>>>,
    scale: f32,
    sampled_at: Instant,
    next_read: Instant,
    draw_at: Instant,
    sample: Option<NowPlaying>,
    rx: Option<mpsc::Receiver<Option<NowPlaying>>>,
    art: Option<BitmapImage>,
    accent: u32,
    lyrics: Lyrics,
    permission: Arc<()>,
    data_dir: PathBuf,
    meter: PeakMeter,
    metering: bool,
    options: Surfaces,
    hidden: bool,
    glass: Option<Box<crate::glass_engine::Layer>>,
}

impl Player {
    fn create(options: Surfaces, data_dir: &str) -> Option<Self> {
        let (left, top, work_w, work_h, s) = crate::primary_work();
        let scale = s.min(work_w as f32 / 360.0).min(work_h as f32 / 210.0);
        let (w, h) = (
            (336.0 * scale).round() as i32,
            (186.0 * scale).round() as i32,
        );
        let x = left + work_w - w - (12.0 * scale) as i32;
        let y = top + (32.0 * scale) as i32;
        let command = Rc::new(Cell::new(None));
        let input = Rc::clone(&command);
        let window = LayeredWindow::create(
            "MacDockPlayer",
            "Reproductor de MacDock",
            x,
            y,
            w,
            h,
            Box::new(move |hwnd, msg, key, l| match msg {
                0x0010 => Some(0),
                0x0084 => {
                    let sy = (l >> 16) as i16 as i32;
                    macdock_native::win32::get_window_rect(hwnd)
                        .filter(|r| sy < r.top + (26.0 * scale) as i32)
                        .map(|_| 2)
                }
                0x0202 => {
                    let x = f32::from(l as i16) / scale;
                    let y = f32::from((l >> 16) as i16) / scale;
                    if let Some(key) = click_command(x, y) {
                        input.set(Some(key));
                        macdock_native::window::activate_window(hwnd);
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
        window.show_no_activate();
        let now = Instant::now();
        Some(Self {
            window,
            canvas,
            command,
            scale,
            sampled_at: now,
            next_read: now,
            draw_at: now,
            sample: None,
            rx: None,
            art: None,
            accent: 0,
            lyrics: Lyrics::Waiting,
            permission: Arc::new(()),
            data_dir: data_dir.into(),
            meter: PeakMeter::new(),
            metering: false,
            options,
            hidden: false,
            glass: None,
        })
    }

    fn stop(&mut self) {
        self.meter.stop();
        self.metering = false;
        self.rx = None;
        self.permission = Arc::new(());
        self.lyrics = Lyrics::Waiting;
    }

    fn tick(&mut self) -> u64 {
        if self.hidden {
            return 1000;
        }
        let now = Instant::now();
        if let Some(glass) = &mut self.glass {
            if glass.tick(macdock_native::win32::get_window_rect(self.window.hwnd())) {
                self.draw_at = now;
            }
        }
        if let Some(key) = self.command.take() {
            if self.sample.is_some() {
                macdock_native::sys::media_key(&[key]);
                self.next_read = now;
            }
        }
        if let Some(rx) = &self.rx {
            match rx.try_recv() {
                Ok(track) => {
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
                    self.draw_at = now;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.rx = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if self.rx.is_none() && now >= self.next_read {
            self.rx = Some(crate::ui_worker::submit(macdock_native::sys::now_playing));
            self.next_read = now + Duration::from_secs(2);
        }
        if let Lyrics::Loading(rx) = &self.lyrics {
            match rx.try_recv() {
                Ok(lines) if !lines.is_empty() => self.lyrics = Lyrics::Ready(lines),
                Ok(_) | Err(mpsc::TryRecvError::Disconnected) => self.lyrics = Lyrics::Missing,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(track) = &self.sample {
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
        let metering = playing && self.options.visualizer;
        if metering != self.metering {
            if metering {
                self.meter.start()
            } else {
                self.meter.stop()
            }
            self.metering = metering;
        }
        let delay = if metering {
            50
        } else if playing || self.rx.is_some() || matches!(self.lyrics, Lyrics::Loading(_)) {
            150
        } else {
            500
        };
        if now >= self.draw_at {
            self.draw(now);
            self.draw_at = now + Duration::from_millis(delay);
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
        let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
        let s = self.scale;
        let r = |x, y, width, height| RectF {
            x: x * s,
            y: y * s,
            width: width * s,
            height: height * s,
        };
        let light = macdock_native::registry::system_uses_light_theme();
        let ink = if light { 0xFF191919 } else { 0xFFF5F5F5 };
        let bg = if light { 0xFFFAFAFA } else { 0xFF242424 };
        let c = &self.canvas;
        c.clear(0, w, h);
        c.fill_rounded_rect(bg, r(0.0, 0.0, 336.0, 186.0), 18.0 * s);
        if let Some(glass) = &self.glass {
            glass.draw(c, r(0.0, 0.0, 336.0, 186.0), 18.0 * s, bg);
        }
        c.fill_rounded_rect(self.accent, r(10.0, 26.0, 68.0, 68.0), 13.0 * s);
        if let Some(art) = &self.art {
            c.draw_image_rect_f(art, r(14.0, 30.0, 60.0, 60.0));
        }
        c.draw_text(
            "Reproductor",
            FontKind::Medium,
            12.0 * s,
            r(14.0, 4.0, 308.0, 19.0),
            ink,
            false,
        );
        let (title, artist) = self
            .sample
            .as_ref()
            .map(|t| (t.title.as_str(), t.artist.as_str()))
            .unwrap_or(("No hay reproducción", ""));
        for (text, size, y) in [(title, 16.0, 34.0), (artist, 13.0, 58.0)] {
            c.draw_text_named_default(
                text,
                "Segoe UI",
                size * s,
                r(88.0, y, 230.0, 23.0),
                ink,
                false,
                false,
                true,
            );
        }
        let mut position = None;
        if let Some(track) = &self.sample {
            let mut time = track.clone();
            time.advance(now.duration_since(self.sampled_at));
            if time.position >= 0.0 && time.duration > 0.0 {
                position = Some(time.position);
                c.fill_rect_f(0x55888888, 14.0 * s, 101.0 * s, 308.0 * s, 3.0 * s);
                c.fill_rect_f(
                    ink,
                    14.0 * s,
                    101.0 * s,
                    308.0 * s * (time.position / time.duration) as f32,
                    3.0 * s,
                );
            }
            for (n, label) in [
                "Anterior",
                if track.playing { "Pausa" } else { "Reproducir" },
                "Siguiente",
            ]
            .into_iter()
            .enumerate()
            {
                let button = r(14.0 + n as f32 * 104.0, 111.0, 100.0, 32.0);
                c.stroke_rounded_rect(ink, s, button, 8.0 * s);
                c.draw_text(label, FontKind::Medium, 13.0 * s, button, ink, true);
            }
            c.draw_text(
                self.lyrics.text(position, self.options.online),
                FontKind::Medium,
                12.0 * s,
                r(14.0, 148.0, 308.0, 32.0),
                ink,
                true,
            );
        }
        if self.metering {
            let peak = self.meter.peak().sqrt().clamp(0.0, 1.0) * 15.0;
            for (n, coefficient) in [0.55, 0.9, 0.65, 1.0, 0.4].into_iter().enumerate() {
                let height = (peak * coefficient).max(2.0);
                c.fill_rect_f(
                    ink,
                    (293.0 + n as f32 * 5.0) * s,
                    (23.0 - height) * s,
                    3.0 * s,
                    height * s,
                );
            }
        }
        self.window.present(rect.left, rect.top, 255);
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.meter.stop();
    }
}

fn click_command(x: f32, y: f32) -> Option<u8> {
    if !(111.0..143.0).contains(&y) {
        return None;
    }
    [0xB1, 0xB3, 0xB0]
        .into_iter()
        .enumerate()
        .find_map(|(index, key)| {
            let left = 14.0 + index as f32 * 104.0;
            (left..left + 100.0).contains(&x).then_some(key)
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
        if player.options.online != options.online {
            player.permission = Arc::new(());
            player.lyrics = Lyrics::Waiting;
        }
        player.options = options;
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
                player.window.show_no_activate();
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
    PLAYER.with_borrow_mut(|slot| *slot = None);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_gaps_and_unavailable_timeline_do_not_fabricate_a_lyric() {
        assert_eq!(click_command(35.0, 125.0), Some(0xB1));
        assert_eq!(click_command(115.0, 125.0), None);
        assert_eq!(click_command(170.0, 125.0), Some(0xB3));
        assert_eq!(click_command(225.0, 124.0), Some(0xB0));
        assert_eq!(click_command(225.0, 144.0), None);
        let lines = Lyrics::Ready(vec![Line {
            at: 2.0,
            text: "Primera línea".into(),
            words: None,
        }]);
        assert_eq!(lines.text(None, false), "La sesión no informa la posición");
        assert_eq!(lines.text(Some(3.0), false), "Primera línea");
    }
}
