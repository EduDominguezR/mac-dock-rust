//! Tokens del sistema visual de `Ui.cs` (literales ARGB exactos).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgba(pub u8, pub u8, pub u8, pub u8); // a, r, g, b

impl Rgba {
    pub const fn argb(a: u8, r: u8, g: u8, b: u8) -> Self {
        Rgba(a, r, g, b)
    }
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Rgba(255, r, g, b)
    }
    pub fn to_u32_argb(&self) -> u32 {
        ((self.0 as u32) << 24) | ((self.1 as u32) << 16) | ((self.2 as u32) << 8) | self.3 as u32
    }
}

pub const ROW_HEIGHT: i32 = 48;
pub const GLASS_STRIP_HEIGHT: i32 = 64;

pub fn window(light: bool) -> Rgba {
    if light {
        Rgba::rgb(246, 246, 248)
    } else {
        Rgba::rgb(40, 40, 44)
    }
}
pub fn text(light: bool) -> Rgba {
    if light {
        Rgba::rgb(28, 28, 30)
    } else {
        Rgba::rgb(236, 236, 240)
    }
}
pub fn secondary(light: bool) -> Rgba {
    if light {
        Rgba::rgb(120, 120, 128)
    } else {
        Rgba::rgb(150, 150, 160)
    }
}
pub const ACCENT: Rgba = Rgba::rgb(10, 132, 255);
pub fn border(light: bool) -> Rgba {
    if light {
        Rgba::rgb(222, 222, 226)
    } else {
        Rgba::rgb(62, 62, 68)
    }
}
pub fn hover(light: bool) -> Rgba {
    if light {
        Rgba::argb(18, 0, 0, 0)
    } else {
        Rgba::argb(26, 255, 255, 255)
    }
}
pub fn focus(light: bool) -> Rgba {
    if light {
        Rgba::rgb(0, 103, 209)
    } else {
        Rgba::rgb(114, 179, 255)
    }
}
pub const LIGHT_INK: Rgba = Rgba::rgb(28, 28, 32);
pub const WHITE_EDGE: Rgba = Rgba::argb(40, 255, 255, 255);

/// Fila `y` de la franja de cristal de `Ui.GlassStrip` (el resto es GDI+).
pub fn glass_strip_row(y: i32, light: bool, shine: bool) -> Rgba {
    let tint: i32 = if light {
        247 - y * 6 / GLASS_STRIP_HEIGHT
    } else {
        15 - y * 8 / GLASS_STRIP_HEIGHT
    };
    let reflection: i32 = if !shine || y >= 13 {
        0
    } else {
        (13 - y) * (if light { 7 } else { 12 }) / 13
    };
    let v = tint + reflection;
    Rgba::argb(245, v as u8, v as u8, (v + 1) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_match_ui_cs() {
        assert_eq!(window(true), Rgba::rgb(246, 246, 248));
        assert_eq!(window(false), Rgba::rgb(40, 40, 44));
        assert_eq!(text(true).to_u32_argb(), 0xFF1C_1C1E);
        assert_eq!(ACCENT, Rgba::rgb(10, 132, 255));
        assert_eq!(
            glass_strip_row(0, true, true),
            Rgba::argb(245, 254, 254, 255)
        );
        assert_eq!(glass_strip_row(13, true, true).1, 247 - 13 * 6 / 64);
    }
}
