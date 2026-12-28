//! Captura GDI: rectángulos de pantalla y ventanas (PrintWindow) a
//! píxeles ARGB (alfa directo, tal como salen de GetDIBits). Es la base
//! del banco de paridad visual (comparar contra el original por píxel).

use crate::{Hwnd, Rect};

#[repr(C)]
#[derive(Clone, Copy)]
struct BitmapInfoHeader {
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_x_pels_per_meter: i32,
    bi_y_pels_per_meter: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
}
#[repr(C)]
struct BitmapInfo {
    header: BitmapInfoHeader,
    colors: [u32; 1],
}
#[repr(C)]
struct Bitmap {
    bm_type: i32,
    bm_width: i32,
    bm_height: i32,
    bm_width_bytes: i32,
    bm_planes: u16,
    bm_bits_pixel: u16,
    bm_bits: *mut u8,
}

const SRCCOPY: u32 = 0x00CC_0020;
const PW_RENDERFULLCONTENT: u32 = 2;

extern "system" {
    fn GetDC(hwnd: Hwnd) -> isize;
    fn ReleaseDC(hwnd: Hwnd, dc: isize) -> i32;
    fn CreateCompatibleDC(dc: isize) -> isize;
    fn CreateCompatibleBitmap(dc: isize, w: i32, h: i32) -> isize;
    fn SelectObject(dc: isize, obj: isize) -> isize;
    fn DeleteDC(dc: isize) -> i32;
    fn DeleteObject(obj: isize) -> i32;
    fn BitBlt(
        dst: isize,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        src: isize,
        sx: i32,
        sy: i32,
        rop: u32,
    ) -> i32;
    fn StretchBlt(
        dst: isize,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        src: isize,
        sx: i32,
        sy: i32,
        sw: i32,
        sh: i32,
        rop: u32,
    ) -> i32;
    fn SetStretchBltMode(dc: isize, mode: i32) -> i32;
    fn GdiFlush() -> i32;
    fn PrintWindow(hwnd: Hwnd, dc: isize, flags: u32) -> i32;
    fn GetDIBits(
        dc: isize,
        bitmap: isize,
        start: u32,
        lines: u32,
        bits: *mut u8,
        info: *mut BitmapInfo,
        usage: u32,
    ) -> i32;
    fn GetObjectW(obj: isize, size: i32, out: *mut Bitmap) -> i32;
}

fn header(width: i32, height: i32) -> BitmapInfo {
    BitmapInfo {
        header: BitmapInfoHeader {
            bi_size: 40,
            bi_width: width,
            bi_height: -height,
            bi_planes: 1,
            bi_bit_count: 32,
            bi_compression: 0,
            bi_size_image: 0,
            bi_x_pels_per_meter: 0,
            bi_y_pels_per_meter: 0,
            bi_clr_used: 0,
            bi_clr_important: 0,
        },
        colors: [0],
    }
}

/// HBITMAP a ARGB reutilizando el buffer destino (mismo tamaño = misma
/// asignación; cero asignaciones por fotograma en fundidos).
pub fn bitmap_to_argb_into(hbitmap: isize, out: &mut Vec<u32>) -> Option<(i32, i32)> {
    let mut bm = Bitmap {
        bm_type: 0,
        bm_width: 0,
        bm_height: 0,
        bm_width_bytes: 0,
        bm_planes: 0,
        bm_bits_pixel: 0,
        bm_bits: std::ptr::null_mut(),
    };
    let got = unsafe { GetObjectW(hbitmap, std::mem::size_of::<Bitmap>() as i32, &mut bm) };
    if got == 0 || bm.bm_width <= 0 || bm.bm_height == 0 {
        return None;
    }
    let w = bm.bm_width;
    let h = bm.bm_height.abs();
    let mut info = header(w, h);
    let dc = unsafe { GetDC(0) };
    if dc == 0 {
        return None;
    }
    out.resize((w as usize) * (h as usize), 0);
    let pixels: &mut [u32] = out;
    let byte_rows = unsafe {
        GetDIBits(
            dc,
            hbitmap,
            0,
            h as u32,
            pixels.as_mut_ptr() as *mut u8,
            &mut info,
            0,
        )
    };
    unsafe { ReleaseDC(0, dc) };
    if byte_rows == 0 {
        return None;
    }
    // Los bytes de GetDIBits 32bpp son B,G,R,A por píxel.
    for px in pixels.iter_mut() {
        let bgr = *px;
        let b = bgr & 0xFF;
        let g = (bgr >> 8) & 0xFF;
        let r = (bgr >> 16) & 0xFF;
        let a = (bgr >> 24) & 0xFF;
        *px = (a << 24) | (r << 16) | (g << 8) | b;
    }
    Some((w, h))
}

