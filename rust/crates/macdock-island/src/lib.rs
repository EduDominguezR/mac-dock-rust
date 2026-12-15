//! Isla dinámica (`Island.cs`). La ventana/paneles están **PENDIENTES**;
//! aquí va la regla pura de desplazamiento (`Island.BoundOffset`, reexportada
//! de `macdock-core::config`, que es quien la aplica al leer config).

pub use macdock_core::config::bound_offset;

/// Paneles recordables (`IslaPanelHoy` / `IslaPanelSistema`, 0-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IslandPanel {
    Today = 0,
    System = 1,
}

pub fn panel_from_index(index: i32) -> IslandPanel {
    if index == 1 {
        IslandPanel::System
    } else {
        IslandPanel::Today
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offset_and_panel() {
        assert_eq!(bound_offset(99_999), 16384);
        assert_eq!(bound_offset(-99_999), -16384);
        assert_eq!(panel_from_index(1), IslandPanel::System);
        assert_eq!(panel_from_index(7), IslandPanel::Today);
    }
}
