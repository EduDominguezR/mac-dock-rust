//! Layout del Dock (`DockForm.DoLayout`/`HitIndex`/`Bounce` en Dock.cs):
//! centros en reposo, escala de lupa coseno con propagación `Ic*2.7`,
//! desplazamiento proporcional a la posición del ratón y suavizados
//! exponenciales del motor de movimiento.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockItemKind {
    Normal,
    Separator,
    Peripheral,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedItem {
    pub cx: f32,
    pub x: f32,
    pub w: f32,
    pub scale: f32,
}

/// `DoLayout(mx, mag)`: slots = ancho base de cada elemento en reposo.
pub fn do_layout(
    slots: &[f32],
    kinds: &[DockItemKind],
    window_w: f32,
    icon_size: f32,
    mouse_x: f32,
    mag: f32,
    max_mag: f32,
) -> Vec<PlacedItem> {
    let rest_total: f32 = slots.iter().sum();
    let rest_start = (window_w - rest_total) / 2.0;
    let mut centers = Vec::with_capacity(slots.len());
    let mut cx = rest_start;
    for &slot in slots {
        centers.push(cx + slot / 2.0);
        cx += slot;
    }
    let spread = icon_size * 2.7;
    let mut placed: Vec<PlacedItem> = Vec::with_capacity(slots.len());
    let mut total: f32 = 0.0;
    for (i, &slot) in slots.iter().enumerate() {
        let kind = kinds[i];
        let mut scale = 1.0f32;
        if mag > 0.0 && kind == DockItemKind::Normal && max_mag > 1.0 {
            let d = (mouse_x - centers[i]).abs() / spread;
            if d < 1.0 {
                scale =
                    1.0 + (max_mag - 1.0) * mag * (((std::f32::consts::PI * d).cos() + 1.0) / 2.0);
            }
        }
        let extra = if kind == DockItemKind::Normal {
            icon_size * (scale - 1.0)
        } else {
            0.0
        };
        let w = slot + extra;
        total += w;
        placed.push(PlacedItem {
            cx: centers[i],
            x: 0.0,
            w,
            scale,
        });
    }
    let t = if rest_total > 0.0 {
        ((mouse_x - rest_start) / rest_total).clamp(0.0, 1.0)
    } else {
        0.5
    };
    let mut x = rest_start - (total - rest_total) * t;
    for item in placed.iter_mut() {
        item.x = x;
        x += item.w;
    }
    placed
}

/// `HitIndex`: -1 si no hay elemento o si es un separador.
pub fn hit_index(placed: &[PlacedItem], kinds: &[DockItemKind], mouse_x: f32) -> i32 {
    for (i, item) in placed.iter().enumerate() {
        if mouse_x >= item.x && mouse_x < item.x + item.w {
            return if kinds[i] == DockItemKind::Separator {
                -1
            } else {
                i as i32
            };
        }
    }
    -1
}

/// Suavizado exponencial del motor: `v += (target-v)*(1-exp(-dt/tau))`.
pub fn smooth(current: f32, target: f32, dt_s: f32, tau_s: f32) -> f32 {
    current + (target - current) * (1.0 - (-dt_s / tau_s).exp())
}

/// Métricas del Dock (Dock.cs:2875-2888, 3772-3773).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DockMetrics {
    pub ic: f32,
    pub gap: f32,
    pub sep_w: f32,
    pub pad_x: f32,
    pub pad_y: f32,
    pub bar_h: f32,
    pub bottom_m: f32,
    pub peripheral_ring: f32,
    pub peripheral_gap: f32,
}

pub fn dock_metrics(icon_size_cfg: f32, scale: f32) -> DockMetrics {
    let unit = icon_size_cfg / 48.0;
    let ic = icon_size_cfg * scale;
    let pad_y = 5.0 * scale * unit;
    DockMetrics {
        ic,
        gap: 7.0 * scale * unit,
        sep_w: 17.0 * scale * unit,
        pad_x: 5.0 * scale * unit,
        pad_y,
        bar_h: ic + pad_y * 2.0 + 3.0 * scale * unit,
        bottom_m: 5.0 * scale,
        peripheral_ring: ic * 0.66,
        peripheral_gap: 4.0 * scale * unit,
    }
}

