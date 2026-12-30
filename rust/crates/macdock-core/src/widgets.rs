use crate::glass::GlassMode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Widget {
    Clock,
    Calendar,
    Battery,
}

impl Widget {
    pub const ALL: [Self; 3] = [Self::Clock, Self::Calendar, Self::Battery];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Clock => "Reloj",
            Self::Calendar => "Calendario",
            Self::Battery => "Batería de periféricos",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Clock => "reloj",
            Self::Calendar => "calendario",
            Self::Battery => "bateria",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WidgetOptions {
    pub enabled: bool,
    pub glass: GlassMode,
    pub corners: bool,
    pub shadow: bool,
    pub opacity: u8,
    pub theme: u8,
    pub accent: bool,
}

impl Default for WidgetOptions {
    fn default() -> Self {
        Self {
            enabled: false,
            glass: GlassMode::Static,
            corners: true,
            shadow: true,
            opacity: 95,
            theme: 0,
            accent: true,
        }
    }
}

impl WidgetOptions {
    pub(crate) fn parse(text: &str) -> Self {
        let mut options = Self::default();
        let mut fields = text.split(',').map(|value| value.trim().parse::<u8>().ok());
        options.enabled = fields.next().flatten() == Some(1);
        if let Some(glass) = fields
            .next()
            .flatten()
            .and_then(|v| GlassMode::from_setting(v.into()))
        {
            options.glass = glass;
        }
        if let Some(corners) = fields.next().flatten() {
            options.corners = corners != 0;
        }
        if let Some(shadow) = fields.next().flatten() {
            options.shadow = shadow != 0;
        }
        if let Some(opacity) = fields.next().flatten() {
            options.opacity = opacity.clamp(80, 100);
        }
        if let Some(theme) = fields.next().flatten() {
            options.theme = theme.min(2);
        }
        if let Some(accent) = fields.next().flatten() {
            options.accent = accent != 0;
        }
        options
    }

    pub(crate) fn ini_value(self) -> String {
        format!(
            "{},{},{},{},{},{},{}",
            u8::from(self.enabled),
            self.glass as i32,
            u8::from(self.corners),
            u8::from(self.shadow),
            self.opacity,
            self.theme,
            u8::from(self.accent)
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClockOptions {
    pub analog: bool,
    pub twelve_hour: bool,
    pub seconds: bool,
    pub date: bool,
}

impl Default for ClockOptions {
    fn default() -> Self {
        Self {
            analog: false,
            twelve_hour: false,
            seconds: false,
            date: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Config;

    #[test]
    fn widgets_are_off_for_old_ini_and_options_round_trip() {
        let old = Config::parse("IconSize=52\n");
        assert!(old.widgets.iter().all(|w| !w.enabled));
        let cfg = Config::parse("WidgetReloj=1,3,0,0,87,2,0\nWidgetRelojAnalogico=1\nWidgetReloj12h=1\nWidgetRelojSegundos=1\nWidgetRelojFecha=0\nWidgetBateria=1,2,1,1,10,0,1\n");
        let clock = cfg.widgets[Widget::Clock.index()];
        assert!(
            clock.enabled
                && cfg.widget_clock.analog
                && cfg.widget_clock.twelve_hour
                && cfg.widget_clock.seconds
        );
        assert!(!clock.corners && !clock.shadow && !clock.accent && !cfg.widget_clock.date);
        assert_eq!(
            (clock.glass, clock.opacity, clock.theme),
            (GlassMode::Live, 87, 2)
        );
        assert_eq!(cfg.widgets[Widget::Battery.index()].opacity, 80);
        let round_trip = Config::parse(&cfg.to_ini_text());
        assert_eq!(
            (round_trip.widgets, round_trip.widget_clock),
            (cfg.widgets, cfg.widget_clock)
        );
    }
}
