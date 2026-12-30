//! Centro de Control (`MenuBar.cs` + `ControlCenterCapsules.cs` +
//! `DeviceDrawer.cs`). La GUI está **PENDIENTE**; aquí viven las reglas
//! puras de piezas/cristal de `ControlCenterCapsules.cs` (reexportadas
//! de `macdock-core`, donde las usa `Config`).

pub use macdock_core::config::{
    clamp_glass, validate_piece_order, validate_piece_sizes, DEFAULT_PIECE_ORDER,
    DEFAULT_PIECE_SIZES,
};

pub const WIFI_PIECE: u8 = 0;
pub const BLUETOOTH_PIECE: u8 = 1;
pub const MUSIC_PIECE: u8 = 2;
pub const DEVICES_PIECE: u8 = 3;
pub const PROJECT_PIECE: u8 = 4;
pub const THEME_PIECE: u8 = 5;
pub const SNIP_PIECE: u8 = 6;
pub const FOCUS_PIECE: u8 = 7;
pub const SCREEN_PIECE: u8 = 8;
pub const SOUND_PIECE: u8 = 9;

pub const PIECE_NAMES: [&str; 10] = [
    "Wi-Fi",
    "Bluetooth",
    "Música",
    "Dispositivos",
    "Proyectar",
    "Tema",
    "Captura",
    "Concentración",
    "Pantalla",
    "Sonido",
];

/// Matriz `GlassVibrance` del juez aplicada a píxeles ARGB
/// (salida = entrada × matriz, con el término constante
/// 0,008·255 = 2,04; alfa intacto). Es el realce de color que
/// `BlurGlassInto` aplica al subir la captura desenfocada.
pub fn glass_vibrance_argb(px: &mut [u32]) {
    fn chan(v: f32) -> u32 {
        v.round().clamp(0.0, 255.0) as u32
    }
    for p in px.iter_mut() {
        let (a, r, g, b) = (
            (*p >> 24) & 0xFF,
            ((*p >> 16) & 0xFF) as f32,
            ((*p >> 8) & 0xFF) as f32,
            (*p & 0xFF) as f32,
        );
        let nr = chan(1.067 * r - 0.043 * g - 0.004 * b + 2.04);
        let ng = chan(-0.013 * r + 1.037 * g - 0.004 * b + 2.04);
        let nb = chan(-0.013 * r - 0.043 * g + 1.076 * b + 2.04);
        *p = (a << 24) | (nr << 16) | (ng << 8) | nb;
    }
}

/// Factor de desenfoque de `BlurGlassInto`: `1 + 7*(blur/100)^2`.
pub fn glass_blur_factor(blur: i32) -> f64 {
    let amount = clamp_glass(blur) as f64 / 100.0;
    1.0 + 7.0 * amount * amount
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces() {
        assert_eq!(validate_piece_order(Some("0213456789")), "0213456789");
        assert_eq!(validate_piece_order(Some("111")), DEFAULT_PIECE_ORDER);
        assert_eq!(validate_piece_sizes(Some("0000000011")), "0000000011");
        assert_eq!(
            validate_piece_sizes(Some("0000000000")),
            DEFAULT_PIECE_SIZES
        );
        assert_eq!(clamp_glass(250), 100);
        assert!((glass_blur_factor(100) - 8.0).abs() < 1e-9);
        assert!((glass_blur_factor(0) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn glass_vibrance_matches_matrix() {
        // (R,G,B) = (100,150,200) -> (101,155,209); alfa intacto.
        let mut px = [0x8064_96C8u32, 0xFFFF_FFFF, 0xFF00_0000];
        glass_vibrance_argb(&mut px);
        assert_eq!(px[0], 0x8065_9BD1);
        // Blanco satura sin pasarse; negro sube el término constante.
        assert_eq!(px[1], 0xFFFF_FFFF);
        assert_eq!(px[2], 0xFF02_0202);
    }
}
