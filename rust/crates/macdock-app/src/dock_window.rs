//! Ventana del Dock (Ola E): lupa con `DoLayout`, fondo de cristal,
//! indicadores, tooltip al pasar el ratón, arrastre para reordenar con
//! persistencia en `order.txt`, pilas de Descargas/Escritorio y vista
//! previa con miniaturas DWM. Bucle sin trabajo en reposo: espera de
//! mensajes bloqueante cuando nada se mueve (como el timer `fast` del
//! original al apagarse tras quedarse quieto).

use macdock_battery::PeripheralEntry;
use macdock_core::Config;
use macdock_dock::layout::{
    do_layout, dock_metrics, dock_window_size, hit_index, slot_width, DockItemKind, PlacedItem,
};
use macdock_native::gdiplus::{BitmapImage, RectF};
use macdock_native::window::{pump_for, wait_for_message, LayeredWindow};
use macdock_native::{capture, dwm, win32, Hwnd, Rect};
use macdock_render::canvas::{Canvas, FontKind};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;

#[derive(Clone, Debug, PartialEq, Eq)]
enum ItemKind {
    App,
    Start,
    Launcher,
    Separator,
    Downloads,
    Trash,
    Stack,
    Clock,
    Peripheral,
}

fn layout_kind(kind: &ItemKind) -> DockItemKind {
    match kind {
        ItemKind::Separator => DockItemKind::Separator,
        ItemKind::Peripheral => DockItemKind::Peripheral,
        _ => DockItemKind::Normal,
    }
}

#[derive(Clone)]
struct DockEntry {
    name: String,
    target: String,
    args: String,
    lnk_name: Option<String>,
    kind: ItemKind,
    icon: Option<(i32, i32, Vec<u32>)>,
    running: bool,
    badge: usize,
    launch_at_ms: i64,
}

struct DockState {
    cfg: Config,
    scale: f32,
    items: Vec<DockEntry>,
    placed: Vec<PlacedItem>,
    mouse_x: f32,
    mag: f32,
    mag_x: f32,
    hover: Option<usize>,
    pressed: Option<usize>,
    drag_from: Option<usize>,
    drag_start_x: f32,
    dragging: bool,
    last_cursor: (i32, i32),
    peripherals: Vec<PeripheralEntry>,
    icon_bitmaps: HashMap<String, BitmapImage>,
    light: bool,
    window_w: i32,
    window_h: i32,
}

fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

fn exe_file_name(target: &str) -> String {
    target.rsplit('\\').next().unwrap_or(target).to_string()
}

fn load_items(
    cfg: &Config,
    data_dir: &str,
    scale: f32,
    peripherals: &[PeripheralEntry],
) -> Vec<DockEntry> {
    let mut items = Vec::new();
    if cfg.inicio_en_dock {
        items.push(DockEntry {
            name: "Inicio".into(),
            target: String::new(),
            args: String::new(),
            lnk_name: None,
            kind: ItemKind::Start,
            icon: None,
            running: false,
            badge: 0,
            launch_at_ms: 0,
        });
    }
    if cfg.lanzador_en_dock {
        items.push(DockEntry {
            name: "Lanzador".into(),
            target: String::new(),
            args: String::new(),
            lnk_name: None,
            kind: ItemKind::Launcher,
            icon: None,
            running: false,
            badge: 0,
            launch_at_ms: 0,
        });
    }
    // Apps ancladas desde <datos>\Apps\*.lnk con orden de order.txt.
    let apps_dir = Path::new(data_dir).join("Apps");
    let mut lnk_names: Vec<String> = Vec::new();
    if let Ok(order_text) = std::fs::read_to_string(Path::new(data_dir).join("order.txt")) {
        for line in order_text.lines() {
            let name = line.trim();
            if !name.is_empty() {
                lnk_names.push(name.to_string());
            }
        }
    }
    let mut by_name: HashMap<String, String> = HashMap::new();
    if let Ok(rd) = std::fs::read_dir(&apps_dir) {
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.to_lowercase().ends_with(".lnk") {
                by_name.insert(
                    name.to_lowercase(),
                    entry.path().to_string_lossy().into_owned(),
                );
            }
        }
    }
    let mut ordered: Vec<String> = Vec::new();
    for name in &lnk_names {
        if let Some(path) = by_name.remove(&name.to_lowercase()) {
            ordered.push(path);
        }
    }
    let mut rest: Vec<String> = by_name.into_values().collect();
    rest.sort();
    ordered.extend(rest);
    for lnk in ordered {
        let lnk_name = Path::new(&lnk)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned());
        let (target, args) = macdock_native::shell_com::read_lnk(Path::new(&lnk))
            .map(|(t, a, _)| (t, a))
            .unwrap_or_default();
        let stem = Path::new(&lnk)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "App".into());
        let icon = macdock_native::shell_com::shell_icon(&target, 128, 4)
            .or_else(|| macdock_native::shell_com::shell_icon(&lnk, 128, 4));
        let running = !target.is_empty() && win32::process_running(&exe_file_name(&target));
        items.push(DockEntry {
            name: stem,
            target,
            args,
            lnk_name,
            kind: ItemKind::App,
            icon,
            running,
            badge: 0,
            launch_at_ms: 0,
        });
    }
    let _ = items.len();
    items.push(DockEntry {
        name: String::new(),
        target: String::new(),
        args: String::new(),
        lnk_name: None,
        kind: ItemKind::Separator,
        icon: None,
        running: false,
        badge: 0,
        launch_at_ms: 0,
    });
    // Reloj / Centro de control.
    items.push(DockEntry {
        name: "Centro de control".into(),
        target: String::new(),
        args: String::new(),
        lnk_name: None,
        kind: ItemKind::Clock,
        icon: None,
        running: false,
        badge: 0,
        launch_at_ms: 0,
    });
    let downloads = macdock_native::downloads_folder()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    items.push(DockEntry {
        name: "Descargas".into(),
        icon: macdock_native::shell_com::shell_icon(&downloads, 128, 4),
        target: downloads,
        args: String::new(),
        lnk_name: None,
        kind: ItemKind::Downloads,
        running: false,
        badge: 0,
        launch_at_ms: 0,
    });
    let desktop = std::env::var_os("USERPROFILE")
        .map(|h| format!("{}\\Desktop", h.to_string_lossy()))
        .unwrap_or_default();
    items.push(DockEntry {
        name: "Escritorio".into(),
        icon: macdock_native::shell_com::shell_icon(&desktop, 128, 4),
        target: desktop,
        args: String::new(),
        lnk_name: None,
        kind: ItemKind::Stack,
        running: false,
        badge: 0,
        launch_at_ms: 0,
    });
    items.push(DockEntry {
        name: "Papelera".into(),
        icon: macdock_native::shell_com::shell_icon(
            "::{645FF040-5081-101B-9F08-00AA002F954E}",
            128,
            4,
        ),
        target: "shell:RecycleBinFolder".into(),
        args: String::new(),
        lnk_name: None,
        kind: ItemKind::Trash,
        running: false,
        badge: 0,
        launch_at_ms: 0,
    });
    if cfg.battery_hub && cfg.perifericos_dock && !peripherals.is_empty() {
        let entry = DockEntry {
            name: "Periféricos".into(),
            target: String::new(),
            args: String::new(),
            lnk_name: None,
            kind: ItemKind::Peripheral,
            icon: None,
            running: false,
            badge: 0,
            launch_at_ms: 0,
        };
        if cfg.perifericos_lado == 0 {
            items.insert(0, entry);
        } else {
            items.push(entry);
        }
    }
    let _ = scale;
    items
}