/// Ancho/alto de la ventana del Dock (Dock.cs:3772-3773).
pub fn dock_window_size(
    rest_total: f32,
    metrics: &DockMetrics,
    scale: f32,
    max_mag: f32,
    screen_w: i32,
) -> (i32, i32) {
    let w = (rest_total + metrics.pad_x * 2.0 + metrics.ic * (max_mag - 1.0) * 3.0 + 240.0 * scale)
        .min(screen_w as f32) as i32;
    let h =
        (metrics.bottom_m + metrics.bar_h + metrics.ic * (max_mag - 1.0).max(0.6) + 50.0 * scale)
            as i32;
    (w, h)
}

/// Slot en reposo por tipo (Dock.cs:2903 + PeripheralSlot).
pub fn slot_width(
    kind: DockItemKind,
    metrics: &DockMetrics,
    peripheral_count: usize,
    peripheral_more: f32,
) -> f32 {
    match kind {
        DockItemKind::Separator => metrics.sep_w,
        DockItemKind::Peripheral => {
            if peripheral_count == 0 {
                0.0
            } else {
                let c = peripheral_count as f32;
                c * metrics.peripheral_ring
                    + (c - 1.0) * metrics.peripheral_gap
                    + metrics.peripheral_gap * 2.0
                    + peripheral_more
            }
        }
        DockItemKind::Normal => metrics.ic + metrics.gap,
    }
}

/// `Bounce`: tres saltos decrecientes tras lanzar una app.
pub fn bounce_offset(elapsed_s: f64, duration_s: f64, icon_size: f32, downloads: bool) -> f32 {
    if elapsed_s <= 0.0 || elapsed_s > duration_s || duration_s <= 0.0 {
        return 0.0;
    }
    let amp = f64::from(icon_size) * (if downloads { 0.22 } else { 0.34 });
    let decay = (-3.6 * (elapsed_s / duration_s)).exp();
    let phase = elapsed_s * std::f64::consts::PI / (duration_s * 0.28);
    (amp * phase.sin().abs() * decay) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [DockItemKind; 3] = [
        DockItemKind::Normal,
        DockItemKind::Separator,
        DockItemKind::Normal,
    ];

    #[test]
    fn rest_layout() {
        let placed = do_layout(&[48.0, 10.0, 48.0], &KINDS, 200.0, 48.0, 0.0, 0.0, 1.8);
        assert_eq!(placed[0].cx, 71.0);
        assert_eq!(placed[1].cx, 100.0);
        assert_eq!(placed[2].cx, 129.0);
        assert_eq!(placed[0].x, 47.0);
        assert_eq!(placed[1].x, 95.0);
        assert_eq!(placed[2].x, 105.0);
        assert_eq!(hit_index(&placed, &KINDS, 50.0), 0);
        assert_eq!(
            hit_index(&placed, &KINDS, 98.0),
            -1,
            "separador no clicable"
        );
        assert_eq!(hit_index(&placed, &KINDS, 500.0), -1);
    }

    #[test]
    fn magnification_cos() {
        // Ratón sobre el centro del primero: escala máxima ahí.
        let placed = do_layout(&[48.0, 10.0, 48.0], &KINDS, 200.0, 48.0, 71.0, 1.0, 1.8);
        assert!((placed[0].scale - 1.8).abs() < 1e-6);
        // El separador nunca se escala.
        assert_eq!(placed[1].scale, 1.0);
        assert_eq!(placed[1].w, 10.0);
        // Tercero: d = |71-129|/(48*2.7)
        let d = 58.0f32 / (48.0 * 2.7);
        let expected = 1.0 + 0.8 * (((std::f32::consts::PI * d).cos() + 1.0) / 2.0);
        assert!(
            (placed[2].scale - expected).abs() < 1e-6,
            "{} vs {}",
            placed[2].scale,
            expected
        );
        assert!(placed[2].scale > 1.0 && placed[2].scale < 1.8);
        // Sin mag (m=0) todo a escala 1 aunque el ratón esté encima.
        let placed = do_layout(
            &[48.0],
            &[DockItemKind::Normal],
            200.0,
            48.0,
            100.0,
            0.0,
            1.8,
        );
        assert_eq!(placed[0].scale, 1.0);
    }

    #[test]
    fn bounce_and_smooth() {
        assert_eq!(bounce_offset(0.0, 1.0, 48.0, false), 0.0);
        assert_eq!(bounce_offset(2.0, 1.0, 48.0, false), 0.0);
        let peak = bounce_offset(0.14, 1.0, 48.0, false);
        assert!(peak > 0.0 && peak <= 48.0 * 0.34);
        assert_eq!(smooth(0.0, 1.0, 0.0, 0.06), 0.0);
        assert!((smooth(0.0, 1.0, 10.0, 0.06) - 1.0).abs() < 1e-9);
    }
}
