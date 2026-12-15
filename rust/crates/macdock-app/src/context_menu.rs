//! Menú contextual propio (estilo del puerto, como los menús del
//! Dock): ventana en capa con filas, hover, marcas de verificación
//! y separadores. Bloqueante: devuelve el índice elegido o None
//! (Escape / clic fuera de las filas). Lo usan el Finder y
//! cualquier superficie que necesite un menú rápido.

use macdock_native::gdiplus::RectF;
use macdock_native::window::{activate_window, pump_for, LayeredWindow};
use macdock_render::canvas::{Canvas, FontKind};
use std::cell::RefCell;
use std::rc::Rc;

const WM_CLOSE: u32 = 0x0010;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_KEYDOWN: u32 = 0x0100;

#[derive(Clone, Debug)]
pub struct CtxItem {
    pub label: String,
    pub enabled: bool,
    pub checked: bool,
    pub separator: bool,
    /// Punto de color (etiquetas del Finder) a la izquierda.
    pub dot: Option<u32>,
}

impl CtxItem {
    pub fn new(label: &str) -> Self {
        CtxItem {
            label: label.to_string(),
            enabled: true,
            checked: false,
            separator: false,
            dot: None,
        }
    }
    pub fn check(label: &str, checked: bool) -> Self {
        CtxItem {
            label: label.to_string(),
            enabled: true,
            checked,
            separator: false,
            dot: None,
        }
    }
    pub fn sep() -> Self {
        CtxItem {
            label: String::new(),
            enabled: false,
            checked: false,
            separator: true,
            dot: None,
        }
    }
    pub fn with_dot(mut self, color: u32) -> Self {
        self.dot = Some(color);
        self
    }
}

struct CtxState {
    hover: i32,
    result: Option<usize>,
    closed: bool,
}

fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

const ROW_H: f32 = 26.0;

fn ctx_row_at(px: f32, py: f32, width: i32, s: f32, items: &[CtxItem]) -> i32 {
    if px < 6.0 * s || px >= width as f32 - 6.0 * s {
        return -1;
    }
    let rel = (py - 6.0 * s) / (ROW_H * s);
    if rel < 0.0 {
        return -1;
    }
    let idx = rel as i32;
    if idx < items.len() as i32 && !items[idx as usize].separator {
        idx
    } else {
        -1
    }
}

