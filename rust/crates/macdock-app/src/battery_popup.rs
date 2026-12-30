//! Popup de periféricos en ventana real (Ola C, BH1-C): filas con
//! anillo, glifo, nombre y estado; navegación con teclado/rueda
//! (`PopupListState` de macdock-battery, la lógica de BH1-C).

use macdock_battery::ring::draw_ring;
#[cfg(feature = "test-harness")]
use macdock_battery::{scan_hub, PeripheralState};
use macdock_native::gdiplus::RectF;
#[cfg(feature = "test-harness")]
#[cfg(feature = "test-harness")]
use macdock_native::window::pump_for;
use macdock_native::window::LayeredWindow;
use macdock_render::canvas::{Canvas, FontKind};

fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

#[cfg(feature = "test-harness")]
pub fn run_battery_popup_test(data_dir: &str) -> i32 {
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let _ = std::fs::create_dir_all(data_dir);
    let dir = std::path::Path::new(data_dir);
    // Lecturas reales PnP + sintéticas si no hay periféricos en esta máquina.
    let mut errors = Vec::new();
    let pnp = macdock_battery::pnp::PnpBatteryProvider;
    let readings = scan_hub(&[&pnp], &|| false, &|| 0, &mut errors);
    let now = crate::anim_engine::now_ms();
    let mut state = PeripheralState::default();
    if readings.is_empty() {
        let synthetic = macdock_battery::DeviceBattery::at(
            "sintetico-1",
            "Ratón de prueba",
            "Ratón",
            Some(66),
            None,
            Some(true),
            "Prueba",
            now,
        );
        state.apply(&[synthetic], now);
    } else {
        state.apply(&readings, now);
    }
    let entries: Vec<_> = state.entries.clone();
    let scale = crate::primary_work().4;
    let row_h = 52.0 * scale;
    let rows_visible = entries.len().clamp(1, 4);
    let width = (336.0 * scale) as i32;
    let height = ((12.0 + 36.0) * 2.0 * scale + rows_visible as f32 * row_h + 12.0 * scale) as i32;
    let (wl, wt, ww, _, _) = crate::primary_work();
    let x = wl + ww - width - (8.0 * scale) as i32;
    let y = wt + (40.0 * scale) as i32;
    let Some(mut window) = LayeredWindow::create(
        "MacDockBatteryPopup",
        "Periféricos",
        x,
        y,
        width,
        height,
        Box::new(|_, _, _, _| None),
    ) else {
        crate::out("BATTERY_POPUP_FAIL crear ventana");
        return 1;
    };
    let Some(dc) = window.dc() else {
        crate::out("BATTERY_POPUP_FAIL sin DC");
        return 1;
    };
    let Some(canvas) = Canvas::from_hdc(dc) else {
        crate::out("BATTERY_POPUP_FAIL sin canvas");
        return 1;
    };
    window.show_no_activate();
    let mut popup = macdock_battery::popup::PopupListState::new(4);
    popup.set_entries(&entries.iter().map(|e| e.id.clone()).collect::<Vec<_>>());
    let mut stats = macdock_render::FrameStats::default();
    let mut draw = |canvas: &Canvas, popup: &macdock_battery::popup::PopupListState| {
        let started = std::time::Instant::now();
        canvas.clear(0, width, height);
        canvas.fill_rounded_rect(
            argb(245, 250, 250, 252),
            RectF {
                x: 0.0,
                y: 0.0,
                width: width as f32,
                height: height as f32,
            },
            14.0 * scale,
        );
        canvas.stroke_rounded_rect(
            argb(255, 210, 210, 218),
            1.0,
            RectF {
                x: 0.5,
                y: 0.5,
                width: width as f32 - 1.0,
                height: height as f32 - 1.0,
            },
            14.0 * scale,
        );
        canvas.draw_text(
            "Periféricos",
            FontKind::SemiBold,
            15.0 * scale,
            RectF {
                x: 14.0 * scale,
                y: 10.0 * scale,
                width: 200.0 * scale,
                height: 22.0 * scale,
            },
            argb(255, 28, 28, 30),
            false,
        );
        if entries.is_empty() {
            canvas.draw_text(
                "Sin periféricos con batería.",
                FontKind::Regular,
                12.0 * scale,
                RectF {
                    x: 14.0 * scale,
                    y: 44.0 * scale,
                    width: width as f32 - 28.0 * scale,
                    height: 20.0 * scale,
                },
                argb(255, 120, 120, 128),
                false,
            );
        }
        let top = popup.scroll_top();
        for (vi, entry) in entries.iter().enumerate().skip(top as usize).take(4) {
            let ry = (48.0 * scale) + (vi - top as usize) as f32 * row_h;
            if vi as i32 == popup.selected_index() {
                canvas.fill_rounded_rect(
                    argb(255, 228, 232, 238),
                    RectF {
                        x: 6.0 * scale,
                        y: ry,
                        width: width as f32 - 12.0 * scale,
                        height: row_h - 2.0 * scale,
                    },
                    8.0 * scale,
                );
            }
            let ring = (38.0 * scale).min(row_h - 12.0 * scale);
            draw_ring(
                canvas,
                16.0 * scale,
                ry + 4.0 * scale,
                ring,
                entry,
                now,
                true,
                0,
                0,
                false,
            );
            canvas.draw_text(
                &entry.name,
                FontKind::SemiBold,
                13.0 * scale,
                RectF {
                    x: 64.0 * scale,
                    y: ry + 4.0 * scale,
                    width: width as f32 - 80.0 * scale,
                    height: 18.0 * scale,
                },
                argb(255, 28, 28, 30),
                false,
            );
            canvas.draw_text(
                &entry.status_text(now, true),
                FontKind::Regular,
                11.0 * scale,
                RectF {
                    x: 64.0 * scale,
                    y: ry + 24.0 * scale,
                    width: width as f32 - 80.0 * scale,
                    height: 16.0 * scale,
                },
                argb(255, 120, 120, 128),
                false,
            );
        }
        stats.push(started.elapsed().as_secs_f64() * 1000.0);
    };
    draw(&canvas, &popup);
    window.present(x, y, 255);
    pump_for(250, &mut || {});
    let mut captures = Vec::new();
    captures.push(crate::save_capture(
        window.hwnd(),
        &dir.join("battery-popup.bmp"),
    ));
    // Navegación BH1-C: abajo, AvPag, Inicio.
    for key in [
        macdock_battery::popup::PopupKey::Down,
        macdock_battery::popup::PopupKey::Down,
        macdock_battery::popup::PopupKey::PageDown,
        macdock_battery::popup::PopupKey::Home,
        macdock_battery::popup::PopupKey::Down,
    ] {
        popup.key(key);
    }
    popup.wheel(-120);
    draw(&canvas, &popup);
    window.present(x, y, 255);
    pump_for(200, &mut || {});
    captures.push(crate::save_capture(
        window.hwnd(),
        &dir.join("battery-popup-nav.bmp"),
    ));
    let dpi = (scale * 96.0).round() as u32;
    let summary = stats.summary_line(scale as f64, dpi);
    crate::out(&format!("Fotogramas (prueba): {summary}"));
    let _ = std::fs::write(
        dir.join("battery-popup-frames.txt"),
        format!(
            "{summary}\nframes={}\nseleccion={}\nerrores_pnp={}\n",
            stats.len(),
            popup.selected_id().unwrap_or("-"),
            errors.len()
        ),
    );
    window.destroy();
    // Fase runtime (arnés): la ventana interactiva con las mismas
    // entradas; se cierra con Esc o clic fuera desde fuera.
    if std::env::var_os("MACDOCK_TEST_BATTERY_RUNTIME").is_some() {
        let anchor = (wl + ww - width / 2, wt + (300.0 * scale) as i32);
        run_battery_popup_window(&entries, scale, true, anchor);
    }
    if captures.iter().all(|c| *c) {
        crate::out("BATTERY_POPUP_OK");
        0
    } else {
        crate::out("BATTERY_POPUP_FAIL captura");
        1
    }
}

