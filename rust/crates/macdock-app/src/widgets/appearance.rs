use crate::glass_engine::{CaptureStream, GlassFrame, GlassMode, GlassProfile, PendingCapture};
use macdock_core::widgets::WidgetOptions;
use macdock_native::gdiplus::{BitmapImage, RectF};
use macdock_native::{win32, Hwnd, Rect};
use macdock_render::canvas::Canvas;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

struct Pending {
    rx: PendingCapture,
    started: Instant,
}

#[derive(Default)]
pub(super) struct Glass {
    pending: Option<Pending>,
    frame: Option<BitmapImage>,
    pixels: Vec<u32>,
    stream: CaptureStream,
    raw: Option<Arc<GlassFrame>>,
    attempted: bool,
}

impl Glass {
    #[cfg(all(test, feature = "cpu-diagnostics"))]
    pub(super) fn test_background(rgb: u32) -> Self {
        Self {
            frame: BitmapImage::from_argb_pixels(8, 8, &[rgb; 64]),
            ..Self::default()
        }
    }

    pub(super) fn update(
        &mut self,
        hwnd: Hwnd,
        rect: Rect,
        options: WidgetOptions,
        light: bool,
    ) -> (bool, Option<u32>) {
        let mode = options.glass;
        if mode == GlassMode::Static {
            return (false, None);
        }
        if let Some(pending) = &self.pending {
            let result = pending.rx.try_recv();
            let delay = pending.rx.interval().as_millis() as u32;
            if matches!(result, Err(mpsc::TryRecvError::Empty))
                && pending.started.elapsed() < Duration::from_secs(3)
            {
                return (false, Some(50));
            }
            self.pending = None;
            if let Ok(Some(frame)) = result {
                if self
                    .raw
                    .as_ref()
                    .is_some_and(|old| Arc::ptr_eq(old, &frame))
                {
                    return (false, (mode == GlassMode::Live).then_some(delay));
                }
                let mut pixels = frame.px.clone();
                tint(&mut pixels, light, options.opacity);
                if self.pixels == pixels {
                    self.raw = Some(frame);
                    return (false, (mode == GlassMode::Live).then_some(delay));
                }
                if let Some(image) = BitmapImage::from_argb_pixels(frame.w, frame.h, &pixels) {
                    self.frame = Some(image);
                    self.pixels = pixels;
                    self.raw = Some(frame);
                    return (true, (mode == GlassMode::Live).then_some(delay));
                }
            }
            return (false, (mode == GlassMode::Live).then_some(5000));
        }
        if mode == GlassMode::Frosted && self.attempted {
            return (false, None);
        }
        self.attempted = true;
        let affinity_set = {
            #[cfg(feature = "cpu-diagnostics")]
            let _cpu = macdock_native::cpu_diagnostics::Span::enter(
                macdock_native::cpu_diagnostics::Zone::WidgetAffinity,
            );
            win32::set_window_display_affinity(hwnd, 0x11)
        };
        if !affinity_set {
            return (false, None);
        }
        let rx = self.stream.request(
            hwnd,
            rect,
            GlassProfile {
                mode,
                divisor: 6.0,
                blur_radius: 3,
                blur_passes: 2,
                upscale: false,
                saturation: 1.0,
                optics: Default::default(),
            },
        );
        self.pending = Some(Pending {
            rx,
            started: Instant::now(),
        });
        (false, Some(50))
    }

    pub(super) fn background(
        &self,
        canvas: &Canvas,
        width: i32,
        height: i32,
        zoom: f32,
        options: WidgetOptions,
        light: bool,
    ) {
        let card = RectF {
            x: 3.0 * zoom,
            y: 3.0 * zoom,
            width: width as f32 - 6.0 * zoom,
            height: height as f32 - 8.0 * zoom,
        };
        let radius = if options.corners { 18.0 * zoom } else { 0.0 };
        if options.shadow {
            for (offset, alpha) in [(0.0, 0x16), (1.0, 0x15), (2.0, 0x14)] {
                canvas.fill_rounded_rect(
                    alpha << 24,
                    RectF {
                        x: offset * zoom,
                        y: (4.0 + offset) * zoom,
                        width: width as f32 - 2.0 * offset * zoom,
                        height: height as f32 - (4.0 + offset * 2.0) * zoom,
                    },
                    radius + 2.0 * zoom,
                );
            }
        }
        if let Some(image) = &self.frame {
            let state = canvas.save();
            if radius > 0.0 {
                if let Some(path) = canvas.rounded_rect_path(card, radius) {
                    canvas.clip_path_intersect(&path);
                }
            }
            canvas.set_interpolation_bilinear();
            canvas.draw_image_rect_f(image, card);
            canvas.restore(state);
        } else {
            let gray = if light { 250 } else { 22 };
            canvas.fill_rounded_rect(
                (gray * 0x010101) | (alpha(options.opacity) << 24),
                card,
                radius,
            );
        }
    }
}

fn alpha(opacity: u8) -> u32 {
    u32::from(opacity) * 255 / 100
}

fn tint(pixels: &mut [u32], light: bool, opacity: u8) {
    let gray = if light { 250 } else { 22 };
    for pixel in pixels {
        let mix = |shift: u32| {
            let channel = (*pixel >> shift) & 255;
            (87 * gray + 13 * channel) / 100
        };
        *pixel = alpha(opacity) << 24 | mix(16) << 16 | mix(8) << 8 | mix(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tint_preserves_wallpaper_detail_and_text_contrast_at_minimum_opacity() {
        for (light, ink) in [(true, [16, 55, 116]), (false, [198, 222, 255])] {
            let mut px = [0xFF000000, 0xFFFFFFFF];
            tint(&mut px, light, 80);
            assert!(px[0] < px[1]);
            assert_eq!(px[0] >> 24, 204);
            let worst_bg = if light {
                (px[0] & 255) * 4 / 5
            } else {
                (px[1] & 255) * 4 / 5 + 51
            };
            let linear = |ch: u32| ((f64::from(ch) / 255.0 + 0.055) / 1.055).powf(2.4);
            let ink = 0.2126 * linear(ink[0]) + 0.7152 * linear(ink[1]) + 0.0722 * linear(ink[2]);
            let bg = linear(worst_bg);
            assert!((ink.max(bg) + 0.05) / (ink.min(bg) + 0.05) >= 4.5);
        }
    }
}
