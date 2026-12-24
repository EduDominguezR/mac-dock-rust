//! Lógica pura compartida: configuración (`config.ini`), geometría de
//! monitores, calculadora/conversor de unidades, tokens de UI y la máquina
//! de estados de la tecla Windows. Puerto fiel de `Dock.cs` (Config),
//! `DisplayGeometry.cs`, `Calc.cs`, `Ui.cs` (tokens) y `WinTapState` en
//! `Dock.cs`. Sin Win32: todo es testeable sin tocar el sistema.

pub mod calc;
pub mod config;
pub mod datadir;
pub mod game_mode;
pub mod geometry;
pub mod glass;
pub mod power;
pub mod tokens;
pub mod widgets;
pub mod wintap;

pub use config::Config;
pub use geometry::{MonitorGeometry, Rect};
pub use wintap::{WinTapResult, WinTapState};
