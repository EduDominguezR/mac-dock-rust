//! Modelo puro de la Isla (`Island.cs`): estilo desde `Config`
//! (`IslandStyleNow` en Dock.cs), dimensiones, colocación, resorte de
//! la forma, parpadeo y navegación de paneles con cola.

use macdock_core::Config;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IslandStyle {
    pub size: i32,
    pub eyes: i32,
    pub mode: i32,
    pub width: i32,
    pub notice_seconds: i32,
    pub animations: i32,
    pub position: i32,
    pub separation: i32,
    pub auto_contract_seconds: i32,
    pub hover_ms: i32,
    pub blink: bool,
    pub media: bool,
    pub lyrics: bool,
    pub media_first: bool,
    pub clock: bool,
    pub no_shine: bool,
    pub no_cover_glow: bool,
    pub forget_panel: bool,
    pub light: bool,
    pub auto_contract: bool,
    pub hover_expand: bool,
    pub event_expand: bool,
    pub movable: bool,
    pub today: bool,
    pub system_panel: bool,
    pub glass: bool,
    pub offset: (i32, i32),
    pub dpi_scale: f32,
}

impl IslandStyle {
    /// `IslandStyleNow` (Dock.cs): `light` es el tema claro actual del sistema.
    pub fn from_config(cfg: &Config, light: bool, dpi_scale: f32) -> IslandStyle {
        IslandStyle {
            size: cfg.isla_tamano,
            eyes: cfg.isla_ojos,
            mode: cfg.isla_modo,
            width: cfg.isla_ancho,
            notice_seconds: cfg.isla_aviso_seg,
            animations: cfg.isla_animaciones,
            position: cfg.isla_posicion,
            separation: cfg.isla_separacion,
            auto_contract_seconds: cfg.isla_auto_contraer_seg,
            hover_ms: cfg.isla_expandir_hover_ms,
            blink: cfg.isla_parpadeo,
            media: cfg.isla_media,
            lyrics: cfg.isla_letras,
            media_first: cfg.isla_prioridad == 1,
            clock: cfg.isla_reposo == 1,
            no_shine: !cfg.isla_brillo,
            no_cover_glow: !cfg.isla_brillo_caratula,
            forget_panel: !cfg.isla_recordar_panel,
            light: cfg.isla_tema == 1 || (cfg.isla_tema == 2 && light),
            auto_contract: cfg.isla_auto_contraer,
            hover_expand: cfg.isla_expandir_hover,
            event_expand: cfg.isla_expandir_eventos,
            movable: cfg.isla_movible,
            today: cfg.isla_panel_hoy,
            system_panel: cfg.isla_panel_sistema,
            glass: cfg.isla_vidrio,
            offset: (cfg.isla_dx, cfg.isla_dy),
            dpi_scale,
        }
    }
}

/// `IslandArt.Dimensions`.
pub fn dimensions(style: &IslandStyle, scale: f32) -> (i32, i32) {
    let index = style.size.clamp(0, 2);
    let width = if style.width == 0 {
        124
    } else if style.width == 2 {
        150
    } else {
        136
    };
    (
        ((width as f32 * scale).round_ties_even() as i32).max(1),
        (((28 + 2 * index) as f32 * scale).round_ties_even() as i32).max(1),
    )
}

/// `Island.RestSize` (has_track/battery_front ya resueltos por el llamador).
pub fn rest_size(
    style: &IslandStyle,
    scale: f32,
    minimal_rest: bool,
    battery_front: bool,
    has_track: bool,
) -> (i32, i32) {
    let mut size = dimensions(style, scale);
    if style.mode == 1 && minimal_rest && !battery_front && !has_track {
        size.0 = (size.1 as f32 * 2.0).max((size.1 as f32 * 2.4).round_ties_even()) as i32;
    } else if battery_front {
        return (
            (228.0 * scale).round_ties_even() as i32,
            (40.0 * scale).round_ties_even() as i32,
        );
    }
    if has_track && (style.media || style.lyrics) {
        let w = if style.width == 0 {
            212
        } else if style.width == 2 {
            246
        } else {
            228
        };
        size = (
            (w as f32 * scale).round_ties_even() as i32,
            ((38 + 2 * style.size.clamp(0, 2)) as f32 * scale).round_ties_even() as i32,
        );
    }
    size
}

/// Rect (x,y,w,h) — `Place` sin el desplazamiento movible.
pub type Rect4 = (i32, i32, i32, i32);

