//! Ola K2: motor compartido de cristal líquido ligero (ruta K0).
//! Una sola vía de captura+desenfoque para todas las superficies con
//! vidrio: captura BitBlt de la región trasera (1:1), bajada bicúbica
//! GDI+, desenfoque CPU opcional, subida bicúbica y matriz de
//! vibración/saturación. Se ejecuta en el trabajador de la Ola S;
//! los fotogramas viven solo en memoria, nunca en disco ni red.
//! Perfiles: Live (recaptura periódica con cambio), Frosted
//! (captura única al abrir) y Static (sin captura; tinte plano).
//! DXGI/D3D11 queda fuera: en K0 midió +19,3 MiB frente a
//! +0,3-1,2 MiB de esta vía con fidelidad equivalente para paneles.

/// Perfil de cristal de una superficie.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GlassMode {
    Live,
    Frosted,
    Static,
}

/// Parámetros de captura de una superficie con vidrio.
#[derive(Clone, Copy, Debug)]
pub struct GlassProfile {
    pub mode: GlassMode,
    /// Divisor de la bajada bicúbica (1.0 = sin bajada).
    pub divisor: f64,
    /// Radio del desenfoque CPU sobre la imagen bajada (0 = no aplica).
    pub blur_radius: i32,
    pub blur_passes: u8,
    /// Subir la imagen procesada al tamaño destino (centro); si no,
    /// se devuelve la imagen bajada (lanzador, que la estira al pintar).
    pub upscale: bool,
    /// Saturación posterior a la vibración (1.0 = neutra).
    pub saturation: f32,
}

/// Fotograma capturado (píxeles ARGB, tamaño destino o bajado).
pub struct GlassFrame {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

/// Ajuste de saturación por mezcla con la luminancia (1.0 = neutro).
pub fn adjust_saturation(px: &mut [u32], factor: f32) {
    if (factor - 1.0).abs() < f32::EPSILON {
        return;
    }
    let chan = |v: f32| v.round().clamp(0.0, 255.0) as u32;
    for p in px.iter_mut() {
        let a = (*p >> 24) & 0xFF;
        let r = ((*p >> 16) & 0xFF) as f32;
        let g = ((*p >> 8) & 0xFF) as f32;
        let b = (*p & 0xFF) as f32;
        let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let nr = chan(luma + (r - luma) * factor);
        let ng = chan(luma + (g - luma) * factor);
        let nb = chan(luma + (b - luma) * factor);
        *p = (a << 24) | (nr << 16) | (ng << 8) | nb;
    }
}

/// Captura y procesa la región `rect` según el perfil (K2). Pensado
/// para correr en el trabajador; `None` = sin captura (fallback a
/// tinte plano del llamante). En `Static` devuelve None sin capturar.
pub fn capture_glass(rect: macdock_native::Rect, profile: &GlassProfile) -> Option<GlassFrame> {
    if profile.mode == GlassMode::Static {
        return None;
    }
    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;
    if width <= 0 || height <= 0 {
        return None;
    }
    let (_w, _h, mut px) = macdock_native::capture::capture_rect(rect)?;
    for p in px.iter_mut() {
        *p |= 0xFF00_0000;
    }
    let divisor = profile.divisor.max(1.0);
    let (sw, sh) = (
        ((width as f64 / divisor) as i32).max(1),
        ((height as f64 / divisor) as i32).max(1),
    );
    let sharp = macdock_native::gdiplus::BitmapImage::from_argb_pixels(width, height, &px)?;
    let small = macdock_native::gdiplus::BitmapImage::new_argb_allocated(sw, sh)?;
    let g1 = macdock_native::gdiplus::Graphics::from_image(&small)?;
    g1.set_interpolation_high_quality_bicubic();
    g1.draw_image_full(&sharp, (0, 0, sw, sh));
    drop(g1);
    let mut small_px = small.read_argb_pixels()?;
    if profile.blur_passes > 0 && profile.blur_radius > 0 {
        small_px = crate::glass_blur(
            &small_px,
            sw,
            sh,
            profile.blur_radius,
            profile.blur_passes as usize,
        );
    }
    if !profile.upscale {
        // Lanzador: la imagen bajada con desenfoque CPU es el fondo
        // (sin vibración, como hasta K2).
        adjust_saturation(&mut small_px, profile.saturation);
        return Some(GlassFrame {
            w: sw,
            h: sh,
            px: small_px,
        });
    }
    let small_bmp = macdock_native::gdiplus::BitmapImage::from_argb_pixels(sw, sh, &small_px)?;
    let result = macdock_native::gdiplus::BitmapImage::new_argb_allocated(width, height)?;
    let g2 = macdock_native::gdiplus::Graphics::from_image(&result)?;
    g2.set_interpolation_high_quality_bicubic();
    g2.draw_image_full(&small_bmp, (0, 0, width, height));
    drop(g2);
    let mut rp = result.read_argb_pixels()?;
    // La vibración va también sobre el resultado final (como el
    // juez, que la aplica al bitmap dibujado y a los tonos).
    macdock_control_center::glass_vibrance_argb(&mut rp);
    Some(GlassFrame {
        w: width,
        h: height,
        px: rp,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saturation_identity_and_gray() {
        let mut px = vec![0xFFC83C28u32, 0xFF102030];
        let orig = px.clone();
        adjust_saturation(&mut px, 1.0);
        assert_eq!(px, orig);
        adjust_saturation(&mut px, 0.0);
        for p in &px {
            let (r, g, b) = ((p >> 16) & 0xFF, (p >> 8) & 0xFF, p & 0xFF);
            assert_eq!(r, g);
            assert_eq!(g, b);
        }
    }

    #[test]
    fn static_profile_never_captures() {
        let profile = GlassProfile {
            mode: GlassMode::Static,
            divisor: 4.0,
            blur_radius: 2,
            blur_passes: 2,
            upscale: true,
            saturation: 1.0,
        };
        let rect = macdock_native::Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        assert!(capture_glass(rect, &profile).is_none());
    }
}
