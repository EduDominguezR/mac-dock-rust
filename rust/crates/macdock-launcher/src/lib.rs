//! Lanzador (`Launcher.cs` + `LauncherSurface.cs`). La ventana y el
//! catálogo están **PENDIENTES**; `LayoutBounds` (pura) sí está portada.

use macdock_core::geometry::{center, monitor_for, MonitorGeometry, Rect};

pub const PENDING_REASON: &str = "Launcher GUI (2236 líneas) pendiente";

/// `Launcher.LayoutBounds`: panel centrado en el área de trabajo con un
/// margen del 5 % por lado; devuelve (rect, escala del monitor).
pub fn layout_bounds(
    monitors: &[MonitorGeometry],
    cursor_x: i32,
    cursor_y: i32,
    fallback: f32,
) -> (Rect, f32) {
    let index = monitor_for(monitors, Rect::new(cursor_x, cursor_y, 1, 1));
    let scale = if index < 0 {
        fallback
    } else {
        monitors[index as usize].scale
    };
    if index < 0 {
        return (Rect::EMPTY, scale);
    }
    let work = monitors[index as usize].work;
    let dx = (work.w as f64 * 0.05).ceil() as i32;
    let dy = (work.h as f64 * 0.05).ceil() as i32;
    let limit = Rect::new(work.x + dx, work.y + dy, work.w - 2 * dx, work.h - 2 * dy);
    (center(limit, 820, 640, scale), scale)
}

#[cfg(test)]
mod tests {
    use super::*;
    use macdock_core::geometry::MonitorGeometry;

    #[test]
    fn dryrun_layout_bounds() {
        // Caso DryRun: límite L2 del 90 % a cada DPI (work = bounds-40px).
        for dpi in [1.0f32, 1.25, 1.5] {
            let work = MonitorGeometry {
                bounds: Rect::new(-800, 0, 800, 640),
                work: Rect::new(-800, 0, 800, 600),
                scale: dpi,
                primary: true,
            };
            let (panel, selected) = layout_bounds(&[work], -400, 200, 1.0);
            assert_eq!(selected, dpi);
            assert_eq!(panel, Rect::new(-760, 30, 720, 540));
        }
        let (rect, scale) = layout_bounds(&[], 0, 0, 1.25);
        assert_eq!(rect, Rect::EMPTY);
        assert_eq!(scale, 1.25);
    }
}
