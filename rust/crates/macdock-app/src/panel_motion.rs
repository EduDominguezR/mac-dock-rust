use macdock_dock::animations::{AlphaMotion, CLOSE_DURATION_MS, OPEN_DURATION_MS};
use std::time::Instant;

pub(crate) struct PanelMotion {
    alpha: AlphaMotion,
    clock: Instant,
    shift: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Frame {
    pub alpha: u8,
    pub dy: i32,
}

pub(crate) fn allowed(cfg: &macdock_core::Config) -> bool {
    #[cfg(feature = "test-harness")]
    if std::env::var_os("MACDOCK_TEST_PANEL_REVERSALS").is_some() {
        return !crate::game_mode::effects().active;
    }
    !crate::game_mode::effects().active && crate::anim_engine::motion_allowed(cfg)
}

impl PanelMotion {
    pub fn opening(enabled: bool, shift: f32) -> Self {
        Self {
            alpha: AlphaMotion::new(
                if enabled { 0 } else { 255 },
                255,
                0,
                OPEN_DURATION_MS as u128,
            ),
            clock: Instant::now(),
            shift,
        }
    }

    pub fn target(&mut self, visible: bool) {
        let (target, duration) = if visible {
            (255, OPEN_DURATION_MS)
        } else {
            (0, CLOSE_DURATION_MS)
        };
        self.alpha = self
            .alpha
            .retarget(target, self.elapsed(), duration as u128);
    }

    pub fn frame(&self) -> Frame {
        self.frame_at(self.elapsed())
    }

    fn frame_at(&self, elapsed: u128) -> Frame {
        let alpha = self.alpha.value(elapsed);
        Frame {
            alpha,
            dy: (self.shift * (1.0 - f32::from(alpha) / 255.0)).round() as i32,
        }
    }

    pub fn wake(&self) -> Option<u32> {
        self.alpha.wake_ms(self.elapsed())
    }

    fn elapsed(&self) -> u128 {
        self.clock.elapsed().as_millis()
    }

    pub fn finish_open(&mut self) {
        self.snap(true);
    }

    pub fn snap(&mut self, visible: bool) {
        let alpha = if visible { 255 } else { 0 };
        self.alpha = AlphaMotion::new(alpha, alpha, self.elapsed(), 0);
    }

    pub fn advance(
        &mut self,
        cfg: &macdock_core::Config,
        shown: &mut Frame,
        mut present: impl FnMut(Frame),
    ) {
        if shown.alpha != 255 && !allowed(cfg) {
            self.finish_open();
        }
        let next = self.frame();
        if next != *shown {
            *shown = next;
            present(next);
        }
    }

    pub fn close(&mut self, mut allowed: impl FnMut() -> bool, mut present: impl FnMut(Frame)) {
        self.close_or_reopen(&mut allowed, || false, &mut present);
    }

    pub fn close_or_reopen(
        &mut self,
        mut allowed: impl FnMut() -> bool,
        mut take_reopen: impl FnMut() -> bool,
        mut present: impl FnMut(Frame),
    ) -> bool {
        self.target(false);
        while allowed() {
            if take_reopen() {
                self.target(true);
                return true;
            }
            present(self.frame());
            let Some(wake) = self.wake() else {
                break;
            };
            if !crate::modal_loop::pump(wake) {
                if allowed() && take_reopen() {
                    self.target(true);
                    return true;
                }
                break;
            }
        }
        false
    }
}

#[cfg(feature = "test-harness")]
pub(crate) fn measure_presentation(report: &mut String) -> Option<()> {
    use macdock_native::window::LayeredWindow;
    use macdock_render::canvas::Canvas;
    use std::fmt::Write;

    for (dpi, scale) in [(100, 1.0), (125, 1.25), (150, 1.5), (200, 2.0)] {
        let width = (388.0 * scale) as i32;
        let height = (480.0 * scale) as i32;
        let window = LayeredWindow::create(
            "MacDockPanelMotionProbe",
            "",
            -30_000,
            -30_000,
            width,
            height,
            Box::new(|_, _, _, _| None),
        )?;
        {
            let canvas = Canvas::from_hdc(window.dc()?)?;
            canvas.clear(0xff303030, width, height);
        }
        let mut samples = Vec::new();
        for _ in 0..60 {
            let mut motion = PanelMotion::opening(true, 8.0 * scale);
            for (start, duration, target) in
                [(0, OPEN_DURATION_MS, 255), (200, CLOSE_DURATION_MS, 0)]
            {
                motion.alpha = motion.alpha.retarget(target, start, duration as u128);
                for elapsed in (0..=duration as u128).step_by(16) {
                    let at = Instant::now();
                    let frame = motion.frame_at(start + elapsed);
                    if !window.present(-30_000, -30_000 + frame.dy, frame.alpha) {
                        return None;
                    }
                    samples.push(at.elapsed().as_secs_f64() * 1000.0);
                }
            }
        }
        samples.sort_unstable_by(f64::total_cmp);
        let n = samples.len();
        writeln!(
            report,
            "Panel compartido, capa fuera de pantalla: escala={dpi}% n={n} p95={:.3} ms",
            samples[(n * 95).div_ceil(100) - 1]
        )
        .ok()?;
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_open_reverses_without_jumping_and_stops() {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let mut motion = PanelMotion::opening(true, -8.0 * scale);
            assert_eq!(
                motion.frame_at(0),
                Frame {
                    alpha: 0,
                    dy: (-8.0 * scale).round() as i32
                }
            );
            for elapsed in [25, 80, 150] {
                motion.alpha = AlphaMotion::new(0, 255, 0, OPEN_DURATION_MS as u128);
                let partial = motion.frame_at(120);
                motion.alpha = motion.alpha.retarget(0, 120, CLOSE_DURATION_MS as u128);
                assert_eq!(motion.frame_at(120), partial);
                let reopen = 120 + elapsed;
                let closing = motion.frame_at(reopen);
                motion.alpha = motion.alpha.retarget(255, reopen, OPEN_DURATION_MS as u128);
                assert_eq!(motion.frame_at(reopen), closing);
                assert_eq!(motion.frame_at(reopen + 200), Frame { alpha: 255, dy: 0 });
                assert_eq!(motion.alpha.wake_ms(reopen + 200), None);
            }
            assert_eq!(PanelMotion::opening(false, 8.0 * scale).wake(), None);
        }
    }
}
