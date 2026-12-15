//! Pintado de anillos de batería (`PeripheralRing.Paint` en
//! PeripheralBattery.cs): pista, progreso, glifo central en caja 20x20
//! (`DeviceGlyphShapes`) y rayo de carga. Sin `unsafe`.

use crate::{auto_color, color_for, DeviceGlyph, PeripheralEntry, Rgb};
use macdock_native::gdiplus::{Path, PointF};
use macdock_render::canvas::Canvas;

fn argb(c: Rgb, alpha: u8) -> u32 {
    ((alpha as u32) << 24) | ((c.1 as u32) << 16) | ((c.2 as u32) << 8) | c.3 as u32
}

/// `DeviceGlyphShapes.Build` en coordenadas de la caja dada (float).
fn glyph_path(glyph: DeviceGlyph, bx: f32, by: f32, bw: f32, bh: f32) -> Option<Path> {
    let path = Path::new()?;
    let sx = bw / 20.0;
    let sy = bh / 20.0;
    let px = |x: f32, y: f32| PointF {
        x: bx + x * sx,
        y: by + y * sy,
    };
    let line = |p: &Path, x1: f32, y1: f32, x2: f32, y2: f32| {
        let a = px(x1, y1);
        let b = px(x2, y2);
        p.add_line_f(a.x, a.y, b.x, b.y);
    };
    let rect = |p: &Path, x: f32, y: f32, w: f32, h: f32| {
        let a = px(x, y);
        p.add_rectangle_f(a.x, a.y, w * sx, h * sy);
    };
    let ellipse = |p: &Path, x: f32, y: f32, w: f32, h: f32| {
        let a = px(x, y);
        p.add_ellipse_f(a.x, a.y, w * sx, h * sy);
    };
    let arc = |p: &Path, x: f32, y: f32, w: f32, h: f32, start: f32, sweep: f32| {
        let a = px(x, y);
        p.add_arc_f(a.x, a.y, w * sx, h * sy, start, sweep);
    };
    match glyph {
        DeviceGlyph::Speaker => {
            path.add_polygon_f(&[
                px(1.0, 7.0),
                px(5.0, 7.0),
                px(10.0, 3.0),
                px(10.0, 15.0),
                px(5.0, 11.0),
                px(1.0, 11.0),
            ]);
            arc(&path, 8.0, 4.0, 9.0, 11.0, -60.0, 120.0);
        }
        DeviceGlyph::Headset => {
            arc(&path, 2.0, 2.0, 14.0, 14.0, 180.0, 180.0);
            rect(&path, 2.0, 9.0, 4.0, 6.0);
            rect(&path, 12.0, 9.0, 4.0, 6.0);
        }
        DeviceGlyph::Wifi => {
            arc(&path, -1.0, 2.0, 20.0, 16.0, 225.0, 90.0);
            arc(&path, 3.0, 6.0, 12.0, 11.0, 225.0, 90.0);
            ellipse(&path, 8.0, 13.0, 2.0, 2.0);
        }
        DeviceGlyph::Keyboard => {
            rect(&path, 1.0, 5.0, 16.0, 9.0);
            line(&path, 4.0, 9.0, 14.0, 9.0);
            line(&path, 6.0, 12.0, 12.0, 12.0);
        }
        DeviceGlyph::Mouse => {
            ellipse(&path, 4.0, 1.0, 10.0, 15.0);
            line(&path, 9.0, 4.0, 9.0, 8.0);
        }
        DeviceGlyph::Gamepad => {
            ellipse(&path, 1.0, 5.0, 16.0, 9.0);
            line(&path, 4.0, 9.0, 8.0, 9.0);
            line(&path, 6.0, 7.0, 6.0, 11.0);
            ellipse(&path, 11.0, 8.0, 2.0, 2.0);
        }
        DeviceGlyph::Device => {
            rect(&path, 3.0, 3.0, 12.0, 12.0);
            ellipse(&path, 7.0, 7.0, 4.0, 4.0);
        }
    }
    Some(path)
}

/// Dibuja el glifo con pluma (como `PaintGlyph`).
#[allow(clippy::too_many_arguments)] // espejo de PaintGlyph
pub fn draw_glyph(
    canvas: &Canvas,
    glyph: DeviceGlyph,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    argb_color: u32,
    width_px: f32,
) {
    if w <= 1.0 {
        return;
    }
    if let Some(path) = glyph_path(glyph, x, y, w, h) {
        canvas.stroke_path(&path, argb_color, width_px);
    }
}

/// Rayo de carga unitario (`BuildBolt`) sobre la caja dada.
pub fn draw_bolt(canvas: &Canvas, x: f32, y: f32, size: f32, fill_argb: u32, edge_argb: u32) {
    if size <= 1.0 {
        return;
    }
    let Some(path) = Path::new() else { return };
    let pts = [
        (0.55f32, 0.0f32),
        (0.05, 0.55),
        (0.42, 0.55),
        (0.30, 1.0),
        (0.95, 0.42),
        (0.55, 0.42),
    ];
    let mapped: Vec<PointF> = pts
        .iter()
        .map(|(px, py)| PointF {
            x: x + px * size,
            y: y + py * size,
        })
        .collect();
    path.add_polygon_f(&mapped);
    canvas.fill_path(&path, fill_argb);
    canvas.stroke_path(&path, edge_argb, (size * 0.10).max(1.0));
}

