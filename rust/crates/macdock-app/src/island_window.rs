//! Ventana de la Isla dinámica (Ola B): cápsula compacta con ojos o
//! reloj, expansión con resorte (rigidez 520, subpasos de 8 ms), paneles
//! Música/Dispositivos/Hoy/Sistema con fundido direccional de 240 ms,
//! carátula con asentado de escala y ecualizador. Sin `unsafe`.

use crate::anim_engine::now_ms;
use macdock_battery::ring::draw_ring;
use macdock_battery::PeripheralEntry;
use macdock_core::Config;
use macdock_island::model::{
    dimensions, place_bounds, progress, spring, spring_steps, weather_condition, BlinkMachine,
    IslandEyes, IslandPanel, IslandStyle, PanelNav, PANEL_TITLES,
};
use macdock_native::gdiplus::RectF;
use macdock_native::window::{pump_for, LayeredWindow};
use macdock_native::{capture, win32};
use macdock_render::canvas::{Canvas, FontKind};
use std::cell::RefCell;
use std::rc::Rc;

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
        if closed >= 0.92 {
            canvas.fill_rect(
                color,
                (cx - eye_w / 2.0) as i32,
                (center_y - h / 2.0) as i32,
                eye_w as i32,
                h as i32,
            );
        } else {
            canvas.fill_ellipse(
                color,
                (cx - eye_w / 2.0) as i32,
                (center_y - h / 2.0) as i32,
                eye_w as i32,
                h as i32,
            );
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
pub struct IslandUi {
    toggle: bool,
    wheel: i32,
}

pub struct IslandRuntime {
    window: LayeredWindow,
    canvas: Canvas,
    style: IslandStyle,
    scale: f32,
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
    nav: PanelNav,
    fade_from: Option<(Vec<u32>, i32, i32)>,
    fade_start: i64,
    fade_dir: i32,
    last_frame_ms: i64,
    last_draw_ms: i64,
    stats: macdock_render::FrameStats,
    // Datos de la prueba
    track_pos: f64,
    peripherals: Vec<PeripheralEntry>,
    weather: Option<(i32, i32)>,
    cpu_prev: Option<(u64, u64, u64)>,
    cpu_text: String,
    ui: Rc<RefCell<IslandUi>>,
    last_input_ms: i64,
}

impl IslandRuntime {
    fn target_rect(&self) -> (f32, f32, f32, f32, f32) {
        if self.expanded_flag {
            (
                self.expanded.0 as f32,
                self.expanded.1 as f32,
                self.expanded.2 as f32,
                self.expanded.3 as f32,
                26.0 * self.scale,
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
        RectF {
            x: self.x - self.motion.0 as f32,
            y: self.y - self.motion.1 as f32,
            width: self.w.max(2.0),
            height: self.h.max(2.0),
        }
    }

    fn draw(&mut self, now: i64) {
        let pal = palette(&self.style);
        let s = self.scale;
        let boxr = self.box_rel();
        self.canvas.clear(0, self.motion.2, self.motion.3);
        draw_capsule(&self.canvas, boxr, self.radius, &self.style);
        if !self.expanded_flag {
            if self.style.clock {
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
                    &self.blink.eyes,
                );
            }
            if let Some((temp, code)) = self.weather {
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
        // Fundido direccional: la copia saliente se desliza encima.
        if self.fade_from.is_some() {
            let p = macdock_dock::animations::ease_in_out(progress(self.fade_start, now, 0.24));
            if p < 1.0 {
                if let Some((pixels, fw, fh)) = self.fade_from.clone() {
                    if let Some(img) =
                        macdock_native::gdiplus::BitmapImage::from_argb_pixels(fw, fh, &pixels)
                    {
                        let dx = (-self.fade_dir as f32 * p * boxr.width * 0.35) as i32;
                        self.canvas.graphics().draw_image_full(
                            &img,
                            (
                                boxr.x as i32 + dx,
                                boxr.y as i32,
                                boxr.width as i32,
                                boxr.height as i32,
                            ),
                        );
                    }
                }
            }
        }
        self.window.present(self.motion.0, self.motion.1, 255);
    }

    fn draw_expanded(&mut self, boxr: RectF, now: i64) {
        let s = self.scale;
        let pal = palette(&self.style);
        let header_h = (26.0 * s).min(boxr.height);
        let header = RectF {
            height: header_h,
            ..boxr
        };
        // Ecualizador si suena música; si no, ojos en la cabecera.
        if self.nav.current == IslandPanel::Music {
            let t = now as f64 / 1000.0;
            for i in 0..5 {
                let bh = header_h
                    * (0.25 + 0.65 * (0.5 + 0.5 * (t * 6.0 + i as f64 * 1.3).sin())) as f32;
                let bx = header.x + header_h * 0.65 + i as f32 * header_h * 0.22;
                self.canvas.fill_rounded_rect(
                    pal.text,
                    RectF {
                        x: bx,
                        y: header.y + (header_h - bh) / 2.0,
                        width: header_h * 0.10,
                        height: bh,
                    },
                    header_h * 0.05,
                );
            }
        } else {
            draw_eyes(
                &self.canvas,
                (header.x, header.y, header.width, header.height),
                &self.style,
                &self.blink.eyes,
            );
        }
        // Título del panel a la izquierda de la cabecera (tras los ojos se dibuja encima en Música).
        let title = PANEL_TITLES[self.nav.current.index()];
        self.canvas.draw_text(
            title,
            FontKind::SemiBold,
            11.0 * s,
            RectF {
                x: header.x + 10.0 * s,
                y: header.y,
                width: 120.0 * s,
                height: header.height,
            },
            pal.muted,
            false,
        );
        let content = RectF {
            x: boxr.x,
            y: header.y + header.height,
            width: boxr.width,
            height: (boxr.y + boxr.height) - (header.y + header.height),
        };
        match self.nav.current {
            IslandPanel::Music => self.draw_music(content),
            IslandPanel::Devices => self.draw_devices(content),
            IslandPanel::Today => self.draw_today(content),
            IslandPanel::System => self.draw_system(content),
        }
    }

    fn draw_music(&mut self, content: RectF) {
        let s = self.scale;
        let pal = palette(&self.style);
        let gutter = 14.0 * s;
        let cover = (content.height * 0.62).min(64.0 * s);
        let cx = content.x + gutter;
        let cy = content.y + (content.height - cover) / 2.0;
        self.canvas.fill_rect_gradient_v(
            cx as i32,
            cy as i32,
            cover as i32,
            cover as i32,
            0xFF0A84FF,
            0xFF5E5CE6,
        );
        self.canvas.stroke_rounded_rect(
            pal.edge,
            1.0,
            RectF {
                x: cx,
                y: cy,
                width: cover,
                height: cover,
            },
            8.0 * s,
        );
        let tx = cx + cover + 12.0 * s;
        self.canvas.draw_text(
            "Canción de prueba",
            FontKind::SemiBold,
            14.0 * s,
            RectF {
                x: tx,
                y: content.y + 8.0 * s,
                width: content.width - cover - 30.0 * s,
                height: 20.0 * s,
            },
            pal.text,
            false,
        );
        self.canvas.draw_text(
            "Artista de prueba",
            FontKind::Regular,
            12.0 * s,
            RectF {
                x: tx,
                y: content.y + 30.0 * s,
                width: content.width - cover - 30.0 * s,
                height: 18.0 * s,
            },
            pal.muted,
            false,
        );
        // Progreso
        let bar_y = content.y + content.height - 34.0 * s;
        self.canvas.fill_rounded_rect(
            pal.track,
            RectF {
                x: tx,
                y: bar_y,
                width: content.width - cover - 30.0 * s,
                height: 4.0 * s,
            },
            2.0 * s,
        );
        let frac = ((self.track_pos / 213.0) % 1.0) as f32;
        self.canvas.fill_rounded_rect(
            pal.text,
            RectF {
                x: tx,
                y: bar_y,
                width: (content.width - cover - 30.0 * s) * frac,
                height: 4.0 * s,
            },
            2.0 * s,
        );
        // Controles: anterior / play-pausa / siguiente (triángulos y barras).
        let midx = content.x + content.width / 2.0;
        let midy = content.y + content.height - 16.0 * s;
        let r = 7.0 * s;
        for (dx, kind) in [(-34.0 * s, 0), (0.0, 1), (34.0 * s, 2)] {
            let cxp = midx + dx;
            if kind == 1 {
                self.canvas.fill_rect(
                    pal.text,
                    (cxp - r * 0.8) as i32,
                    (midy - r) as i32,
                    (r * 0.6) as i32,
                    (r * 2.0) as i32,
                );
                self.canvas.fill_rect(
                    pal.text,
                    (cxp + r * 0.2) as i32,
                    (midy - r) as i32,
                    (r * 0.6) as i32,
                    (r * 2.0) as i32,
                );
            } else {
                let dir = if kind == 0 { -1.0 } else { 1.0 };
                let path = macdock_native::gdiplus::Path::new();
                if let Some(path) = path {
                    let pts = [
                        macdock_native::gdiplus::PointF {
                            x: cxp - dir * r,
                            y: midy - r,
                        },
                        macdock_native::gdiplus::PointF {
                            x: cxp - dir * r,
                            y: midy + r,
                        },
                        macdock_native::gdiplus::PointF {
                            x: cxp + dir * r,
                            y: midy,
                        },
                    ];
                    path.add_polygon_f(&pts);
                    self.canvas.fill_path(&path, pal.text);
                }
            }
        }
    }

    fn draw_today(&self, content: RectF) {
        let s = self.scale;
        let pal = palette(&self.style);
        let (year, month, day, dow, hh, mm, _) = win32::local_time();
        let month_name = MONTHS
            .get((month as usize).saturating_sub(1))
            .copied()
            .unwrap_or("");
        let weekday = WEEKDAYS.get(dow as usize).copied().unwrap_or("");
        self.canvas.draw_text(
            &format!("{weekday}, {day} de {month_name} de {year}"),
            FontKind::Regular,
            12.0 * s,
            RectF {
                x: content.x + 14.0 * s,
                y: content.y + 8.0 * s,
                width: content.width - 28.0 * s,
                height: 18.0 * s,
            },
            pal.muted,
            false,
        );
        self.canvas.draw_text(
            &format!("{hh:02}:{mm:02}"),
            FontKind::SemiBold,
            30.0 * s,
            RectF {
                x: content.x + 14.0 * s,
                y: content.y + 28.0 * s,
                width: content.width - 28.0 * s,
                height: 38.0 * s,
            },
            pal.text,
            false,
        );
        if let Some((temp, code)) = self.weather {
            let cy = content.y + content.height - 22.0 * s;
            draw_weather_glyph(&self.canvas, content.x + 24.0 * s, cy, 11.0 * s, code, &pal);
            self.canvas.draw_text(
                &format!("{temp}°  {}", weather_condition(code)),
                FontKind::Regular,
                13.0 * s,
                RectF {
                    x: content.x + 44.0 * s,
                    y: cy - 10.0 * s,
                    width: content.width - 60.0 * s,
                    height: 20.0 * s,
                },
                pal.muted,
                false,
            );
        }
    }

    fn draw_system(&mut self, content: RectF) {
        let s = self.scale;
        let pal = palette(&self.style);
        // CPU por delta de GetSystemTimes, RAM por GlobalMemoryStatusEx.
        let cpu = if let Some((idle, kernel, user)) = win32::system_times() {
            let total = kernel + user;
            let txt = if let Some((pi, pt, _)) = self.cpu_prev {
                let dt = (total - pt) as f64;
                let di = (idle - pi) as f64;
                if dt > 0.0 {
                    format!("{:.0} %", ((dt - di) / dt * 100.0).clamp(0.0, 100.0))
                } else {
                    "—".into()
                }
            } else {
                "—".into()
            };
            self.cpu_prev = Some((idle, total, kernel));
            txt
        } else {
            "—".into()
        };
        self.cpu_text = cpu;
        let ram = win32::memory_status()
            .map(|m| {
                if m.total_phys() > 0 {
                    format!(
                        "{:.0} %",
                        (1.0 - m.avail_phys() as f64 / m.total_phys() as f64) * 100.0
                    )
                } else {
                    "—".into()
                }
            })
            .unwrap_or_else(|| "—".into());
        let _ = ram.clone();
        let batt = macdock_native::sys::system_battery()
            .and_then(|(pct, charging, present)| {
                if present && pct >= 0 {
                    Some(format!(
                        "{pct} %{}",
                        if charging { " · Cargando" } else { "" }
                    ))
                } else {
                    None
                }
            })
            .unwrap_or_else(|| "—".into());
        let values = [
            ("CPU", self.cpu_text.clone()),
            ("RAM", ram),
            ("Batería", batt),
        ];
        let col_w = content.width / 3.0;
        for (i, (label, value)) in values.iter().enumerate() {
            let x = content.x + i as f32 * col_w;
            self.canvas.draw_text(
                label,
                FontKind::Regular,
                11.0 * s,
                RectF {
                    x,
                    y: content.y + 16.0 * s,
                    width: col_w,
                    height: 21.0 * s,
                },
                pal.muted,
                true,
            );
            self.canvas.draw_text(
                value,
                FontKind::SemiBold,
                17.0 * s,
                RectF {
                    x,
                    y: content.y + 39.0 * s,
                    width: col_w,
                    height: 40.0 * s,
                },
                pal.text,
                true,
            );
        }
    }

    fn draw_devices(&self, content: RectF) {
        let s = self.scale;
        let pal = palette(&self.style);
        let now = now_ms();
        let margin = 14.0 * s;
        let cols = 4;
        let cell = (content.width - margin * 2.0) / cols as f32;
        let ring = (cell - 4.0 * s).min(content.height - 30.0 * s).max(8.0);
        for (i, entry) in self.peripherals.iter().take(4).enumerate() {
            let cx = content.x + margin + i as f32 * cell;
            draw_ring(
                &self.canvas,
                cx + (cell - ring) / 2.0,
                content.y + 6.0 * s,
                ring,
                entry,
                now,
                self.style.light,
                self.style.eyes,
                0,
                false,
            );
            let ty = content.y + 6.0 * s + ring + 2.0 * s;
            self.canvas.draw_text(
                &entry.name,
                FontKind::SemiBold,
                11.0 * s,
                RectF {
                    x: cx,
                    y: ty,
                    width: cell,
                    height: 15.0 * s,
                },
                pal.text,
                true,
            );
            self.canvas.draw_text(
                &entry.status_text(now, true),
                FontKind::Regular,
                10.0 * s,
                RectF {
                    x: cx,
                    y: ty + 15.0 * s,
                    width: cell,
                    height: 14.0 * s,
                },
                pal.muted,
                true,
            );
            let _ = pal.track;
        }
        if self.peripherals.is_empty() {
            self.canvas.draw_text(
                "Sin periféricos",
                FontKind::Regular,
                12.0 * s,
                RectF {
                    height: content.height,
                    ..content
                },
                pal.muted,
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

    /// Ms máximos a bloquear esperando mensaje sin perder animación,
    /// parpadeo, reloj o auto-contracción; None = bloquear sin plazo.
    pub fn wake_ms(&self) -> Option<u64> {
        if !self.settled() || self.nav.fading {
            return Some(16);
        }
        if self.expanded_flag {
            if self.nav.current == IslandPanel::Music {
                return Some(16); // ecualizador
            }
            if self.style.auto_contract {
                return Some(250);
            }
            return None;
        }
        if self.style.clock {
            Some(1000)
        } else if self.style.blink {
            Some(250)
        } else {
            None
        }
    }

    /// `--trim`: soltar la captura retenida del fundido.
    pub fn trim(&mut self) {
        self.fade_from = None;
    }

    pub fn destroy(&mut self) {
        self.window.destroy();
    }

    /// Un paso del runtime: consume clic/rueda, resorte, parpadeo,
    /// fundido y dibuja (máx. cada 16 ms). Lo llaman el bucle del Dock
    /// (runtime real) y el arnés de prueba.
    pub fn tick(&mut self) {
        let now = now_ms();
        let (toggle, wheel) = {
            let mut u = self.ui.borrow_mut();
            let v = (u.toggle, u.wheel);
            u.toggle = false;
            u.wheel = 0;
            v
        };
        if toggle {
            if self.expanded_flag {
                self.expanded_flag = false;
            } else if self
                .nav
                .count(false, !self.peripherals.is_empty(), &self.style)
                > 0
            {
                self.expanded_flag = true;
                if self.style.forget_panel {
                    self.nav.current = IslandPanel::Music;
                    if !self.nav.available(
                        IslandPanel::Music,
                        false,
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
        if wheel != 0 {
            self.last_input_ms = now;
            let dir = wheel.signum();
            if self.expanded_flag {
                if let Some((_from, to)) =
                    self.nav
                        .switch(dir, false, !self.peripherals.is_empty(), &self.style)
                {
                    self.begin_fade_to(to, dir);
                }
            }
        }
        if self.expanded_flag
            && self.style.auto_contract
            && self.style.auto_contract_seconds > 0
            && now - self.last_input_ms > self.style.auto_contract_seconds as i64 * 1000
        {
            self.expanded_flag = false;
        }
        if !self.settled() {
            self.advance_spring(now);
        }
        self.blink
            .tick(now, true, self.style.blink, !self.expanded_flag, 0.3);
        if self.nav.fading && progress(self.fade_start, now, 0.24) >= 1.0 {
            let _ = self
                .nav
                .fade_done(self.nav.current == IslandPanel::Music, true, &self.style);
            self.fade_from = None;
            self.nav.fading = false;
        }
        if now - self.last_draw_ms >= 16 {
            let started = std::time::Instant::now();
            if self.expanded_flag && self.nav.current == IslandPanel::Music {
                self.track_pos += 0.016;
            }
            self.draw(now);
            self.stats.push(started.elapsed().as_secs_f64() * 1000.0);
            self.last_draw_ms = now;
        }
    }

    fn begin_fade_to(&mut self, target: IslandPanel, dir: i32) {
        if let Some(surf) = self.window.surface.as_ref() {
            if let Some((w, h, pixels)) = capture::bitmap_to_argb(surf.dib_handle()) {
                self.fade_from = Some((pixels, w, h));
            }
        }
        self.nav.current = target;
        self.nav.fading = true;
        self.fade_dir = dir;
        self.fade_start = now_ms();
    }
}

/// Isla del runtime real (Ola B): cápsula compacta visible junto al Dock;
/// clic = expandir/contraer, rueda = cambiar de panel, auto-contracción
/// según `IslaAutoContraer`. Sin pista GSMTC todavía (Ola H): el panel
/// Música no se ofrece en runtime y Hoy/Sistema/Dispositivos son reales.
pub fn create_runtime(
    cfg: &Config,
    scale: f32,
    light: bool,
    work: (i32, i32, i32, i32),
    peripherals: Vec<PeripheralEntry>,
    weather: Option<(i32, i32)>,
) -> Option<IslandRuntime> {
    let style = IslandStyle::from_config(cfg, light, scale);
    let rest = dimensions(&style, scale);
    let (compact, expanded, motion) = place_bounds(&style, scale, work, false, 0, false, rest);
    let ui = Rc::new(RefCell::new(IslandUi {
        toggle: false,
        wheel: 0,
    }));
    let ui_handler = ui.clone();
    let window = LayeredWindow::create(
        "MacDockIsland",
        "Isla dinámica",
        motion.0,
        motion.1,
        motion.2,
        motion.3,
        Box::new(move |_hwnd, msg, w, _l| match msg {
            0x0202 => {
                // WM_LBUTTONUP
                ui_handler.borrow_mut().toggle = true;
                Some(0)
            }
            0x020A => {
                // WM_MOUSEWHEEL
                let d = ((w >> 16) & 0xFFFF) as i16 as i32;
                ui_handler.borrow_mut().wheel += d.signum();
                Some(0)
            }
            _ => None,
        }),
    )?;
    let dc = window.dc()?;
    let canvas = Canvas::from_hdc(dc)?;
    let mut nav = PanelNav::default();
    nav.current = nav.current_available(false, !peripherals.is_empty(), &style);
    let mut blink = BlinkMachine::default();
    if style.blink && !style.clock {
        blink.arm(now_ms(), 3000);
    }
    let mut rt = IslandRuntime {
        window,
        canvas,
        style,
        scale,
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
        nav,
        fade_from: None,
        fade_start: 0,
        fade_dir: 0,
        last_frame_ms: now_ms(),
        last_draw_ms: 0,
        stats: macdock_render::FrameStats::default(),
        track_pos: 42.0,
        peripherals,
        weather,
        cpu_prev: None,
        cpu_text: "—".into(),
        ui,
        last_input_ms: now_ms(),
    };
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
pub fn run_island_test(data_dir: &str) -> i32 {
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
        window,
        canvas,
        style,
        scale,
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
        nav: PanelNav::default(),
        fade_from: None,
        fade_start: 0,
        fade_dir: 0,
        last_frame_ms: now_ms(),
        last_draw_ms: 0,
        stats: macdock_render::FrameStats::default(),
        track_pos: 42.0,
        peripherals: synthetic_peripherals(now_ms()),
        weather,
        cpu_prev: None,
        cpu_text: "—".into(),
        ui: Rc::new(RefCell::new(IslandUi {
            toggle: false,
            wheel: 0,
        })),
        last_input_ms: now_ms(),
    };
    rt.nav.current = IslandPanel::Music;
    rt.blink.arm(now_ms(), 250);
    rt.window.show_no_activate();
    let dir = std::path::Path::new(data_dir);
    let mut captures: Vec<String> = Vec::new();
    let tick_draw = |rt: &mut IslandRuntime| {
        rt.tick();
    };

    // 1) Compacta con parpadeo.
    let t0 = std::time::Instant::now();
    while t0.elapsed().as_millis() < 700 {
        pump_for(2, &mut || tick_draw(&mut rt));
    }
    captures.push(capture_named(&rt, dir, "isla-compacta.bmp"));
    // 2) Expansión con resorte a Música.
    rt.expanded_flag = true;
    let t0 = std::time::Instant::now();
    while t0.elapsed().as_millis() < 2500 {
        pump_for(2, &mut || tick_draw(&mut rt));
        let (tx, _ty, tw, _th, _) = rt.target_rect();
        if (rt.x - tx).abs() < 0.01 && (rt.w - tw).abs() < 0.01 && rt.vx.abs() < 0.01 {
            break;
        }
    }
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
        if !rt.nav.fading && rt.fade_from.is_none() {
            break;
        }
    }
    captures.push(capture_named(&rt, dir, "isla-sistema.bmp"));
    // 4) Dispositivos (anillos).
    rt.begin_fade_to(IslandPanel::Devices, -1);
    let t0 = std::time::Instant::now();
    while t0.elapsed().as_millis() < 1200 && rt.nav.fading {
        pump_for(2, &mut || tick_draw(&mut rt));
    }
    rt.nav.fading = false;
    rt.fade_from = None;
    rt.draw(now_ms());
    pump_for(60, &mut || {});
    captures.push(capture_named(&rt, dir, "isla-dispositivos.bmp"));
    // 5) Contracción.
    rt.expanded_flag = false;
    let t0 = std::time::Instant::now();
    while t0.elapsed().as_millis() < 2500 {
        pump_for(2, &mut || tick_draw(&mut rt));
        let (tx, _ty, tw, _th, _) = rt.target_rect();
        if (rt.x - tx).abs() < 0.01 && (rt.w - tw).abs() < 0.01 && rt.vx.abs() < 0.01 {
            break;
        }
    }
    rt.snap();
    rt.draw(now_ms());
    pump_for(60, &mut || {});
    captures.push(capture_named(&rt, dir, "isla-compacta2.bmp"));

    let dpi = (scale * 96.0).round() as u32;
    let summary = rt.stats.summary_line(scale as f64, dpi);
    crate::out(&format!("Fotogramas (prueba): {summary}"));
    let ok = captures.iter().all(|p| pathlib_exists(p));
    let _ = std::fs::write(
        dir.join("isla-frames.txt"),
        format!(
            "{summary}\nframes={}\ncapturas={}\n",
            rt.stats.len(),
            captures.join(",")
        ),
    );
    rt.window.destroy();
    if ok && !rt.stats.is_empty() {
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