/// HBITMAP (p.ej. el de IShellItemImageFactory.GetImage) a ARGB.
pub fn bitmap_to_argb(hbitmap: isize) -> Option<(i32, i32, Vec<u32>)> {
    let mut v: Vec<u32> = Vec::new();
    bitmap_to_argb_into(hbitmap, &mut v).map(|(w, h)| (w, h, v))
}

fn capture_with_dc<F: FnOnce(isize, isize) -> bool>(
    width: i32,
    height: i32,
    draw: F,
) -> Option<(i32, i32, Vec<u32>)> {
    if width <= 0 || height <= 0 {
        return None;
    }
    unsafe {
        let screen = GetDC(0);
        if screen == 0 {
            return None;
        }
        let mem = CreateCompatibleDC(screen);
        if mem == 0 {
            ReleaseDC(0, screen);
            return None;
        }
        let bitmap = CreateCompatibleBitmap(screen, width, height);
        if bitmap == 0 {
            DeleteDC(mem);
            ReleaseDC(0, screen);
            return None;
        }
        let old = SelectObject(mem, bitmap);
        let drawn = draw(mem, screen);
        let result = if drawn { bitmap_to_argb(bitmap) } else { None };
        if old != 0 && old != -1 {
            SelectObject(mem, old);
        }
        DeleteObject(bitmap);
        DeleteDC(mem);
        ReleaseDC(0, screen);
        result
    }
}

/// Rectángulo de la pantalla (coordenadas virtuales) a ARGB.
pub fn capture_rect(rect: Rect) -> Option<(i32, i32, Vec<u32>)> {
    capture_with_dc(
        rect.right - rect.left,
        rect.bottom - rect.top,
        |mem, screen| unsafe {
            BitBlt(
                mem,
                0,
                0,
                rect.right - rect.left,
                rect.bottom - rect.top,
                screen,
                rect.left,
                rect.top,
                SRCCOPY,
            ) != 0
        },
    )
}

#[cfg(feature = "test-harness")]
pub struct CaptureLabResult {
    pub pixels: Vec<u32>,
    pub ns: [u128; 4],
    pub gdi: [u32; 3],
}

