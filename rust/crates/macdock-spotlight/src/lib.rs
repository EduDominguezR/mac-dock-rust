//! Spotlight (`Spotlight.cs`). La ventana de resultados está
//! **PENDIENTE**; la calculadora/conversor que Spotlight consulta primero
//! (`Calc.Try`) está portada en `macdock-core::calc` y se reexporta aquí.

pub use macdock_core::calc::try_eval;

/// Atajo de Spotlight: Alt+Espacio (VK 0x20 con ALT), según el README.
pub const SPOTLIGHT_VK: i32 = 0x20;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calc_first() {
        assert_eq!(try_eval("3*7").as_deref(), Some("21"));
        assert_eq!(try_eval("notion"), None);
    }
}