pub fn place_bounds(
    style: &IslandStyle,
    scale: f32,
    work: Rect4,
    hidden_bar: bool,
    bar_height_px: i32,
    minimal_rest: bool,
    rest: (i32, i32),
) -> (Rect4, Rect4, Rect4) {
    let top = if style.position == 1 {
        work.1
            + (if hidden_bar { 0 } else { bar_height_px })
            + (style.separation.clamp(4, 16) as f32 * scale).round_ties_even() as i32
    } else {
        work.1
            + ((if style.mode == 1 && minimal_rest {
                1.0
            } else {
                4.0
            }) * scale)
                .round_ties_even() as i32
    };
    let mut compact = (work.0 + (work.2 - rest.0) / 2, top, rest.0, rest.1);
    let width = work.2.min((350.0 * scale).round_ties_even() as i32);
    let etop = compact.1 + (4.0 * scale).round_ties_even() as i32;
    let mut expanded = (
        work.0 + (work.2 - width) / 2,
        etop,
        width,
        (work.1 + work.3 - etop)
            .min((132.0 * scale).round_ties_even() as i32)
            .max(2),
    );
    let ux = compact.0.min(expanded.0);
    let uy = compact.1.min(expanded.1);
    let ur = (compact.0 + compact.2).max(expanded.0 + expanded.2);
    let ub = (compact.1 + compact.3).max(expanded.1 + expanded.3);
    let pad_x = (20.0 * scale).ceil() as i32;
    let pad_y = (12.0 * scale).ceil() as i32;
    let mut motion = (
        ux - pad_x,
        uy - pad_y,
        (ur - ux) + 2 * pad_x,
        (ub - uy) + 2 * pad_y,
    );
    if style.movable {
        let desired = (
            (style.offset.0 as f32 * style.dpi_scale).round_ties_even() as i32,
            (style.offset.1 as f32 * style.dpi_scale).round_ties_even() as i32,
        );
        let (dx, dy) = drag_offset((0, 0), desired, work, compact, expanded);
        for bounds in [&mut compact, &mut expanded, &mut motion] {
            bounds.0 += dx;
            bounds.1 += dy;
        }
    }
    (compact, expanded, motion)
}

pub fn drag_offset(
    applied: (i32, i32),
    desired: (i32, i32),
    work: Rect4,
    compact: Rect4,
    expanded: Rect4,
) -> (i32, i32) {
    (
        clip_axis(
            desired.0,
            applied.0,
            work.0,
            work.0 + work.2,
            compact.0,
            compact.2,
            expanded.0,
            expanded.2,
        ),
        clip_axis(
            desired.1,
            applied.1,
            work.1,
            work.1 + work.3,
            compact.1,
            compact.3,
            expanded.1,
            expanded.3,
        ),
    )
}

pub fn gaze(cursor_x: f32, left: f32, width: f32) -> f32 {
    ((cursor_x - left - width / 2.0) / (width / 2.0).max(1.0)).clamp(-1.0, 1.0)
}

#[cfg(test)]
#[test]
fn island_offsets_are_bounded_and_gaze_does_not_overrun() {
    let work = (-1600, 20, 1600, 900);
    let compact = (-860, 25, 130, 28);
    let expanded = (-975, 29, 350, 132);
    assert_eq!(drag_offset((0, 0), (0, 0), work, compact, expanded), (0, 0));
    let (_, y) = drag_offset((0, 0), (0, -5000), work, compact, expanded);
    assert_eq!(y, -23);
    assert_eq!(gaze(-700.0, -860.0, 130.0), 1.0);
    assert_eq!(gaze(-795.0, -860.0, 130.0), 0.0);
}

/// `Island.ClipAxis`.
#[allow(clippy::too_many_arguments)] // espejo de ClipAxis (8 enteros)
pub fn clip_axis(
    desired: i32,
    applied: i32,
    low: i32,
    high: i32,
    a: i32,
    size_a: i32,
    b: i32,
    size_b: i32,
) -> i32 {
    let min = (low - a - 2 * size_a / 3).max(low - b - 2 * size_b / 3) + applied;
    let max = (high - a - (size_a + 2) / 3).min(high - b - (size_b + 2) / 3) + applied;
    if min > max {
        return min + (max - min) / 2;
    }
    desired.clamp(min, max)
}

