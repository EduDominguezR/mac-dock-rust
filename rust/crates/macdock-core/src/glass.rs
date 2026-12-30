#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum GlassMode {
    Static = 1,
    Frosted = 2,
    Live = 3,
}

impl GlassMode {
    pub fn from_setting(value: i32) -> Option<Self> {
        match value {
            1 => Some(Self::Static),
            2 => Some(Self::Frosted),
            3 => Some(Self::Live),
            _ => None,
        }
    }

    pub fn effective(profile: Option<Self>, legacy_enabled: bool) -> Self {
        profile.unwrap_or(if legacy_enabled {
            Self::Live
        } else {
            Self::Static
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Dock,
    Bar,
    Island,
    Center,
    Launcher,
    Player,
}

impl Surface {
    pub const ALL: [Self; 6] = [
        Self::Dock,
        Self::Bar,
        Self::Island,
        Self::Center,
        Self::Launcher,
        Self::Player,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Dock => "dock",
            Self::Bar => "barra",
            Self::Island => "isla",
            Self::Center => "centro",
            Self::Launcher => "lanzador",
            Self::Player => "reproductor",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Optics {
    pub mode: Option<GlassMode>,
    pub intensity: u8,
    pub contrast: u8,
    pub reflection: u8,
}

impl Default for Optics {
    fn default() -> Self {
        Self {
            mode: None,
            intensity: 50,
            contrast: 50,
            reflection: 0,
        }
    }
}

impl Optics {
    pub(crate) fn parse(text: &str) -> Self {
        let mut fields = text.split(',').map(|value| value.trim().parse::<u8>().ok());
        Self {
            mode: fields
                .next()
                .flatten()
                .and_then(|value| GlassMode::from_setting(value.into())),
            intensity: fields.next().flatten().unwrap_or(50).min(100),
            contrast: fields.next().flatten().unwrap_or(50).min(100),
            reflection: fields.next().flatten().unwrap_or(0).min(100),
        }
    }

    pub(crate) fn ini_value(self) -> String {
        format!(
            "{},{},{},{}",
            self.mode.map_or(0, |m| m as i32),
            self.intensity,
            self.contrast,
            self.reflection
        )
    }
}