#[cfg(feature = "test-harness")]
pub fn capture_lab_sample(
    fixture: Hwnd,
    rect: Rect,
    size: (i32, i32),
    mode: Option<i32>,
    layered: bool,
    reuse: bool,
    count: usize,
) -> Option<CaptureLabResult> {
    use std::time::Instant;

    struct Target {
        screen: isize,
        dc: isize,
        bitmap: isize,
    }
    impl Drop for Target {
        fn drop(&mut self) {
            unsafe {
                if self.bitmap != 0 {
                    DeleteObject(self.bitmap);
                }
                if self.dc != 0 {
                    DeleteDC(self.dc);
                }
                ReleaseDC(0, self.screen);
            }
        }
    }
    let make_target = || unsafe {
        let screen = GetDC(0);
        if screen == 0 {
            return None;
        }
        let mut target = Target {
            screen,
            dc: 0,
            bitmap: 0,
        };
        target.dc = CreateCompatibleDC(screen);
        target.bitmap = CreateCompatibleBitmap(screen, size.0, size.1);
        (target.dc != 0 && target.bitmap != 0).then_some(target)
    };
    let mut totals = [0; 4];
    let mut target = None;
    let mut pixels = Vec::new();
    let gdi_before = crate::win32::process_gdi_count();
    let mut gdi_peak = gdi_before;
    for _ in 0..count {
        let mut covered = false;
        crate::win32::enum_windows(|hwnd| {
            if !crate::win32::is_window_visible(hwnd) || crate::win32::is_iconic(hwnd) {
                return true;
            }
            if let Some(bounds) = crate::win32::get_window_rect(hwnd) {
                if bounds.left < rect.right
                    && bounds.right > rect.left
                    && bounds.top < rect.bottom
                    && bounds.bottom > rect.top
                {
                    covered = hwnd == fixture
                        && bounds.left <= rect.left
                        && bounds.top <= rect.top
                        && bounds.right >= rect.right
                        && bounds.bottom >= rect.bottom;
                    return false;
                }
            }
            true
        });
        if !covered || crate::win32::session_locked() {
            return None;
        }
        let started = Instant::now();
        if target.is_none() {
            target = Some(make_target()?);
        }
        let output = target.as_ref()?;
        unsafe {
            let old = SelectObject(output.dc, output.bitmap);
            if old == 0 || old == -1 {
                return None;
            }
            if let Some(mode) = mode {
                SetStretchBltMode(output.dc, mode);
            }
            let rop = SRCCOPY | if layered { 0x4000_0000 } else { 0 };
            let transfer = Instant::now();
            let ok = if mode.is_some() {
                StretchBlt(
                    output.dc,
                    0,
                    0,
                    size.0,
                    size.1,
                    output.screen,
                    rect.left,
                    rect.top,
                    rect.right - rect.left,
                    rect.bottom - rect.top,
                    rop,
                )
            } else {
                BitBlt(
                    output.dc,
                    0,
                    0,
                    size.0,
                    size.1,
                    output.screen,
                    rect.left,
                    rect.top,
                    rop,
                )
            };
            totals[0] += transfer.elapsed().as_nanos();
            let flush = Instant::now();
            let flushed = GdiFlush() != 0;
            totals[1] += flush.elapsed().as_nanos();
            SelectObject(output.dc, old);
            if ok == 0 || !flushed {
                return None;
            }
        }
        let read = Instant::now();
        pixels = bitmap_to_argb(output.bitmap)?.2;
        totals[2] += read.elapsed().as_nanos();
        if !reuse {
            target = None;
        }
        totals[3] += started.elapsed().as_nanos();
        gdi_peak = gdi_peak.max(crate::win32::process_gdi_count());
    }
    drop(target);
    Some(CaptureLabResult {
        pixels,
        ns: totals,
        gdi: [gdi_before, gdi_peak, crate::win32::process_gdi_count()],
    })
}

/// Ventana con PrintWindow (PW_RENDERFULLCONTENT, como el banco visual).
pub fn capture_window(hwnd: Hwnd) -> Option<(i32, i32, Vec<u32>)> {
    let rect = crate::win32::get_window_rect(hwnd)?;
    let w = rect.right - rect.left;
    let h = rect.bottom - rect.top;
    capture_with_dc(w, h, |mem, _screen| unsafe {
        PrintWindow(hwnd, mem, PW_RENDERFULLCONTENT) != 0
    })
}

/// Contenido del DC de la ventana; sirve cuando WDA la excluye de captura.
#[cfg(feature = "test-harness")]
pub fn capture_window_dc(hwnd: Hwnd) -> Option<(i32, i32, Vec<u32>)> {
    let rect = crate::win32::get_window_rect(hwnd)?;
    let w = rect.right - rect.left;
    let h = rect.bottom - rect.top;
    capture_with_dc(w, h, |mem, _screen| unsafe {
        let dc = GetDC(hwnd);
        if dc == 0 {
            return false;
        }
        let ok = BitBlt(mem, 0, 0, w, h, dc, 0, 0, SRCCOPY) != 0;
        ReleaseDC(hwnd, dc);
        ok
    })
}

/// `CaptureScreen` del original: BitBlt 1:1 o StretchBlt HALFTONE si se escala.
pub fn capture_rect_scaled(rect: Rect, width: i32, height: i32) -> Option<(i32, i32, Vec<u32>)> {
    let src_w = rect.right - rect.left;
    let src_h = rect.bottom - rect.top;
    capture_with_dc(width, height, |mem, screen| unsafe {
        if width == src_w && height == src_h {
            BitBlt(
                mem, 0, 0, width, height, screen, rect.left, rect.top, SRCCOPY,
            ) != 0
                && GdiFlush() != 0
        } else {
            SetStretchBltMode(mem, 4); // HALFTONE
            StretchBlt(
                mem, 0, 0, width, height, screen, rect.left, rect.top, src_w, src_h, SRCCOPY,
            ) != 0
                && GdiFlush() != 0
        }
    })
}

