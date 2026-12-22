//! `WindowAnimationConfig` y `AnimationShape` (`WindowAnimations.cs`):
//! la matemática pura de los tres efectos (Scale/Genie/Scale+Fade).
//! El motor (capturas, overlays y timers) queda pendiente.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowAnimationConfig {
    pub anim_ventanas: bool,
    pub anim_abrir_scale: bool,
    pub anim_min_genie: bool,
    pub anim_genie_vel: i32,
    pub anim_cerrar_scale: bool,
    pub diagnostico: bool,
    pub client_area_animation: bool,
}

impl Default for WindowAnimationConfig {
    fn default() -> Self {
        WindowAnimationConfig {
            anim_ventanas: false,
            anim_abrir_scale: true,
            anim_min_genie: true,
            anim_genie_vel: -1,
            anim_cerrar_scale: true,
            diagnostico: false,
            client_area_animation: true,
        }
    }
}

impl WindowAnimationConfig {
    pub fn duration_for_genie(speed: i32) -> i32 {
        match speed {
            0 => 500,
            1 => 350,
            2 => 250,
            _ => 290,
        }
    }
    pub fn genie_duration_ms(&self) -> i32 {
        Self::duration_for_genie(self.anim_genie_vel)
    }
    pub fn abrir_enabled(&self) -> bool {
        self.anim_ventanas && self.anim_abrir_scale
    }
    pub fn genie_enabled(&self) -> bool {
        self.anim_ventanas && self.anim_min_genie
    }
    pub fn cerrar_enabled(&self) -> bool {
        self.anim_ventanas && self.anim_cerrar_scale
    }
    /// Desde la config de disco (`Config` de Dock.cs).
    pub fn from_config(cfg: &macdock_core::Config) -> Self {
        WindowAnimationConfig {
            anim_ventanas: cfg.anim_ventanas,
            anim_abrir_scale: cfg.anim_abrir_scale,
            anim_min_genie: cfg.anim_min_genie,
            anim_genie_vel: cfg.anim_genie_vel,
            anim_cerrar_scale: cfg.anim_cerrar_scale,
            diagnostico: cfg.diagnostico,
            client_area_animation: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimKind {
    Open,
    Genie,
    Close,
}

pub const OPEN_DURATION_MS: i32 = 200;
pub const CLOSE_DURATION_MS: i32 = 160;
pub const LAUNCHER_FADE_MS: u128 = 112;
pub const LAUNCHER_SETTLE_MS: u128 = 250;
pub const CAPSULE_FADE_MS: u128 = 160;
pub const ISLAND_PANEL_FADE_MS: u128 = 240;
const OPEN_START: f32 = 0.88;
const CLOSE_END: f32 = 0.92;
const OPEN_ALPHA_START: f32 = 210.0;

pub fn ease_out(t: f32) -> f32 {
    let u = 1.0 - t;
    1.0 - u * u
}

pub fn ease_in_out(t: f32) -> f32 {
    0.5 - 0.5 * (std::f32::consts::PI * t).cos()
}

pub fn fade_alpha(from: u8, to: u8, elapsed_ms: u128, duration_ms: u128) -> u8 {
    let progress = timed_progress(elapsed_ms, duration_ms);
    (f32::from(from) + (f32::from(to) - f32::from(from)) * ease_out(progress)).round_ties_even()
        as u8
}

pub fn timed_progress(elapsed_ms: u128, duration_ms: u128) -> f32 {
    if elapsed_ms >= duration_ms {
        1.0
    } else {
        elapsed_ms as f32 / duration_ms as f32
    }
}

pub fn launcher_offset(elapsed_ms: u128) -> f32 {
    let progress = timed_progress(elapsed_ms, LAUNCHER_SETTLE_MS);
    (1.0 - progress).powi(3) * (progress * std::f32::consts::TAU).cos()
}

#[derive(Clone, Copy, Debug)]
pub struct AlphaMotion {
    from: u8,
    target: u8,
    started_ms: u128,
    duration_ms: u128,
}

impl AlphaMotion {
    pub fn new(from: u8, target: u8, now_ms: u128, duration_ms: u128) -> Self {
        Self {
            from,
            target,
            started_ms: now_ms,
            duration_ms,
        }
    }

    pub fn value(self, now_ms: u128) -> u8 {
        fade_alpha(
            self.from,
            self.target,
            now_ms.saturating_sub(self.started_ms),
            self.duration_ms,
        )
    }

    pub fn retarget(self, target: u8, now_ms: u128, duration_ms: u128) -> Self {
        Self::new(self.value(now_ms), target, now_ms, duration_ms)
    }

    pub fn wake_ms(self, now_ms: u128) -> Option<u32> {
        (self.from != self.target && now_ms.saturating_sub(self.started_ms) < self.duration_ms)
            .then_some(16)
    }
}

pub fn approach(
    value: f32,
    target: f32,
    dt: f32,
    time_constant: f32,
    snap: f32,
    enabled: bool,
) -> f32 {
    if !enabled {
        return target;
    }
    let next = value + (target - value) * (1.0 - (-dt / time_constant).exp());
    if (next - target).abs() < snap {
        target
    } else {
        next
    }
}

pub fn scale_at(opening: bool, t: f32) -> f32 {
    let ease = ease_out(t);
    if opening {
        OPEN_START + (1.0 - OPEN_START) * ease
    } else {
        1.0 - (1.0 - CLOSE_END) * ease
    }
}

/// `(byte)` en C#: truncamiento, como `as u8` con saturación moderna.
pub fn alpha_at(opening: bool, t: f32) -> u8 {
    let ease = ease_out(t);
    if opening {
        (OPEN_ALPHA_START + (255.0 - OPEN_ALPHA_START) * ease) as i32 as u8
    } else {
        (255.0 * (1.0 - ease)) as i32 as u8
    }
}

pub fn scale_rect(width: i32, height: i32, scale: f32) -> (i32, i32, i32, i32) {
    let w = ((width as f32 * scale) as i32).max(1);
    let h = ((height as f32 * scale) as i32).max(1);
    ((width - w) / 2, (height - h) / 2, w, h)
}

/// Segmento Genie (RectangleF: x, y, ancho, alto).
pub fn genie_segment(
    width: i32,
    height: i32,
    target_x: i32,
    target_y: i32,
    index: i32,
    count: i32,
    progress: f32,
) -> (f32, f32, f32, f32) {
    const ICON_WIDTH: f32 = 60.0;
    let height_per_strip = height as f32 / count as f32;
    let strip_progress = (progress + (1.0 - progress) * (index as f32 / count as f32)).min(1.0);
    let remaining = 1.0 - strip_progress;
    let w = (width as f32 * remaining + ICON_WIDTH * strip_progress).max(1.0);
    let y = index as f32 * height_per_strip;
    let top = y * remaining + target_y as f32 * strip_progress;
    let bottom = (y + height_per_strip) * remaining + target_y as f32 * strip_progress;
    (
        target_x as f32 - w / 2.0,
        top,
        w,
        if bottom <= top { 1.0 } else { bottom - top },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_and_durations() {
        let cfg = WindowAnimationConfig::default();
        assert!(!cfg.abrir_enabled() && !cfg.genie_enabled() && !cfg.cerrar_enabled());
        assert_eq!(cfg.genie_duration_ms(), 290);
        assert_eq!(WindowAnimationConfig::duration_for_genie(0), 500);
        assert_eq!(WindowAnimationConfig::duration_for_genie(1), 350);
        assert_eq!(WindowAnimationConfig::duration_for_genie(2), 250);
        assert_eq!(WindowAnimationConfig::duration_for_genie(99), 290);
        let on = WindowAnimationConfig {
            anim_ventanas: true,
            ..WindowAnimationConfig::default()
        };
        assert!(on.abrir_enabled() && on.genie_enabled() && on.cerrar_enabled());
    }

    #[test]
    fn shape_math() {
        assert_eq!(ease_out(0.0), 0.0);
        assert_eq!(ease_out(1.0), 1.0);
        assert!((ease_in_out(0.5) - 0.5).abs() < 1e-6);
        assert_eq!(scale_at(true, 0.0), 0.88);
        assert_eq!(scale_at(true, 1.0), 1.0);
        assert_eq!(scale_at(false, 0.0), 1.0);
        assert!((scale_at(false, 1.0) - 0.92).abs() < 1e-6);
        assert_eq!(alpha_at(true, 0.0), 210);
        assert_eq!(alpha_at(true, 1.0), 255);
        assert_eq!(alpha_at(false, 0.0), 255);
        assert_eq!(alpha_at(false, 1.0), 0);
        assert_eq!(scale_rect(200, 100, 0.5), (50, 25, 100, 50));
        assert_eq!(scale_rect(101, 99, 1.0), (0, 0, 101, 99));
    }

    #[test]
    fn approach_reverses_from_current_position_and_settles() {
        let first = approach(0.0, 1.0, 0.016, 0.05, 0.015, true);
        assert!(first > 0.0 && first < 1.0);
        assert_eq!(approach(first, 0.0, 0.0, 0.05, 0.015, true), first);
        let mut value = first;
        for _ in 0..30 {
            value = approach(value, 0.0, 0.016, 0.05, 0.015, true);
        }
        assert_eq!(value, 0.0);
        assert_eq!(approach(first, 1.0, 0.016, 0.05, 0.015, false), 1.0);
        let opening = fade_alpha(190, 255, 40, LAUNCHER_FADE_MS);
        assert!(opening > 190 && opening < 255);
        assert_eq!(fade_alpha(opening, 180, 0, LAUNCHER_FADE_MS), opening);
        assert_eq!(fade_alpha(opening, 180, 200, LAUNCHER_FADE_MS), 180);
    }

    #[test]
    fn timed_progress_reaches_the_end_and_snaps_for_zero_duration() {
        assert_eq!(timed_progress(0, ISLAND_PANEL_FADE_MS), 0.0);
        assert_eq!(timed_progress(120, ISLAND_PANEL_FADE_MS), 0.5);
        assert_eq!(timed_progress(241, ISLAND_PANEL_FADE_MS), 1.0);
        assert_eq!(timed_progress(0, 0), 1.0);
        assert_eq!(fade_alpha(30, 255, 0, 0), 255);
    }

    #[test]
    fn alpha_can_reverse_without_jumping_and_releases_its_wake_for_sixty_cycles() {
        for duration in [LAUNCHER_FADE_MS, CAPSULE_FADE_MS] {
            for cycle in 0..60 {
                let start = cycle * 1000;
                let opening = AlphaMotion::new(97, 255, start, duration);
                let interrupted = start + duration / 2;
                let closing = opening.retarget(0, interrupted, duration);
                assert_eq!(closing.value(interrupted), opening.value(interrupted));
                assert_eq!(closing.wake_ms(interrupted), Some(16));
                let finished = interrupted + duration;
                assert_eq!(closing.value(finished), 0);
                assert_eq!(closing.wake_ms(finished), None);
                let reduced = opening.retarget(255, interrupted, 0);
                assert_eq!(reduced.value(interrupted), 255);
                assert_eq!(reduced.wake_ms(interrupted), None);
            }
        }
    }

    #[test]
    fn genie_segments() {
        // progress 0: tiras tal cual, centradas en target.X
        assert_eq!(
            genie_segment(1000, 100, 200, 300, 0, 2, 0.0),
            (-300.0, 0.0, 1000.0, 50.0)
        );
        // progress 1: todo colapsa al destino con ancho de icono
        assert_eq!(
            genie_segment(1000, 100, 200, 300, 1, 2, 1.0),
            (170.0, 300.0, 60.0, 1.0)
        );
    }
}
