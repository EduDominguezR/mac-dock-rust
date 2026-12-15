//! Isla dinámica (`Island.cs`): modelo puro en `model` (estilo,
//! resorte, parpadeo, paneles) y `BoundOffset` reexportado de core.

pub mod model;

pub use macdock_core::config::bound_offset;
pub use model::{
    dimensions, place_bounds, rest_size, spring, spring_steps, weather_condition, BlinkMachine,
    Gesture, IslandEyes, IslandPanel, IslandStyle, PanelNav, PANEL_TITLES,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offset_bound() {
        assert_eq!(bound_offset(99_999), 16384);
        assert_eq!(bound_offset(-99_999), -16384);
    }
}
