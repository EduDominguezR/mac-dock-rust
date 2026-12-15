//! Esquinas calientes (`HotCorners` en `Saver.cs:1482`, usado por el Dock):
//! esquina física del cursor con permanencia de 350 ms sin botones
//! pulsados. Devuelve la acción al dispararse una sola vez por entrada:
//! 1 = Win+Tab, 2 = Win+D, 3 = abrir el Lanzador.

use std::time::Instant;

#[derive(Clone, Copy, Debug, Default)]
pub struct HotCorners {
    entered_at: Option<Instant>,
    corner: u8,
    fired: bool,
}

/// Esquina física: 1=arriba-izq, 2=arriba-der, 3=abajo-izq, 4=abajo-der.
pub fn physical_corner(x: i32, y: i32, bounds: (i32, i32, i32, i32)) -> u8 {
    let (l, t, r, b) = bounds;
    if x < l || x >= r || y < t || y >= b {
        return 0;
    }
    if y <= t + 1 {
        if x <= l + 1 {
            return 1;
        }
        if x >= r - 2 {
            return 2;
        }
        return 0;
    }
    if y >= b - 2 {
        if x <= l + 1 {
            return 3;
        }
        if x >= r - 2 {
            return 4;
        }
    }
    0
}

impl HotCorners {
    pub fn new() -> Self {
        HotCorners {
            entered_at: None,
            corner: 0,
            fired: false,
        }
    }

    /// Ms que faltan para que la permanencia en curso dispare (0 si ya
    /// toca); None si no hay esquina en curso o ya disparó. Gobierna el
    /// único despertar por plazo de las esquinas (sin timer fijo).
    pub fn next_deadline(&self, now: Instant) -> Option<u64> {
        if self.fired || self.corner == 0 {
            return None;
        }
        let entered = self.entered_at?;
        Some(
            (350u128)
                .saturating_sub(now.duration_since(entered).as_millis())
                .min(u64::MAX as u128) as u64,
        )
    }