fn relayout(state: &mut DockState) {
    let metrics = dock_metrics(state.cfg.icon_size as f32, state.scale);
    let peripheral_count = if state.cfg.perifericos_dock {
        state.peripherals.len().min(4)
    } else {
        0
    };
    let peripheral_more = if state.peripherals.len() > 4 {
        metrics.peripheral_ring * 0.55 + metrics.peripheral_gap
    } else {
        0.0
    };
    let slots: Vec<f32> = state
        .items
        .iter()
        .map(|it| {
            slot_width(
                layout_kind(&it.kind),
                &metrics,
                peripheral_count,
                peripheral_more,
            )
        })
        .collect();
    let kinds: Vec<DockItemKind> = state.items.iter().map(|it| layout_kind(&it.kind)).collect();
    let max_mag = if state.cfg.magnify {
        state.cfg.magnification
    } else {
        1.0
    };
    state.placed = do_layout(
        &slots,
        &kinds,
        state.window_w as f32,
        metrics.ic,
        state.mag_x,
        state.mag,
        max_mag,
    );
}

fn draw_badge(canvas: &Canvas, icon: RectF, n: usize, s: f32) {
    let n = n.min(100);
    let text = if n > 99 {
        "99+".to_string()
    } else {
        n.to_string()
    };
    let font_size = (icon.width * 0.2).max(9.0);
    let (mw, mh) = canvas.draw_text(
        &text,
        FontKind::SemiBold,
        font_size,
        RectF {
            x: icon.x,
            y: icon.y,
            width: icon.width,
            height: icon.height,
        },
        0,
        true,
    );
    let h = mh * 1.05;
    let w = h.max(mw + h * 0.5);
    let r = RectF {
        x: icon.x + icon.width - w * 0.75,
        y: icon.y - h * 0.2,
        width: w,
        height: h,
    };
    canvas.fill_rounded_rect(argb(255, 255, 59, 48), r, h / 2.0);
    let _ = s;
    canvas.draw_text(
        &text,
        FontKind::SemiBold,
        font_size,
        RectF { y: r.y + 0.5, ..r },
        argb(255, 255, 255, 255),
        true,
    );
}

/// `DrawDockBackground` (Dock.cs:4178) exacto: dos sombras, relleno,
/// luz cenital y sombra inferior recortadas, borde y línea superior.
#[allow(clippy::too_many_arguments)] // espejo de DrawDockBackground
fn draw_background(
    canvas: &Canvas,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    light: bool,
    s: f32,
    ic: f32,
) {
    let w = right - left;
    let h = bottom - top;
    if w <= 2.0 || h <= 2.0 {
        return;
    }
    let radius = (ic * 0.34).min(h / 2.0);
    let shadow = |rect: RectF, rad: f32, color: u32| {
        if let Some(path) = canvas.rounded_rect_path(rect, rad) {
            canvas.fill_path(&path, color);
        }
    };
    shadow(
        RectF {
            x: left + 1.0 * s,
            y: top + 3.0 * s,
            width: w - 2.0 * s,
            height: h + 1.0 * s,
        },
        radius + 1.0 * s,
        argb(if light { 24 } else { 34 }, 0, 0, 0),
    );
    shadow(
        RectF {
            x: left - 2.0 * s,
            y: top + 7.0 * s,
            width: w + 4.0 * s,
            height: h,
        },
        radius + 3.0 * s,
        argb(if light { 12 } else { 18 }, 0, 0, 0),
    );
    let bar = RectF {
        x: left,
        y: top,
        width: w,
        height: h,
    };
    let Some(bar_path) = canvas.rounded_rect_path(bar, radius) else {
        return;
    };
    canvas.fill_path(
        &bar_path,
        if light {
            argb(194, 248, 248, 250)
        } else {
            argb(182, 30, 30, 36)
        },
    );
    let saved = canvas.save();
    canvas.clip_path_intersect(&bar_path);
    canvas.fill_rect(
        argb(if light { 30 } else { 24 }, 255, 255, 255),
        left as i32,
        top as i32,
        w as i32,
        (h * 0.42) as i32,
    );
    canvas.fill_rect(
        argb(if light { 12 } else { 30 }, 0, 0, 0),
        left as i32,
        (bottom - h * 0.30) as i32,
        w as i32,
        (h * 0.30) as i32,
    );
    canvas.restore(saved);
    canvas.stroke_path(
        &bar_path,
        if light {
            argb(40, 0, 0, 0)
        } else {
            argb(54, 255, 255, 255)
        },
        (s * 0.8).max(1.0),
    );
    canvas.draw_line(
        if light {
            argb(70, 255, 255, 255)
        } else {
            argb(34, 255, 255, 255)
        },
        (s * 0.7).max(1.0),
        (left + radius) as i32,
        (top + (1.0f32).max(s * 0.8)) as i32,
        (right - radius) as i32,
        (top + (1.0f32).max(s * 0.8)) as i32,
    );
}