/// `PeripheralRing.Paint` completo.
#[allow(clippy::too_many_arguments)] // espejo de PeripheralRing.Paint
pub fn draw_ring(
    canvas: &Canvas,
    x: f32,
    y: f32,
    size: f32,
    entry: &PeripheralEntry,
    now_ms: i64,
    light: bool,
    shape: i32,
    color_mode: i32,
    dim: bool,
) {
    if size < 4.0 {
        return;
    }
    let stroke = (size * 0.11).max(2.0);
    let arc = (
        x + stroke / 2.0,
        y + stroke / 2.0,
        size - stroke,
        size - stroke,
    );
    let (start, sweep) = if shape == 1 {
        (-90.0, 359.9)
    } else {
        (135.0, 270.0)
    };
    let alpha: u8 = if dim { 120 } else { 255 };
    let track = if light {
        argb(Rgb(0, 0, 0, 0), 72)
    } else {
        argb(Rgb(255, 255, 255, 255), 82)
    };
    canvas.draw_arc(
        track,
        stroke,
        arc.0 as i32,
        arc.1 as i32,
        arc.2 as i32,
        arc.3 as i32,
        start,
        sweep,
    );
    if let Some(pct) = entry.display_percent(now_ms) {
        if pct > 0 {
            let amount = (sweep * (pct.clamp(0, 100) as f32) / 100.0).min(sweep);
            let color = color_for(entry, color_mode, light, now_ms);
            canvas.draw_arc(
                argb(color, alpha),
                stroke,
                arc.0 as i32,
                arc.1 as i32,
                arc.2 as i32,
                arc.3 as i32,
                start,
                amount,
            );
        }
    }
    // Glifo central al 40 %.
    let icon = size * 0.40;
    let ix = x + (size - icon) / 2.0;
    let iy = y + (size - icon) / 2.0;
    let glyph_alpha: u8 = if dim { 140 } else { 255 };
    let glyph_color = if light {
        argb(Rgb(255, 40, 40, 44), glyph_alpha)
    } else {
        argb(Rgb(255, 240, 240, 244), glyph_alpha)
    };
    let glyph_width = (0.9 * (icon / 20.0)).max(icon * 0.075);
    draw_glyph(
        canvas,
        entry.glyph,
        ix,
        iy,
        icon,
        icon,
        glyph_color,
        glyph_width,
    );
    // Rayo si carga y la lectura es actual.
    if entry.charging == Some(true) && !entry.stale(now_ms) {
        let bolt_size = size * 0.30;
        if bolt_size > 1.0 {
            let bx = if shape == 1 {
                x + size - bolt_size * 1.08
            } else {
                x + (size - bolt_size) / 2.0
            };
            let by = y + size - bolt_size * 1.02;
            let fill = argb(color_for(entry, color_mode, light, now_ms), 255);
            let edge = if light {
                argb(Rgb(255, 250, 250, 252), 255)
            } else {
                argb(Rgb(255, 32, 32, 36), 255)
            };
            draw_bolt(canvas, bx, by, bolt_size, fill, edge);
        }
    }
    let _ = auto_color(None, light);
}

#[cfg(test)]
mod tests {
    use super::*;
    use macdock_native::LayeredSurface;

    fn test_entry(percent: Option<i32>, charging: Option<bool>) -> PeripheralEntry {
        PeripheralEntry {
            percent,
            charging,
            last_seen_ms: 1000,
            connected: true,
            glyph: DeviceGlyph::Mouse,
            ..PeripheralEntry::new("dev1")
        }
    }

    #[test]
    fn ring_paints_pixels() {
        let surface = LayeredSurface::create(0, 48, 48).unwrap();
        let canvas = Canvas::from_hdc(surface.dc()).unwrap();
        let entry = test_entry(Some(75), Some(true));
        draw_ring(&canvas, 4.0, 4.0, 40.0, &entry, 2000, false, 0, 0, false);
        let (_, _, pixels) = macdock_native::capture::bitmap_to_argb(surface.dib_handle()).unwrap();
        let non_clear = pixels.iter().filter(|p| **p != 0).count();
        assert!(non_clear > 50, "el anillo pinta píxeles: {non_clear}");
        // Sin porcentaje no hay progreso pero sí pista+glifo.
        let surface2 = LayeredSurface::create(0, 48, 48).unwrap();
        let canvas2 = Canvas::from_hdc(surface2.dc()).unwrap();
        let entry2 = test_entry(None, None);
        draw_ring(&canvas2, 4.0, 4.0, 40.0, &entry2, 2000, false, 1, 1, true);
        let (_, _, pixels2) =
            macdock_native::capture::bitmap_to_argb(surface2.dib_handle()).unwrap();
        assert!(pixels2.iter().filter(|p| **p != 0).count() > 20);
    }
}
