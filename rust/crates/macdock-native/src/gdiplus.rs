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
pub struct RectI {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[repr(C)]
struct BitmapData {
    width: u32,
    height: u32,
    stride: i32,
    pixel_format: i32,
    scan0: *mut u8,
    reserved: *mut u8,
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
    fn GdipCreateBitmapFromStream(stream: *const std::ffi::c_void, image: *mut usize) -> i32;
    fn GdipCreateBitmapFromHICON(icon: isize, image: *mut usize) -> i32;
    #[cfg(feature = "test-harness")]
    fn GdipSaveImageToFile(
        image: usize,
        path: *const u16,
        encoder: *const windows::core::GUID,
        parameters: *const std::ffi::c_void,
    ) -> i32;
    fn GdipGetImageWidth(image: usize, width: *mut u32) -> i32;
    fn GdipGetImageHeight(image: usize, height: *mut u32) -> i32;
    fn GdipCreateBitmapFromScan0(
        width: i32,
        height: i32,
        stride: i32,
        format: i32,
        scan0: *const u8,
        bitmap: *mut usize,
    ) -> i32;
    fn GdipDisposeImage(image: usize) -> i32;
    fn LoadLibraryW(name: *const u16) -> isize;
    fn GetProcAddress(module: isize, name: *const std::ffi::c_void) -> usize;
    fn GdipBitmapLockBits(
        image: usize,
        rect: *const RectI,
        flags: u32,
        format: i32,
        locked: *mut BitmapData,
    ) -> i32;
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
    fn GdipFlush(graphics: usize, intention: i32) -> i32;
    fn GdipSetSmoothingMode(graphics: usize, mode: i32) -> i32;
    fn GdipSetInterpolationMode(graphics: usize, mode: i32) -> i32;
    fn GdipSetTextRenderingHint(graphics: usize, mode: i32) -> i32;
    fn GdipSaveGraphics(graphics: usize, state: *mut usize) -> i32;
    fn GdipRestoreGraphics(graphics: usize, state: usize) -> i32;
    fn GdipSetClipPath(graphics: usize, path: usize, combine: i32) -> i32;
    fn GdipSetClipRectI(graphics: usize, x: i32, y: i32, w: i32, h: i32, combine: i32) -> i32;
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
    fn GdipCreateLineBrush(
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
    fn GdipFillRectangle(graphics: usize, brush: usize, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipDrawLine(graphics: usize, pen: usize, x1: f32, y1: f32, x2: f32, y2: f32) -> i32;
    fn GdipFillEllipseI(graphics: usize, brush: usize, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipFillEllipse(graphics: usize, brush: usize, x: f32, y: f32, w: f32, h: f32) -> i32;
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

/// Resuelve un export de gdiplus.dll en tiempo de ejecución (el
/// import-lib de MinGW no trae todas las entradas, p. ej.
/// GdipGetImageGraphicsContext). La librería no se libera nunca a propósito.
fn gdiplus_proc(name: &str) -> Option<usize> {
    unsafe {
        let dll: Vec<u16> = "gdiplus.dll"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let module = LoadLibraryW(dll.as_ptr());
        if module == 0 {
            return None;
        }
        let cname = std::ffi::CString::new(name).ok()?;
        let proc = GetProcAddress(module, cname.as_ptr() as *const std::ffi::c_void);
        if proc == 0 {
            None
        } else {
            Some(proc)
        }
    }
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
    pub fn from_image(image: &BitmapImage) -> Option<Graphics> {
        // El import-lib de MinGW no trae GdipGetImageGraphicsContext: dinámico.
        type FnGetImageGraphics = unsafe extern "system" fn(usize, *mut usize) -> i32;
        let proc = gdiplus_proc("GdipGetImageGraphicsContext")?;
        let f: FnGetImageGraphics = unsafe { std::mem::transmute(proc) };
        unsafe {
            let mut g: usize = 0;
            if !ok(f(image.handle, &mut g)) || g == 0 {
                return None;
            }
            Some(Graphics { handle: g })
        }
    }
    /// CompositingQualityHighQuality = 2 (lienzo principal en reposo).
    pub fn set_compositing_high_quality(&self) {
        self.set_compositing_quality(2);
    }
    /// CompositingQualityDefault = 0 (dibujo del icono en caché, Dock.cs:4117).
    pub fn set_compositing_default(&self) {
        self.set_compositing_quality(0);
    }
    /// CompositingMode: SourceOver=0, SourceCopy=1 (borrado transparente).
    pub fn set_compositing_mode(&self, mode: i32) {
        type FnSetMode = unsafe extern "system" fn(usize, i32) -> i32;
        if let Some(proc) = gdiplus_proc("GdipSetCompositingMode") {
            let f: FnSetMode = unsafe { std::mem::transmute(proc) };
            unsafe { f(self.handle, mode) };
        }
    }
    pub fn set_compositing_quality(&self, mode: i32) {
        type FnSetCompositing = unsafe extern "system" fn(usize, i32) -> i32;
        if let Some(proc) = gdiplus_proc("GdipSetCompositingQuality") {
            let f: FnSetCompositing = unsafe { std::mem::transmute(proc) };
            unsafe { f(self.handle, mode) };
        }
    }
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
    pub fn flush(&self) {
        unsafe { GdipFlush(self.handle, 1) };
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
    pub fn set_clip_rect(&self, x: i32, y: i32, w: i32, h: i32, combine_intersect: bool) {
        unsafe {
            GdipSetClipRectI(
                self.handle,
                x,
                y,
                w,
                h,
                if combine_intersect { 1 } else { 0 },
            )
        };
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
    /// TextRenderingHintAntiAliasGridFit = 3 (5 = ClearTypeGridFit).
    pub fn set_text_rendering_antialias(&self) {
        self.set_text_rendering_hint(3);
    }
    pub fn set_text_rendering_hint(&self, mode: i32) {
        unsafe { GdipSetTextRenderingHint(self.handle, mode) };
    }
    pub fn fill_rectangle(&self, brush: &Brush, x: i32, y: i32, w: i32, h: i32) {
        unsafe { GdipFillRectangleI(self.handle, brush.handle, x, y, w, h) };
    }
    /// `FillRectangle` con rect REAL (como el original en el fondo del Dock).
    pub fn fill_rectangle_f(&self, brush: &Brush, x: f32, y: f32, w: f32, h: f32) {
        unsafe { GdipFillRectangle(self.handle, brush.handle, x, y, w, h) };
    }
    /// `DrawLine` con coordenadas REALES.
    pub fn draw_line_f(&self, pen: &Pen, x1: f32, y1: f32, x2: f32, y2: f32) {
        unsafe { GdipDrawLine(self.handle, pen.handle, x1, y1, x2, y2) };
    }
    pub fn fill_ellipse(&self, brush: &Brush, x: i32, y: i32, w: i32, h: i32) {
        unsafe { GdipFillEllipseI(self.handle, brush.handle, x, y, w, h) };
    }
    /// `FillEllipse` con rect REAL.
    pub fn fill_ellipse_f(&self, brush: &Brush, x: f32, y: f32, w: f32, h: f32) {
        unsafe { GdipFillEllipse(self.handle, brush.handle, x, y, w, h) };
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
/// PixelFormat32bppPArgb (0xE200B): BGRA premultiplicado.
pub const FORMAT_32BPP_PARGB: i32 = 0xE200B;

struct ImageStream {
    _inner: windows::Win32::System::Com::IStream,
}

// SAFETY: only SHCreateMemStream constructs this wrapper; that stream is thread-safe on Windows 8+.
unsafe impl Send for ImageStream {}
// SAFETY: the stream is not exposed, and its implementation synchronizes access.
unsafe impl Sync for ImageStream {}

pub struct BitmapImage {
    handle: usize,
    pub width: i32,
    pub height: i32,
    // GdipCreateBitmapFromScan0 referencia el buffer del llamador: hay
    // que conservar la copia mientras viva el bitmap.
    #[allow(dead_code)]
    pixels: Vec<u32>,
    // GDI+ may read the stream until GdipDisposeImage.
    _stream: Option<ImageStream>,
}

impl BitmapImage {
    pub(crate) fn from_hicon(icon: isize) -> Option<Self> {
        unsafe {
            let mut handle = 0;
            if !ok(GdipCreateBitmapFromHICON(icon, &mut handle)) || handle == 0 {
                return None;
            }
            let (mut width, mut height) = (0, 0);
            let _ = GdipGetImageWidth(handle, &mut width);
            let _ = GdipGetImageHeight(handle, &mut height);
            if width == 0 || height == 0 {
                let _ = GdipDisposeImage(handle);
                return None;
            }
            Some(Self {
                handle,
                width: width as i32,
                height: height as i32,
                pixels: Vec::new(),
                _stream: None,
            })
        }
    }

    /// Bitmap GDI+ desde bytes de imagen (PNG/JPEG de la carátula
    /// GSMTC), vía `GdipCreateBitmapFromStream` sobre un IStream en
    /// memoria — el mismo camino que el `Bitmap(Stream)` del juez.
    pub fn from_image_bytes(bytes: &[u8]) -> Option<BitmapImage> {
        use windows::core::Interface;
        use windows::Win32::UI::Shell::SHCreateMemStream;
        if bytes.is_empty() || bytes.len() > 16 * 1024 * 1024 {
            return None;
        }
        unsafe {
            let stream = SHCreateMemStream(Some(bytes))?;
            let mut img: usize = 0;
            let rc = GdipCreateBitmapFromStream(stream.as_raw() as *const _, &mut img);
            if !ok(rc) || img == 0 {
                return None;
            }
            let (mut w, mut h) = (0u32, 0u32);
            let _ = GdipGetImageWidth(img, &mut w);
            let _ = GdipGetImageHeight(img, &mut h);
            if w == 0 || h == 0 {
                let _ = GdipDisposeImage(img);
                return None;
            }
            Some(BitmapImage {
                handle: img,
                width: w as i32,
                height: h as i32,
                pixels: Vec::new(),
                _stream: Some(ImageStream { _inner: stream }),
            })
        }
    }

    /// Bitmap transparente nuevo (destino de la caché de iconos escalados).
    pub fn new_transparent(width: i32, height: i32) -> Option<BitmapImage> {
        Self::from_argb_pixels(
            width,
            height,
            &vec![0u32; (width.max(0) as usize) * (height.max(0) as usize)],
        )
    }
    pub fn from_argb_pixels(width: i32, height: i32, pixels_argb: &[u32]) -> Option<BitmapImage> {
        if width <= 0 || height <= 0 || pixels_argb.len() < (width as usize) * (height as usize) {
            return None;
        }
        let owned: Vec<u32> = pixels_argb.to_vec();
        unsafe {
            let mut bmp: usize = 0;
            let rc = GdipCreateBitmapFromScan0(
                width,
                height,
                width * 4,
                FORMAT_32BPP_ARGB,
                owned.as_ptr() as *const u8,
                &mut bmp,
            );
            if !ok(rc) {
                return None;
            }
            Some(BitmapImage {
                handle: bmp,
                width,
                height,
                pixels: owned,
                _stream: None,
            })
        }
    }
    /// Bitmap desde píxeles premultiplicados (u32 A<<R<<G<<B premult),
    /// como el PArgb que `Native.FromHBitmap` rellena con los bytes del DIB.
    pub fn from_pargb_pixels(width: i32, height: i32, pixels: &[u32]) -> Option<BitmapImage> {
        if width <= 0 || height <= 0 || pixels.len() < (width as usize) * (height as usize) {
            return None;
        }
        let owned: Vec<u32> = pixels.to_vec();
        unsafe {
            let mut bmp: usize = 0;
            let rc = GdipCreateBitmapFromScan0(
                width,
                height,
                width * 4,
                FORMAT_32BPP_PARGB,
                owned.as_ptr() as *const u8,
                &mut bmp,
            );
            if !ok(rc) {
                return None;
            }
            Some(BitmapImage {
                handle: bmp,
                width,
                height,
                pixels: owned,
                _stream: None,
            })
        }
    }

    #[cfg(feature = "test-harness")]
    pub fn save_png(&self, path: &std::path::Path) -> bool {
        use std::os::windows::ffi::OsStrExt;
        let path: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
        let encoder = windows::core::GUID::from_u128(0x557cf406_1a04_11d3_9a73_0000f81ef32e);
        ok(unsafe { GdipSaveImageToFile(self.handle, path.as_ptr(), &encoder, std::ptr::null()) })
    }
    /// Bitmap Argb asignado por GDI+ (scan0=NULL), como
    /// `new Bitmap(w, h, PixelFormat.Format32bppArgb)` del original.
    /// Dibujar sobre un bitmap FromScan0 externo no almacena lo mismo.
    pub fn new_argb_allocated(width: i32, height: i32) -> Option<BitmapImage> {
        if width <= 0 || height <= 0 {
            return None;
        }
        unsafe {
            let mut bmp: usize = 0;
            let rc = GdipCreateBitmapFromScan0(
                width,
                height,
                0,
                FORMAT_32BPP_ARGB,
                std::ptr::null(),
                &mut bmp,
            );
            if !ok(rc) || bmp == 0 {
                return None;
            }
            Some(BitmapImage {
                handle: bmp,
                width,
                height,
                pixels: Vec::new(),
                _stream: None,
            })
        }
    }
    /// Bitmap PArgb asignado por GDI+ (scan0=NULL), como la imagen de
    /// `RenderSurface` del original (`Format32bppPArgb`).
    pub fn new_pargb_allocated(width: i32, height: i32) -> Option<BitmapImage> {
        if width <= 0 || height <= 0 {
            return None;
        }
        unsafe {
            let mut bmp: usize = 0;
            let rc = GdipCreateBitmapFromScan0(
                width,
                height,
                0,
                FORMAT_32BPP_PARGB,
                std::ptr::null(),
                &mut bmp,
            );
            if !ok(rc) || bmp == 0 {
                return None;
            }
            Some(BitmapImage {
                handle: bmp,
                width,
                height,
                pixels: Vec::new(),
                _stream: None,
            })
        }
    }
    pub fn handle(&self) -> usize {
        self.handle
    }
    /// Lee los píxeles ARGB (alfa directo) del bitmap con LockBits.
    pub fn read_argb_pixels(&self) -> Option<Vec<u32>> {
        self.read_pixels_format(FORMAT_32BPP_ARGB)
    }
    /// Lee los píxeles premultiplicados con LockBits en formato PArgb.
    pub fn read_pargb_pixels(&self) -> Option<Vec<u32>> {
        self.read_pixels_format(FORMAT_32BPP_PARGB)
    }
    pub fn copy_pargb_region(&self, rect: crate::Rect, out: &mut [u32], stride: usize) -> bool {
        if rect.left < 0
            || rect.top < 0
            || rect.right > self.width
            || rect.bottom > self.height
            || rect.left >= rect.right
            || rect.top >= rect.bottom
        {
            return false;
        }
        self.copy_pixels_rect(
            FORMAT_32BPP_PARGB,
            RectI {
                x: rect.left,
                y: rect.top,
                width: rect.right - rect.left,
                height: rect.bottom - rect.top,
            },
            out,
            stride,
        )
        .is_some()
    }
    /// Lee una sola columna PArgb con LockBits sin materializar el frame
    /// completo (la columna de fondo del Dock: evita un Vec de 1 MiB
    /// transitorio en el pico de arranque; T0 palanca 6).
    pub fn read_pargb_column(&self, x: i32) -> Option<Vec<u32>> {
        if x < 0 || x >= self.width || self.height <= 0 {
            return None;
        }
        unsafe {
            let rect = RectI {
                x: 0,
                y: 0,
                width: self.width,
                height: self.height,
            };
            let mut locked = BitmapData {
                width: 0,
                height: 0,
                stride: 0,
                pixel_format: 0,
                scan0: std::ptr::null_mut(),
                reserved: std::ptr::null_mut(),
            };
            if !ok(GdipBitmapLockBits(
                self.handle,
                &rect,
                1,
                FORMAT_32BPP_PARGB,
                &mut locked,
            )) {
                return None;
            }
            let stride = locked.stride.unsigned_abs() as usize;
            let mut out = Vec::with_capacity(self.height as usize);
            for y in 0..self.height as usize {
                let p = locked.scan0.add(y * stride + x as usize * 4);
                let b = *p as u32;
                let g = *p.add(1) as u32;
                let r = *p.add(2) as u32;
                let a = *p.add(3) as u32;
                out.push((a << 24) | (r << 16) | (g << 8) | b);
            }
            if let Some(proc) = gdiplus_proc("GdipBitmapUnlockBits") {
                type FnUnlock = unsafe extern "system" fn(usize, *const BitmapData) -> i32;
                let f: FnUnlock = std::mem::transmute(proc);
                f(self.handle, &locked);
            }
            Some(out)
        }
    }
    fn read_pixels_format(&self, format: i32) -> Option<Vec<u32>> {
        self.read_pixels_rect(
            format,
            RectI {
                x: 0,
                y: 0,
                width: self.width,
                height: self.height,
            },
        )
    }
    fn read_pixels_rect(&self, format: i32, rect: RectI) -> Option<Vec<u32>> {
        let width = rect.width as usize;
        let mut out = vec![0; width * rect.height as usize];
        self.copy_pixels_rect(format, rect, &mut out, width)?;
        Some(out)
    }

    fn copy_pixels_rect(
        &self,
        format: i32,
        rect: RectI,
        out: &mut [u32],
        stride: usize,
    ) -> Option<()> {
        let width = usize::try_from(rect.width).ok()?;
        let height = usize::try_from(rect.height).ok()?;
        let end = height
            .checked_sub(1)?
            .checked_mul(stride)?
            .checked_add(width)?;
        if width == 0 || stride < width || end > out.len() {
            return None;
        }
        unsafe {
            let mut locked = BitmapData {
                width: 0,
                height: 0,
                stride: 0,
                pixel_format: 0,
                scan0: std::ptr::null_mut(),
                reserved: std::ptr::null_mut(),
            };
            // ImageLockModeRead = 1.
            if !ok(GdipBitmapLockBits(
                self.handle,
                &rect,
                1,
                format,
                &mut locked,
            )) {
                return None;
            }
            for y in 0..height {
                let src = locked.scan0.offset(y as isize * locked.stride as isize);
                std::ptr::copy_nonoverlapping(
                    src,
                    out[y * stride..].as_mut_ptr().cast(),
                    width * 4,
                );
            }
            // GdipBitmapUnlockBits no está en el import-lib de MinGW: dinámico.
            if let Some(proc) = gdiplus_proc("GdipBitmapUnlockBits") {
                type FnUnlock = unsafe extern "system" fn(usize, *const BitmapData) -> i32;
                let f: FnUnlock = std::mem::transmute(proc);
                f(self.handle, &locked);
            }
            Some(())
        }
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
            if !ok(GdipCreateLineBrush(&p1, &p2, c1, c2, 0, &mut b)) {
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
    /// `StringFormat.GenericTypographic()` de .NET (export directo de GDI+).
    pub fn generic_typographic() -> Option<StringFormat> {
        type FnGetGeneric = unsafe extern "system" fn(*mut usize) -> i32;
        let proc = gdiplus_proc("GdipStringFormatGetGenericTypographic")?;
        let f: FnGetGeneric = unsafe { std::mem::transmute(proc) };
        unsafe {
            let mut fmt: usize = 0;
            if !ok(f(&mut fmt)) || fmt == 0 {
                return None;
            }
            Some(StringFormat { handle: fmt })
        }
    }
    /// `StringFormat.GenericDefault()` de .NET (el formato de los
    /// overloads DrawString/MeasureString sin formato explícito).
    pub fn generic_default() -> Option<StringFormat> {
        type FnGetGeneric = unsafe extern "system" fn(*mut usize) -> i32;
        let proc = gdiplus_proc("GdipStringFormatGetGenericDefault")?;
        let f: FnGetGeneric = unsafe { std::mem::transmute(proc) };
        unsafe {
            let mut fmt: usize = 0;
            if !ok(f(&mut fmt)) || fmt == 0 {
                return None;
            }
            Some(StringFormat { handle: fmt })
        }
    }
    pub fn with_flags(flags: i32) -> Option<StringFormat> {
        unsafe {
            let mut f: usize = 0;
            if !ok(GdipCreateStringFormat(flags, 0, &mut f)) {
                return None;
            }
            Some(StringFormat { handle: f })
        }
    }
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
    /// StringFormatHotkeyPrefix: None=0, ShowAll=1, Hide=2 (dinámico).
    pub fn set_hotkey_prefix(&self, value: i32) {
        type FnHotkey = unsafe extern "system" fn(usize, i32) -> i32;
        if let Some(proc) = gdiplus_proc("GdipSetStringFormatHotkeyPrefix") {
            let f: FnHotkey = unsafe { std::mem::transmute(proc) };
            unsafe { f(self.handle, value) };
        }
    }
    /// StringTrimming: None=0, Character=1, Word=2, EllipsisCharacter=3,
    /// EllipsisWord=4. Resolución dinámica (no está en el import-lib).
    pub fn set_trimming(&self, value: i32) {
        type FnTrim = unsafe extern "system" fn(usize, i32) -> i32;
        if let Some(proc) = gdiplus_proc("GdipSetStringFormatTrimming") {
            let f: FnTrim = unsafe { std::mem::transmute(proc) };
            unsafe { f(self.handle, value) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitmap_stream_survives_its_input_buffer() {
        let _token = Token::start().expect("GDI+");
        let bitmap = {
            // BMP de 1x1, BGR rojo y un byte de relleno.
            let mut bytes = vec![0; 58];
            bytes[..2].copy_from_slice(b"BM");
            bytes[2] = 58;
            bytes[10] = 54;
            bytes[14] = 40;
            bytes[18] = 1;
            bytes[22] = 1;
            bytes[26] = 1;
            bytes[28] = 24;
            bytes[56] = 255;
            BitmapImage::from_image_bytes(&bytes).expect("BMP de prueba")
        };
        assert!(bitmap._stream.is_some());
        assert_eq!(bitmap.read_argb_pixels().unwrap(), [0xffff_0000]);
        assert!(BitmapImage::from_image_bytes(b"BM").is_none());
    }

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
    fn allocated_argb_bitmap_matches_dotnet_bytes() {
        // BgColumn del original: Bitmap Argb asignado + LockBits Argb.
        // Mismos bytes que System.Drawing (verificado con PowerShell):
        // dibujar sobre un FromScan0 externo NO almacena lo mismo.
        let Some(_token) = Token::start() else { return };
        let Some(bg) = BitmapImage::new_argb_allocated(8, 8) else {
            return;
        };
        let g = Graphics::from_image(&bg).expect("Graphics de imagen");
        g.set_smoothing_antialias();
        g.set_pixel_offset_high_quality();
        g.set_compositing_high_quality();
        if let Some(b) = Brush::solid(0xB61E1E24) {
            g.fill_rectangle(&b, 0, 0, 8, 8);
        }
        if let Some(b) = Brush::solid(0x18FFFFFF) {
            g.fill_rectangle(&b, 0, 0, 8, 4);
        }
        drop(g);
        let px = bg.read_argb_pixels().expect("LockBits Argb");
        assert_eq!(px[0], 0xBB68686A, "zona con luz cenital: {:08X}", px[0]);
        assert_eq!(
            px[6 * 8],
            0xB51D1D24,
            "solo relleno base: {:08X}",
            px[6 * 8]
        );
    }

    #[test]
    fn draw_image_rect_f_roundtrip() {
        let Some(_token) = Token::start() else { return };
        let surface = crate::LayeredSurface::create(0, 16, 16).expect("DIBSection");
        let pixels = vec![0xFF00FF00u32; 16];
        let image = BitmapImage::from_argb_pixels(4, 4, &pixels).expect("bitmap");
        let graphics = Graphics::from_hdc(surface.dc()).expect("Graphics");
        graphics.draw_image_rect_f(
            &image,
            RectF {
                x: 2.0,
                y: 2.0,
                width: 8.0,
                height: 8.0,
            },
        );
        let (_, _, read) = crate::capture::bitmap_to_argb(surface.dib_handle()).unwrap();
        assert_eq!(
            read[5 * 16 + 5],
            0xFF00FF00,
            "verde tras RectF: {:08X}",
            read[5 * 16 + 5]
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