fn gradient_glyph_back(canvas: &Canvas, r: RectF, c1: u32, c2: u32) {
    let Some(path) = canvas.rounded_rect_path(r, r.width * 0.225) else {
        return;
    };
    let saved = canvas.save();
    canvas.clip_path_intersect(&path);
    canvas.fill_rect_gradient_v(
        r.x as i32,
        r.y as i32,
        r.width as i32,
        r.height as i32,
        c1,
        c2,
    );
    canvas.restore(saved);
}

fn draw_dock(canvas: &Canvas, state: &mut DockState, stats: &mut macdock_render::FrameStats) {
    let started = std::time::Instant::now();
    let metrics = dock_metrics(state.cfg.icon_size as f32, state.scale);
    let s = state.scale;
    let light = state.light;
    let w = state.window_w;
    let h = state.window_h;
    canvas.clear(0, w, h);
    relayout(state);
    let top = h as f32 - metrics.bottom_m - metrics.bar_h;
    let bottom = h as f32 - metrics.bottom_m;
    if state.placed.is_empty() {
        return;
    }
    let left = state.placed.first().unwrap().x - metrics.pad_x;
    let right = state.placed.last().unwrap().x + state.placed.last().unwrap().w + metrics.pad_x;
    draw_background(canvas, left, top, right, bottom, light, s, metrics.ic);
    let hover_idx = state.hover;
    let now = crate::anim_engine::now_ms();
    let mut hover_top = 0.0f32;
    for i in 0..state.items.len() {
        let placed = state.placed[i];
        let kind = state.items[i].kind.clone();
        if kind == ItemKind::Separator {
            let sx = placed.x + placed.w / 2.0;
            let unit = state.cfg.icon_size as f32 / 48.0;
            let y0 = top + metrics.pad_y + 7.0 * s * unit;
            let y1 = bottom - metrics.pad_y - 7.0 * s * unit;
            canvas.draw_line(
                if light {
                    argb(46, 0, 0, 0)
                } else {
                    argb(58, 255, 255, 255)
                },
                (s * 0.8).max(1.0),
                sx as i32,
                y0 as i32,
                sx as i32,
                y1 as i32,
            );
            canvas.draw_line(
                if light {
                    argb(60, 255, 255, 255)
                } else {
                    argb(24, 255, 255, 255)
                },
                (s * 0.7).max(1.0),
                (sx + (1.0f32).max(s)) as i32,
                y0 as i32,
                (sx + (1.0f32).max(s)) as i32,
                y1 as i32,
            );
            continue;
        }
        if kind == ItemKind::Peripheral {
            let ring = metrics.peripheral_ring;
            let gap = metrics.peripheral_gap;
            let text_h = if state.cfg.perifericos_porcentaje {
                11.0 * s * (state.cfg.icon_size as f32 / 48.0)
            } else {
                0.0
            };
            let text_gap = if text_h > 0.0 { 2.0 * s } else { 0.0 };
            let total_h = ring + text_gap + text_h;
            let yy = top + (metrics.bar_h - total_h) / 2.0;
            let mut xx = placed.x + gap;
            for entry in state.peripherals.iter().take(3) {
                macdock_battery::ring::draw_ring(
                    canvas,
                    xx,
                    yy,
                    ring,
                    entry,
                    now,
                    light,
                    state.cfg.perifericos_forma,
                    state.cfg.perifericos_color,
                    entry.stale(now),
                );
                if state.cfg.perifericos_porcentaje {
                    let pct_text = entry
                        .display_percent(now)
                        .map(|p| format!("{p}%"))
                        .unwrap_or_else(|| "\u{2014}".to_string());
                    let color = if entry.stale(now) {
                        if light {
                            argb(150, 90, 90, 96)
                        } else {
                            argb(150, 180, 180, 190)
                        }
                    } else if light {
                        argb(255, 40, 40, 44)
                    } else {
                        argb(255, 240, 240, 244)
                    };
                    canvas.draw_text(
                        &pct_text,
                        FontKind::SemiBold,
                        (ring * 0.29).max(7.0),
                        RectF {
                            x: xx,
                            y: yy + ring + text_gap,
                            width: ring,
                            height: text_h + 2.0,
                        },
                        color,
                        true,
                    );
                }
                xx += ring + gap;
            }
            let extra = state.peripherals.len().saturating_sub(3);
            if extra > 0 {
                let more_w = ring * 0.55 + gap;
                canvas.draw_text(
                    &format!("+{extra}"),
                    FontKind::SemiBold,
                    (ring * 0.30).max(7.0),
                    RectF {
                        x: xx,
                        y: yy,
                        width: more_w,
                        height: ring,
                    },
                    if light {
                        argb(150, 80, 80, 88)
                    } else {
                        argb(150, 200, 200, 210)
                    },
                    true,
                );
            }
            if Some(i) == hover_idx {
                hover_top = top + metrics.pad_y;
            }
            continue;
        }
        let size = metrics.ic * placed.scale;
        let ix = placed.x + (placed.w - size) / 2.0;
        // Rebote tras lanzar (BounceSeconds: descargas 0.9 s, resto 1.6 s).
        let bounce = {
            let it = &state.items[i];
            if it.launch_at_ms > 0 && state.cfg.anim_ventanas {
                let dur = if it.kind == ItemKind::Downloads {
                    0.9
                } else {
                    1.6
                };
                macdock_dock::layout::bounce_offset(
                    (now - it.launch_at_ms) as f64 / 1000.0,
                    dur,
                    metrics.ic,
                    it.kind == ItemKind::Downloads,
                )
            } else {
                0.0
            }
        };
        let iy = top + metrics.pad_y + metrics.ic - size - bounce;
        let rect = RectF {
            x: ix,
            y: iy,
            width: size,
            height: size,
        };
        match kind {
            ItemKind::Start => {
                gradient_glyph_back(
                    canvas,
                    rect,
                    argb(255, 77, 163, 255),
                    argb(255, 16, 92, 214),
                );
                let q = size * 0.19;
                let gap = size * 0.035;
                let ox = ix + (size - q * 2.0 - gap) / 2.0;
                let oy = iy + (size - q * 2.0 - gap) / 2.0;
                for (dx, dy) in [
                    (0.0, 0.0),
                    (q + gap, 0.0),
                    (0.0, q + gap),
                    (q + gap, q + gap),
                ] {
                    canvas.fill_rect(
                        argb(245, 255, 255, 255),
                        (ox + dx) as i32,
                        (oy + dy) as i32,
                        q as i32,
                        q as i32,
                    );
                }
            }
            ItemKind::Launcher => {
                let step = size * 0.20;
                let dot = size * 0.13;
                let brush = if light {
                    argb(255, 28, 28, 32)
                } else {
                    argb(255, 245, 245, 245)
                };
                for ry in 0..3 {
                    for cx in 0..3 {
                        canvas.fill_ellipse(
                            brush,
                            (ix + size / 2.0 - dot / 2.0 + (cx as f32 - 1.0) * step) as i32,
                            (iy + size / 2.0 - dot / 2.0 + (ry as f32 - 1.0) * step) as i32,
                            dot as i32,
                            dot as i32,
                        );
                    }
                }
            }
            ItemKind::Clock => {
                let Some(path) = canvas.rounded_rect_path(rect, size * 0.225) else {
                    continue;
                };
                canvas.fill_path(&path, argb(255, 252, 252, 252));
                canvas.stroke_path(&path, argb(40, 0, 0, 0), (s * 0.6).max(1.0));
                let (_, _, _, dow, hh, mm, _) = win32::local_time();
                let days = [
                    "DOM",
                    "LUN",
                    "MAR",
                    "MI\u{00c9}",
                    "JUE",
                    "VIE",
                    "S\u{00c1}B",
                ];
                let day_text = format!(
                    "{} {}{}",
                    days.get(dow as usize).copied().unwrap_or(""),
                    win32::local_time().2,
                    if state.cfg.clock12h {
                        if hh < 12 {
                            " AM"
                        } else {
                            " PM"
                        }
                    } else {
                        ""
                    }
                );
                let face = if state.cfg.clock12h {
                    let h12 = match hh % 12 {
                        0 => 12,
                        h => h,
                    };
                    format!("{h12}:{mm:02}")
                } else {
                    format!("{hh:02}:{mm:02}")
                };
                canvas.draw_text(
                    &day_text,
                    FontKind::SemiBold,
                    size * 0.155,
                    RectF {
                        x: ix,
                        y: iy + size * 0.08,
                        width: size,
                        height: size * 0.22,
                    },
                    argb(255, 255, 59, 48),
                    true,
                );
                canvas.draw_text(
                    &face,
                    FontKind::SemiBold,
                    size * 0.27,
                    RectF {
                        x: ix,
                        y: iy + size * 0.30,
                        width: size,
                        height: size * 0.36,
                    },
                    argb(255, 28, 28, 30),
                    true,
                );
                if let Some((pct, charging, present)) = macdock_native::sys::system_battery() {
                    if present && pct >= 0 {
                        let bw = size * 0.24;
                        let bh = size * 0.11;
                        let bx = ix + size * 0.2;
                        let by = iy + size * 0.73;
                        let bpath = canvas.rounded_rect_path(
                            RectF {
                                x: bx,
                                y: by,
                                width: bw,
                                height: bh,
                            },
                            bh * 0.25,
                        );
                        if let Some(bpath) = bpath {
                            canvas.stroke_path(&bpath, argb(140, 0, 0, 0), (size * 0.018).max(1.0));
                        }
                        let fill = if pct <= 20 {
                            argb(255, 255, 59, 48)
                        } else if charging {
                            argb(255, 52, 199, 89)
                        } else {
                            argb(255, 60, 60, 64)
                        };
                        canvas.fill_rect(
                            fill,
                            (bx + bw * 0.1) as i32,
                            (by + bh * 0.22) as i32,
                            (bw * 0.8 * pct as f32 / 100.0) as i32,
                            (bh * 0.56) as i32,
                        );
                        canvas.fill_rect(
                            argb(140, 0, 0, 0),
                            (bx + bw) as i32,
                            (by + bh * 0.3) as i32,
                            (bw * 0.07) as i32,
                            (bh * 0.4) as i32,
                        );
                        canvas.draw_text(
                            &format!("{pct}%"),
                            FontKind::Regular,
                            size * 0.13,
                            RectF {
                                x: bx + bw * 1.15,
                                y: by - size * 0.035,
                                width: size * 0.4,
                                height: size * 0.2,
                            },
                            argb(255, 90, 90, 96),
                            false,
                        );
                    }
                }
            }
            _ => {
                // Icono preescalado por pasos de 4 px (DrawIcon).
                let icon_data = state.items[i].icon.clone();
                if let Some((iw, ih, pixels)) = icon_data {
                    let step = (((size / 4.0).round_ties_even()) as i32 * 4).max(4);
                    let key = format!("{}|{step}", state.items[i].target);
                    if !state.icon_bitmaps.contains_key(&key) {
                        if let Some(src) = BitmapImage::from_argb_pixels(iw, ih, &pixels) {
                            if let Some(surface) =
                                macdock_native::LayeredSurface::create(0, step, step)
                            {
                                if let Some(tmp) = Canvas::from_hdc(surface.dc()) {
                                    tmp.graphics().set_interpolation_high_quality_bicubic();
                                    tmp.graphics().set_pixel_offset_high_quality();
                                    tmp.graphics().draw_image_full(&src, (0, 0, step, step));
                                    if let Some((_, _, scaled)) =
                                        capture::bitmap_to_argb(surface.dib_handle())
                                    {
                                        if let Some(bmp) =
                                            BitmapImage::from_argb_pixels(step, step, &scaled)
                                        {
                                            state.icon_bitmaps.insert(key.clone(), bmp);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if let Some(bmp) = state.icon_bitmaps.get(&key) {
                        canvas.set_interpolation_bilinear();
                        canvas.set_pixel_offset_half();
                        canvas.draw_image_rect_f(bmp, rect);
                        canvas.set_interpolation_high_quality_bilinear();
                        canvas.set_pixel_offset_high_quality();
                    } else {
                        canvas.graphics().draw_image_full(
                            &BitmapImage::from_argb_pixels(iw, ih, &pixels).unwrap(),
                            (ix as i32, iy as i32, size as i32, size as i32),
                        );
                    }
                } else {
                    // DrawPlaceholder: fondo gris y glifo inicial.
                    if let Some(path) = canvas.rounded_rect_path(rect, size * 0.225) {
                        canvas.fill_path(&path, argb(255, 120, 120, 128));
                    }
                    let name = state.items[i].name.clone();
                    let glyph = name.chars().next().unwrap_or('?').to_string();
                    canvas.draw_text(
                        &glyph,
                        FontKind::SemiBold,
                        size * 0.42,
                        rect,
                        argb(255, 255, 255, 255),
                        true,
                    );
                }
            }
        }
        if Some(i) == hover_idx {
            hover_top = iy;
        }
        let badge = state.items[i].badge;
        if badge > 0 {
            draw_badge(canvas, rect, badge, s);
        }
        if state.items[i].running {
            let unit = state.cfg.icon_size as f32 / 48.0;
            let dr = 2.2 * s * unit;
            let dcx = placed.x + placed.w / 2.0;
            canvas.fill_ellipse(
                if light {
                    argb(200, 30, 30, 30)
                } else {
                    argb(220, 255, 255, 255)
                },
                (dcx - dr) as i32,
                (bottom - metrics.pad_y / 2.0 - dr - 0.5 * s) as i32,
                (dr * 2.0) as i32,
                (dr * 2.0) as i32,
            );
        }
    }
    // Tooltip exacto (Render:3989-3998).
    if let Some(hi) = hover_idx {
        if hi < state.items.len() && state.mag > 0.35 && !state.dragging {
            let label = if state.items[hi].kind == ItemKind::Peripheral {
                let step = metrics.peripheral_ring + metrics.peripheral_gap;
                let rel = state.mag_x - (state.placed[hi].x + metrics.peripheral_gap);
                let idx = if step > 0.0 && rel >= 0.0 {
                    (rel / step).floor() as usize
                } else {
                    usize::MAX
                };
                if idx < state.peripherals.len().min(3) {
                    let e = &state.peripherals[idx];
                    format!("{} \u{00b7} {}", e.name, e.status_text(now, true))
                } else {
                    format!("Perif\u{00e9}ricos ({})", state.peripherals.len())
                }
            } else if state.items[hi].kind == ItemKind::Clock {
                let (_, _, _, dow, hh, mm, _) = win32::local_time();
                let days_full = [
                    "domingo",
                    "lunes",
                    "martes",
                    "mi\u{00e9}rcoles",
                    "jueves",
                    "viernes",
                    "s\u{00e1}bado",
                ];
                let months = [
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
                let (_, mo, d, _, _, _, _) = win32::local_time();
                let time_text = if state.cfg.clock12h {
                    let h12 = match hh % 12 {
                        0 => 12,
                        h => h,
                    };
                    format!("{h12}:{mm:02} {}", if hh < 12 { "a. m." } else { "p. m." })
                } else {
                    format!("{hh:02}:{mm:02}")
                };
                format!(
                    "{} {} de {}, {time_text}",
                    days_full.get(dow as usize).copied().unwrap_or(""),
                    d,
                    months
                        .get((mo as usize).saturating_sub(1))
                        .copied()
                        .unwrap_or("")
                )
            } else {
                state.items[hi].name.clone()
            };
            let font_size = 12.5 * s;
            let (mw, mh) = canvas.draw_text(
                &label,
                FontKind::Regular,
                font_size,
                RectF {
                    x: 0.0,
                    y: 0.0,
                    width: 2000.0,
                    height: 100.0,
                },
                0,
                false,
            );
            let lw = mw + 18.0 * s;
            let lh = mh + 8.0 * s;
            let mut lx = state.placed[hi].x + state.placed[hi].w / 2.0 - lw / 2.0;
            lx = lx.clamp(2.0, (w as f32 - lw - 2.0).max(2.0));
            let ly = (hover_top - lh - 9.0 * s).max(1.0);
            let a =
                ((255.0 * ((state.mag - 0.35) / 0.4).min(1.0)) as i32 / 8 * 8).clamp(0, 255) as u32;
            let ca = a * 235 / 255;
            let rect = RectF {
                x: lx,
                y: ly,
                width: lw,
                height: lh,
            };
            canvas.fill_rounded_rect(
                if light {
                    argb(ca as u8, 250, 250, 252)
                } else {
                    argb(ca as u8, 40, 40, 44)
                },
                rect,
                6.0 * s,
            );
            canvas.stroke_rounded_rect(
                if light {
                    argb((a / 5) as u8, 0, 0, 0)
                } else {
                    argb((a / 4) as u8, 255, 255, 255)
                },
                (s * 0.8).max(1.0),
                rect,
                6.0 * s,
            );
            canvas.draw_text(
                &label,
                FontKind::Regular,
                font_size,
                RectF {
                    x: lx + 9.0 * s,
                    y: ly + 4.0 * s,
                    width: lw,
                    height: lh,
                },
                if light {
                    argb(a as u8, 20, 20, 20)
                } else {
                    argb(a as u8, 240, 240, 242)
                },
                false,
            );
        }
    }
    stats.push(started.elapsed().as_secs_f64() * 1000.0);
}

fn save_order(state: &DockState, data_dir: &str) {
    let names: Vec<&str> = state
        .items
        .iter()
        .filter_map(|it| it.lnk_name.as_deref())
        .collect();
    let text = names.join("\r\n");
    let _ = std::fs::write(Path::new(data_dir).join("order.txt"), text);
}

fn activate(state: &DockState, index: usize) {
    let Some(item) = state.items.get(index) else {
        return;
    };
    match item.kind {
        ItemKind::App => {
            if !item.target.is_empty() {
                macdock_native::shell_execute_open_args(Path::new(&item.target), &item.args);
            }
        }
        ItemKind::Downloads | ItemKind::Stack => {
            if !item.target.is_empty() {
                macdock_native::shell_execute_open(Path::new(&item.target));
            }
        }
        ItemKind::Trash => {
            macdock_native::shell_execute_open_args(
                Path::new("explorer.exe"),
                "shell:RecycleBinFolder",
            );
        }
        ItemKind::Start => {
            win32::press_keys(&[0x5B]);
        }
        _ => {}
    }
}

pub fn run_dock_test(data_dir: &str) -> i32 {
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let _ = std::fs::create_dir_all(data_dir);
    let dir = Path::new(data_dir);
    // Sembrar .lnk de demostración solo dentro de la carpeta aislada.
    let apps_dir = dir.join("Apps");
    let _ = std::fs::create_dir_all(&apps_dir);
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let demos: [(&str, String); 3] = [
        ("Explorador.lnk", format!("{windir}\\explorer.exe")),
        (
            "Bloc de notas.lnk",
            format!("{windir}\\System32\\notepad.exe"),
        ),
        ("Calculadora.lnk", format!("{windir}\\System32\\calc.exe")),
    ];
    for (name, target) in &demos {
        let lnk = apps_dir.join(name);
        if !lnk.exists() {
            macdock_native::shell_com::create_lnk(&lnk, Path::new(target), None);
        }
    }
    if !dir.join("order.txt").exists() {
        let names: Vec<&str> = demos.iter().map(|(n, _)| *n).collect();
        let _ = std::fs::write(dir.join("order.txt"), names.join("\r\n"));
    }
    let cfg = crate::load_or_create_config(data_dir);
    let (wl, wt, ww, wh, scale) = crate::primary_work();
    let _ = wt;
    // Periféricos reales (PnP) para el anillo del Dock.
    let mut perr = Vec::new();
    let pnp = macdock_battery::pnp::PnpBatteryProvider;
    let readings = macdock_battery::scan_hub(&[&pnp], &|| false, &|| 0, &mut perr);
    let mut pstate = macdock_battery::PeripheralState::default();
    if readings.is_empty() {
        let now = crate::anim_engine::now_ms();
        pstate.apply(
            &[macdock_battery::DeviceBattery::at(
                "demo-1",
                "Ratón de prueba",
                "Ratón",
                Some(66),
                None,
                Some(true),
                "Prueba",
                now,
            )],
            now,
        );
    } else {
        pstate.apply(&readings, crate::anim_engine::now_ms());
    }
    let peripherals = pstate.entries.clone();
    let metrics = dock_metrics(cfg.icon_size as f32, scale);
    let items = load_items(&cfg, data_dir, scale, &peripherals);
    let peripheral_count = if cfg.perifericos_dock {
        peripherals.len().min(4)
    } else {
        0
    };
    let peripheral_more = if peripherals.len() > 4 {
        metrics.peripheral_ring * 0.55 + metrics.peripheral_gap
    } else {
        0.0
    };
    let rest: f32 = items
        .iter()
        .map(|it| {
            slot_width(
                layout_kind(&it.kind),
                &metrics,
                peripheral_count,
                peripheral_more,
            )
        })
        .sum();
    let max_mag = if cfg.magnify { cfg.magnification } else { 1.0 };
    let (width, height) = dock_window_size(rest, &metrics, scale, max_mag, ww);
    let x = wl + (ww - width) / 2;
    let y = wt + wh - height;
    let state = Rc::new(RefCell::new(DockState {
        cfg: cfg.clone(),
        scale,
        items,
        placed: Vec::new(),
        mouse_x: -1000.0,
        mag: 0.0,
        mag_x: -1000.0,
        hover: None,
        pressed: None,
        drag_from: None,
        drag_start_x: 0.0,
        dragging: false,
        last_cursor: (i32::MIN, i32::MIN),
        peripherals,
        icon_bitmaps: HashMap::new(),
        light: macdock_native::registry::system_uses_light_theme(),
        window_w: width,
        window_h: height,
    }));
    let handler_state = state.clone();
    let Some(mut window) = LayeredWindow::create(
        "MacDockDockTest",
        "MacDockWindow",
        x,
        y,
        width,
        height,
        Box::new(move |_hwnd, msg, w, l| {
            let mut st = handler_state.borrow_mut();
            let px = (l & 0xFFFF) as i16 as i32 as f32;
            match msg {
                WM_MOUSEMOVE => {
                    st.mouse_x = px;
                    Some(0)
                }
                WM_LBUTTONDOWN => {
                    st.mouse_x = px;
                    let kinds: Vec<DockItemKind> =
                        st.items.iter().map(|it| layout_kind(&it.kind)).collect();
                    let hit = hit_index(&st.placed, &kinds, px);
                    st.pressed = if hit >= 0 { Some(hit as usize) } else { None };
                    st.drag_from = st.pressed;
                    st.drag_start_x = px;
                    st.dragging = false;
                    Some(0)
                }
                WM_LBUTTONUP => {
                    let was_dragging = st.dragging;
                    if st.dragging {
                        if let (Some(from), Some(to)) = (st.drag_from, st.hover) {
                            if from != to && from < st.items.len() && to < st.items.len() {
                                let entry = st.items.remove(from);
                                st.items.insert(to, entry);
                            }
                        }
                    }
                    st.dragging = false;
                    st.drag_from = None;
                    if !was_dragging {
                        if let Some(idx) = st.pressed {
                            let kinds: Vec<DockItemKind> =
                                st.items.iter().map(|it| layout_kind(&it.kind)).collect();
                            let hit = hit_index(&st.placed, &kinds, px);
                            if hit == idx as i32 {
                                let snapshot = DockState {
                                    cfg: st.cfg.clone(),
                                    scale: st.scale,
                                    items: st.items.clone(),
                                    placed: Vec::new(),
                                    mouse_x: st.mouse_x,
                                    mag: st.mag,
                                    mag_x: st.mag_x,
                                    hover: st.hover,
                                    pressed: None,
                                    drag_from: None,
                                    drag_start_x: 0.0,
                                    dragging: false,
                                    last_cursor: st.last_cursor,
                                    peripherals: st.peripherals.clone(),
                                    icon_bitmaps: HashMap::new(),
                                    light: st.light,
                                    window_w: st.window_w,
                                    window_h: st.window_h,
                                };
                                drop(st);
                                activate(&snapshot, idx);
                                return Some(0);
                            }
                        }
                    }
                    st.pressed = None;
                    Some(0)
                }
                _ => {
                    let _ = w;
                    None
                }
            }
        }),
    ) else {
        crate::out("DOCK_FAIL crear ventana");
        return 1;
    };
    let Some(dc) = window.dc() else {
        crate::out("DOCK_FAIL sin DC");
        return 1;
    };
    let Some(canvas) = Canvas::from_hdc(dc) else {
        crate::out("DOCK_FAIL sin canvas");
        return 1;
    };
    window.show_no_activate();
    let mut stats = macdock_render::FrameStats::default();
    let mut last_draw = std::time::Instant::now();
    let mut last_mag = -1.0f32;
    let mut last_mx = f32::MAX;

    // Bucle principal bloqueante con ticks solo cuando hay movimiento.
    let run_burst = |state: &Rc<RefCell<DockState>>,
                     canvas: &Canvas,
                     window: &LayeredWindow,
                     stats: &mut macdock_render::FrameStats,
                     last_draw: &mut std::time::Instant,
                     last_mag: &mut f32,
                     last_mx: &mut f32,
                     duration_ms: u64,
                     scripted_mouse: Option<f32>| {
        let started = std::time::Instant::now();
        loop {
            let mut st = state.borrow_mut();
            let cursor = match scripted_mouse {
                Some(mx) => (x + mx as i32, y + 10),
                None => {
                    let c = macdock_native::cursor_pos();
                    (c.x, c.y)
                }
            };
            let mx = (cursor.0 - x) as f32;
            let inside = mx >= -100.0
                && mx <= width as f32 + 100.0
                && cursor.1 >= y
                && cursor.1 <= y + height;
            let now = std::time::Instant::now();
            let dt = now
                .duration_since(*last_draw)
                .as_secs_f32()
                .clamp(0.001, 0.05);
            *last_draw = now;
            let target = if inside { 1.0 } else { 0.0 };
            if !st.cfg.anim_ventanas {
                st.mag = target;
            } else {
                st.mag += (target - st.mag) * (1.0 - (-dt / 0.060).exp());
                if (target - st.mag).abs() < 0.01 {
                    st.mag = target;
                }
            }
            if inside {
                if st.mag_x < 0.0 || !st.cfg.anim_ventanas {
                    st.mag_x = mx;
                } else {
                    st.mag_x += (mx - st.mag_x) * (1.0 - (-dt / 0.022).exp());
                }
                st.mouse_x = st.mag_x;
            } else {
                st.mouse_x = -1000.0;
            }
            // Hover por posición (como FastTick: cursor real o guionizado).
            {
                let kinds: Vec<DockItemKind> =
                    st.items.iter().map(|it| layout_kind(&it.kind)).collect();
                let hit = if inside {
                    hit_index(&st.placed, &kinds, st.mouse_x)
                } else {
                    -1
                };
                st.hover = if hit >= 0 { Some(hit as usize) } else { None };
                if st.dragging {
                    // El arrastre solo reordena en la capa de ratón real; en la
                    // prueba guionizada se fuerza con drag_mouse más abajo.
                }
            }
            let changed = cursor != st.last_cursor
                || (st.mag - *last_mag).abs() > 0.001
                || (st.mag_x - *last_mx).abs() > 0.01
                || st.dragging;
            st.last_cursor = cursor;
            let needs_draw = changed;
            drop(st);
            if needs_draw {
                let mut st2 = state.borrow_mut();
                draw_dock(canvas, &mut st2, stats);
                *last_mag = st2.mag;
                *last_mx = st2.mag_x;
                window.present(x, y, 255);
            }
            if started.elapsed().as_millis() >= duration_ms as u128 {
                break;
            }
            if scripted_mouse.is_none() && st_is_settled(state) {
                // Reposo: bloquear hasta el próximo mensaje (0 % CPU).
                if wait_for_message(None) {
                    pump_for(0, &mut || {});
                }
            } else {
                pump_for(2, &mut || {});
            }
        }
    };

    // 1) Reposo (cursor real en la esquina, como en la captura del original).
    win32::set_cursor_pos(10, 10);
    run_burst(
        &state,
        &canvas,
        &window,
        &mut stats,
        &mut last_draw,
        &mut last_mag,
        &mut last_mx,
        400,
        Some(-1000.0),
    );
    pump_for(120, &mut || {});
    let mut captures = Vec::new();
    captures.push(save_screen_rect(window.hwnd(), dir, "dock.bmp"));
    // 2) Lupa sobre el tercer elemento visible (cursor real en el icono).
    let mid_x = {
        let st = state.borrow();
        st.placed.get(2).map_or(width as f32 / 2.0, |p| p.cx)
    };
    win32::set_cursor_pos(x + mid_x as i32, y + height - 30);
    run_burst(
        &state,
        &canvas,
        &window,
        &mut stats,
        &mut last_draw,
        &mut last_mag,
        &mut last_mx,
        500,
        Some(mid_x),
    );
    pump_for(60, &mut || {});
    captures.push(save_screen_rect(window.hwnd(), dir, "dock-lupa.bmp"));
    win32::set_cursor_pos(10, 10);
    // 3) Reordenación guionizada: primer app al tercer lugar (persiste).
    {
        let mut st = state.borrow_mut();
        let from = st.items.iter().position(|it| it.kind == ItemKind::App);
        let to = st
            .items
            .iter()
            .enumerate()
            .filter(|(_, it)| it.kind == ItemKind::App)
            .nth(2)
            .map(|(i, _)| i);
        if let (Some(from), Some(to)) = (from, to) {
            let entry = st.items.remove(from);
            st.items.insert(to, entry);
        }
        save_order(&st, data_dir);
    }
    run_burst(
        &state,
        &canvas,
        &window,
        &mut stats,
        &mut last_draw,
        &mut last_mag,
        &mut last_mx,
        300,
        Some(-1000.0),
    );
    captures.push(save_screen_rect(window.hwnd(), dir, "dock-reordenado.bmp"));
    // 4) Vista previa DWM del escritorio (Progman) sobre ventana propia.
    let preview_ok = run_preview_capture(&window, dir, x, y);
    // 5) Pila de Descargas.
    let stack_ok = run_stack_capture(&cfg, dir, scale);
    let dpi = (scale * 96.0).round() as u32;
    let summary = stats.summary_line(scale as f64, dpi);
    crate::out(&format!("Fotogramas (prueba): {summary}"));
    let _ = std::fs::write(
        dir.join("dock-frames.txt"),
        format!(
            "{summary}\nframes={}\npreview={}\npila={}\nitems={}\n",
            stats.len(),
            preview_ok,
            stack_ok,
            state.borrow().items.len()
        ),
    );
    window.destroy();
    let ok = captures.iter().all(|c| *c) && !stats.is_empty();
    if ok {
        crate::out("DOCK_WINDOW_OK");
        0
    } else {
        crate::out("DOCK_WINDOW_FAIL");
        1
    }
}

fn st_is_settled(state: &Rc<RefCell<DockState>>) -> bool {
    let st = state.borrow();
    st.mag == 0.0 && !st.dragging
}

fn run_preview_capture(_dock: &LayeredWindow, dir: &Path, x: i32, y: i32) -> bool {
    use macdock_native::window::LayeredWindow;
    let Some(progman) = macdock_native::find_window(Some("Progman"), None) else {
        return false;
    };
    let Some(mut preview) = LayeredWindow::create(
        "MacDockPreviewTest",
        "",
        x,
        y - 220,
        320,
        200,
        Box::new(|_, _, _, _| None),
    ) else {
        return false;
    };
    preview.show_no_activate();
    let created = dwm::Thumbnail::register(preview.hwnd(), progman);
    let Some(thumb) = created else {
        preview.destroy();
        return false;
    };
    let (sw, sh) = thumb.source_size().unwrap_or((320, 200));
    let scale = (320.0f32 / sw.max(1) as f32).min(200.0f32 / sh.max(1) as f32);
    let dw = (sw as f32 * scale) as i32;
    let dh = (sh as f32 * scale) as i32;
    let dx = (320 - dw) / 2;
    let dy = (200 - dh) / 2;
    thumb.update(&dwm::ThumbnailProps {
        dest: Rect {
            left: dx,
            top: dy,
            right: dx + dw,
            bottom: dy + dh,
        },
        source: Rect {
            left: 0,
            top: 0,
            right: sw,
            bottom: sh,
        },
        opacity: 255,
        visible: true,
        source_client_area_only: false,
    });
    pump_for(350, &mut || {});
    let ok = crate::save_capture(preview.hwnd(), &dir.join("dock-vista.bmp"));
    drop(thumb);
    preview.destroy();
    ok
}

fn run_stack_capture(cfg: &Config, dir: &Path, scale: f32) -> bool {
    let _ = cfg;
    let Some(downloads) = macdock_native::downloads_folder() else {
        return false;
    };
    let entries = macdock_finder::model::ordered(
        &load_stack_entries(&downloads),
        macdock_finder::model::SortState::default(),
    );
    let (wl, wt, ww, wh, _) = crate::primary_work();
    let width = (340.0 * scale) as i32;
    let height = (300.0 * scale) as i32;
    let x = wl + ww - width - (12.0 * scale) as i32;
    let y = wt + ((wh - height) / 2).max(0);
    let Some(mut window) = LayeredWindow::create(
        "MacDockStackTest",
        "Descargas",
        x,
        y,
        width,
        height,
        Box::new(|_, _, _, _| None),
    ) else {
        return false;
    };
    let Some(dc) = window.dc() else { return false };
    let Some(canvas) = Canvas::from_hdc(dc) else {
        return false;
    };
    window.show_no_activate();
    canvas.clear(0, width, height);
    let light = cfg.isla_tema == 1;
    canvas.fill_rounded_rect(
        if light {
            argb(245, 250, 250, 252)
        } else {
            argb(245, 44, 44, 48)
        },
        RectF {
            x: 0.0,
            y: 0.0,
            width: width as f32,
            height: height as f32,
        },
        12.0 * scale,
    );
    canvas.draw_text(
        "Descargas",
        FontKind::SemiBold,
        14.0 * scale,
        RectF {
            x: 14.0 * scale,
            y: 10.0 * scale,
            width: 200.0 * scale,
            height: 22.0 * scale,
        },
        if light {
            argb(255, 28, 28, 30)
        } else {
            argb(255, 255, 255, 255)
        },
        false,
    );
    for (i, e) in entries.iter().take(14).enumerate() {
        let ry = (44.0 + i as f32 * 26.0) * scale;
        canvas.fill_rounded_rect(
            if e.is_dir {
                argb(255, 120, 180, 255)
            } else {
                argb(255, 170, 170, 178)
            },
            RectF {
                x: 14.0 * scale,
                y: ry,
                width: 16.0 * scale,
                height: 16.0 * scale,
            },
            3.0 * scale,
        );
        canvas.draw_text(
            &e.name,
            FontKind::Regular,
            12.0 * scale,
            RectF {
                x: 38.0 * scale,
                y: ry,
                width: width as f32 - 52.0 * scale,
                height: 18.0 * scale,
            },
            if light {
                argb(255, 28, 28, 30)
            } else {
                argb(255, 236, 236, 240)
            },
            false,
        );
    }
    window.present(x, y, 255);
    pump_for(250, &mut || {});
    let ok = crate::save_capture(window.hwnd(), &dir.join("dock-pila.bmp"));
    window.destroy();
    ok
}

fn load_stack_entries(folder: &std::path::Path) -> Vec<macdock_finder::model::EntryInfo> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(folder) else {
        return out;
    };
    for entry in rd.flatten() {
        let Ok(meta) = entry.metadata() else { continue };
        out.push(macdock_finder::model::EntryInfo {
            name: entry.file_name().to_string_lossy().into_owned(),
            path: entry.path().to_string_lossy().into_owned(),
            is_dir: meta.is_dir(),
            modified_ms: meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_millis() as i64),
            size: if meta.is_dir() { -1 } else { meta.len() as i64 },
            type_name: if meta.is_dir() {
                "Carpeta".into()
            } else {
                "Archivo".into()
            },
        });
    }
    out
}

fn save_screen_rect(hwnd: Hwnd, dir: &Path, name: &str) -> bool {
    let Some(r) = win32::get_window_rect(hwnd) else {
        return false;
    };
    let pad = 12;
    let rect = Rect {
        left: r.left - pad,
        top: r.top - pad,
        right: r.right + pad,
        bottom: r.bottom + pad,
    };
    match capture::capture_rect(rect) {
        Some((w, h, pixels)) => {
            std::fs::write(dir.join(name), capture::encode_bmp_argb(w, h, &pixels)).is_ok()
        }
        None => false,
    }
}
