//! Popup de volumen por aplicación (Control Center clásico).
//! Lista filas agrupadas o por sesión según ajustes, refresca la
//! instantánea del servicio de audio y admite ratón y teclado.

use macdock_core::Config;
use macdock_media::volume::{group_sessions, AudioRow, RawSession};
use macdock_native::gdiplus::RectF;
use macdock_native::window::{activate_window, LayeredWindow};
use macdock_render::canvas::{Canvas, FontKind};
use std::cell::RefCell;
use std::rc::Rc;

const WM_CLOSE: u32 = 0x0010;
const WM_KEYDOWN: u32 = 0x0100;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_MOUSEWHEEL: u32 = 0x020A;
const ROW_H: f32 = 44.0;
const HDR_H: f32 = 34.0;
const VISIBLE: usize = 6;

struct VolState {
    rows: Vec<AudioRow>,
    generation: u64,
    selected: usize,
    scroll: usize,
    light: bool,
    closed: bool,
    dirty: bool,
    cfg: Config,
    _lease: macdock_native::audio_service::AudioLease,
}

fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

fn apply_row(row: &AudioRow, volume: f32, muted: bool) {
    for pid in row.pids.clone() {
        macdock_native::sys::set_audio_session_volume(pid, volume, muted);
    }
}

fn config_rows(cfg: &Config, raw: Vec<RawSession>) -> Vec<AudioRow> {
    group_sessions(
        &raw,
        cfg.volumen_app_agrupar != 0,
        cfg.volumen_app_sistema,
        &cfg.volumen_app_ocultas,
    )
}

fn raw_from_snapshot() -> Vec<RawSession> {
    macdock_native::audio_service::query_sessions()
        .into_iter()
        .map(|s| RawSession {
            pid: s.pid,
            name: s.name,
            exe_path: s.exe_path,
            volume: s.volume,
            muted: s.muted,
            active: s.active,
        })
        .collect()
}

fn ensure_visible(st: &mut VolState) {
    if st.selected < st.scroll {
        st.scroll = st.selected;
    }
    if st.selected >= st.scroll + VISIBLE {
        st.scroll = st.selected + 1 - VISIBLE;
    }
}

fn handle_key(st: &mut VolState, key: usize) {
    if st.rows.is_empty() {
        return;
    }
    let last = st.rows.len() - 1;
    match key {
        0x26 => st.selected = st.selected.saturating_sub(1),
        0x28 => st.selected = (st.selected + 1).min(last),
        0x21 => st.selected = st.selected.saturating_sub(VISIBLE),
        0x22 => st.selected = (st.selected + VISIBLE).min(last),
        0x4D => {
            let muted = !st.rows[st.selected].muted;
            st.rows[st.selected].muted = muted;
            apply_row(&st.rows[st.selected], st.rows[st.selected].volume, muted);
        }
        0x25 | 0x6D | 0x2D => {
            let v = (st.rows[st.selected].volume - 0.05).clamp(0.0, 1.0);
            st.rows[st.selected].volume = v;
            st.rows[st.selected].muted = false;
            apply_row(&st.rows[st.selected], v, false);
        }
        0x27 | 0x6B | 0x2B => {
            let v = (st.rows[st.selected].volume + 0.05).clamp(0.0, 1.0);
            st.rows[st.selected].volume = v;
            st.rows[st.selected].muted = false;
            apply_row(&st.rows[st.selected], v, false);
        }
        _ => {}
    }
    ensure_visible(st);
}

