//! `Program.UseDataDir` (`Dock.cs`): `--datos <carpeta absoluta>` para
//! pruebas aisladas. Rechaza rutas relativas y la carpeta real de
//! instalación (`%LOCALAPPDATA%\MacDock`), saliendo con código 2.

use std::path::{Component, Path, PathBuf};

/// Normaliza como `Path.GetFullPath` en lo relevante para comparar:
/// resuelve `.`/`..` léxicamente y unifica separadores.
pub fn full_path(p: &str) -> Option<String> {
    if p.is_empty() || p.contains('\0') {
        return None;
    }
    let path = Path::new(p);
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::Prefix(prefix) => out.push(prefix.as_os_str()),
            Component::RootDir => out.push("\\"),
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(c) => out.push(c),
        }
    }
    // PathBuf en Windows usa '\'; normaliza cualquier '/' restante.
    Some(out.to_string_lossy().replace('/', "\\"))
}

pub fn is_rooted(p: &str) -> bool {
    let b = p.as_bytes();
    if b.len() >= 2 && b[1] == b':' && (b[0].is_ascii_alphabetic()) {
        return b.len() >= 3 && (b[2] == b'\\' || b[2] == b'/');
    }
    // Nota: "C:foo" no es rooted para IsPathRooted (es relativo a unidad).
    p.starts_with('\\') || p.starts_with('/')
}

fn trimmed_end_slash(s: &str) -> &str {
    s.trim_end_matches('\\')
}

/// `--datos` inválido: el llamador sale con código 2, como `Environment.Exit(2)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidDataDir;

/// Devuelve `Ok((args_sin_datos, carpeta))` o `Err(InvalidDataDir)`.
pub fn use_data_dir(
    args: &[String],
    real_data_dir: &str,
) -> Result<(Vec<String>, String), InvalidDataDir> {
    for i in 0..args.len().saturating_sub(1) {
        if args[i] != "--datos" {
            continue;
        }
        let raw = &args[i + 1];
        let folder = full_path(raw);
        let real = full_path(real_data_dir).unwrap_or_else(|| real_data_dir.to_string());
        let bad = folder.is_none()
            || !is_rooted(raw)
            || trimmed_end_slash(folder.as_deref().unwrap())
                .eq_ignore_ascii_case(trimmed_end_slash(&real));
        if bad {
            return Err(InvalidDataDir);
        }
        let mut rest: Vec<String> = Vec::with_capacity(args.len() - 2);
        rest.extend_from_slice(&args[..i]);
        rest.extend_from_slice(&args[i + 2..]);
        return Ok((rest, folder.unwrap()));
    }
    Ok((args.to_vec(), real_data_dir.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const REAL: &str = r"C:\Users\reyes\AppData\Local\MacDock";

    #[test]
    fn rejects_relative_and_real() {
        assert!(use_data_dir(&["--datos".into(), "relativa".into()], REAL).is_err());
        assert!(use_data_dir(&["--datos".into(), REAL.into()], REAL).is_err());
        assert!(use_data_dir(&["--datos".into(), format!("{REAL}\\")], REAL).is_err());
        assert!(use_data_dir(&["--datos".into(), REAL.to_lowercase()], REAL).is_err());
    }

    #[test]
    fn accepts_absolute_test_folder_and_strips_flag() {
        let (rest, dir) = use_data_dir(
            &[
                "--datos".into(),
                r"C:\Temp\opencode\prueba".into(),
                "--battery-probe".into(),
            ],
            REAL,
        )
        .unwrap();
        assert_eq!(rest, vec!["--battery-probe".to_string()]);
        assert!(dir.ends_with("prueba"));
        // Sin --datos: args intactos y carpeta real por defecto.
        let (rest, dir) = use_data_dir(&["--exit".into()], REAL).unwrap();
        assert_eq!(rest.len(), 1);
        assert_eq!(dir, REAL);
    }
}
