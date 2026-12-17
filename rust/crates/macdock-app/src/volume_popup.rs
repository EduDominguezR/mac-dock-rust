//! Popup de volumen por aplicación (Ola M): lista las sesiones
//! de audio con su nivel y permite ajustar/silenciar cada una.
//! Se abre desde el botón de salida de audio del Centro clásico
//! y desde la pieza de música/dispositivos de Cápsulas.

use macdock_native::gdiplus::RectF;
use macdock_native::sys::AudioSessionInfo;
use macdock_native::window::{activate_window, LayeredWindow};
use macdock_render::canvas::{Canvas, FontKind};
use std::cell::RefCell;
use std::rc::Rc;

const WM_CLOSE: u32 = 0x0010;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_KEYDOWN: u32 = 0x0100;

struct VolState {
    sessions: Vec<AudioSessionInfo>,
    generation: u64,
    light: bool,
    closed: bool,
    dirty: bool,
    cfg: macdock_core::config::Config,
    _lease: macdock_native::audio_service::AudioLease,
}

fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

const ROW_H: f32 = 44.0;
const HDR_H: f32 = 34.0;

fn draw_volumes(canvas: &Canvas, st: &VolState, width: i32, height: i32, s: f32) {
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
    canvas.fill_rounded_rect(
        bg,
        RectF {
            x: 0.0,
            y: 0.0,
            width: width as f32,
            height: height as f32,
        },
        12.0 * s,
    );
    canvas.draw_text(
        "Volumen por aplicación",
        FontKind::SemiBold,
        13.0 * s,
        RectF {
            x: 16.0 * s,
            y: 8.0 * s,
            width: width as f32 - 32.0 * s,
            height: 20.0 * s,
        },
        fg,
        false,
    );
    if st.sessions.is_empty() {
        canvas.draw_text(
            "Sin sesiones de audio",
            FontKind::Regular,
            12.5 * s,
            RectF {
                x: 16.0 * s,
                y: HDR_H * s + 6.0 * s,
                width: width as f32 - 32.0 * s,
                height: 20.0 * s,
            },
            sub,
            false,
        );
        return;
    }
    for (i, sess) in st.sessions.iter().enumerate() {
        let ry = HDR_H * s + i as f32 * ROW_H * s;
        canvas.draw_text_named_styled(
            if sess.muted { "\u{E74F}" } else { "\u{E767}" },
            "Segoe MDL2 Assets",
            15.0 * s,
            0,
            RectF {
                x: 14.0 * s,
                y: ry + 12.0 * s,
                width: 22.0 * s,
                height: 20.0 * s,
            },
            if sess.muted { sub } else { fg },
            true,
            true,
        );
        canvas.draw_text_named_default(
            &sess.name,
            "Inter",
            12.5 * s,
            RectF {
                x: 40.0 * s,
                y: ry + 4.0 * s,
                width: width as f32 - 56.0 * s - 120.0 * s,
                height: 18.0 * s,
            },
            fg,
            false,
            false,
            true,
        );
        // Deslizador a la derecha.
        let tw = 120.0 * s;
        let tx = width as f32 - 16.0 * s - tw;
        let ty = ry + ROW_H * s / 2.0;
        canvas.fill_rounded_rect(
            box_bg,
            RectF {
                x: tx,
                y: ty - 3.0 * s,
                width: tw,
                height: 6.0 * s,
            },
            3.0 * s,
        );
        if sess.volume > 0.0 && !sess.muted {
            canvas.fill_rounded_rect(
                accent,
                RectF {
                    x: tx,
                    y: ty - 3.0 * s,
                    width: tw * sess.volume,
                    height: 6.0 * s,
                },
                3.0 * s,
            );
        }
        let kx = tx + tw * sess.volume - 7.0 * s;
        canvas.fill_ellipse(
            argb(255, 255, 255, 255),
            kx as i32,
            (ty - 7.0 * s) as i32,
            (14.0 * s) as i32,
            (14.0 * s) as i32,
        );
        let pct = format!("{}%", (sess.volume * 100.0).round() as i32);
        canvas.draw_text(
            &pct,
            FontKind::Regular,
            11.0 * s,
            RectF {
                x: 40.0 * s,
                y: ry + 24.0 * s,
                width: 60.0 * s,
                height: 16.0 * s,
            },
            sub,
            false,
        );
    }
}

