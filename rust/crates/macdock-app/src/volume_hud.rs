use macdock_core::Config;
use macdock_native::gdiplus::{Brush, Path, RectF};
use macdock_native::win32;
use macdock_native::window::LayeredWindow;
use macdock_native::{sys, Hwnd};
use macdock_render::canvas::Canvas;
use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

const BASE: usize = 20;
const FADE: Duration = Duration::from_millis(150);

struct View {
    window: LayeredWindow,
    at: (i32, i32),
    expires: Instant,
}

pub(crate) struct Hud {
    owner: Hwnd,
    keys: VecDeque<i32>,
    result: Option<Receiver<Option<(f32, bool)>>>,
    view: Option<View>,
}

impl Hud {
    pub(crate) fn register(owner: Hwnd) -> Option<Self> {
        let hud = Self {
            owner,
            keys: VecDeque::new(),
            result: None,
            view: None,
        };
        for offset in 0..3 {
            if !win32::register_hot_key(owner, (BASE + offset) as i32, 0x4000, 0xAD + offset as u32)
            {
                return None;
            }
        }
        Some(hud)
    }

    pub(crate) fn key(&mut self, id: usize) -> bool {
        let direction = match id {
            BASE => 0,
            21 => -1,
            22 => 1,
            _ => return false,
        };
        self.keys.push_back(direction);
        true
    }

    pub(crate) fn tick(&mut self, cfg: &Config, scale: f32, edge: i32, full_screen: bool) -> bool {
        if let Some(rx) = &self.result {
            match rx.try_recv() {
                Ok(Some((level, muted))) => {
                    self.result = None;
                    if !full_screen && win32::sh_query_user_notification_state() == Some(5) {
                        self.view = show(cfg, scale, edge, level, muted);
                    }
                }
                Ok(None) | Err(TryRecvError::Disconnected) => return false,
                Err(TryRecvError::Empty) => {}
            }
        }
        if self.result.is_none() {
            if let Some(direction) = self.keys.pop_front() {
                self.result = Some(crate::ui_worker::submit(move || {
                    let (volume, muted) = sys::master_volume()?;
                    let (level, mute) = volume_step(volume, muted, direction);
                    if !sys::set_master_volume(level, mute) {
                        return None;
                    }
                    sys::master_volume()
                }));
            }
        }
        if let Some(view) = &self.view {
            let now = Instant::now();
            if full_screen
                || (now >= view.expires && !win32::client_area_animation())
                || now >= view.expires + FADE
            {
                self.view = None;
            } else if now >= view.expires {
                let fraction = now.duration_since(view.expires).as_secs_f32() / FADE.as_secs_f32();
                view.window
                    .present(view.at.0, view.at.1, (255.0 * (1.0 - fraction)) as u8);
            }
        }
        true
    }

    pub(crate) fn wake(&self) -> Option<u64> {
        if self.result.is_some() {
            Some(20)
        } else {
            self.view.as_ref().map(|view| {
                let remaining = view
                    .expires
                    .saturating_duration_since(Instant::now())
                    .as_millis() as u64;
                if remaining == 0 {
                    15
                } else {
                    remaining
                }
            })
        }
    }
}

impl Drop for Hud {
    fn drop(&mut self) {
        for id in BASE..BASE + 3 {
            win32::unregister_hot_key(self.owner, id as i32);
        }
    }
}

fn volume_step(level: f32, muted: bool, direction: i32) -> (f32, Option<bool>) {
    match direction {
        0 => (level, Some(!muted)),
        _ => (
            (level + direction as f32 / 16.0).clamp(0.0, 1.0),
            if muted && direction > 0 {
                Some(false)
            } else {
                None
            },
        ),
    }
}