fn draw_volumes(canvas: &Canvas, st: &VolState, width: i32, height: i32, s: f32) {
    let (bg, fg, sub, box_bg, hover_bg) = if st.light {
        (
            argb(255, 246, 246, 248),
            argb(255, 28, 28, 30),
            argb(255, 120, 120, 128),
            argb(255, 226, 226, 232),
            argb(255, 232, 232, 238),
        )
    } else {
        (
            argb(255, 40, 40, 44),
            argb(255, 236, 236, 240),
            argb(255, 150, 150, 160),
            argb(255, 56, 56, 62),
            argb(255, 58, 58, 64),
        )
    };
    let accent = if st.light {
        argb(255, 38, 38, 42)
    } else {
        argb(255, 236, 236, 240)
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
        12.0 * s,
    );
    canvas.draw_text(
        "Aplicaciones",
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
    if st.rows.is_empty() {
        canvas.draw_text(
            "Ninguna app está reproduciendo sonido",
            FontKind::Regular,
            11.5 * s,
            RectF {
                x: 16.0 * s,
                y: HDR_H * s + 10.0 * s,
                width: width as f32 - 32.0 * s,
                height: 20.0 * s,
            },
            sub,
            false,
        );
        return;
    }
    let end = (st.scroll + VISIBLE).min(st.rows.len());
    for (slot, idx) in (st.scroll..end).enumerate() {
        let row = &st.rows[idx];
        let ry = HDR_H * s + slot as f32 * ROW_H * s;
        if idx == st.selected {
            canvas.fill_rounded_rect(
                hover_bg,
                RectF {
                    x: 8.0 * s,
                    y: ry + 2.0 * s,
                    width: width as f32 - 16.0 * s,
                    height: ROW_H * s - 4.0 * s,
                },
                7.0 * s,
            );
        }
        let glyph = if row.muted {
            "\u{E74F}"
        } else if row.active {
            "\u{E767}"
        } else {
            "\u{E768}"
        };
        canvas.draw_text_named_styled(
            glyph,
            "Segoe MDL2 Assets",
            15.0 * s,
            0,
            RectF {
                x: 14.0 * s,
                y: ry + 12.0 * s,
                width: 22.0 * s,
                height: 20.0 * s,
            },
            if row.muted { sub } else { fg },
            true,
            true,
        );
        canvas.draw_text_named_default(
            &row.name,
            "Inter",
            12.5 * s,
            RectF {
                x: 40.0 * s,
                y: ry + 5.0 * s,
                width: width as f32 - 56.0 * s - 120.0 * s,
                height: 18.0 * s,
            },
            fg,
            false,
            false,
            true,
        );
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
        if row.volume > 0.0 && !row.muted {
            canvas.fill_rounded_rect(
                accent,
                RectF {
                    x: tx,
                    y: ty - 3.0 * s,
                    width: tw * row.volume,
                    height: 6.0 * s,
                },
                3.0 * s,
            );
        }
        let kx = tx + tw * row.volume - 7.0 * s;
        canvas.fill_ellipse(
            argb(255, 255, 255, 255),
            kx as i32,
            (ty - 7.0 * s) as i32,
            (14.0 * s) as i32,
            (14.0 * s) as i32,
        );
        let pct = if row.muted {
            "Silenciado".to_string()
        } else {
            format!("{}%", (row.volume * 100.0).round() as i32)
        };
        canvas.draw_text(
            &pct,
            FontKind::Regular,
            10.5 * s,
            RectF {
                x: 40.0 * s,
                y: ry + 25.0 * s,
                width: 100.0 * s,
                height: 16.0 * s,
            },
            sub,
            false,
        );
    }
}

/// Popup del Centro clásico, anclado bajo la barra o junto al Centro.
pub fn run_volume_popup(anchor_x: i32, light: bool, cfg: &Config) -> i32 {
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let (wl, wt, ww, _wh, scale) = crate::primary_work();
    let lease = macdock_native::audio_service::AudioLease::new();
    let cfg = cfg.clone();
    let rows = config_rows(&cfg, raw_from_snapshot());
    let (generation, _) = macdock_native::audio_service::snapshot();
    let width = (380.0 * scale) as i32;
    let shown = rows.len().clamp(1, VISIBLE) as f32;
    let height = ((HDR_H + shown * ROW_H + 12.0) * scale) as i32;
    let mut x = anchor_x - width;
    let y = wt + 8;
    if x < wl + 4 {
        x = wl + 4;
    }
    if x + width > wl + ww - 4 {
        x = wl + ww - width - 4;
    }
    let state = Rc::new(RefCell::new(VolState {
        rows,
        generation,
        selected: 0,
        scroll: 0,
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
                    let slot = ((py - HDR_H * scale) / (ROW_H * scale)) as usize;
                    let idx = st.scroll + slot;
                    if idx >= st.rows.len() || slot >= VISIBLE {
                        st.closed = true;
                        return Some(0);
                    }
                    st.selected = idx;
                    let tw = 120.0 * scale;
                    let tx = width as f32 - 16.0 * scale - tw;
                    if px < 38.0 * scale {
                        let muted = !st.rows[idx].muted;
                        st.rows[idx].muted = muted;
                        apply_row(&st.rows[idx], st.rows[idx].volume, muted);
                    } else if px >= tx && px < tx + tw {
                        let v = ((px - tx) / tw).clamp(0.0, 1.0);
                        st.rows[idx].volume = v;
                        st.rows[idx].muted = false;
                        apply_row(&st.rows[idx], v, false);
                    }
                    Some(0)
                }
                WM_MOUSEWHEEL => {
                    let delta = ((w >> 16) as i16) as i32;
                    if delta > 0 {
                        st.selected = st.selected.saturating_sub(1);
                    } else if delta < 0 && st.selected + 1 < st.rows.len() {
                        st.selected += 1;
                    }
                    ensure_visible(&mut st);
                    st.dirty = true;
                    Some(0)
                }
                WM_KEYDOWN => {
                    st.dirty = true;
                    if w == 0x1B {
                        st.closed = true;
                    } else {
                        handle_key(&mut st, w);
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
        let (gen, _) = macdock_native::audio_service::snapshot();
        if gen != state.borrow().generation {
            let mut st = state.borrow_mut();
            st.generation = gen;
            let raw: Vec<RawSession> = macdock_native::audio_service::snapshot()
                .1
                .into_iter()
                .map(|s| RawSession {
                    pid: s.pid,
                    name: s.name,
                    exe_path: s.exe_path,
                    volume: s.volume,
                    muted: s.muted,
                    active: s.active,
                })
                .collect();
            st.rows = config_rows(&st.cfg, raw);
            if st.selected >= st.rows.len() {
                st.selected = st.rows.len().saturating_sub(1);
            }
            ensure_visible(&mut st);
            st.dirty = true;
            continue;
        }
        if !crate::modal_loop::pump(100) {
            break;
        }
    }
    window.destroy();
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(key: &str, pid: u32) -> AudioRow {
        AudioRow {
            key: key.into(),
            name: key.into(),
            exe_path: format!("C:\\{key}.exe"),
            pids: vec![pid],
            volume: 0.4,
            muted: false,
            active: false,
        }
    }

    #[test]
    fn popup_rows_honour_grouping_hidden_and_system_settings() {
        let raw = vec![
            RawSession {
                pid: 0,
                name: "Sistema".into(),
                exe_path: String::new(),
                volume: 0.2,
                muted: false,
                active: false,
            },
            RawSession {
                pid: 4,
                name: "Juego".into(),
                exe_path: "C:\\Juego.exe".into(),
                volume: 0.2,
                muted: false,
                active: false,
            },
            RawSession {
                pid: 5,
                name: "Juego".into(),
                exe_path: "C:\\Juego.exe".into(),
                volume: 0.6,
                muted: false,
                active: true,
            },
            RawSession {
                pid: 6,
                name: "Oculta".into(),
                exe_path: "C:\\Oculta.exe".into(),
                volume: 0.4,
                muted: false,
                active: true,
            },
        ];
        let mut cfg = Config::default();
        assert_eq!(config_rows(&cfg, raw.clone()).len(), 2);
        cfg.volumen_app_agrupar = 1;
        assert_eq!(config_rows(&cfg, raw.clone()).len(), 3);
        cfg.volumen_app_sistema = true;
        assert_eq!(config_rows(&cfg, raw.clone()).len(), 4);
        cfg.volumen_app_ocultas = vec!["oculta".into()];
        let rows = config_rows(&cfg, raw);
        assert_eq!(rows.len(), 3);
        assert!(rows.iter().all(|r| r.name != "Oculta"));
    }

    #[test]
    fn selection_scrolls_after_six_and_keys_adjust_focus() {
        let cfg = Config::default();
        let lease = macdock_native::audio_service::AudioLease::new();
        let mut st = VolState {
            rows: (0..8)
                .map(|i| row(&format!("app{i}"), i as u32 + 1))
                .collect(),
            generation: 0,
            selected: 0,
            scroll: 0,
            light: true,
            closed: false,
            dirty: true,
            cfg,
            _lease: lease,
        };
        for _ in 0..7 {
            st.selected = (st.selected + 1).min(st.rows.len() - 1);
            ensure_visible(&mut st);
        }
        assert_eq!(st.selected, 7);
        assert_eq!(st.scroll, 2);
        handle_key(&mut st, 0x25);
        assert!((st.rows[7].volume - 0.35).abs() < 1e-6);
        handle_key(&mut st, 0x27);
        handle_key(&mut st, 0x27);
        assert!((st.rows[7].volume - 0.45).abs() < 1e-6);
        handle_key(&mut st, 0x4D);
        assert!(st.rows[7].muted);
        handle_key(&mut st, 0x26);
        assert_eq!(st.selected, 6);
    }
}
