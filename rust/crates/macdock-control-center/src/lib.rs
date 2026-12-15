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
}
