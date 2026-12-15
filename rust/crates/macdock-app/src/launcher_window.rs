//! Ventana del Lanzador (Ola F, mínimo): panel centrado con
//! buscador y cuadrícula de aplicaciones (accesos del menú Inicio
//! y el Escritorio). Categorías, anclados, apps empaquetadas y
//! menú de energía del juez quedan para una ola posterior.

use macdock_native::gdiplus::{BitmapImage, RectF};
use macdock_native::window::{activate_window, pump_for, LayeredWindow};
use macdock_render::canvas::Canvas;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

const WM_CLOSE: u32 = 0x0010;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONDBLCLK: u32 = 0x0203;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_KEYDOWN: u32 = 0x0100;
const WM_CHAR: u32 = 0x0102;

struct LauncherState {
    entries: Vec<(String, String)>,
    filtered: Vec<usize>,
    query: String,
    selected: usize,
    scroll_row: usize,
    icons: HashMap<String, BitmapImage>,
    light: bool,
    closed: bool,
    dirty: bool,
    pending_open: Option<String>,
}

impl LauncherState {
    fn refilter(&mut self) {
        let q = self.query.to_lowercase();
        self.filtered = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, (t, _))| q.is_empty() || t.to_lowercase().contains(&q))
            .map(|(i, _)| i)
            .collect();
        self.selected = 0;
        self.scroll_row = 0;
    }
}

fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

fn grid_cols(width: i32, s: f32) -> usize {
    (((width as f32 - 48.0 * s) / (110.0 * s)).floor() as usize).max(1)
}

fn draw_launcher(
    canvas: &Canvas,
    st: &mut LauncherState,
    width: i32,
    height: i32,
    s: f32,
    glass: Option<&BitmapImage>,
    glass_alpha: u8,
) {
    let (bg, fg, sub, box_bg) = if st.light {
        (
            argb(255, 246, 246, 248),
            argb(255, 28, 28, 30),
            argb(255, 120, 120, 128),
            argb(255, 226, 226, 232),
        )
    } else {
        (
            argb(255, 40, 40, 44),
            argb(255, 236, 236, 240),
            argb(255, 150, 150, 160),
            argb(255, 56, 56, 62),
        )
    };
    let accent = argb(255, 10, 132, 255);
    canvas.clear(0, width, height);
    if let Some(img) = glass {
        // Cristal ligero (K): fondo difuminado capturado al abrir,
        // velo de color según la intensidad configurada.
        canvas
            .graphics()
            .draw_image_full(img, (0, 0, width, height));
        let (r, g, b) = if st.light {
            (246, 246, 248)
        } else {
            (40, 40, 44)
        };
        canvas.fill_rounded_rect(
            argb(glass_alpha, r, g, b),
            RectF {
                x: 0.0,
                y: 0.0,
                width: width as f32,
                height: height as f32,
            },
            18.0 * s,
        );
    }
    canvas.fill_rounded_rect(
        if glass.is_some() {
            argb(0, 0, 0, 0)
        } else {
            bg
        },
        RectF {
            x: 0.0,
            y: 0.0,
            width: width as f32,
            height: height as f32,
        },
        18.0 * s,
    );
    // Buscador superior.
    let bx = 24.0 * s;
    let by = 16.0 * s;
    let bw = width as f32 - 48.0 * s;
    canvas.fill_rounded_rect(
        box_bg,
        RectF {
            x: bx,
            y: by,
            width: bw,
            height: 34.0 * s,
        },
        10.0 * s,
    );
    let (cx, cy, r) = (bx + 18.0 * s, by + 17.0 * s, 6.0 * s);
    canvas.stroke_ellipse(
        sub,
        2.0 * s,
        (cx - r) as i32,
        (cy - r) as i32,
        (r * 2.0) as i32,
        (r * 2.0) as i32,
    );
    canvas.draw_line(
        sub,
        2.0 * s,
        (cx + r * 0.7) as i32,
        (cy + r * 0.7) as i32,
        (cx + r * 1.5) as i32,
        (cy + r * 1.5) as i32,
    );
    let qtext = if st.query.is_empty() {
        "Buscar aplicaciones"
    } else {
        &st.query
    };
    canvas.draw_text_named_styled(
        qtext,
        "Inter",
        14.0 * s,
        0,
        RectF {
            x: bx + 32.0 * s,
            y: by + 6.0 * s,
            width: bw - 44.0 * s,
            height: 22.0 * s,
        },
        if st.query.is_empty() { sub } else { fg },
        false,
        true,
    );
    // Cuadrícula.
    let cols = grid_cols(width, s);
    let cell_w = 110.0 * s;
    let cell_h = 108.0 * s;
    let top = 66.0 * s;
    let start = st.scroll_row * cols;
    for (vi, &ei) in st.filtered.iter().enumerate().skip(start) {
        let row = vi / cols;
        let col = vi % cols;
        let cx0 = 24.0 * s + col as f32 * cell_w;
        let cy0 = top + (row - st.scroll_row) as f32 * cell_h;
        if cy0 + cell_h > height as f32 - 8.0 * s {
            break;
        }
        let (title, path) = st.entries[ei].clone();
        if vi == st.selected {
            canvas.fill_rounded_rect(
                accent,
                RectF {
                    x: cx0 + 4.0 * s,
                    y: cy0 + 4.0 * s,
                    width: cell_w - 8.0 * s,
                    height: cell_h - 8.0 * s,
                },
                12.0 * s,
            );
        }
        if !st.icons.contains_key(&path) {
            if let Some((iw, ih, px)) = macdock_native::shell_com::shell_icon(&path, 48, 4) {
                if let Some(img) = BitmapImage::from_argb_pixels(iw, ih, &px) {
                    st.icons.insert(path.clone(), img);
                }
            }
        }
        let isz = 48.0 * s;
        if let Some(img) = st.icons.get(&path) {
            canvas.graphics().draw_image_full(
                img,
                (
                    (cx0 + (cell_w - isz) / 2.0) as i32,
                    (cy0 + 10.0 * s) as i32,
                    isz as i32,
                    isz as i32,
                ),
            );
        }
        canvas.draw_text_named_default(
            &title,
            "Inter",
            11.5 * s,
            RectF {
                x: cx0 + 6.0 * s,
                y: cy0 + 64.0 * s,
                width: cell_w - 12.0 * s,
                height: 34.0 * s,
            },
            if vi == st.selected {
                argb(255, 255, 255, 255)
            } else {
                fg
            },
            true,
            false,
            false,
        );
    }
}

