//! Superficie de software premultiplicada ARGB: el equivalente en
//! memoria de `RenderSurface.cs` (Format32bppPArgb). La presentación
//! (`UpdateLayeredWindow`) vive en `macdock-native`. Incluye la lógica
//! de `TileColumn` y el anillo de estadísticas de fotogramas de
//! `Diagnostico=1` (512 muestras, p50/p95/max).

pub mod canvas;

/// Premultiplica un canal: `round(c*a/255)` como GDI+ al pasar a PArgb.
pub fn premultiply_channel(c: u8, a: u8) -> u8 {
    ((c as u32 * a as u32 + 127) / 255) as u8
}

pub fn premultiply_argb(r: u8, g: u8, b: u8, a: u8) -> u32 {
    ((a as u32) << 24)
        | ((premultiply_channel(r, a) as u32) << 16)
        | ((premultiply_channel(g, a) as u32) << 8)
        | premultiply_channel(b, a) as u32
}

/// Composición source-over en premultiplicado (para `AlphaBlend`/
/// `SourceOver` sobre la superficie).
pub fn source_over(dst: u32, src: u32) -> u32 {
    let sa = (src >> 24) & 0xFF;
    if sa == 255 {
        return src;
    }
    if sa == 0 {
        return dst;
    }
    let inv = 255 - sa;
    let a = sa + (((dst >> 24) & 0xFF) * inv + 127) / 255;
    let r = ((src >> 16) & 0xFF) + (((dst >> 16) & 0xFF) * inv + 127) / 255;
    let g = ((src >> 8) & 0xFF) + (((dst >> 8) & 0xFF) * inv + 127) / 255;
    let b = (src & 0xFF) + ((dst & 0xFF) * inv + 127) / 255;
    (a.min(255) << 24) | (r.min(255) << 16) | (g.min(255) << 8) | b.min(255)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Surface {
    pub width: i32,
    pub height: i32,
    /// ARGB premultiplicado, fila-major.
    pub pixels: Vec<u32>,
}

impl Surface {
    pub fn new(width: i32, height: i32) -> Surface {
        let count = if width > 0 && height > 0 {
            (width as usize) * (height as usize)
        } else {
            0
        };
        Surface {
            width,
            height,
            pixels: vec![0; count],
        }
    }

    pub fn resize(&mut self, width: i32, height: i32) {
        if self.width == width && self.height == height && !self.pixels.is_empty() {
            return;
        }
        *self = Surface::new(width, height);
    }
    pub fn clear(&mut self, argb_premultiplied: u32) {
        self.pixels.fill(argb_premultiplied);
    }
    pub fn get(&self, x: i32, y: i32) -> Option<u32> {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return None;
        }
        Some(self.pixels[y as usize * self.width as usize + x as usize])
    }
    pub fn set(&mut self, x: i32, y: i32, argb_premultiplied: u32) {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return;
        }
        self.pixels[y as usize * self.width as usize + x as usize] = argb_premultiplied;
    }
    pub fn blend_pixel(&mut self, x: i32, y: i32, src: u32) {
        if let Some(dst) = self.get(x, y) {
            self.set(x, y, source_over(dst, src));
        }
    }
    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, argb_premultiplied: u32) {
        for yy in y..y.saturating_add(h) {
            for xx in x..x.saturating_add(w) {
                self.set(xx, yy, argb_premultiplied);
            }
        }
    }
    pub fn blend_rect(&mut self, x: i32, y: i32, w: i32, h: i32, src: u32) {
        for yy in y..y.saturating_add(h) {
            for xx in x..x.saturating_add(w) {
                self.blend_pixel(xx, yy, src);
            }
        }
    }

    /// `RenderSurface.TileColumn`: rellena una banda repitiendo el píxel
    /// de la columna (copia por duplicado, sin recomponer por GDI+).
    pub fn tile_column(&mut self, x: i32, width: i32, height: i32, column: &[u32]) -> bool {
        if width <= 0
            || x < 0
            || x.saturating_add(width) > self.width
            || height <= 0
            || height > self.height
            || column.len() < height as usize
        {
            return false;
        }
        for y in 0..height {
            let px = column[y as usize];
            for xx in x..x + width {
                self.set(xx, y, px);
            }
        }
        true
    }

    /// `CopyFrom` con SourceCopy: copia 1:1 sin recomponer.
    pub fn copy_from(&mut self, source: &Surface) -> bool {
        if source.width != self.width || source.height != self.height {
            return false;
        }
        self.pixels.copy_from_slice(&source.pixels);
        true
    }
}

