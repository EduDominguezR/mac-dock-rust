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