/// Muestras dispersas en una sola lectura GDI. COLORONCOLOR descarta
/// píxeles en vez de filtrarlos.
pub fn capture_probes(rects: &[Rect]) -> Vec<Option<Vec<u32>>> {
    const W: i32 = 32;
    const H: i32 = 24;
    if rects.is_empty() || rects.len() > 16 {
        return vec![None; rects.len()];
    }
    let mut valid = vec![false; rects.len()];
    let pixels = capture_with_dc(W, H * rects.len() as i32, |mem, screen| unsafe {
        SetStretchBltMode(mem, 3);
        for (i, rect) in rects.iter().enumerate() {
            valid[i] = StretchBlt(
                mem,
                0,
                i as i32 * H,
                W,
                H,
                screen,
                rect.left,
                rect.top,
                rect.right - rect.left,
                rect.bottom - rect.top,
                SRCCOPY,
            ) != 0;
        }
        valid.iter().any(|ok| *ok) && GdiFlush() != 0
    });
    let Some((_, _, pixels)) = pixels else {
        return vec![None; rects.len()];
    };
    valid
        .into_iter()
        .zip(pixels.as_chunks::<{ (W * H) as usize }>().0)
        .map(|(ok, pixels)| ok.then(|| pixels.iter().map(|pixel| pixel & 0x00ff_ffff).collect()))
        .collect()
}

/// Copia un fotograma completo sin escalado; respeta el recorte del DC destino.
pub fn blit(dst: isize, src: isize, width: i32, height: i32) -> bool {
    unsafe { BitBlt(dst, 0, 0, width, height, src, 0, 0, SRCCOPY) != 0 }
}

/// StretchBlt HALFTONE entre DCs (segmentos Genie del motor de animación).
pub fn stretch_blt(
    dst_dc: isize,
    dst: (i32, i32, i32, i32),
    src_dc: isize,
    src: (i32, i32, i32, i32),
) -> bool {
    if dst.2 <= 0 || dst.3 <= 0 || src.2 <= 0 || src.3 <= 0 {
        return false;
    }
    unsafe {
        SetStretchBltMode(dst_dc, 4); // HALFTONE
        StretchBlt(
            dst_dc, dst.0, dst.1, dst.2, dst.3, src_dc, src.0, src.1, src.2, src.3, SRCCOPY,
        ) != 0
            && GdiFlush() != 0
    }
}

/// Superficie DIB con píxeles ya copiados (fuente para StretchBlt);
/// el hwnd nulo hace que la presentación falle sin efecto: solo importan los bits.
pub fn surface_from_argb(
    width: i32,
    height: i32,
    pixels_argb: &[u32],
) -> Option<crate::LayeredSurface> {
    let surface = crate::LayeredSurface::create(0, width, height)?;
    let _ = surface.present_argb(pixels_argb, 0, 0, 255);
    Some(surface)
}

/// Codifica ARGB (alfa directo) como BMP 32bpp top-down (para volcados).
pub fn encode_bmp_argb(width: i32, height: i32, pixels: &[u32]) -> Vec<u8> {
    let row_bytes = (width.max(0) as usize) * 4;
    let img_size = row_bytes * (height.max(0) as usize);
    let mut out = Vec::with_capacity(54 + img_size);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&((54 + img_size) as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&(-height).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(img_size as u32).to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    for &px in pixels {
        // ARGB -> B,G,R,A
        out.push((px & 0xFF) as u8);
        out.push(((px >> 8) & 0xFF) as u8);
        out.push(((px >> 16) & 0xFF) as u8);
        out.push((px >> 24) as u8);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bmp_header_and_bytes() {
        let bmp = encode_bmp_argb(2, 1, &[0xFF112233, 0x80445566]);
        assert_eq!(&bmp[..2], b"BM");
        assert_eq!(
            u32::from_le_bytes(bmp[2..6].try_into().unwrap()),
            bmp.len() as u32
        );
        assert_eq!(&bmp[54..58], &[0x33, 0x22, 0x11, 0xFF]);
        assert_eq!(&bmp[58..62], &[0x66, 0x55, 0x44, 0x80]);
    }
}