/// Anillo fijo de 512 fotogramas de `Diagnostico=1` en Dock.cs.
#[derive(Clone, Debug)]
pub struct FrameStats {
    ring: [f64; 512],
    index: usize,
    count: usize,
}

impl Default for FrameStats {
    fn default() -> Self {
        Self::new()
    }
}

impl FrameStats {
    pub fn new() -> Self {
        FrameStats {
            ring: [0.0; 512],
            index: 0,
            count: 0,
        }
    }
    pub fn push(&mut self, ms: f64) {
        self.ring[self.index % 512] = ms;
        self.index += 1;
        self.count = (self.count + 1).min(512);
    }
    pub fn len(&self) -> usize {
        self.count
    }
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }
    fn sorted(&self) -> Vec<f64> {
        let mut v: Vec<f64> = self.ring[..self.count].to_vec();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        v
    }
    fn percentile(&self, p: f64) -> f64 {
        if self.count == 0 {
            return 0.0;
        }
        let sorted = self.sorted();
        // Índice "nearest-rank" como en el banco de fotogramas de PERF4.
        let rank = (p * self.count as f64).ceil() as usize;
        let idx = rank.saturating_sub(1).min(self.count - 1);
        sorted[idx]
    }
    pub fn p50(&self) -> f64 {
        self.percentile(0.50)
    }
    pub fn p95(&self) -> f64 {
        self.percentile(0.95)
    }
    pub fn max(&self) -> f64 {
        if self.count == 0 {
            0.0
        } else {
            *self.sorted().last().unwrap()
        }
    }
    pub fn over_16(&self) -> usize {
        self.ring[..self.count]
            .iter()
            .filter(|v| **v > 16.0)
            .count()
    }
    pub fn over_24(&self) -> usize {
        self.ring[..self.count]
            .iter()
            .filter(|v| **v > 24.0)
            .count()
    }
    /// Línea de diagnóstico con el formato de Dock.cs:
    /// `n=512 p50=.. p95=.. max=.. ms; >16=.. >24=..; escala=.. dpi=..`
    pub fn summary_line(&self, scale: f64, dpi: u32) -> String {
        format!(
            "n={} p50={:.2} p95={:.2} max={:.2} ms; >16={} >24={}; escala={} dpi={}",
            self.count,
            self.p50(),
            self.p95(),
            self.max(),
            self.over_16(),
            self.over_24(),
            scale,
            dpi
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn premultiply_and_over() {
        assert_eq!(premultiply_argb(255, 0, 0, 255), 0xFFFF0000);
        assert_eq!(premultiply_argb(255, 0, 0, 0), 0);
        assert_eq!(source_over(0xFF000000, 0xFFFF0000), 0xFFFF0000);
        assert_eq!(source_over(0xFF112233, 0), 0xFF112233);
        // Semitransparente rojo sobre negro opaco.
        let mid = source_over(0xFF000000, premultiply_argb(255, 0, 0, 128));
        assert_eq!(mid, 0xFF800000);
    }

    #[test]
    fn surface_tile_column_and_bounds() {
        let mut s = Surface::new(4, 3);
        assert!(s.tile_column(1, 2, 2, &[0xFF000001, 0xFF000002]));
        assert_eq!(s.get(1, 0), Some(0xFF000001));
        assert_eq!(s.get(2, 1), Some(0xFF000002));
        assert!(!s.tile_column(3, 2, 1, &[0]));
        s.set(99, 99, 0xFFFFFFFF);
        assert_eq!(s.get(99, 0), None);
        let mut other = Surface::new(4, 3);
        assert!(other.copy_from(&s));
        assert_eq!(other.pixels, s.pixels);
    }

    #[test]
    fn frame_stats_ring_and_summary() {
        let mut stats = FrameStats::new();
        for i in 1..=100 {
            stats.push(i as f64);
        }
        assert_eq!(stats.len(), 100);
        assert_eq!(stats.p50(), 50.0);
        assert_eq!(stats.p95(), 95.0);
        assert_eq!(stats.max(), 100.0);
        assert_eq!(stats.over_16(), 84);
        assert_eq!(stats.over_24(), 76);
        assert!(stats
            .summary_line(1.25, 120)
            .contains("escala=1.25 dpi=120"));
        // El anillo rota: tras 513 empujes la primera muestra desaparece.
        let mut stats = FrameStats::new();
        stats.push(999.0);
        for _ in 0..512 {
            stats.push(1.0);
        }
        assert_eq!(stats.max(), 1.0);
        assert_eq!(stats.len(), 512);
    }
}
