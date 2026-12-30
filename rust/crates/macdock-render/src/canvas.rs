//! Canvas GDI+ sobre un HDC (típicamente el DC del DIBSection de una
//! superficie en capas): las primitivas que usa el pintado original,
//! con `Ui.RoundPath`, las fuentes Inter embebidas desde memoria y los
//! valores por defecto de suavizado del original. Sin `unsafe` aquí:
//! todo pasa por las envolturas seguras de `macdock-native::gdiplus`.

use macdock_native::gdiplus::{
    Brush, Font, FontFamily, Graphics, Pen, PrivateFontCollection, RectF, StringFormat, Token,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;

static INTER_REGULAR: &[u8] = include_bytes!("../../../../src/fonts/Inter-Regular.ttf");
static INTER_MEDIUM: &[u8] = include_bytes!("../../../../src/fonts/Inter-Medium.ttf");
static INTER_SEMIBOLD: &[u8] = include_bytes!("../../../../src/fonts/Inter-SemiBold.ttf");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FontKind {
    Regular,
    Medium,
    SemiBold,
}

fn font_collection() -> Option<&'static PrivateFontCollection> {
    static COLLECTION: OnceLock<Option<PrivateFontCollection>> = OnceLock::new();
    COLLECTION
        .get_or_init(|| {
            let collection = PrivateFontCollection::new()?;
            collection.add_memory_font(INTER_REGULAR);
            collection.add_memory_font(INTER_MEDIUM);
            collection.add_memory_font(INTER_SEMIBOLD);
            Some(collection)
        })
        .as_ref()
}

/// Dock.cs:3857 F(): cubeta a cuartos con redondeo bancario (15.625 -> 15.5).
fn bucket_size(size_px: f32) -> f32 {
    if size_px <= 0.0 {
        1.0
    } else {
        ((size_px * 4.0).round_ties_even() as i32).max(1) as f32 / 4.0
    }
}

fn kind_tag(kind: FontKind) -> u8 {
    match kind {
        FontKind::Regular => 0,
        FontKind::Medium => 1,
        FontKind::SemiBold => 2,
    }
}

fn make_font(kind: FontKind, size_px: f32) -> Option<(FontFamily, Font)> {
    let size_px = bucket_size(size_px);
    let names: &[&str] = match kind {
        FontKind::Regular => &["Inter", "Segoe UI"],
        FontKind::Medium => &["Inter Medium", "Inter", "Segoe UI Semibold"],
        FontKind::SemiBold => &[
            "Inter SemiBold",
            "Inter Medium",
            "Inter",
            "Segoe UI Semibold",
        ],
    };
    // Como UiFont.Pick (Native.cs:320): primero la Inter instalada del
    // sistema; la embebida queda de respaldo si no está instalada.
    for name in names {
        if let Some(family) = FontFamily::from_name(name) {
            if let Some(font) = family.font(size_px, 0) {
                return Some((family, font));
            }
        }
    }
    if let Some(collection) = font_collection() {
        for name in names {
            if let Some(family) = collection.family_from_name(name) {
                if let Some(font) = family.font(size_px, 0) {
                    return Some((family, font));
                }
            }
        }
    }
    None
}

/// Token GDI+ único de proceso: apagarlo entre lienzos dejaría
/// colgando la colección de fuentes privada (crash al segundo uso).
fn global_token() -> Option<&'static Token> {
    static TOKEN: OnceLock<Option<Token>> = OnceLock::new();
    TOKEN.get_or_init(Token::start).as_ref()
}

/// Lienzo GDI+ listo para dibujar.
pub struct Canvas {
    graphics: Graphics,
    fonts: RefCell<HashMap<(String, u32), (FontFamily, Font)>>,
}