/// `Island.Spring`: devuelve true al asentar (valor y velocidad a cero).
pub fn spring(value: &mut f32, velocity: &mut f32, target: f32, dt: f32, damping: f32) -> bool {
    *velocity += ((target - *value) * 520.0 - *velocity * damping) * dt;
    *value += *velocity * dt;
    if (*value - target).abs() > 0.12 || velocity.abs() > 3.0 {
        return false;
    }
    *value = target;
    *velocity = 0.0;
    true
}

/// Subpasos de 8 ms del resorte (máx. 64 ms): (pasos, dt).
pub fn spring_steps(elapsed_s: f32) -> (usize, f32) {
    let elapsed = elapsed_s.min(0.064);
    let steps = ((elapsed / 0.008).ceil() as usize).clamp(1, 8);
    (steps, elapsed / steps as f32)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IslandEyes {
    pub look: f32,
    pub left: f32,
    pub right: f32,
    pub wide: f32,
    pub happy: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    Look,
    Blink,
    DoubleBlink,
    Wink,
    Surprise,
}

impl Gesture {
    fn duration_ms(self) -> i64 {
        match self {
            Self::Look => 300,
            Self::Surprise => 200,
            Self::DoubleBlink => 340,
            Self::Blink | Self::Wink => 150,
        }
    }
}

/// `IslandBlink` puro: el llamador inyecta azar y reloj.
#[derive(Clone, Debug)]
pub struct BlinkMachine {
    pub eyes: IslandEyes,
    gesture: Gesture,
    started_ms: Option<i64>,
    direction: f32,
    armed_at_ms: Option<i64>,
}

impl Default for BlinkMachine {
    fn default() -> Self {
        BlinkMachine {
            eyes: IslandEyes::default(),
            gesture: Gesture::Look,
            started_ms: None,
            direction: 1.0,
            armed_at_ms: None,
        }
    }
}

impl BlinkMachine {
    pub fn active(&self) -> bool {
        self.started_ms.is_some()
    }
    pub fn arm(&mut self, now_ms: i64, delay_ms: i64) {
        self.armed_at_ms = Some(now_ms + delay_ms.max(0));
    }
    pub fn start(&mut self, gesture: Gesture, now_ms: i64, random01: f32) {
        self.gesture = gesture;
        self.direction = if random01 < 0.5 { -1.0 } else { 1.0 };
        self.started_ms = Some(now_ms);
        self.armed_at_ms = None;
    }
    /// Instante (ms) del próximo cambio visible del parpadeo: fin del
    /// gesto en curso o la señal armada; None si no hay nada pendiente.
    pub fn deadline_ms(&self) -> Option<i64> {
        self.started_ms
            .map(|started| started + self.gesture.duration_ms())
            .or(self.armed_at_ms)
    }
    pub fn dispose(&mut self) {
        self.started_ms = None;
        self.armed_at_ms = None;
        self.eyes = IslandEyes::default();
    }

    pub fn update(&mut self, now_ms: i64, visible: bool, idle: bool, random01: f32) -> bool {
        let winking = self.active() && self.gesture == Gesture::Wink;
        if !visible || !(idle || winking) {
            let changed = self.active();
            self.dispose();
            return changed;
        }
        if self.deadline_ms().is_none() {
            self.arm(now_ms, blink_interval(random01));
        }
        self.tick(now_ms, true, true, idle, random01)
    }

    /// Avanza un tick: devuelve true si hubo que redibujar (update()).
    pub fn tick(
        &mut self,
        now_ms: i64,
        client_area_animation: bool,
        allow_blink: bool,
        idle: bool,
        random01: f32,
    ) -> bool {
        if !client_area_animation {
            self.dispose();
            return true;
        }
        if !self.active() {
            match self.armed_at_ms {
                Some(at) if now_ms >= at => {
                    self.start(
                        if allow_blink && random01 < 0.1 {
                            Gesture::DoubleBlink
                        } else if allow_blink && random01 < 0.5 {
                            Gesture::Blink
                        } else {
                            Gesture::Look
                        },
                        now_ms,
                        random01,
                    );
                    return true;
                }
                _ => return false,
            }
        }
        let Some(started) = self.started_ms else {
            return false;
        };
        let elapsed = (now_ms - started).max(0);
        let duration = self.gesture.duration_ms();
        if elapsed >= duration {
            self.started_ms = None;
            self.eyes = IslandEyes::default();
            if idle {
                self.arm(now_ms, blink_interval(random01));
            } else {
                self.dispose();
            }
        } else {
            let t = if self.gesture == Gesture::DoubleBlink {
                // Los dos cierres se separan por 40 ms con los ojos abiertos.
                let phase = if elapsed < 150 {
                    elapsed
                } else {
                    (elapsed - 190).max(0)
                };
                phase as f32 / 150.0
            } else {
                elapsed as f32 / duration as f32
            };
            let bend = (std::f32::consts::PI * t).sin();
            self.eyes = match self.gesture {
                Gesture::Look => IslandEyes {
                    look: self.direction * bend,
                    ..Default::default()
                },
                Gesture::Surprise => IslandEyes {
                    wide: bend,
                    ..Default::default()
                },
                Gesture::Blink | Gesture::DoubleBlink => IslandEyes {
                    left: bend,
                    right: bend,
                    ..Default::default()
                },
                Gesture::Wink => IslandEyes {
                    left: bend,
                    right: 0.0,
                    ..Default::default()
                },
            };
        }
        true
    }
}

fn blink_interval(random01: f32) -> i64 {
    3000 + (random01.clamp(0.0, 1.0) * 5000.0) as i64
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IslandPanel {
    Music = 0,
    Devices = 1,
    Today = 2,
    System = 3,
}

pub const PANEL_TITLES: [&str; 4] = ["Música", "Dispositivos", "Hoy", "Sistema"];

impl IslandPanel {
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn from_index(i: usize) -> IslandPanel {
        match i % 4 {
            0 => IslandPanel::Music,
            1 => IslandPanel::Devices,
            2 => IslandPanel::Today,
            _ => IslandPanel::System,
        }
    }
}

/// Navegación de paneles con cola (`SwitchPanel`/`AdvancePanelFade`).
#[derive(Clone, Copy, Debug)]
pub struct PanelNav {
    pub current: IslandPanel,
    pub fading: bool,
    queued: i32,
}

impl Default for PanelNav {
    fn default() -> Self {
        PanelNav {
            current: IslandPanel::Music,
            fading: false,
            queued: 0,
        }
    }
}

impl PanelNav {
    pub fn available(
        &self,
        panel: IslandPanel,
        has_music: bool,
        has_devices: bool,
        style: &IslandStyle,
    ) -> bool {
        match panel {
            IslandPanel::Music => has_music,
            IslandPanel::Devices => has_devices,
            IslandPanel::Today => style.today,
            IslandPanel::System => style.system_panel,
        }
    }
    pub fn current_available(
        &self,
        has_music: bool,
        has_devices: bool,
        style: &IslandStyle,
    ) -> IslandPanel {
        if self.available(self.current, has_music, has_devices, style) {
            return self.current;
        }
        for i in 0..4 {
            let p = IslandPanel::from_index(i);
            if self.available(p, has_music, has_devices, style) {
                return p;
            }
        }
        IslandPanel::Music
    }
    pub fn count(&self, has_music: bool, has_devices: bool, style: &IslandStyle) -> i32 {
        (0..4)
            .filter(|&i| self.available(IslandPanel::from_index(i), has_music, has_devices, style))
            .count() as i32
    }
    /// Devuelve el panel destino si arranca un fundido ya; si hay uno en
    /// curso, encola la dirección (como `queuedPanel`).
    pub fn switch(
        &mut self,
        direction: i32,
        has_music: bool,
        has_devices: bool,
        style: &IslandStyle,
    ) -> Option<(IslandPanel, IslandPanel)> {
        if self.count(has_music, has_devices, style) < 2 {
            return None;
        }
        if self.fading {
            self.queued = direction;
            return None;
        }
        let from = self.current_available(has_music, has_devices, style);
        let mut index = from.index() as i32;
        for _ in 0..4 {
            index = (index + direction).rem_euclid(4);
            let next = IslandPanel::from_index(index as usize);
            if self.available(next, has_music, has_devices, style) {
                if next != from {
                    self.current = next;
                    self.fading = true;
                    return Some((from, next));
                }
                break;
            }
        }
        None
    }
    /// Al terminar el fundido: devuelve el siguiente panel encolado si lo hay.
    pub fn fade_done(
        &mut self,
        has_music: bool,
        has_devices: bool,
        style: &IslandStyle,
    ) -> Option<(IslandPanel, IslandPanel)> {
        self.fading = false;
        let queued = self.queued;
        self.queued = 0;
        if queued != 0 {
            self.switch(queued, has_music, has_devices, style)
        } else {
            None
        }
    }
    pub fn restore(&mut self, devices: bool, style: &IslandStyle) {
        self.current = if devices && !style.forget_panel {
            IslandPanel::Devices
        } else {
            IslandPanel::Music
        };
    }
}

/// `Progress(start, seconds)` con tiempo inyectado.
pub fn progress(start_ms: i64, now_ms: i64, seconds: f32) -> f32 {
    if start_ms == 0 {
        1.0
    } else {
        ((now_ms - start_ms) as f32 / (1000.0 * seconds)).min(1.0)
    }
}

pub const PANEL_FADE_SECONDS: f32 = 0.24;
pub const MEDIA_FADE_SECONDS: f32 = 0.20;

/// `WeatherCondition` (Island.cs).
pub fn weather_condition(code: i32) -> &'static str {
    if code == 0 {
        "Despejado"
    } else if code <= 3 {
        if code == 3 {
            "Nublado"
        } else {
            "Parcialmente nublado"
        }
    } else if code == 45 || code == 48 {
        "Niebla"
    } else if code < 60 {
        "Llovizna"
    } else if code < 70 {
        "Lluvia"
    } else if code <= 77 || code == 85 || code == 86 {
        "Nieve"
    } else if code <= 82 {
        "Chubascos"
    } else if code >= 95 {
        "Tormenta"
    } else {
        "Condición no disponible"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macdock_core::Config;

    #[test]
    fn style_from_config() {
        let cfg = Config::parse("Isla=1\nIslaTamano=2\nIslaOjos=3\nIslaTema=2\nLightFrom=07:00\n");
        let style = IslandStyle::from_config(&cfg, true, 1.25);
        assert_eq!(style.size, 2);
        assert_eq!(style.eyes, 3);
        assert!(style.light, "tema 2 sigue al sistema claro");
        assert!(!style.media && !style.forget_panel);
        assert_eq!(style.offset, (cfg.isla_dx, cfg.isla_dy));
    }

    #[test]
    fn dimensions_and_place() {
        let style = IslandStyle {
            size: 1,
            width: 1,
            media: true,
            ..IslandStyle::from_config(&Config::default(), false, 1.25)
        };
        assert_eq!(dimensions(&style, 1.25), (170, 38));
        assert_eq!(dimensions(&style, 1.0), (136, 30));
        let rest = rest_size(&style, 1.25, true, false, true);
        assert_eq!(rest, (285, 50));
        let (compact, expanded, motion) = place_bounds(
            &style,
            1.25,
            (0, 0, 1920, 1040),
            false,
            40,
            false,
            dimensions(&style, 1.25),
        );
        assert_eq!(compact.0, (1920 - 170) / 2);
        assert_eq!(compact.1, 5);
        assert_eq!(expanded.2, 438);
        assert!(motion.2 >= expanded.2 && motion.0 <= expanded.0);
    }

    #[test]
    fn dragged_offset_uses_monitor_dpi_not_island_scale() {
        let cfg = Config::parse("IslaMovible=1\nIslaDX=40\nIslaDY=8\n");
        let style = IslandStyle::from_config(&cfg, false, 1.25);
        let scale = 1.5;
        let compact = |style: IslandStyle| {
            place_bounds(
                &style,
                scale,
                (0, 0, 1920, 1080),
                false,
                0,
                false,
                dimensions(&style, scale),
            )
            .0
        };
        let base = compact(IslandStyle {
            offset: (0, 0),
            ..style
        });
        let moved = compact(style);
        assert_eq!((moved.0 - base.0, moved.1 - base.1), (50, 10));
    }

    #[test]
    fn spring_settles() {
        let (mut v, mut vel) = (0.0f32, 0.0f32);
        let mut settled = false;
        for _ in 0..2000 {
            settled = spring(&mut v, &mut vel, 100.0, 0.008, 31.0);
            if settled {
                break;
            }
        }
        assert!(settled, "el resorte asienta");
        assert_eq!(v, 100.0);
        assert_eq!(spring_steps(0.016), (2, 0.008));
        assert_eq!(spring_steps(0.5).0, 8);
        assert_eq!(spring_steps(0.0), (1, 0.0));
    }

    #[test]
    fn idle_blink_suspends_its_deadline_and_rearms_on_return() {
        let mut blink = BlinkMachine::default();
        assert!(!blink.update(0, true, true, 0.2));
        assert_eq!(blink.deadline_ms(), Some(4000));
        assert!(blink.update(4000, true, true, 0.2));
        blink.update(4037, true, true, 0.2);
        let closing = blink.eyes.left;
        blink.update(4075, true, true, 0.2);
        assert!((0.5..0.9).contains(&closing));
        assert_eq!(blink.eyes.left, 1.0);
        blink.update(4113, true, true, 0.2);
        assert!((0.5..0.9).contains(&blink.eyes.left));
        assert!(blink.update(4120, false, true, 0.2));
        assert_eq!(blink.eyes.left, 0.0);
        assert_eq!(blink.deadline_ms(), None);
        assert!(!blink.update(100_000, false, true, 0.0));
        assert_eq!(blink.deadline_ms(), None);
        assert!(!blink.update(100_000, true, true, 0.8));
        assert_eq!(blink.deadline_ms(), Some(107_000));
    }

    #[test]
    fn double_blink_reopens_between_closures_then_rearms_once() {
        let mut blink = BlinkMachine::default();
        blink.arm(0, 3000);
        blink.update(3000, true, true, 0.05);
        for (now, closure) in [(3075, 1.0), (3170, 0.0), (3265, 1.0), (3340, 0.0)] {
            assert!(blink.update(now, true, true, 0.2));
            assert_eq!((blink.eyes.left, blink.eyes.right), (closure, closure));
        }
        assert!(!blink.active());
        assert_eq!(blink.deadline_ms(), Some(7340));
    }

    #[test]
    fn wink_works_with_idle_blink_disabled_and_stops_when_hidden() {
        let mut blink = BlinkMachine::default();
        blink.start(Gesture::Wink, 0, 0.2);
        assert!(blink.update(75, true, false, 0.2));
        assert_eq!((blink.eyes.left, blink.eyes.right), (1.0, 0.0));
        assert!(blink.update(100, false, false, 0.2));
        assert_eq!(blink.eyes, IslandEyes::default());
        assert_eq!(blink.deadline_ms(), None);
        blink.start(Gesture::Wink, 200, 0.2);
        assert!(blink.update(350, true, false, 0.2));
        assert_eq!(blink.deadline_ms(), None);
    }

    #[test]
    fn blink_machine() {
        let mut blink = BlinkMachine::default();
        blink.arm(0, 4000);
        assert!(!blink.tick(1000, true, true, true, 0.3));
        assert!(blink.tick(4100, true, true, true, 0.3));
        assert!(blink.active());
        assert!(blink.tick(4200, true, true, true, 0.3));
        assert!(
            blink.eyes.left > 0.0 && blink.eyes.right > 0.0,
            "parpadeo: ambos ojos"
        );
        // Sin animación del sistema: se cancela y redibuja una vez.
        assert!(blink.tick(4300, false, true, true, 0.3));
        assert!(!blink.active());
        // Mirada: solo Look varía.
        blink.start(Gesture::Look, 5000, 0.9);
        blink.tick(5150, true, true, false, 0.5);
        assert!(blink.eyes.look.abs() > 0.9);
        assert_eq!(blink.eyes.left, 0.0);
    }

    #[test]
    fn panel_navigation() {
        let style = IslandStyle::from_config(&Config::default(), false, 1.0);
        let mut nav = PanelNav::default();
        // Solo Hoy y Sistema disponibles (sin música ni dispositivos).
        assert_eq!(nav.count(false, false, &style), 2);
        assert_eq!(
            nav.current_available(false, false, &style),
            IslandPanel::Today
        );
        let (from, to) = nav.switch(1, false, false, &style).unwrap();
        assert_eq!((from, to), (IslandPanel::Today, IslandPanel::System));
        // Durante el fundido se encola.
        assert_eq!(nav.switch(1, true, true, &style), None);
        let next = nav.fade_done(true, true, &style).unwrap();
        assert_eq!(next.1, IslandPanel::Music);
        nav.restore(true, &style);
        assert_eq!(nav.current, IslandPanel::Devices);
        let mut forget = style;
        forget.forget_panel = true;
        nav.restore(true, &forget);
        assert_eq!(nav.current, IslandPanel::Music);
    }

    #[test]
    fn weather_labels() {
        assert_eq!(weather_condition(0), "Despejado");
        assert_eq!(weather_condition(2), "Parcialmente nublado");
        assert_eq!(weather_condition(3), "Nublado");
        assert_eq!(weather_condition(45), "Niebla");
        assert_eq!(weather_condition(53), "Llovizna");
        assert_eq!(weather_condition(65), "Lluvia");
        assert_eq!(weather_condition(75), "Nieve");
        assert_eq!(weather_condition(80), "Chubascos");
        assert_eq!(weather_condition(95), "Tormenta");
        assert_eq!(weather_condition(83), "Condición no disponible");
    }
}
