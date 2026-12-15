//! GDI+ API plana (`gdiplus.dll`): subconjunto usado por el pintado del
//! original (brochas, plumas, rutas, degradados, fuentes con colecciÃƒÂ³n
//! privada y texto). Handles opacos con `Drop`; todo el `unsafe` aquÃƒÂ­.
//! Igualar `System.Drawing` exige los mismos valores por defecto:
//! smoothing/interpolaciÃƒÂ³n se fijan explÃƒÂ­citos donde el original los fija.

#[repr(C)]
struct StartupInput {
    gdiplus_version: u32,
    debug_callback: *mut std::ffi::c_void,
    suppress_background_thread: i32,
    suppress_external_codecs: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct PointF {
    pub x: f32,
    pub y: f32,
}

extern "system" {
    fn GdiplusStartup(
        token: *mut usize,
        input: *const StartupInput,
        output: *mut std::ffi::c_void,
    ) -> i32;
    fn GdiplusShutdown(token: usize);
    fn GdipCreateFromHDC(hdc: isize, graphics: *mut usize) -> i32;
    fn GdipCreateBitmapFromScan0(
        width: i32,
        height: i32,
        stride: i32,
        format: i32,
        scan0: *const u8,
        bitmap: *mut usize,
    ) -> i32;
    fn GdipDisposeImage(image: usize) -> i32;
    fn GdipDrawImageRectI(
        graphics: usize,
        image: usize,
        dx: i32,
        dy: i32,
        dw: i32,
        dh: i32,
        unit: i32,
    ) -> i32;
    fn GdipDeleteGraphics(graphics: usize) -> i32;
    fn GdipSetSmoothingMode(graphics: usize, mode: i32) -> i32;
    fn GdipSetInterpolationMode(graphics: usize, mode: i32) -> i32;
    fn GdipSetTextRenderingHint(graphics: usize, mode: i32) -> i32;
    fn GdipSaveGraphics(graphics: usize, state: *mut usize) -> i32;
    fn GdipRestoreGraphics(graphics: usize, state: usize) -> i32;
    fn GdipSetClipPath(graphics: usize, path: usize, combine: i32) -> i32;
    fn GdipSetPixelOffsetMode(graphics: usize, mode: i32) -> i32;
    fn GdipDrawImageRect(
        graphics: usize,
        image: usize,
        dx: f32,
        dy: f32,
        dw: f32,
        dh: f32,
        unit: i32,
    ) -> i32;
    fn GdipCreateSolidFill(argb: u32, brush: *mut usize) -> i32;
    fn GdipCreateLineBrushI(
        p1: *const PointF,
        p2: *const PointF,
        c1: u32,
        c2: u32,
        wrap: i32,
        brush: *mut usize,
    ) -> i32;
    fn GdipDeleteBrush(brush: usize) -> i32;
    fn GdipCreatePen1(argb: u32, width: f32, unit: i32, pen: *mut usize) -> i32;
    fn GdipDeletePen(pen: usize) -> i32;
    fn GdipFillRectangleI(graphics: usize, brush: usize, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipFillEllipseI(graphics: usize, brush: usize, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipDrawEllipseI(graphics: usize, pen: usize, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipDrawArc(
        graphics: usize,
        pen: usize,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        start: f32,
        sweep: f32,
    ) -> i32;
    fn GdipAddPathLine2(path: usize, points: *const PointF, count: i32) -> i32;
    fn GdipAddPathArc(path: usize, x: f32, y: f32, w: f32, h: f32, start: f32, sweep: f32) -> i32;
    fn GdipAddPathEllipse(path: usize, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipAddPathRectangle(path: usize, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipDrawRectangleI(graphics: usize, pen: usize, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipDrawLineI(graphics: usize, pen: usize, x1: i32, y1: i32, x2: i32, y2: i32) -> i32;
    fn GdipCreatePath(fill_mode: i32, path: *mut usize) -> i32;
    fn GdipDeletePath(path: usize) -> i32;
    fn GdipAddPathLineI(path: usize, x1: i32, y1: i32, x2: i32, y2: i32) -> i32;
    fn GdipAddPathRectangleI(path: usize, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipAddPathEllipseI(path: usize, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipAddPathArcI(path: usize, x: i32, y: i32, w: i32, h: i32, start: f32, sweep: f32) -> i32;
    fn GdipClosePathFigure(path: usize) -> i32;
    fn GdipFillPath(graphics: usize, brush: usize, path: usize) -> i32;
    fn GdipDrawPath(graphics: usize, pen: usize, path: usize) -> i32;
    fn GdipNewPrivateFontCollection(collection: *mut usize) -> i32;
    fn GdipDeletePrivateFontCollection(collection: usize) -> i32;
    fn GdipPrivateAddMemoryFont(collection: usize, memory: *const u8, length: i32) -> i32;
    fn GdipCreateFontFamilyFromName(name: *const u16, collection: usize, family: *mut usize)
        -> i32;
    fn GdipDeleteFontFamily(family: usize) -> i32;
    fn GdipCreateFont(family: usize, size: f32, style: i32, unit: i32, font: *mut usize) -> i32;
    fn GdipDeleteFont(font: usize) -> i32;
    fn GdipCreateStringFormat(flags: i32, language: u16, format: *mut usize) -> i32;
    fn GdipDeleteStringFormat(format: usize) -> i32;
    fn GdipSetStringFormatAlign(format: usize, align: i32) -> i32;
    fn GdipSetStringFormatLineAlign(format: usize, align: i32) -> i32;
    fn GdipDrawString(
        graphics: usize,
        text: *const u16,
        length: i32,
        font: usize,
        rect: *const RectF,
        format: usize,
        brush: usize,
    ) -> i32;
    fn GdipMeasureString(
        graphics: usize,
        text: *const u16,
        length: i32,
        font: usize,
        rect: *const RectF,
        format: usize,
        measured: *mut RectF,
        children: *mut usize,
        children_count: *mut i32,
    ) -> i32;
}

fn ok(status: i32) -> bool {
    status == 0
}

/// Token de arranque de GDI+ (GdiplusStartup). Debe vivir mientras se
/// usen objetos creados con ÃƒÂ©l.
pub struct Token {
    value: usize,
}
impl Token {
    pub fn start() -> Option<Token> {
        unsafe {
            let input = StartupInput {
                gdiplus_version: 1,
                debug_callback: std::ptr::null_mut(),
                suppress_background_thread: 0,
                suppress_external_codecs: 0,
            };
            let mut token: usize = 0;
            if GdiplusStartup(&mut token, &input, std::ptr::null_mut()) != 0 || token == 0 {
                return None;
            }
            Some(Token { value: token })
        }
    }
}
impl Drop for Token {
    fn drop(&mut self) {
        unsafe { GdiplusShutdown(self.value) };
    }
}

/// Graphics sobre un HDC (p. ej. el DC del DIBSection de LayeredSurface).
pub struct Graphics {
    handle: usize,
}
impl Graphics {
    pub fn from_hdc(hdc: isize) -> Option<Graphics> {
        unsafe {
            let mut g: usize = 0;
            if !ok(GdipCreateFromHDC(hdc, &mut g)) || g == 0 {
                return None;
            }
            Some(Graphics { handle: g })
        }
    }
    pub fn handle(&self) -> usize {
        self.handle
    }
    /// SmoothingModeAntiAlias = 4 (el que fija el original en sus lienzos).
    pub fn set_smoothing_antialias(&self) {
        unsafe { GdipSetSmoothingMode(self.handle, 4) };
    }
    /// InterpolationModeHighQualityBicubic = 7 (iconos, como en PERF4).
    pub fn set_interpolation_high_quality_bicubic(&self) {
        unsafe { GdipSetInterpolationMode(self.handle, 7) };
    }
    pub fn save(&self) -> usize {
        unsafe {
            let mut state: usize = 0;
            GdipSaveGraphics(self.handle, &mut state);
            state
        }
    }
    pub fn restore(&self, state: usize) {
        unsafe { GdipRestoreGraphics(self.handle, state) };
    }
    /// CombineMode: Replace=0, Intersect=1.
    pub fn set_clip_path(&self, path: &Path, combine_intersect: bool) {
        unsafe {
            GdipSetClipPath(
                self.handle,
                path.handle,
                if combine_intersect { 1 } else { 0 },
            )
        };
    }
    /// PixelOffsetModeHalf = 4 (el que usa DrawIcon del original).
    pub fn set_pixel_offset_half(&self) {
        unsafe { GdipSetPixelOffsetMode(self.handle, 4) };
    }
    /// PixelOffsetModeHighQuality = 2.
    pub fn set_pixel_offset_high_quality(&self) {
        unsafe { GdipSetPixelOffsetMode(self.handle, 2) };
    }
    /// InterpolationModeBilinear = 3, HighQualityBilinear = 6.
    pub fn set_interpolation_bilinear(&self) {
        unsafe { GdipSetInterpolationMode(self.handle, 3) };
    }
    pub fn set_interpolation_high_quality_bilinear(&self) {
        unsafe { GdipSetInterpolationMode(self.handle, 6) };
    }
    /// DrawImage con rect REAL destino (UnitPixel=2).
    pub fn draw_image_rect_f(&self, image: &BitmapImage, dst: RectF) {
        unsafe {
            GdipDrawImageRect(
                self.handle,
                image.handle,
                dst.x,
                dst.y,
                dst.width.max(1.0),
                dst.height.max(1.0),
                2,
            );
        }
    }
    /// TextRenderingHintAntiAliasGridFit = 4.
    pub fn set_text_rendering_antialias(&self) {
        unsafe { GdipSetTextRenderingHint(self.handle, 4) };
    }
    pub fn fill_rectangle(&self, brush: &Brush, x: i32, y: i32, w: i32, h: i32) {
        unsafe { GdipFillRectangleI(self.handle, brush.handle, x, y, w, h) };
    }
    pub fn fill_ellipse(&self, brush: &Brush, x: i32, y: i32, w: i32, h: i32) {
        unsafe { GdipFillEllipseI(self.handle, brush.handle, x, y, w, h) };
    }
    pub fn draw_ellipse(&self, pen: &Pen, x: i32, y: i32, w: i32, h: i32) {
        unsafe { GdipDrawEllipseI(self.handle, pen.handle, x, y, w, h) };
    }
    /// GdipDrawArc: ángulos REAL (grados, desde el eje +x en el sentido horario).
    #[allow(clippy::too_many_arguments)] // espejo de GdipDrawArc
    pub fn draw_arc(&self, pen: &Pen, x: i32, y: i32, w: i32, h: i32, start: f32, sweep: f32) {
        unsafe { GdipDrawArc(self.handle, pen.handle, x, y, w, h, start, sweep) };
    }
    pub fn draw_rectangle(&self, pen: &Pen, x: i32, y: i32, w: i32, h: i32) {
        unsafe { GdipDrawRectangleI(self.handle, pen.handle, x, y, w, h) };
    }
    pub fn draw_line(&self, pen: &Pen, x1: i32, y1: i32, x2: i32, y2: i32) {
        unsafe { GdipDrawLineI(self.handle, pen.handle, x1, y1, x2, y2) };
    }
    pub fn fill_path(&self, brush: &Brush, path: &Path) {
        unsafe { GdipFillPath(self.handle, brush.handle, path.handle) };
    }
    pub fn draw_path(&self, pen: &Pen, path: &Path) {
        unsafe { GdipDrawPath(self.handle, pen.handle, path.handle) };
    }
    /// `DrawImage` escalando la imagen completa al destino.
    pub fn draw_image_full(&self, image: &BitmapImage, dst: (i32, i32, i32, i32)) {
        unsafe {
            GdipDrawImageRectI(
                self.handle,
                image.handle,
                dst.0,
                dst.1,
                dst.2.max(1),
                dst.3.max(1),
                2,
            );
        }
    }

    pub fn draw_string(
        &self,
        text: &str,
        font: &Font,
        rect: RectF,
        format: &StringFormat,
        brush: &Brush,
    ) {
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            GdipDrawString(
                self.handle,
                wide.as_ptr(),
                -1,
                font.handle,
                &rect,
                format.handle,
                brush.handle,
            );
        }
    }
    pub fn measure_string(
        &self,
        text: &str,
        font: &Font,
        rect: RectF,
        format: &StringFormat,
    ) -> (f32, f32) {
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let mut measured = RectF::default();
        let rc = unsafe {
            GdipMeasureString(
                self.handle,
                wide.as_ptr(),
                -1,
                font.handle,
                &rect,
                format.handle,
                &mut measured,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        if rc == 0 {
            (measured.width, measured.height)
        } else {
            (0.0, 0.0)
        }
    }
}
impl Drop for Graphics {
    fn drop(&mut self) {
        unsafe { GdipDeleteGraphics(self.handle) };
    }
}

macro_rules! owned_handle {
    ($name:ident, $handle:ident, $delete:ident) => {
        pub struct $name {
            handle: usize,
        }
        impl $name {
            pub fn handle(&self) -> usize {
                self.handle
            }
        }
        impl Drop for $name {
            fn drop(&mut self) {
                unsafe { $delete(self.handle) };
            }
        }
    };
}

/// PixelFormat32bppARGB (0x26200A): bytes B,G,R,A en memoria; un
/// `u32` 0xAARRGGBB en little-endian ya estÃƒÂ¡ en ese orden.
pub const FORMAT_32BPP_ARGB: i32 = 0x26200A;

pub struct BitmapImage {
    handle: usize,
    pub width: i32,
    pub height: i32,
}

impl BitmapImage {
    pub fn from_argb_pixels(width: i32, height: i32, pixels_argb: &[u32]) -> Option<BitmapImage> {
        if width <= 0 || height <= 0 || pixels_argb.len() < (width as usize) * (height as usize) {
            return None;
        }
        unsafe {
            let mut bmp: usize = 0;
            let rc = GdipCreateBitmapFromScan0(
                width,
                height,
                width * 4,
                FORMAT_32BPP_ARGB,
                pixels_argb.as_ptr() as *const u8,
                &mut bmp,
            );
            if !ok(rc) {
                return None;
            }
            Some(BitmapImage {
                handle: bmp,
                width,
                height,
            })
        }
    }
    pub fn handle(&self) -> usize {
        self.handle
    }
}

impl Drop for BitmapImage {
    fn drop(&mut self) {
        unsafe { GdipDisposeImage(self.handle) };
    }
}

owned_handle!(Brush, handle, GdipDeleteBrush);
owned_handle!(Pen, handle, GdipDeletePen);
owned_handle!(Path, handle, GdipDeletePath);
owned_handle!(Font, handle, GdipDeleteFont);
owned_handle!(FontFamily, handle, GdipDeleteFontFamily);
owned_handle!(StringFormat, handle, GdipDeleteStringFormat);
owned_handle!(
    PrivateFontCollection,
    handle,
    GdipDeletePrivateFontCollection
);

impl Brush {
    pub fn solid(argb: u32) -> Option<Brush> {
        unsafe {
            let mut b: usize = 0;
            if !ok(GdipCreateSolidFill(argb, &mut b)) {
                return None;
            }
            Some(Brush { handle: b })
        }
    }
    pub fn linear_gradient(p1: PointF, p2: PointF, c1: u32, c2: u32) -> Option<Brush> {
        unsafe {
            let mut b: usize = 0;
            // WrapModeTile = 0.
            if !ok(GdipCreateLineBrushI(&p1, &p2, c1, c2, 0, &mut b)) {
                return None;
            }
            Some(Brush { handle: b })
        }
    }
}

impl Pen {
    pub fn new(argb: u32, width: f32) -> Option<Pen> {
        unsafe {
            let mut p: usize = 0;
            // UnitPixel = 2.
            if !ok(GdipCreatePen1(argb, width, 2, &mut p)) {
                return None;
            }
            Some(Pen { handle: p })
        }
    }
}

impl Path {
    pub fn new() -> Option<Path> {
        unsafe {
            let mut p: usize = 0;
            // FillModeAlternate = 0.
            if !ok(GdipCreatePath(0, &mut p)) {
                return None;
            }
            Some(Path { handle: p })
        }
    }
    pub fn add_line(&self, x1: i32, y1: i32, x2: i32, y2: i32) {
        unsafe { GdipAddPathLineI(self.handle, x1, y1, x2, y2) };
    }
    pub fn add_rectangle(&self, x: i32, y: i32, w: i32, h: i32) {
        unsafe { GdipAddPathRectangleI(self.handle, x, y, w, h) };
    }
    pub fn add_ellipse(&self, x: i32, y: i32, w: i32, h: i32) {
        unsafe { GdipAddPathEllipseI(self.handle, x, y, w, h) };
    }
    pub fn add_arc(&self, x: i32, y: i32, w: i32, h: i32, start: f32, sweep: f32) {
        unsafe { GdipAddPathArcI(self.handle, x, y, w, h, start, sweep) };
    }
    pub fn close_figure(&self) {
        unsafe { GdipClosePathFigure(self.handle) };
    }
    pub fn add_line_f(&self, x1: f32, y1: f32, x2: f32, y2: f32) {
        let points = [PointF { x: x1, y: y1 }, PointF { x: x2, y: y2 }];
        unsafe { GdipAddPathLine2(self.handle, points.as_ptr(), 2) };
    }
    pub fn add_polygon_f(&self, points: &[PointF]) {
        if points.len() >= 2 {
            unsafe { GdipAddPathLine2(self.handle, points.as_ptr(), points.len() as i32) };
            self.close_figure();
        }
    }
    pub fn add_arc_f(&self, x: f32, y: f32, w: f32, h: f32, start: f32, sweep: f32) {
        unsafe { GdipAddPathArc(self.handle, x, y, w, h, start, sweep) };
    }
    pub fn add_ellipse_f(&self, x: f32, y: f32, w: f32, h: f32) {
        unsafe { GdipAddPathEllipse(self.handle, x, y, w, h) };
    }
    pub fn add_rectangle_f(&self, x: f32, y: f32, w: f32, h: f32) {
        unsafe { GdipAddPathRectangle(self.handle, x, y, w, h) };
    }
}

impl PrivateFontCollection {
    pub fn new() -> Option<PrivateFontCollection> {
        unsafe {
            let mut c: usize = 0;
            if !ok(GdipNewPrivateFontCollection(&mut c)) {
                return None;
            }
            Some(PrivateFontCollection { handle: c })
        }
    }
    pub fn add_memory_font(&self, font_bytes: &[u8]) -> bool {
        unsafe {
            ok(GdipPrivateAddMemoryFont(
                self.handle,
                font_bytes.as_ptr(),
                font_bytes.len() as i32,
            ))
        }
    }
    pub fn family_from_name(&self, name: &str) -> Option<FontFamily> {
        let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            let mut f: usize = 0;
            if !ok(GdipCreateFontFamilyFromName(
                wide.as_ptr(),
                self.handle,
                &mut f,
            )) {
                return None;
            }
            Some(FontFamily { handle: f })
        }
    }
}

impl FontFamily {
    /// Familia instalada por nombre (sin colecciÃƒÂ³n): GdipCreateFontFamilyFromName con NULL.
    pub fn from_name(name: &str) -> Option<FontFamily> {
        let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            let mut f: usize = 0;
            if !ok(GdipCreateFontFamilyFromName(wide.as_ptr(), 0, &mut f)) {
                return None;
            }
            Some(FontFamily { handle: f })
        }
    }
    pub fn font(&self, em_size: f32, style: i32) -> Option<Font> {
        unsafe {
            let mut font: usize = 0;
            // UnitPixel = 2.
            if !ok(GdipCreateFont(self.handle, em_size, style, 2, &mut font)) {
                return None;
            }
            Some(Font { handle: font })
        }
    }
}

impl StringFormat {
    pub fn new() -> Option<StringFormat> {
        unsafe {
            let mut f: usize = 0;
            if !ok(GdipCreateStringFormat(0, 0, &mut f)) {
                return None;
            }
            Some(StringFormat { handle: f })
        }
    }
    /// StringAlignment: Near=0, Center=1, Far=2.
    pub fn set_align(&self, align: i32) {
        unsafe { GdipSetStringFormatAlign(self.handle, align) };
    }
    /// StringLineAlignment: Near=0, Center=1, Far=2.
    pub fn set_line_align(&self, align: i32) {
        unsafe { GdipSetStringFormatLineAlign(self.handle, align) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitmap_from_scan0_roundtrip() {
        let Some(_token) = Token::start() else { return };
        let surface = crate::LayeredSurface::create(0, 4, 4).expect("DIBSection");
        let pixels = vec![0xFF112233u32; 16];
        let image = BitmapImage::from_argb_pixels(4, 4, &pixels).expect("bitmap scan0");
        let graphics = Graphics::from_hdc(surface.dc()).expect("Graphics");
        graphics.draw_image_full(&image, (0, 0, 4, 4));
        let (_, _, read) = crate::capture::bitmap_to_argb(surface.dib_handle()).unwrap();
        assert_eq!(
            read[5], 0xFF112233,
            "color 0x112233 ida y vuelta: {:08X}",
            read[5]
        );
    }

    #[test]
    fn gdiplus_roundtrip_pixels() {
        let Some(_token) = Token::start() else {
            // Sin GDI+ disponible el mÃƒÂ³dulo no es usable; se registra y pasa.
            return;
        };
        // DIBSection propio vÃƒÂ­a LayeredSurface con hwnd nulo (solo DC).
        let surface = crate::LayeredSurface::create(0, 8, 8).expect("DIBSection");
        let dc = surface.dc();
        let graphics = Graphics::from_hdc(dc).expect("Graphics");
        graphics.set_smoothing_antialias();
        let brush = Brush::solid(0xFFFF0000).expect("brush rojo");
        graphics.fill_rectangle(&brush, 2, 2, 4, 4);
        let (w, h, pixels) = crate::capture::bitmap_to_argb(surface.dib_handle()).expect("lectura");
        assert_eq!((w, h), (8, 8));
        let center = pixels[3 * 8 + 3];
        assert_eq!(
            center, 0xFFFF0000,
            "pÃƒÂ­xel central rojo opaco: {center:08X}"
        );
        let corner = pixels[0];
        assert_eq!(corner, 0, "esquina transparente: {corner:08X}");
    }
}
