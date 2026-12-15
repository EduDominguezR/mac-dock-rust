//! Puerto de `DisplayGeometry.cs` y de `Ui.FitToArea` (`Ui.cs`).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const EMPTY: Rect = Rect {
        x: 0,
        y: 0,
        w: 0,
        h: 0,
    };
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Rect { x, y, w, h }
    }
    pub fn left(&self) -> i32 {
        self.x
    }
    pub fn top(&self) -> i32 {
        self.y
    }
    pub fn right(&self) -> i32 {
        self.x.saturating_add(self.w)
    }
    pub fn bottom(&self) -> i32 {
        self.y.saturating_add(self.h)
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left() && x < self.right() && y >= self.top() && y < self.bottom()
    }
    /// `Rectangle.Intersect`: vacío si no se solapan.
    pub fn intersect(a: Rect, b: Rect) -> Rect {
        let x = a.x.max(b.x);
        let y = a.y.max(b.y);
        let r = a.right().min(b.right());
        let bot = a.bottom().min(b.bottom());
        if r <= x || bot <= y {
            return Rect::EMPTY;
        }
        Rect::new(x, y, r - x, bot - y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MonitorGeometry {
    pub bounds: Rect,
    pub work: Rect,
    pub scale: f32,
    pub primary: bool,
}

/// `DisplayGeometry.MonitorFor`.
pub fn monitor_for(monitors: &[MonitorGeometry], window: Rect) -> i32 {
    if monitors.is_empty() {
        return -1;
    }
    let mut best: usize = 0;
    let mut overlap: i64 = -1;
    let mut distance = f64::MAX;
    let x = window.x as f64 + window.w as f64 / 2.0;
    let y = window.y as f64 + window.h as f64 / 2.0;
    for (i, monitor) in monitors.iter().enumerate() {
        let bounds = monitor.bounds;
        let hit = Rect::intersect(bounds, window);
        let area = hit.w as i64 * hit.h as i64;
        let dx = (bounds.left() as f64 - x)
            .max(x - (bounds.right() - 1) as f64)
            .max(0.0);
        let dy = (bounds.top() as f64 - y)
            .max(y - (bounds.bottom() - 1) as f64)
            .max(0.0);
        let length = dx * dx + dy * dy;
        if area < overlap
            || (area == overlap
                && (length > distance
                    || (length == distance && (!monitor.primary || monitors[best].primary))))
        {
            continue;
        }
        best = i;
        overlap = area;
        distance = length;
    }
    best as i32
}

/// `DisplayGeometry.Center`.
pub fn center(area: Rect, logical_w: i32, logical_h: i32, scale: f32) -> Rect {
    let w = area.w.min((logical_w as f32 * scale) as i32);
    let h = area.h.min((logical_h as f32 * scale) as i32);
    Rect::new(area.x + (area.w - w) / 2, area.y + (area.h - h) / 2, w, h)
}

/// `DisplayGeometry.AtCursor` (cursor como punto x/y).
pub fn at_cursor(
    monitors: &[MonitorGeometry],
    cursor_x: i32,
    cursor_y: i32,
    logical_w: i32,
    logical_h: i32,
) -> Rect {
    let index = monitor_for(monitors, Rect::new(cursor_x, cursor_y, 1, 1));
    if index < 0 {
        Rect::EMPTY
    } else {
        let m = &monitors[index as usize];
        center(m.work, logical_w, logical_h, m.scale)
    }
}

/// `HotCorners.PhysicalCorner` (`Saver.cs`): 1 sup-izq, 2 sup-der,
/// 3 inf-izq, 4 inf-der, 0 ninguna.
pub fn physical_corner(cx: i32, cy: i32, b: Rect) -> i32 {
    if !b.contains(cx, cy) {
        return 0;
    }
    if cy <= b.top() + 1 {
        return if cx <= b.left() + 1 {
            1
        } else if cx >= b.right() - 2 {
            2
        } else {
            0
        };
    }
    if cy >= b.bottom() - 2 {
        return if cx <= b.left() + 1 {
            3
        } else if cx >= b.right() - 2 {
            4
        } else {
            0
        };
    }
    0
}

/// Mapeo de esquina física a lógica de `HotCorners.Tick` (sin el envío
/// de teclas): 3 = lanzador si coincide, 1 = ver todas, 2 = escritorio.
pub fn hot_corner_action(
    physical: i32,
    launcher: i32,
    system_corners: bool,
    menu_bar_on: bool,
) -> i32 {
    if physical == 0 {
        0
    } else if physical == launcher {
        3
    } else if system_corners && physical == (if menu_bar_on { 2 } else { 1 }) {
        1
    } else if system_corners && physical == 3 {
        2
    } else {
        0
    }
}

/// `Ui.FitToArea`.
pub fn fit_to_area(bounds: Rect, area: Rect) -> Rect {
    let w = bounds.w.min(area.w);
    let h = bounds.h.min(area.h);
    Rect::new(
        area.x.max(bounds.x.min(area.x + area.w - w)),
        area.y.max(bounds.y.min(area.y + area.h - h)),
        w,
        h,
    )
}

/// `DisplayGeometry.Recover`.
pub fn recover(monitors: &[MonitorGeometry], bounds: Rect) -> Rect {
    for monitor in monitors {
        if monitor.work.contains(bounds.x, bounds.y)
            && monitor.work.contains(
                bounds.right().saturating_sub(1),
                bounds.bottom().saturating_sub(1),
            )
            && bounds.x >= monitor.work.x
            && bounds.y >= monitor.work.y
            && bounds.right() <= monitor.work.right()
            && bounds.bottom() <= monitor.work.bottom()
        {
            return bounds;
        }
    }
    let index = monitor_for(monitors, bounds);
    if index < 0 {
        bounds
    } else {
        fit_to_area(bounds, monitors[index as usize].work)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mons() -> Vec<MonitorGeometry> {
        vec![
            MonitorGeometry {
                bounds: Rect::new(0, 0, 1920, 1080),
                work: Rect::new(0, 0, 1920, 1040),
                scale: 1.25,
                primary: true,
            },
            MonitorGeometry {
                bounds: Rect::new(1920, 0, 1280, 1024),
                work: Rect::new(1920, 0, 1280, 1024),
                scale: 1.0,
                primary: false,
            },
        ]
    }

    #[test]
    fn monitor_for_picks_overlapping_then_primary() {
        let ms = mons();
        assert_eq!(monitor_for(&ms, Rect::new(100, 100, 200, 100)), 0);
        assert_eq!(monitor_for(&ms, Rect::new(2000, 100, 200, 100)), 1);
        assert_eq!(monitor_for(&ms, Rect::new(5000, 5000, 10, 10)), 1);
        assert_eq!(monitor_for(&[], Rect::new(0, 0, 1, 1)), -1);
    }

    #[test]
    fn center_scales_and_clamps() {
        let r = center(Rect::new(0, 0, 1919, 1039), 400, 200, 1.25);
        assert_eq!(r, Rect::new((1919 - 500) / 2, (1039 - 250) / 2, 500, 250));
        let big = center(Rect::new(10, 10, 100, 80), 400, 200, 2.0);
        assert_eq!(big, Rect::new(10, 10, 100, 80));
    }

    #[test]
    fn dryrun_geometry_cases() {
        // Casos exactos de tools/DryRun.cs (Pantallas simuladas).
        fn screen(x: i32, y: i32, w: i32, h: i32, scale: f32, primary: bool) -> MonitorGeometry {
            MonitorGeometry {
                bounds: Rect::new(x, y, w, h),
                work: Rect::new(x, y, w, h - 40),
                scale,
                primary,
            }
        }
        let main = screen(0, 0, 1920, 1080, 1.0, true);
        assert_eq!(
            at_cursor(&[main], 1, 1, 760, 560),
            Rect::new(580, 240, 760, 560)
        );
        let sides = [
            screen(-1280, -200, 1280, 1080, 1.5, false),
            screen(1920, 0, 2560, 1440, 1.5, false),
            screen(0, -900, 1600, 900, 1.5, false),
            screen(0, 1080, 1200, 1050, 1.5, false),
        ];
        for side in sides {
            let pair = vec![main, side];
            let placed = at_cursor(&pair, side.bounds.x + 16, side.bounds.y + 16, 760, 560);
            assert!(side.work.contains(placed.x, placed.y) && placed.w == 1140 && placed.h == 840);
            let recovered = recover(&[main], placed);
            assert!(
                main.work.contains(recovered.x, recovered.y)
                    && recovered.w == placed.w
                    && recovered.h == placed.h
            );
            assert_eq!(recover(&pair, placed), placed);
        }
        let left = sides[0];
        let partly = Rect::new(-1400, 120, 400, 280);
        let repaired = recover(&[left, main], partly);
        assert!(
            left.work.contains(repaired.x, repaired.y)
                && repaired.w == partly.w
                && repaired.h == partly.h
        );
        let lost = Rect::new(5000, -2000, 400, 280);
        assert!(main
            .work
            .contains(recover(&[main], lost).x, recover(&[main], lost).y));
        let duplicate = MonitorGeometry {
            scale: 1.5,
            primary: true,
            ..main
        };
        let not_primary = MonitorGeometry {
            scale: 1.0,
            primary: false,
            ..main
        };
        assert_eq!(
            monitor_for(&[not_primary, duplicate], Rect::new(1, 1, 5, 5)),
            1
        );
        assert_eq!(monitor_for(&[main, not_primary], Rect::new(1, 1, 5, 5)), 0);
        let dpi125 = screen(-1920, -200, 1920, 1080, 1.25, false);
        let scaled = at_cursor(&[main, dpi125], -1000, 0, 760, 560);
        assert!(dpi125.work.contains(scaled.x, scaled.y) && scaled.w == 950 && scaled.h == 700);
        // HotCorners.PhysicalCorner (DryRun: esquinas y coordenadas negativas).
        let scr = Rect::new(-1024, -768, 1024, 768);
        assert_eq!(physical_corner(-1024, -768, scr), 1);
        assert_eq!(physical_corner(-1, -1, scr), 4);
        assert_eq!(physical_corner(0, 0, scr), 0);
        assert_eq!(hot_corner_action(2, 0, true, true), 1);
        assert_eq!(hot_corner_action(1, 0, true, false), 1);
        assert_eq!(hot_corner_action(3, 0, true, true), 2);
        assert_eq!(hot_corner_action(4, 4, true, true), 3);
    }

    #[test]
    fn fit_and_recover() {
        assert_eq!(
            fit_to_area(Rect::new(-50, 5000, 300, 200), Rect::new(0, 0, 1920, 1040)),
            Rect::new(0, 840, 300, 200)
        );
        let ms = mons();
        let inside = Rect::new(10, 10, 100, 100);
        assert_eq!(recover(&ms, inside), inside);
        let outside = Rect::new(5000, 5000, 100, 100);
        assert_eq!(recover(&ms, outside), fit_to_area(outside, ms[1].work));
    }
}