/// Popup de volumen por app anclado bajo la barra (esquina
/// superior derecha o junto al Centro). Bloqueante como el
/// resto de popups: se destruye al cerrar.
fn filter_sessions(
    sessions: Vec<AudioSessionInfo>,
    cfg: &macdock_core::config::Config,
) -> Vec<AudioSessionInfo> {
    let hidden: Vec<String> = cfg
        .volumen_app_ocultas
        .iter()
        .map(|name| name.to_lowercase())
        .collect();
    sessions
        .into_iter()
        .filter(|s| cfg.volumen_app_sistema || s.pid != 0)
        .filter(|s| {
            let name = s.name.to_lowercase();
            let path = s.exe_path.to_lowercase();
            !hidden
                .iter()
                .any(|h| h == &name || (!path.is_empty() && h == &path))
        })
        .collect()
}

pub fn run_volume_popup(anchor_x: i32, light: bool, cfg: &macdock_core::config::Config) -> i32 {
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let (wl, wt, ww, _wh, scale) = crate::primary_work();
    let lease = macdock_native::audio_service::AudioLease::new();
    let cfg = cfg.clone();
    let sessions = filter_sessions(macdock_native::audio_service::query_sessions(), &cfg);
    let generation = macdock_native::audio_service::snapshot().0;
    let width = (380.0 * scale) as i32;
    let rows = sessions.len().clamp(1, 6) as f32;
    let height = ((HDR_H + rows * ROW_H + 12.0) * scale) as i32;
    let mut x = anchor_x - width;
    let y = wt + 8;
    if x < wl + 4 {
        x = wl + 4;
    }
    if x + width > wl + ww - 4 {
        x = wl + ww - width - 4;
    }
    let state = Rc::new(RefCell::new(VolState {
        sessions,
        generation,
        light,
        closed: false,
        dirty: true,
        cfg,
        _lease: lease,
    }));
    let handler_state = state.clone();
    let Some(mut window) = LayeredWindow::create(
        "MacDockVolume",
        "Volumen por aplicación",
        x,
        y,
        width,
        height,
        Box::new(move |hwnd, msg, w, l| {
            let mut st = handler_state.borrow_mut();
            match msg {
                WM_CLOSE => {
                    st.closed = true;
                    Some(0)
                }
                WM_LBUTTONDOWN => {
                    st.dirty = true;
                    activate_window(hwnd);
                    let px = (l & 0xFFFF) as i16 as i32 as f32;
                    let py = ((l >> 16) & 0xFFFF) as i16 as i32 as f32;
                    if py < HDR_H * scale {
                        st.closed = true;
                        return Some(0);
                    }
                    let idx = ((py - HDR_H * scale) / (ROW_H * scale)) as usize;
                    if idx >= st.sessions.len() {
                        if !st.sessions.is_empty() {
                            st.closed = true;
                        }
                        return Some(0);
                    }
                    let tw = 120.0 * scale;
                    let tx = width as f32 - 16.0 * scale - tw;
                    let sess = &mut st.sessions[idx];
                    if px < 38.0 * scale {
                        // Altavoz: alternar silencio.
                        sess.muted = !sess.muted;
                        let (pid, v, m) = (sess.pid, sess.volume, sess.muted);
                        macdock_native::sys::set_audio_session_volume(pid, v, m);
                    } else if px >= tx && px < tx + tw {
                        let v = ((px - tx) / tw).clamp(0.0, 1.0);
                        sess.volume = v;
                        if v > 0.0 {
                            sess.muted = false;
                        }
                        let (pid, vv, m) = (sess.pid, sess.volume, sess.muted);
                        macdock_native::sys::set_audio_session_volume(pid, vv, m);
                    }
                    Some(0)
                }
                WM_KEYDOWN => {
                    st.dirty = true;
                    if w == 0x1B {
                        st.closed = true;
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
    draw_volumes(&canvas, &state.borrow(), width, height, scale);
    state.borrow_mut().dirty = false;
    window.present(x, y, 255);
    loop {
        {
            let st = state.borrow();
            if st.closed {
                break;
            }
            if st.dirty {
                drop(st);
                draw_volumes(&canvas, &state.borrow(), width, height, scale);
                window.present(x, y, 255);
                state.borrow_mut().dirty = false;
                continue;
            }
        }
        let (gen, latest) = macdock_native::audio_service::snapshot();
        if gen != state.borrow().generation {
            let mut st = state.borrow_mut();
            st.generation = gen;
            st.sessions = filter_sessions(latest, &st.cfg);
            st.dirty = true;
            continue;
        }
        if !crate::modal_loop::pump(250) {
            break;
        }
    }
    window.destroy();
    0
}
