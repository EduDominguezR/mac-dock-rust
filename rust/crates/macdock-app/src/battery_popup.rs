//! Popup de periféricos en ventana real (Ola C, BH1-C): filas con
//! anillo, glifo, nombre y estado; navegación con teclado/rueda
//! (`PopupListState` de macdock-battery, la lógica de BH1-C).

use macdock_battery::ring::draw_ring;
#[cfg(feature = "test-harness")]
use macdock_battery::{scan_hub, PeripheralState};
use macdock_native::gdiplus::RectF;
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
pub fn run_battery_popup_window(
    entries: &[macdock_battery::PeripheralEntry],
    scale: f32,
    light: bool,
    anchor: (i32, i32),
) -> i32 {
    macdock_native::set_process_dpi_awareness_per_monitor_v2();
    let s = scale;
    let row_h = 52.0 * s;
    let rows_visible = entries.len().clamp(1, 4);
    let width = (336.0 * s) as i32;
    let height = ((12.0 + 36.0) * 2.0 * s + rows_visible as f32 * row_h + 12.0 * s) as i32;
    let (wl, wt, ww, wh, _) = crate::primary_work();
    let x = (anchor.0 - width / 2).clamp(wl + 8, (wl + ww - width - 8).max(wl + 8));
    let y =
        (anchor.1 - height - (8.0 * s) as i32).clamp(wt + 8, (wt + wh - height - 8).max(wt + 8));
    struct PopupUi {
        click_y: Option<i32>,
        wheel: i32,
        key: Option<macdock_battery::popup::PopupKey>,
        closed: bool,
    }
    let ui = std::rc::Rc::new(std::cell::RefCell::new(PopupUi {
        click_y: None,
        wheel: 0,
        key: None,
        closed: false,
    }));
    let ui_handler = ui.clone();
    let Some(mut window) = LayeredWindow::create(
        "MacDockBatteryPopupRt",
        "Periféricos",
        x,
        y,
        width,
        height,
        Box::new(move |_hwnd, msg, w, l| {
            let mut u = ui_handler.borrow_mut();
            match msg {
                0x0202 => {
                    u.click_y = Some(((l >> 16) & 0xFFFF) as i16 as i32);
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
    let mut popup = macdock_battery::popup::PopupListState::new(4);
    popup.set_entries(&entries.iter().map(|e| e.id.clone()).collect::<Vec<_>>());
    let draw = |canvas: &Canvas, popup: &macdock_battery::popup::PopupListState| {
        let now = crate::anim_engine::now_ms();
        let bg_tok = macdock_core::tokens::window(light);
        let bg = argb(245, bg_tok.1, bg_tok.2, bg_tok.3);
        let fg_tok = macdock_core::tokens::text(light);
        let fg = argb(255, fg_tok.1, fg_tok.2, fg_tok.3);
        let sub_tok = macdock_core::tokens::secondary(light);
        let sub = argb(255, sub_tok.1, sub_tok.2, sub_tok.3);
        let edge_tok = macdock_core::tokens::border(light);
        let edge = argb(255, edge_tok.1, edge_tok.2, edge_tok.3);
        canvas.clear(0, width, height);
        canvas.fill_rounded_rect(
            bg,
            RectF {
                x: 0.0,
                y: 0.0,
                width: width as f32,
                height: height as f32,
            },
            14.0 * s,
        );
        canvas.stroke_rounded_rect(
            edge,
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
            fg,
            false,
        );
        if entries.is_empty() {
            canvas.draw_text(
                "Sin periféricos con batería.",
                FontKind::Regular,
                12.0 * s,
                RectF {
                    x: 14.0 * s,
                    y: 44.0 * s,
                    width: width as f32 - 28.0 * s,
                    height: 20.0 * scale,
                },
                sub,
                false,
            );
        }
        let hover_c = macdock_core::tokens::hover(light).to_u32_argb();
        let top = popup.scroll_top();
        for (vi, entry) in entries.iter().enumerate().skip(top as usize).take(4) {
            let ry = 48.0 * s + (vi - top as usize) as f32 * row_h;
            if vi as i32 == popup.selected_index() {
                canvas.fill_rounded_rect(
                    hover_c,
                    RectF {
                        x: 6.0 * s,
                        y: ry,
                        width: width as f32 - 12.0 * s,
                        height: row_h - 2.0 * scale,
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
                fg,
                false,
            );
            canvas.draw_text(
                &entry.status_text(now, true),
                FontKind::Regular,
                11.0 * s,
                RectF {
                    x: 64.0 * s,
                    y: ry + 24.0 * scale,
                    width: width as f32 - 80.0 * scale,
                    height: 16.0 * scale,
                },
                sub,
                false,
            );
        }
    };
    window.show_no_activate();
    draw(&canvas, &popup);
    window.present(x, y, 255);
    // El popup original recibe teclado (BH1-C): se intenta el foco; si
    // Windows lo niega, quedan ratón y rueda.
    let _ = macdock_native::win32::set_foreground_window(window.hwnd());
    let mut was_down = false;
    loop {
        let closed = {
            let mut u = ui.borrow_mut();
            let mut dirty = false;
            if let Some(click_y) = u.click_y.take() {
                let row = popup.row_at(click_y, 0, (48.0 * s) as i32, row_h as i32);
                if row >= 0 {
                    if let Some(entry) = entries.get(row as usize) {
                        popup.select_entry(&entry.id.clone());
                        dirty = true;
                    }
                }
            }
            if u.wheel != 0 {
                popup.wheel(u.wheel);
                u.wheel = 0;
                dirty = true;
            }
            if let Some(k) = u.key.take() {
                let (_handled, action) = popup.key(k);
                if action == macdock_battery::popup::PopupAction::Close {
                    u.closed = true;
                }
                dirty = true;
            }
            if dirty {
                draw(&canvas, &popup);
                window.present(x, y, 255);
            }
            u.closed
        };
        if closed {
            break;
        }
        // Clic fuera (borde) cierra, como el menú contextual del Dock.
        let cursor = macdock_native::cursor_pos();
        let down_now = macdock_native::win32::key_down(0x01);
        let outside = down_now
            && !was_down
            && !(cursor.x >= x && cursor.x < x + width && cursor.y >= y && cursor.y < y + height);
        was_down = down_now;
        if outside {
            break;
        }
        if macdock_native::window::wait_for_message(Some(250)) {
            macdock_native::window::pump_for(0, &mut || {});
        }
    }
    window.destroy();
    0
}