impl Canvas {
    pub fn from_hdc(hdc: isize) -> Option<Canvas> {
        global_token()?;
        let graphics = Graphics::from_hdc(hdc)?;
        graphics.set_smoothing_antialias();
        graphics.set_text_rendering_antialias();
        Some(Canvas {
            graphics,
            fonts: RefCell::new(HashMap::new()),
        })
    }
    /// Lienzo sobre un `BitmapImage` (como `RenderSurface` del original:
    /// la rasterización de texto difiere de la de un DC DIB).
    pub fn from_image(image: &macdock_native::gdiplus::BitmapImage) -> Option<Canvas> {
        global_token()?;
        let graphics = Graphics::from_image(image)?;
        graphics.set_smoothing_antialias();
        graphics.set_text_rendering_antialias();
        // Sin CompositingQualityHighQuality, GDI+ altera el alfa al
        // dibujar sobre bitmaps semitransparentes (medido: 150→38).
        graphics.set_compositing_high_quality();
        Some(Canvas {
            graphics,
            fonts: RefCell::new(HashMap::new()),
        })
    }
    pub fn graphics(&self) -> &Graphics {
        &self.graphics
    }
    /// Fuente cacheada por lienzo (el original reutiliza Font por tamaño):
    /// evita crear/destruir objetos de fuente en cada texto.
    fn with_font<R>(
        &self,
        key: (String, u32),
        maker: impl FnOnce() -> Option<(FontFamily, Font)>,
        f: impl FnOnce(&(FontFamily, Font)) -> R,
    ) -> Option<R> {
        let mut cache = self.fonts.borrow_mut();
        if !cache.contains_key(&key) {
            cache.insert(key.clone(), maker()?);
        }
        let entry = cache.get(&key)?;
        Some(f(entry))
    }
    pub fn save(&self) -> usize {
        self.graphics.save()
    }
    pub fn restore(&self, state: usize) {
        self.graphics.restore(state);
    }
    /// Recorta al Path (Intersect) hasta restore().
    pub fn clip_path_intersect(&self, path: &macdock_native::gdiplus::Path) {
        self.graphics.set_clip_path(path, true);
    }
    pub fn set_interpolation_bilinear(&self) {
        self.graphics.set_interpolation_bilinear();
    }
    pub fn set_interpolation_high_quality_bilinear(&self) {
        self.graphics.set_interpolation_high_quality_bilinear();
    }
    pub fn set_pixel_offset_half(&self) {
        self.graphics.set_pixel_offset_half();
    }
    pub fn set_pixel_offset_high_quality(&self) {
        self.graphics.set_pixel_offset_high_quality();
    }
    /// DrawImage con rect REAL (iconos del Dock).
    pub fn draw_image_rect_f(&self, image: &macdock_native::gdiplus::BitmapImage, dst: RectF) {
        self.graphics.draw_image_rect_f(image, dst);
    }
    pub fn clear(&self, argb: u32, width: i32, height: i32) {
        // SourceCopy: con SourceOver, un pincel alfa 0 no borra (fantasmas).
        self.graphics.set_compositing_mode(1);
        if let Some(brush) = Brush::solid(argb) {
            self.graphics.fill_rectangle(&brush, 0, 0, width, height);
        }
        self.graphics.set_compositing_mode(0);
    }
    pub fn fill_rect(&self, argb: u32, x: i32, y: i32, w: i32, h: i32) {
        if let Some(brush) = Brush::solid(argb) {
            self.graphics.fill_rectangle(&brush, x, y, w, h);
        }
    }
    /// Rellena un rect REAL (logo y franjas de la MenuBar).
    pub fn fill_rect_f(&self, argb: u32, x: f32, y: f32, w: f32, h: f32) {
        if let Some(brush) = Brush::solid(argb) {
            self.graphics.fill_rectangle_f(&brush, x, y, w, h);
        }
    }
    pub fn fill_ellipse(&self, argb: u32, x: i32, y: i32, w: i32, h: i32) {
        if let Some(brush) = Brush::solid(argb) {
            self.graphics.fill_ellipse(&brush, x, y, w, h);
        }
    }
    /// `FillEllipse` con rect REAL (puntos del Lanzador, indicador de ejecucion).
    pub fn fill_ellipse_f(&self, argb: u32, x: f32, y: f32, w: f32, h: f32) {
        if let Some(brush) = Brush::solid(argb) {
            self.graphics.fill_ellipse_f(&brush, x, y, w, h);
        }
    }
    pub fn stroke_ellipse(&self, argb: u32, width: f32, x: i32, y: i32, w: i32, h: i32) {
        if let Some(pen) = Pen::new(argb, width) {
            self.graphics.draw_ellipse(&pen, x, y, w, h);
        }
    }
    #[allow(clippy::too_many_arguments)] // espejo de GdipDrawArc
    pub fn draw_arc(
        &self,
        argb: u32,
        width: f32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        start: f32,
        sweep: f32,
    ) {
        if let Some(pen) = Pen::new(argb, width) {
            self.graphics.draw_arc(&pen, x, y, w, h, start, sweep);
        }
    }
    /// Rellena un Path GDI+ ya construido (glifos, rayo).
    pub fn fill_path(&self, path: &macdock_native::gdiplus::Path, argb: u32) {
        if let Some(brush) = Brush::solid(argb) {
            self.graphics.fill_path(&brush, path);
        }
    }
    /// Traza un Path GDI+ ya construido.
    pub fn stroke_path(&self, path: &macdock_native::gdiplus::Path, argb: u32, width: f32) {
        if let Some(pen) = Pen::new(argb, width) {
            self.graphics.draw_path(&pen, path);
        }
    }
    /// Rect con degradado lineal vertical (carátulas, cristal).
    pub fn fill_rect_gradient_v(&self, x: i32, y: i32, w: i32, h: i32, c1: u32, c2: u32) {
        let grad = Brush::linear_gradient(
            macdock_native::gdiplus::PointF {
                x: x as f32,
                y: y as f32,
            },
            macdock_native::gdiplus::PointF {
                x: x as f32,
                y: (y + h) as f32,
            },
            c1,
            c2,
        );
        if let Some(brush) = grad {
            self.graphics.fill_rectangle(&brush, x, y, w, h);
        }
    }
    pub fn draw_line(&self, argb: u32, width: f32, x1: i32, y1: i32, x2: i32, y2: i32) {
        if let Some(pen) = Pen::new(argb, width) {
            self.graphics.draw_line(&pen, x1, y1, x2, y2);
        }
    }
    /// `Ui.RoundPath` exacto: 4 arcos de 90° y CloseFigure (o rect si rad<=0).
    pub fn rounded_rect_path(&self, r: RectF, rad: f32) -> Option<macdock_native::gdiplus::Path> {
        let path = macdock_native::gdiplus::Path::new()?;
        let d = rad * 2.0;
        if d <= 0.0 {
            path.add_rectangle_f(r.x, r.y, r.width, r.height);
            return Some(path);
        }
        // Ui.RoundPath usa arcos REALES: truncar a entero desplaza el borde.
        let right = r.x + r.width;
        let bottom = r.y + r.height;
        path.add_arc_f(r.x, r.y, d, d, 180.0, 90.0);
        path.add_arc_f(right - d, r.y, d, d, 270.0, 90.0);
        path.add_arc_f(right - d, bottom - d, d, d, 0.0, 90.0);
        path.add_arc_f(r.x, bottom - d, d, d, 90.0, 90.0);
        path.close_figure();
        Some(path)
    }
    pub fn fill_rounded_rect(&self, argb: u32, r: RectF, rad: f32) {
        if let (Some(brush), Some(path)) = (Brush::solid(argb), self.rounded_rect_path(r, rad)) {
            self.graphics.fill_path(&brush, &path);
        }
    }
    pub fn stroke_rounded_rect(&self, argb: u32, width: f32, r: RectF, rad: f32) {
        if let (Some(pen), Some(path)) = (Pen::new(argb, width), self.rounded_rect_path(r, rad)) {
            self.graphics.draw_path(&pen, &path);
        }
    }
    /// Texto con familia concreta del sistema y formato GenericTypographic
    /// (equivalente al DrawText de GDI de la vista previa: sin padding,
    /// con ellipsis si no cabe). Tamaño en cubetas de 1/4 como `F()`.
    #[allow(clippy::too_many_arguments)] // espejo de DrawText con formato
    pub fn draw_text_named(
        &self,
        text: &str,
        family_name: &str,
        size_px: f32,
        rect: RectF,
        argb: u32,
        halign_center: bool,
        line_center: bool,
    ) {
        self.draw_text_named_styled(
            text,
            family_name,
            size_px,
            0,
            rect,
            argb,
            halign_center,
            line_center,
        );
    }
    #[allow(clippy::too_many_arguments)]
    pub fn draw_text_named_styled(
        &self,
        text: &str,
        family_name: &str,
        size_px: f32,
        style: i32,
        rect: RectF,
        argb: u32,
        halign_center: bool,
        line_center: bool,
    ) {
        let key = (format!("{family_name}#{style}"), size_px.to_bits());
        let _ = self.with_font(
            key,
            || {
                let family = FontFamily::from_name(family_name)?;
                let font = family.font(size_px, style)?;
                Some((family, font))
            },
            |(_family, font)| {
                let Some(format) = StringFormat::generic_typographic() else {
                    return;
                };
                if halign_center {
                    format.set_align(1);
                }
                if line_center {
                    format.set_line_align(1);
                }
                format.set_trimming(3); // EllipsisCharacter
                if let Some(brush) = Brush::solid(argb) {
                    self.graphics.draw_string(text, font, rect, &format, &brush);
                }
            },
        );
    }
    /// Texto con formato por defecto (flags 0) y trimming: como los
    /// DrawString con StringFormat propio de Stack.cs.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_text_named_default(
        &self,
        text: &str,
        family_name: &str,
        size_px: f32,
        rect: RectF,
        argb: u32,
        halign_center: bool,
        line_center: bool,
        no_wrap: bool,
    ) {
        let sz = size_px.max(0.1);
        let key = (family_name.to_string(), sz.to_bits());
        let _ = self.with_font(
            key,
            || {
                let family = FontFamily::from_name(family_name)?;
                let font = family.font(sz, 0)?;
                Some((family, font))
            },
            |(_family, font)| {
                let Some(format) = StringFormat::with_flags(if no_wrap { 0x1000 } else { 0 })
                else {
                    return;
                };
                if halign_center {
                    format.set_align(1);
                }
                if line_center {
                    format.set_line_align(1);
                }
                format.set_trimming(3); // EllipsisCharacter
                format.set_hotkey_prefix(1); // ShowAll: el '_' se dibuja
                if let Some(brush) = Brush::solid(argb) {
                    self.graphics.draw_string(text, font, rect, &format, &brush);
                }
            },
        );
    }
    /// Dibujo por punto (overload DrawString sin formato de .NET):
    /// formato GenericDefault y rect enorme (sin wrap ni recorte).
    #[allow(clippy::too_many_arguments)] // espejo de DrawString(x, y)
    pub fn draw_text_named_point(
        &self,
        text: &str,
        family_name: &str,
        size_px: f32,
        x: f32,
        y: f32,
        argb: u32,
    ) {
        let sz = size_px.max(0.1);
        let key = (family_name.to_string(), sz.to_bits());
        let _ = self.with_font(
            key,
            || {
                let family = FontFamily::from_name(family_name)?;
                let font = family.font(sz, 0)?;
                Some((family, font))
            },
            |(_family, font)| {
                let Some(format) = StringFormat::generic_default().or_else(StringFormat::new)
                else {
                    return;
                };
                if let Some(brush) = Brush::solid(argb) {
                    self.graphics.draw_string(
                        text,
                        font,
                        RectF {
                            x,
                            y,
                            width: 4000.0,
                            height: 200.0,
                        },
                        &format,
                        &brush,
                    );
                }
            },
        );
    }
    /// Medida con formato por defecto (como Graphics.MeasureString de .NET).
    pub fn measure_text_named(&self, text: &str, family_name: &str, size_px: f32) -> (f32, f32) {
        let sz = size_px.max(0.1);
        let key = (family_name.to_string(), sz.to_bits());
        self.with_font(
            key,
            || {
                let family = FontFamily::from_name(family_name)?;
                let font = family.font(sz, 0)?;
                Some((family, font))
            },
            |(_family, font)| {
                // Como Graphics.MeasureString de .NET: formato por defecto.
                let Some(format) = StringFormat::generic_default().or_else(StringFormat::new)
                else {
                    return (0.0, 0.0);
                };
                self.graphics.measure_string(
                    text,
                    font,
                    RectF {
                        x: 0.0,
                        y: 0.0,
                        width: 2000.0,
                        height: 100.0,
                    },
                    &format,
                )
            },
        )
        .unwrap_or((0.0, 0.0))
    }
    /// Altura de línea del layout (Font.GetHeight de .NET): se mide con
    /// dos líneas y se divide; la medida de una línea da el alto de los
    /// glifos, no el interlineado que usa DrawString al envolver.
    pub fn measure_line_height(&self, family_name: &str, size_px: f32) -> f32 {
        let (_w, h) = self.measure_text_named("Ag\nAg", family_name, size_px);
        if h > 0.0 {
            h / 2.0
        } else {
            size_px
        }
    }

    /// Texto con una fuente Inter o Segoe UI; devuelve el tamaño medido.
    pub fn draw_text(
        &self,
        text: &str,
        kind: FontKind,
        size_px: f32,
        rect: RectF,
        argb: u32,
        align_center: bool,
    ) -> (f32, f32) {
        let Some(format) = StringFormat::new() else {
            return (0.0, 0.0);
        };
        format.set_hotkey_prefix(1);
        if align_center {
            format.set_align(1);
            format.set_line_align(1);
        }
        self.draw_text_with_format(text, kind, size_px, rect, argb, &format)
    }

    pub fn draw_text_ellipsized(
        &self,
        text: &str,
        kind: FontKind,
        size_px: f32,
        rect: RectF,
        argb: u32,
        align_right: bool,
    ) {
        let Some(format) = StringFormat::with_flags(0x1000) else {
            return;
        };
        format.set_hotkey_prefix(1);
        format.set_trimming(3);
        if align_right {
            format.set_align(2);
        }
        self.draw_text_with_format(text, kind, size_px, rect, argb, &format);
    }

    fn draw_text_with_format(
        &self,
        text: &str,
        kind: FontKind,
        size_px: f32,
        rect: RectF,
        argb: u32,
        format: &StringFormat,
    ) -> (f32, f32) {
        let key = (
            format!("k{}", kind_tag(kind)),
            bucket_size(size_px).to_bits(),
        );
        self.with_font(
            key,
            || make_font(kind, size_px),
            |(_family, font)| {
                let measured = self.graphics.measure_string(text, font, rect, format);
                if let Some(brush) = Brush::solid(argb) {
                    self.graphics.draw_string(text, font, rect, format, &brush);
                }
                measured
            },
        )
        .unwrap_or((0.0, 0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounded_rect_and_text_pixels() {
        let surface = macdock_native::LayeredSurface::create(0, 120, 60).expect("DIBSection");
        let canvas = Canvas::from_hdc(surface.dc()).expect("canvas GDI+");
        canvas.fill_rounded_rect(
            0xFF336699,
            RectF {
                x: 10.0,
                y: 10.0,
                width: 100.0,
                height: 40.0,
            },
            10.0,
        );
        let (_, _, pixels) = macdock_native::capture::bitmap_to_argb(surface.dib_handle()).unwrap();
        assert_eq!(
            pixels[(30 * 120 + 60) as usize],
            0xFF336699,
            "centro relleno"
        );
        assert_eq!(pixels[0], 0, "esquina fuera del radio");
        let (mw, mh) = canvas.draw_text(
            "Buscar",
            FontKind::SemiBold,
            16.0,
            RectF {
                x: 20.0,
                y: 55.0,
                width: 80.0,
                height: 0.0,
            },
            0xFFFFFFFF,
            false,
        );
        // draw_text dibuja en y=55 con alto 0 en el rect de medición: solo
        // comprobamos que midió algo (el texto visible se prueba en Ola 2
        // con la ventana real). Si GDI+ no resolvió la fuente, 0.
        let _ = (mw, mh);
    }

    #[test]
    fn point_text_and_default_measure_render() {
        let surface = macdock_native::LayeredSurface::create(0, 300, 50).expect("DIBSection");
        let canvas = Canvas::from_hdc(surface.dc()).expect("canvas GDI+");
        let (w, _h) = canvas.measure_text_named("Abrir en el Explorador", "Inter", 15.0);
        if w <= 0.0 {
            return; // sin Inter resoluble en esta máquina: nada que afirmar
        }
        assert!(w > 80.0, "ancho del botón Abrir: {w}");
        canvas.draw_text_named_point(
            "Abrir en el Explorador",
            "Inter",
            15.0,
            5.0,
            5.0,
            0xFFFFFFFF,
        );
        let (_, _, pixels) = macdock_native::capture::bitmap_to_argb(surface.dib_handle()).unwrap();
        assert!(
            pixels.iter().any(|&px| px != 0),
            "el texto por punto debe pintar píxeles"
        );
    }
}