/// Lanzador del runtime: panel centrado (`layout_bounds` del
/// modelo) con buscador y cuadrícula; Enter/clic abre y cierra.
pub fn run_launcher_window(data_dir: &str) -> i32 {
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let _ = std::fs::create_dir_all(data_dir);
    let monitors: Vec<macdock_core::geometry::MonitorGeometry> = macdock_native::monitors()
        .iter()
        .map(|m| macdock_core::geometry::MonitorGeometry {
            bounds: macdock_core::geometry::Rect {
                x: m.bounds.left,
                y: m.bounds.top,
                w: m.bounds.right - m.bounds.left,
                h: m.bounds.bottom - m.bounds.top,
            },
            work: macdock_core::geometry::Rect {
                x: m.work.left,
                y: m.work.top,
                w: m.work.right - m.work.left,
                h: m.work.bottom - m.work.top,
            },
            scale: m.scale(),
            primary: m.primary,
        })
        .collect();
    let (wl, wt, ww, wh, scale0) = crate::primary_work();
    let center_pt = (wl + ww / 2, wt + wh / 2);
    let (rect, scale) =
        macdock_launcher::layout_bounds(&monitors, center_pt.0, center_pt.1, scale0);
    let (x, y, width, height) = if rect.w > 0 {
        (rect.x, rect.y, rect.w, rect.h)
    } else {
        let w = (820.0 * scale0) as i32;
        let h = (640.0 * scale0) as i32;
        (wl + (ww - w) / 2, wt + (wh - h) / 2, w, h)
    };
    // Cristal líquido del Lanzador (config del juez): captura
    // ligera del fondo (1/8 + blur CPU, ruta de K0) una sola vez
    // al abrir, antes de mostrar la ventana. Sin config, sólido.
    let cfg = crate::load_or_create_config(data_dir);
    let (glass_img, glass_alpha) = if cfg.lanzador_vidrio {
        let rect = macdock_native::Rect {
            left: x,
            top: y,
            right: x + width,
            bottom: y + height,
        };
        let (sw, sh) = (((width + 7) / 8).max(1), ((height + 7) / 8).max(1));
        let img = macdock_native::capture::capture_rect_scaled(rect, sw, sh).and_then(
            |(_w, _h, mut px)| {
                for p in px.iter_mut() {
                    *p |= 0xFF00_0000;
                }
                let radius = cfg.lanzador_vidrio_desenfoque.clamp(1, 24);
                let blurred = crate::glass_blur(&px, sw, sh, radius, 2);
                BitmapImage::from_argb_pixels(sw, sh, &blurred)
            },
        );
        let alpha = (cfg.lanzador_vidrio_intensidad.clamp(0, 100) as u32 * 255 / 100) as u8;
        (img, alpha)
    } else {
        (None, 0)
    };
    let mut state = LauncherState {
        entries: crate::collect_shortcuts(data_dir),
        filtered: Vec::new(),
        query: String::new(),
        selected: 0,
        scroll_row: 0,
        icons: HashMap::new(),
        light: macdock_native::registry::system_uses_light_theme(),
        closed: false,
        dirty: true,
        pending_open: None,
    };
    state.refilter();
    let state = Rc::new(RefCell::new(state));
    let state_handler = state.clone();
    let cols0 = grid_cols(width, scale);
    let Some(mut window) = LayeredWindow::create(
        "MacDockLauncher",
        "Lanzador",
        x,
        y,
        width,
        height,
        Box::new(move |hwnd, msg, w, l| {
            let mut st = state_handler.borrow_mut();
            let px = (l & 0xFFFF) as i16 as i32 as f32;
            let py = ((l >> 16) & 0xFFFF) as i16 as i32 as f32;
            let cell_at = |st: &LauncherState| -> Option<usize> {
                let top = 66.0 * scale;
                if py < top || px < 24.0 * scale {
                    return None;
                }
                let col = ((px - 24.0 * scale) / (110.0 * scale)) as usize;
                if col >= cols0 {
                    return None;
                }
                let row = st.scroll_row + ((py - top) / (108.0 * scale)) as usize;
                let vi = row * cols0 + col;
                if vi < st.filtered.len() {
                    Some(vi)
                } else {
                    None
                }
            };
            match msg {
                WM_CLOSE => {
                    st.closed = true;
                    Some(0)
                }
                WM_LBUTTONDOWN => {
                    st.dirty = true;
                    activate_window(hwnd);
                    if let Some(vi) = cell_at(&st) {
                        st.selected = vi;
                    }
                    Some(0)
                }
                WM_LBUTTONDBLCLK => {
                    st.dirty = true;
                    if let Some(vi) = cell_at(&st) {
                        st.selected = vi;
                        if let Some(&ei) = st.filtered.get(vi) {
                            st.pending_open = Some(st.entries[ei].1.clone());
                        }
                    }
                    Some(0)
                }
                WM_MOUSEWHEEL => {
                    let d = ((w >> 16) & 0xFFFF) as i16 as i32;
                    st.dirty = true;
                    if d > 0 {
                        st.scroll_row = st.scroll_row.saturating_sub(1);
                    } else {
                        let max_row = st.filtered.len().div_ceil(cols0.max(1)).saturating_sub(1);
                        st.scroll_row = (st.scroll_row + 1).min(max_row);
                    }
                    Some(0)
                }
                WM_KEYDOWN => {
                    st.dirty = true;
                    let cols = cols0.max(1);
                    let rows_visible =
                        (((height as f32 - 66.0 * scale) / (108.0 * scale)) as usize).max(1);
                    let fix_scroll = |st: &mut LauncherState| {
                        let row = st.selected / cols;
                        if row < st.scroll_row {
                            st.scroll_row = row;
                        } else if row >= st.scroll_row + rows_visible {
                            st.scroll_row = row + 1 - rows_visible;
                        }
                    };
                    match w {
                        0x1B => {
                            if !st.query.is_empty() {
                                st.query.clear();
                                st.refilter();
                            } else {
                                st.closed = true;
                            }
                        }
                        0x08 => {
                            st.query.pop();
                            st.refilter();
                        }
                        0x0D => {
                            if let Some(&ei) = st.filtered.get(st.selected) {
                                st.pending_open = Some(st.entries[ei].1.clone());
                            }
                        }
                        0x24 => st.selected = 0,
                        0x23 => {
                            if !st.filtered.is_empty() {
                                st.selected = st.filtered.len() - 1;
                            }
                        }
                        0x25 => st.selected = st.selected.saturating_sub(1),
                        0x27 => {
                            if st.selected + 1 < st.filtered.len() {
                                st.selected += 1;
                            }
                        }
                        0x26 => st.selected = st.selected.saturating_sub(cols),
                        0x28 => {
                            if !st.filtered.is_empty() {
                                st.selected = (st.selected + cols).min(st.filtered.len() - 1);
                            }
                        }
                        0x21 => st.selected = st.selected.saturating_sub(cols * 3),
                        0x22 if !st.filtered.is_empty() => {
                            st.selected = (st.selected + cols * 3).min(st.filtered.len() - 1);
                        }
                        _ => {}
                    }
                    fix_scroll(&mut st);
                    Some(0)
                }
                WM_CHAR => {
                    st.dirty = true;
                    let c = char::from_u32(w as u32).unwrap_or('\0');
                    if !c.is_control() {
                        st.query.push(c);
                        st.refilter();
                    }
                    Some(0)
                }
                _ => None,
            }
        }),
    ) else {
        return 1;
    };
    let Some(dc) = window.dc() else {
        window.destroy();
        return 1;
    };
    let Some(canvas) = Canvas::from_hdc(dc) else {
        window.destroy();
        return 1;
    };
    window.show_no_activate();
    window.activate();
    draw_launcher(
        &canvas,
        &mut state.borrow_mut(),
        width,
        height,
        scale,
        glass_img.as_ref(),
        glass_alpha,
    );
    state.borrow_mut().dirty = false;
    window.present(x, y, 255);
    loop {
        if let Some(p) = state.borrow_mut().pending_open.take() {
            macdock_native::shell_execute_open(std::path::Path::new(&p));
            break;
        }
        {
            let st = state.borrow();
            if st.closed {
                break;
            }
            if st.dirty {
                drop(st);
                draw_launcher(
                    &canvas,
                    &mut state.borrow_mut(),
                    width,
                    height,
                    scale,
                    glass_img.as_ref(),
                    glass_alpha,
                );
                window.present(x, y, 255);
                state.borrow_mut().dirty = false;
                continue;
            }
        }
        if macdock_native::window::wait_for_message(Some(250)) {
            pump_for(0, &mut || {});
        }
    }
    window.destroy();
    0
}
