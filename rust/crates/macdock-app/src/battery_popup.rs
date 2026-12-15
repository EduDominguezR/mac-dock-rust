//! Popup de periféricos en ventana real (Ola C, BH1-C): filas con
//! anillo, glifo, nombre y estado; navegación con teclado/rueda
//! (`PopupListState` de macdock-battery, la lógica de BH1-C).

use macdock_battery::ring::draw_ring;
use macdock_battery::{scan_hub, PeripheralState};
use macdock_native::gdiplus::RectF;
use macdock_native::window::{pump_for, LayeredWindow};
use macdock_render::canvas::{Canvas, FontKind};

fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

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
    if captures.iter().all(|c| *c) {
        crate::out("BATTERY_POPUP_OK");
        0
    } else {
        crate::out("BATTERY_POPUP_FAIL captura");
        1
    }
}