    /// Avanza un tick; devuelve la acción (1/2/3) solo en el tick que dispara.
    #[allow(clippy::too_many_arguments)] // espejo de HotCorners.Tick
    pub fn tick(
        &mut self,
        cursor: (i32, i32),
        bounds: (i32, i32, i32, i32),
        menu_bar_on: bool,
        system_corners: bool,
        launcher_corner: i32,
        buttons_down: bool,
        now: Instant,
    ) -> Option<u8> {
        let physical = physical_corner(cursor.0, cursor.1, bounds);
        let now_corner = if physical == 0 {
            0
        } else if physical == launcher_corner as u8 {
            3
        } else if system_corners && physical == if menu_bar_on { 2 } else { 1 } {
            1
        } else if system_corners && physical == 3 {
            2
        } else {
            0
        };
        if now_corner == 0 || buttons_down {
            self.corner = 0;
            self.fired = false;
            self.entered_at = None;
            return None;
        }
        if now_corner != self.corner {
            self.corner = now_corner;
            self.fired = false;
            self.entered_at = Some(now);
            return None;
        }
        if self.fired {
            return None;
        }
        let entered = self.entered_at.unwrap_or(now);
        if now.duration_since(entered).as_millis() < 350 {
            return None;
        }
        self.fired = true;
        Some(now_corner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn physical_corners() {
        let b = (0, 0, 1920, 1080);
        assert_eq!(physical_corner(0, 0, b), 1);
        assert_eq!(physical_corner(1, 1, b), 1);
        assert_eq!(physical_corner(1919, 0, b), 2);
        assert_eq!(physical_corner(0, 1079, b), 3);
        assert_eq!(physical_corner(1919, 1079, b), 4);
        assert_eq!(physical_corner(960, 540, b), 0);
        assert_eq!(physical_corner(100, 0, b), 0);
        assert_eq!(physical_corner(-1, 0, b), 0);
    }

    #[test]
    fn tick_fires_once_after_dwell() {
        let b = (0, 0, 1920, 1080);
        let t0 = Instant::now();
        let mut hc = HotCorners::new();
        // Entrada a la esquina del lanzador (abajo-izquierda = 3).
        assert_eq!(hc.tick((0, 1079), b, false, false, 3, false, t0), None);
        assert_eq!(
            hc.tick(
                (0, 1079),
                b,
                false,
                false,
                3,
                false,
                t0 + Duration::from_millis(200)
            ),
            None
        );
        assert_eq!(
            hc.tick(
                (0, 1079),
                b,
                false,
                false,
                3,
                false,
                t0 + Duration::from_millis(351)
            ),
            Some(3)
        );
        // Una sola vez por entrada.
        assert_eq!(
            hc.tick(
                (0, 1079),
                b,
                false,
                false,
                3,
                false,
                t0 + Duration::from_millis(900)
            ),
            None
        );
        // Salir y volver rearman.
        let _ = hc.tick(
            (960, 540),
            b,
            false,
            false,
            3,
            false,
            t0 + Duration::from_millis(950),
        );
        assert_eq!(
            hc.tick(
                (0, 1079),
                b,
                false,
                false,
                3,
                false,
                t0 + Duration::from_millis(1000)
            ),
            None
        );
        assert_eq!(
            hc.tick(
                (0, 1079),
                b,
                false,
                false,
                3,
                false,
                t0 + Duration::from_millis(1400)
            ),
            Some(3)
        );
    }

    #[test]
    fn next_deadline_counts_down() {
        let b = (0, 0, 1920, 1080);
        let t0 = Instant::now();
        let mut hc = HotCorners::new();
        assert_eq!(hc.next_deadline(t0), None);
        let _ = hc.tick((0, 1079), b, false, false, 3, false, t0);
        assert_eq!(hc.next_deadline(t0), Some(350));
        assert_eq!(hc.next_deadline(t0 + Duration::from_millis(100)), Some(250));
        assert_eq!(hc.next_deadline(t0 + Duration::from_millis(400)), Some(0));
        let _ = hc.tick(
            (0, 1079),
            b,
            false,
            false,
            3,
            false,
            t0 + Duration::from_millis(400),
        );
        assert_eq!(hc.next_deadline(t0 + Duration::from_millis(401)), None);
    }

    #[test]
    fn tick_system_corners_and_buttons() {
        let b = (0, 0, 1920, 1080);
        let t0 = Instant::now();
        // Con MenuBar: arriba-derecha = Win+Tab (1); abajo-izq = Win+D (2).
        let mut hc = HotCorners::new();
        assert_eq!(hc.tick((1919, 0), b, true, true, 0, false, t0), None);
        assert_eq!(
            hc.tick(
                (1919, 0),
                b,
                true,
                true,
                0,
                false,
                t0 + Duration::from_millis(400)
            ),
            Some(1)
        );
        let mut hc = HotCorners::new();
        assert_eq!(hc.tick((0, 1079), b, false, true, 0, false, t0), None);
        assert_eq!(
            hc.tick(
                (0, 1079),
                b,
                false,
                true,
                0,
                false,
                t0 + Duration::from_millis(400)
            ),
            Some(2)
        );
        // Botón pulsado: nunca dispara y reinicia el temporizador.
        let mut hc = HotCorners::new();
        assert_eq!(hc.tick((1919, 0), b, true, true, 0, true, t0), None);
        assert_eq!(
            hc.tick(
                (1919, 0),
                b,
                true,
                true,
                0,
                false,
                t0 + Duration::from_millis(1000)
            ),
            None
        );
        assert_eq!(
            hc.tick(
                (1919, 0),
                b,
                true,
                true,
                0,
                false,
                t0 + Duration::from_millis(1400)
            ),
            Some(1)
        );
        // Sin esquinas del sistema ni lanzador: nunca.
        let mut hc = HotCorners::new();
        assert_eq!(hc.tick((0, 0), b, false, false, 0, false, t0), None);
        assert_eq!(
            hc.tick(
                (0, 0),
                b,
                false,
                false,
                0,
                false,
                t0 + Duration::from_millis(1000)
            ),
            None
        );
    }
}
