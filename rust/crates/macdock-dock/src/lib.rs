//! Dock (`Dock.cs` DockForm, `DockPreview.cs`, `Stack.cs`,
//! `WindowAnimations.cs`, `ShellIconRecovery.cs` en su parte de iconos).
//! **PENDIENTE**: la ventana con lupa/pilas/vista previa; las matemáticas
//! de animación sí están en `animations`. Ver docs/RUST-INVENTARIO.md.

pub mod animations;
pub mod corners;
pub mod layout;
pub mod window_anims;

/// Causa documentada de la pendiente (no es un stub silencioso).
pub const PENDING_REASON: &str =
    "DockForm (5804 líneas) requiere RenderSurface+GDI+Hooks; portar tras native/render";