/// Ventana del popup en el runtime (Ola C/T2): anclada sobre el anillo
/// de periféricos del Dock; clic en fila selecciona, rueda desplaza,
/// Esc o clic fuera cierran. Sin foco de teclado real (ventana
/// NOACTIVATE, como el resto: las teclas quedan para cuando la ventana
/// pueda activarse; el ratón cubre la navegación básica de BH1-C).
#[cfg(feature = "test-harness")]
pub fn run_battery_popup_window(
    entries: &[macdock_battery::PeripheralEntry],
    scale: f32,
    light: bool,
    anchor: (i32, i32),
) -> i32 {
    run_peripherals_window(
        entries,
        scale,
        light,
        anchor,
        &macdock_core::Config {
            battery_hub: false,
            ..Default::default()
        },
        &|| false,
        &|| false,
    )
}

pub(crate) fn run_peripherals_window(
    entries: &[macdock_battery::PeripheralEntry],
    scale: f32,
    light: bool,
    anchor: (i32, i32),
    cfg: &macdock_core::Config,
    owner_closed: &dyn Fn() -> bool,
    take_reopen: &dyn Fn() -> bool,
) -> i32 {
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let s = scale;
    let row_h = 52.0 * s;
    let (wl, wt, ww, wh) = macdock_native::monitors()
        .into_iter()
        .find(|m| {
            anchor.0 >= m.bounds.left
                && anchor.0 < m.bounds.right
                && anchor.1 >= m.bounds.top
                && anchor.1 < m.bounds.bottom
        })
        .map(|m| {
            (
                m.work.left,
                m.work.top,
                m.work.right - m.work.left,
                m.work.bottom - m.work.top,
            )
        })
        .unwrap_or_else(|| {
            let (l, t, w, h, _) = crate::primary_work();
            (l, t, w, h)
        });
    let rows_visible = (((wh as f32 / s - 80.0) / 52.0) as i32).clamp(1, 4);
    let width = ((360.0 * s) as i32).min(ww);
    let height = ((64.0 * s + rows_visible as f32 * row_h) as i32).min(wh);
    let x = (anchor.0 - width / 2).clamp(wl + 8, (wl + ww - width - 8).max(wl + 8));
    let y =
        (anchor.1 - height - (8.0 * s) as i32).clamp(wt + 8, (wt + wh - height - 8).max(wt + 8));
    let close_x = width - (38.0 * s) as i32;
    let row_y = (48.0 * s) as i32;
    struct PopupUi {
        click_y: Option<i32>,
        hover_y: Option<i32>,
        wheel: i32,
        key: Option<macdock_battery::popup::PopupKey>,
        closed: bool,
        device_changed: bool,
    }
    let ui = std::rc::Rc::new(std::cell::RefCell::new(PopupUi {
        click_y: None,
        hover_y: None,
        wheel: 0,
        key: None,
        closed: false,
        device_changed: false,
    }));
    let ui_handler = ui.clone();
    let Some(mut window) = LayeredWindow::create(
        "MacDockBatteryPopupRt",
        "Periféricos",
        x,
        y,
        width,
        height,
        Box::new(move |hwnd, msg, w, l| {
            let mut u = ui_handler.try_borrow_mut().ok()?;
            let py = ((l >> 16) & 0xFFFF) as i16 as i32;
            match msg {
                0x0219 if matches!(w, 7 | 0x8000 | 0x8004) => {
                    u.device_changed = true;
                    Some(0)
                }
                0x0202 => {
                    let px = (l & 0xFFFF) as i16 as i32;
                    if px >= close_x && py < row_y {
                        u.closed = true;
                    } else {
                        u.click_y = Some(py);
                    }
                    Some(0)
                }
                0x0200 => {
                    macdock_native::window::track_mouse_leave(hwnd);
                    u.hover_y = Some(py);
                    Some(0)
                }
                0x02A3 => {
                    u.hover_y = None;
                    Some(0)
                }
                0x020A => {
                    u.wheel += ((w >> 16) & 0xFFFF) as i16 as i32;
                    Some(0)
                }
                0x0100 => {
                    use macdock_battery::popup::PopupKey;
                    u.key = match w {
                        0x1B => Some(PopupKey::Escape),
                        0x0D => Some(PopupKey::Enter),
                        0x26 => Some(PopupKey::Up),
                        0x28 => Some(PopupKey::Down),
                        0x21 => Some(PopupKey::PageUp),
                        0x22 => Some(PopupKey::PageDown),
                        0x24 => Some(PopupKey::Home),
                        0x23 => Some(PopupKey::End),
                        _ => None,
                    };
                    Some(0)
                }
                0x0010 => {
                    u.closed = true;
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
    let mut device_state = macdock_battery::PeripheralState::default();
    device_state.entries = entries.to_vec();
    let mut entries = entries.to_vec();
    let mut popup = macdock_battery::popup::PopupListState::new(rows_visible);
    popup.set_entries(&entries.iter().map(|e| e.id.clone()).collect::<Vec<_>>());
    let mut rescan = cfg.battery_hub && !crate::stability_fixture();
    let mut message = if rescan {
        "Buscando periféricos…"
    } else {
        "Sin periféricos con batería."
    };
    let draw = |canvas: &Canvas,
                popup: &macdock_battery::popup::PopupListState,
                entries: &[macdock_battery::PeripheralEntry],
                hover: i32,
                message: &str| {
        let now = crate::anim_engine::now_ms();
        let palette = crate::mixer::palette(light);
        canvas.clear(0, width, height);
        canvas.fill_rounded_rect(
            palette.bg,
            RectF {
                x: 0.0,
                y: 0.0,
                width: width as f32,
                height: height as f32,
            },
            14.0 * s,
        );
        canvas.stroke_rounded_rect(
            palette.border,
            1.0,
            RectF {
                x: 0.5,
                y: 0.5,
                width: width as f32 - 1.0,
                height: height as f32 - 1.0,
            },
            14.0 * s,
        );
        canvas.draw_text(
            "Periféricos",
            FontKind::SemiBold,
            15.0 * s,
            RectF {
                x: 14.0 * s,
                y: 10.0 * s,
                width: 200.0 * s,
                height: 22.0 * scale,
            },
            palette.ink,
            false,
        );
        canvas.draw_text_named_styled(
            "×",
            "Inter",
            17.0 * s,
            0,
            RectF {
                x: close_x as f32,
                y: 5.0 * s,
                width: 30.0 * s,
                height: 28.0 * s,
            },
            palette.ink,
            true,
            true,
        );
        if entries.is_empty() {
            canvas.draw_text(
                message,
                FontKind::Regular,
                12.0 * s,
                RectF {
                    x: 14.0 * s,
                    y: 44.0 * s,
                    width: width as f32 - 28.0 * s,
                    height: 20.0 * scale,
                },
                palette.sub,
                false,
            );
        }
        let top = popup.scroll_top();
        for (vi, entry) in entries
            .iter()
            .enumerate()
            .skip(top as usize)
            .take(rows_visible as usize)
        {
            let ry = 48.0 * s + (vi - top as usize) as f32 * row_h;
            if vi as i32 == popup.selected_index() || vi as i32 == hover {
                canvas.fill_rounded_rect(
                    palette.hover,
                    RectF {
                        x: 6.0 * s,
                        y: ry,
                        width: width as f32 - 12.0 * s,
                        height: row_h - 2.0 * scale,
                    },
                    8.0 * s,
                );
            }
            if vi as i32 == popup.selected_index() {
                canvas.stroke_rounded_rect(
                    palette.focus,
                    s.max(1.0),
                    RectF {
                        x: 6.5 * s,
                        y: ry + 0.5 * s,
                        width: width as f32 - 13.0 * s,
                        height: row_h - 3.0 * s,
                    },
                    8.0 * s,
                );
            }
            let ring = (38.0 * s).min(row_h - 12.0 * s);
            draw_ring(
                canvas,
                16.0 * s,
                ry + 4.0 * s,
                ring,
                entry,
                now,
                light,
                0,
                0,
                false,
            );
            canvas.draw_text(
                &entry.name,
                FontKind::SemiBold,
                13.0 * s,
                RectF {
                    x: 64.0 * s,
                    y: ry + 4.0 * s,
                    width: width as f32 - 80.0 * scale,
                    height: 18.0 * scale,
                },
                palette.ink,
                false,
            );
            let status = entry.status_text(now, true);
            let status = if !entry.connected {
                format!("Desconectado · {status}")
            } else if entry.charging != Some(true)
                && entry.display_percent(now).is_some_and(|p| p <= 15)
            {
                format!("{status} · Batería baja")
            } else {
                status
            };
            canvas.draw_text(
                &status,
                FontKind::Regular,
                11.0 * s,
                RectF {
                    x: 64.0 * s,
                    y: ry + 24.0 * scale,
                    width: width as f32 - 80.0 * scale,
                    height: 16.0 * scale,
                },
                palette.sub,
                false,
            );
        }
        let tooltip_row = if hover >= 0 {
            hover
        } else {
            popup.selected_index()
        };
        if let Some(entry) = entries.get(tooltip_row as usize) {
            let name = &entry.name;
            if canvas
                .measure_text_named(name, "Inter SemiBold", 13.0 * s)
                .0
                > width as f32 - 80.0 * s
            {
                let bounds = RectF {
                    x: 8.0 * s,
                    y: 18.0 * s,
                    width: width as f32 - 50.0 * s,
                    height: 26.0 * s,
                };
                canvas.fill_rounded_rect(palette.bg, bounds, 6.0 * s);
                canvas.stroke_rounded_rect(palette.focus, s.max(1.0), bounds, 6.0 * s);
                canvas.draw_text_named_default(
                    name,
                    "Inter SemiBold",
                    11.0 * s,
                    bounds,
                    palette.ink,
                    true,
                    true,
                    true,
                );
            }
        }
    };
    let mut motion =
        crate::panel_motion::PanelMotion::opening(crate::panel_motion::allowed(cfg), 6.0 * s);
    let mut shown = motion.frame();
    let present = |frame: crate::panel_motion::Frame| {
        window.present(x, (y + frame.dy).min(wt + wh - height), frame.alpha);
    };
    let mut hover = -1;
    draw(&canvas, &popup, &entries, hover, message);
    present(shown);
    window.show_no_activate();
    window.activate();
    let mut was_down = macdock_native::win32::key_down(0x01);
    type ScanResult = Option<Vec<macdock_battery::DeviceBattery>>;
    let mut scan: Option<std::sync::mpsc::Receiver<ScanResult>> = None;
    loop {
        if owner_closed() {
            break;
        }
        motion.advance(cfg, &mut shown, present);
        let mut dirty = false;
        if let Some(rx) = &scan {
            use std::sync::mpsc::TryRecvError;
            match rx.try_recv() {
                Ok(readings) => {
                    message = if let Some(readings) = readings {
                        device_state.apply(&readings, crate::anim_engine::now_ms());
                        entries =
                            crate::dock_window::visible_peripherals(&device_state.entries, cfg);
                        popup
                            .set_entries(&entries.iter().map(|e| e.id.clone()).collect::<Vec<_>>());
                        "Sin periféricos con batería."
                    } else {
                        "Lectura de periféricos incompleta."
                    };
                    scan = None;
                    dirty = true;
                }
                Err(TryRecvError::Disconnected) => {
                    scan = None;
                    message = "No se pudieron leer los periféricos.";
                    dirty = true;
                }
                Err(TryRecvError::Empty) => {}
            }
        }
        let closed = {
            let mut u = ui.borrow_mut();
            rescan |= std::mem::take(&mut u.device_changed)
                && cfg.battery_hub
                && !crate::stability_fixture();
            if let Some(click_y) = u.click_y.take() {
                let row = popup.row_at(click_y, 0, row_y, row_h as i32);
                if row >= 0 {
                    if let Some(entry) = entries.get(row as usize) {
                        popup.select_entry(&entry.id);
                        dirty = true;
                    }
                }
            }
            if u.wheel != 0 {
                popup.wheel(u.wheel);
                u.wheel = 0;
                dirty = true;
            }
            let next_hover = u
                .hover_y
                .map_or(-1, |y| popup.row_at(y, 0, row_y, row_h as i32));
            dirty |= next_hover != hover;
            hover = next_hover;
            if let Some(k) = u.key.take() {
                let (_handled, action) = popup.key(k);
                if action == macdock_battery::popup::PopupAction::Close {
                    u.closed = true;
                }
                dirty = true;
            }
            u.closed
        };
        if scan.is_none() && rescan && !crate::game_mode::effects().pause_updates && !closed {
            rescan = false;
            scan = Some(crate::ui_worker::submit(|| {
                let started = std::time::Instant::now();
                let mut errors = Vec::new();
                let readings = macdock_battery::scan_hub(
                    &[&macdock_battery::pnp::PnpBatteryProvider],
                    &|| false,
                    &|| started.elapsed().as_millis() as u64,
                    &mut errors,
                );
                errors.is_empty().then_some(readings)
            }));
        }
        if dirty && !closed {
            draw(&canvas, &popup, &entries, hover, message);
            present(shown);
        }
        // Clic fuera (borde) cierra, como el menú contextual del Dock.
        let cursor = macdock_native::cursor_pos();
        let down_now = macdock_native::win32::key_down(0x01);
        let outside = down_now
            && !was_down
            && !(cursor.x >= x && cursor.x < x + width && cursor.y >= y && cursor.y < y + height);
        was_down = down_now;
        if closed || outside {
            if !motion.close_or_reopen(
                || !owner_closed() && crate::panel_motion::allowed(cfg),
                take_reopen,
                |frame| {
                    shown = frame;
                    present(frame);
                },
            ) {
                break;
            }
            ui.borrow_mut().closed = false;
            window.activate();
        } else if take_reopen() {
            window.activate();
        }
        if !crate::modal_loop::pump(
            motion
                .wake()
                .unwrap_or(if scan.is_some() { 40 } else { 250 }),
        ) {
            break;
        }
    }
    window.destroy();
    0
}