fn show(cfg: &Config, s: f32, edge: i32, level: f32, muted: bool) -> Option<View> {
    let (left, top, width, height) = crate::primary_bounds();
    let side = (210.0 * s).round() as i32;
    let x = left + ((width - side) / 2).max(0);
    let y = if cfg.volume_hud_position == 1 {
        top + ((height - side) / 2).max(0)
    } else {
        (edge - (216.0 * s).round() as i32).max(top)
    };
    let window = LayeredWindow::create_with_ex(
        "MacDockVolumeHud",
        "Indicador de volumen",
        x,
        y,
        side,
        side,
        0x20,
        Box::new(|_, msg, _, _| (msg == 0x0084).then_some(-1)),
    )?;
    let canvas = Canvas::from_hdc(window.dc()?)?;
    let rect = |x, y, width, height| RectF {
        x: x * s,
        y: y * s,
        width: width * s,
        height: height * s,
    };
    canvas.clear(0, side, side);
    let transparent = macdock_native::registry::read_hkcu_dword(
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "EnableTransparency",
    ) != Some(0);
    for (i, alpha) in [0x0C000000, 0x12000000, 0x1A000000].into_iter().enumerate() {
        let inset = i as f32 * 3.0;
        canvas.fill_rounded_rect(
            alpha,
            rect(inset, 4.0 + inset, 210.0 - 2.0 * inset, 206.0 - 2.0 * inset),
            (41.0 - inset) * s,
        );
    }
    canvas.fill_rounded_rect(
        if transparent { 0xE0202022 } else { 0xFF202022 },
        rect(10.0, 10.0, 190.0, 190.0),
        34.0 * s,
    );
    let border = canvas.rounded_rect_path(rect(11.0, 11.0, 188.0, 188.0), 33.0 * s)?;
    canvas.stroke_path(&border, 0x14FFFFFF, s);
    let speaker = Path::new()?;
    let points = [
        (68.0, 84.0),
        (82.0, 84.0),
        (101.0, 69.0),
        (104.0, 71.0),
        (104.0, 116.0),
        (101.0, 119.0),
        (82.0, 104.0),
        (68.0, 104.0),
        (65.0, 101.0),
        (65.0, 87.0),
    ];
    for pair in points.windows(2) {
        let [(x0, y0), (x1, y1)] = [pair[0], pair[1]];
        speaker.add_line_f(x0 * s, y0 * s, x1 * s, y1 * s);
    }
    speaker.close_figure();
    let ink = 0xFFD8D8E6;
    canvas.fill_path(&speaker, ink);
    let px = |value: f32| (value * s).round() as i32;
    if muted {
        canvas.draw_line(ink, 4.0 * s, px(65.0), px(66.0), px(134.0), px(122.0));
    } else {
        for i in 0..(level * 3.0).ceil() as i32 {
            let radius = (18 + i * 13) as f32;
            canvas.draw_arc(
                ink,
                4.0 * s,
                px(109.0 - radius),
                px(94.0 - radius),
                px(2.0 * radius),
                px(2.0 * radius),
                -50.0,
                100.0,
            );
        }
    }
    let track = canvas.rounded_rect_path(rect(29.0, 165.0, 152.0, 8.0), 4.0 * s)?;
    canvas.fill_path(&track, 0xA8080C19);
    let g = canvas.graphics();
    let saved = g.save();
    g.set_clip_path(&track, true);
    let filled = Brush::solid(0xFFD7DCE8)?;
    let empty = Brush::solid(0x567787A4)?;
    if cfg.volume_hud_style == 0 {
        let active = if muted {
            0
        } else {
            (level * 16.0 - 0.0001).ceil() as i32
        };
        for i in 0..16 {
            let brush = if i < active { &filled } else { &empty };
            g.fill_rectangle_f(
                brush,
                (29.0 + i as f32 * 9.5) * s,
                165.0 * s,
                8.0 * s,
                8.0 * s,
            );
        }
    } else if !muted && level > 0.0 {
        g.fill_rectangle_f(&filled, 29.0 * s, 165.0 * s, 152.0 * level * s, 8.0 * s);
    }
    g.restore(saved);
    if !window.present(x, y, 255) {
        return None;
    }
    window.show_no_activate();
    Some(View {
        window,
        at: (x, y),
        expires: Instant::now() + Duration::from_millis(cfg.volume_hud_duration_ms as u64),
    })
}

#[cfg(test)]
#[test]
fn volume_keys_follow_csharp_steps_and_mute_rules() {
    assert_eq!(volume_step(0.5, false, 0), (0.5, Some(true)));
    assert_eq!(volume_step(0.5, true, 1), (0.5625, Some(false)));
    assert_eq!(volume_step(0.5, true, -1), (0.4375, None));
    assert_eq!(volume_step(1.0, false, 1), (1.0, None));
    assert_eq!(volume_step(0.0, false, -1), (0.0, None));
}