/// Muestra el menú en (x, y) de pantalla y devuelve la elección.
pub fn run_context_menu(x: i32, y: i32, items: &[CtxItem], light: bool) -> Option<usize> {
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let (wl, wt, ww, wh, s) = crate::primary_work();
    // Ancho según la etiqueta más larga (medida en un lienzo 1×1).
    let mut text_w = 0.0f32;
    if let Some(surf) = macdock_native::LayeredSurface::create(0, 1, 1) {
        if let Some(c) = Canvas::from_hdc(surf.dc()) {
            for it in items {
                if !it.separator {
                    let (w, _) = c.measure_text_named(&it.label, "Inter", 12.5 * s);
                    text_w = text_w.max(w);
                }
            }
        }
    }
    let width = (text_w + 56.0 * s).clamp(180.0 * s, 420.0 * s) as i32;
    let height = ((items.len() as f32 * ROW_H + 12.0) * s) as i32;
    let x = x.clamp(wl + 4, (wl + ww - width - 4).max(wl + 4));
    let y = y.clamp(wt + 4, (wt + wh - height - 4).max(wt + 4));
    let state = Rc::new(RefCell::new(CtxState {
        hover: -1,
        result: None,
        closed: false,
    }));
    let handler_state = state.clone();
    let items_h = items.to_vec();
    let mut window = LayeredWindow::create(
        "MacDockContextMenu",
        "Menú",
        x,
        y,
        width,
        height,
        Box::new(move |hwnd, msg, w, l| {
            let px = (l & 0xFFFF) as i16 as i32 as f32;
            let py = ((l >> 16) & 0xFFFF) as i16 as i32 as f32;
            match msg {
                WM_CLOSE => {
                    handler_state.borrow_mut().closed = true;
                    Some(0)
                }
                WM_LBUTTONDOWN => {
                    activate_window(hwnd);
                    let idx = ctx_row_at(px, py, width, s, &items_h);
                    let mut st = handler_state.borrow_mut();
                    if idx >= 0 && items_h[idx as usize].enabled {
                        st.result = Some(idx as usize);
                    }
                    st.closed = true;
                    Some(0)
                }
                WM_MOUSEMOVE => {
                    let idx = ctx_row_at(px, py, width, s, &items_h);
                    let mut st = handler_state.borrow_mut();
                    if st.hover != idx {
                        st.hover = idx;
                    }
                    Some(0)
                }
                WM_KEYDOWN => {
                    if w == 0x1B {
                        handler_state.borrow_mut().closed = true;
                    }
                    Some(0)
                }
                _ => None,
            }
        }),
    )?;
    let dc = match window.dc() {
        Some(d) => d,
        None => {
            window.destroy();
            return None;
        }
    };
    let canvas = match Canvas::from_hdc(dc) {
        Some(c) => c,
        None => {
            window.destroy();
            return None;
        }
    };
    window.show_no_activate();
    window.activate();
    let draw = |canvas: &Canvas, st: &CtxState| {
        let (bg, fg, sub, hover_bg, border) = if light {
            (
                argb(255, 248, 248, 250),
                argb(255, 28, 28, 30),
                argb(255, 150, 150, 160),
                argb(255, 226, 226, 232),
                argb(255, 210, 210, 218),
            )
        } else {
            (
                argb(255, 43, 43, 48),
                argb(255, 240, 240, 245),
                argb(255, 150, 150, 160),
                argb(255, 70, 70, 80),
                argb(255, 80, 80, 90),
            )
        };
        canvas.clear(0, width, height);
        canvas.fill_rounded_rect(
            bg,
            RectF {
                x: 0.0,
                y: 0.0,
                width: width as f32,
                height: height as f32,
            },
            10.0 * s,
        );
        canvas.stroke_rounded_rect(
            border,
            1.0,
            RectF {
                x: 0.5,
                y: 0.5,
                width: width as f32 - 1.0,
                height: height as f32 - 1.0,
            },
            10.0 * s,
        );
        for (i, it) in items.iter().enumerate() {
            let ry = 6.0 * s + i as f32 * ROW_H * s;
            if it.separator {
                canvas.fill_rect(
                    border,
                    (10.0 * s) as i32,
                    (ry + ROW_H * s / 2.0) as i32,
                    (width as f32 - 20.0 * s) as i32,
                    1,
                );
                continue;
            }
            if st.hover == i as i32 {
                canvas.fill_rounded_rect(
                    hover_bg,
                    RectF {
                        x: 6.0 * s,
                        y: ry + 1.0 * s,
                        width: width as f32 - 12.0 * s,
                        height: ROW_H * s - 2.0 * s,
                    },
                    6.0 * s,
                );
            }
            if it.checked {
                canvas.draw_text(
                    "\u{2713}",
                    FontKind::Regular,
                    12.0 * s,
                    RectF {
                        x: 10.0 * s,
                        y: ry + 5.0 * s,
                        width: 16.0 * s,
                        height: 16.0 * s,
                    },
                    fg,
                    true,
                );
            }
            if let Some(dot) = it.dot {
                let r = 4.5 * s;
                canvas.fill_ellipse(
                    dot,
                    (16.0 * s) as i32,
                    (ry + ROW_H * s / 2.0 - r) as i32,
                    (r * 2.0) as i32,
                    (r * 2.0) as i32,
                );
            }
            canvas.draw_text_named_default(
                &it.label,
                "Inter",
                12.5 * s,
                RectF {
                    x: 30.0 * s,
                    y: ry + 5.0 * s,
                    width: width as f32 - 40.0 * s,
                    height: 17.0 * s,
                },
                if it.enabled { fg } else { sub },
                false,
                false,
                true,
            );
        }
    };
    draw(&canvas, &state.borrow());
    window.present(x, y, 255);
    let mut last_hover = -2i32;
    loop {
        {
            let st = state.borrow();
            if st.closed {
                break;
            }
            if st.hover != last_hover {
                last_hover = st.hover;
                drop(st);
                draw(&canvas, &state.borrow());
                window.present(x, y, 255);
                continue;
            }
        }
        if macdock_native::window::wait_for_message(Some(120)) {
            pump_for(0, &mut || {});
        }
    }
    let result = state.borrow().result;
    window.destroy();
    result
}
