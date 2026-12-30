//! Lógica pura de `FileOps.cs`: tamaños legibles, clasificación de
//! soltado (mover/copiar), filtrado del destino y nombres de carpeta
//! nueva. La ejecución con `SHFileOperation` vive en `macdock-native`.

pub const FO_MOVE: i32 = 1;
pub const FO_COPY: i32 = 2;
pub const FO_DELETE: i32 = 3;
pub const FO_RENAME: i32 = 4;
pub const FOF_ALLOWUNDO: i16 = 0x40;
pub const FOF_NOCONFIRMATION: i16 = 0x10;
pub const FOF_RENAMEONCOLLISION: i16 = 0x8;
pub const FOF_NOCONFIRMMKDIR: i16 = 0x200;

/// `FileOps.Multi`: lista separada por NUL con doble terminador.
pub fn multi(paths: &[String]) -> Vec<u16> {
    let mut out: Vec<u16> = Vec::new();
    for p in paths {
        out.extend(p.encode_utf16());
        out.push(0);
    }
    out.push(0);
    out
}

fn trim_end_backslash(p: &str) -> &str {
    p.trim_end_matches('\\')
}

fn parent_dir(p: &str) -> &str {
    let t = trim_end_backslash(p);
    match t.rfind('\\') {
        Some(i) => &t[..i],
        None => "",
    }
}

fn path_root(p: &str) -> &str {
    use std::path::{Component, Path};
    match Path::new(p).components().next() {
        Some(Component::Prefix(prefix)) => prefix.as_os_str().to_str().unwrap_or_default(),
        _ => "",
    }
}

pub fn same_drive(a: &str, b: &str) -> bool {
    let root = path_root(a);
    !root.is_empty() && root.eq_ignore_ascii_case(path_root(b))
}

/// Plan de soltado: `(copiar, lista filtrada)`. Ctrl fuerza copiar,
/// Shift fuerza mover; si no, copiar solo entre discos distintos.
/// Los archivos que ya están en el destino se excluyen.
pub fn plan_drop(
    paths: &[String],
    dest_folder: &str,
    ctrl: bool,
    shift: bool,
) -> Option<(bool, Vec<String>)> {
    let dest_trim = trim_end_backslash(dest_folder);
    let dest_folded = dest_trim.to_lowercase();
    let list: Vec<String> = paths
        .iter()
        .filter(|p| {
            !p.is_empty()
                && !parent_dir(p).eq_ignore_ascii_case(dest_trim)
                && !std::path::Path::new(&dest_folded)
                    .starts_with(trim_end_backslash(p).to_lowercase())
        })
        .cloned()
        .collect();
    if list.is_empty() {
        return None;
    }
    let copy = if ctrl {
        true
    } else if shift {
        false
    } else {
        !same_drive(&list[0], dest_folder)
    };
    Some((copy, list))
}

/// Banderas de `FileOps.Copy` (colisión solo si ya había algo en el destino).
pub fn copy_flags(paths: &[String], dest_folder: &str) -> i16 {
    let same = paths
        .iter()
        .any(|p| parent_dir(p).eq_ignore_ascii_case(dest_folder));
    let base = FOF_ALLOWUNDO | FOF_NOCONFIRMMKDIR;
    if same {
        base | FOF_RENAMEONCOLLISION
    } else {
        base
    }
}

pub fn recycle_flags() -> i16 {
    FOF_ALLOWUNDO | FOF_NOCONFIRMATION
}

/// Nombre libre siguiente: «Carpeta nueva», «Carpeta nueva (2)», …
pub fn new_folder_name<F: Fn(&str) -> bool>(parent: &str, exists: F) -> String {
    let mut name = "Carpeta nueva".to_string();
    let mut i = 2;
    while exists(&format!("{parent}\\{name}")) {
        name = format!("Carpeta nueva ({i})");
        i += 1;
    }
    format!("{parent}\\{name}")
}

/// `FileOps.HumanSize` (formatos "0.#" / "0.##" invariantes).
pub fn human_size(bytes: i64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{} KB", trim_fixed(bytes as f64 / 1024.0, 1))
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{} MB", trim_fixed(bytes as f64 / 1024.0 / 1024.0, 1))
    } else {
        format!(
            "{} GB",
            trim_fixed(bytes as f64 / 1024.0 / 1024.0 / 1024.0, 2)
        )
    }
}

fn trim_fixed(v: f64, decimals: usize) -> String {
    let s = format!("{v:.decimals$}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

// ---------- ejecución (SHFileOperation) ----------

pub fn recycle(owner: macdock_native::Hwnd, paths: &[String]) -> bool {
    macdock_native::fileops::run_file_operation(
        owner,
        macdock_native::fileops::FO_DELETE,
        paths,
        None,
        recycle_flags() as u16,
    )
}

pub fn drop_paths(
    owner: macdock_native::Hwnd,
    paths: &[String],
    dest_folder: &str,
    ctrl: bool,
    shift: bool,
) -> bool {
    let Some((copy, list)) = plan_drop(paths, dest_folder, ctrl, shift) else {
        return false;
    };
    macdock_native::fileops::run_file_operation(
        owner,
        if copy {
            macdock_native::fileops::FO_COPY
        } else {
            macdock_native::fileops::FO_MOVE
        },
        &list,
        Some(dest_folder),
        (FOF_ALLOWUNDO | FOF_NOCONFIRMMKDIR) as u16,
    )
}

pub fn copy_paths(owner: macdock_native::Hwnd, paths: &[String], dest_folder: &str) -> bool {
    macdock_native::fileops::run_file_operation(
        owner,
        macdock_native::fileops::FO_COPY,
        paths,
        Some(dest_folder),
        copy_flags(paths, dest_folder) as u16,
    )
}

pub fn move_paths(owner: macdock_native::Hwnd, paths: &[String], dest_folder: &str) -> bool {
    macdock_native::fileops::run_file_operation(
        owner,
        macdock_native::fileops::FO_MOVE,
        paths,
        Some(dest_folder),
        (FOF_ALLOWUNDO | FOF_NOCONFIRMMKDIR) as u16,
    )
}

pub fn rename_path(owner: macdock_native::Hwnd, path: &str, new_name: &str) -> bool {
    let parent = parent_dir(path).to_string();
    let dest = format!("{parent}\\{new_name}");
    macdock_native::fileops::run_file_operation(
        owner,
        macdock_native::fileops::FO_RENAME,
        &[path.to_string()],
        Some(&dest),
        FOF_ALLOWUNDO as u16,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn human_sizes() {
        assert_eq!(human_size(0), "0 B");
        assert_eq!(human_size(1023), "1023 B");
        assert_eq!(human_size(1024), "1 KB");
        assert_eq!(human_size(1536), "1.5 KB");
        assert_eq!(human_size(1024 * 1024), "1 MB");
        assert_eq!(human_size(1536 * 1024), "1.5 MB");
        assert_eq!(human_size(1024 * 1024 * 1024), "1 GB");
        assert_eq!(human_size(1610612736), "1.5 GB");
    }

    #[test]
    fn drop_plans() {
        let paths = vec![
            r"C:\Users\x\a.txt".to_string(),
            r"D:\datos\b.txt".to_string(),
        ];
        let (copy, list) = plan_drop(&paths, r"C:\destino", false, false).unwrap();
        assert!(!copy, "mismo disco que el primero: mover");
        assert_eq!(list.len(), 2);
        let (copy, _) = plan_drop(&[paths[1].clone()], r"C:\destino", false, false).unwrap();
        assert!(copy, "otro disco: copiar");
        let (copy, _) = plan_drop(&paths, r"C:\destino", true, false).unwrap();
        assert!(copy, "Ctrl fuerza copiar");
        let (copy, _) = plan_drop(&paths, r"D:\destino", false, true).unwrap();
        assert!(!copy, "Shift fuerza mover");
        // Ya está en el destino: excluido; sin resto, sin operación.
        assert!(plan_drop(
            &[r"C:\Users\x\a.txt".to_string()],
            r"C:\Users\x",
            false,
            false
        )
        .is_none());
        assert!(plan_drop(&[r"C:\Datos".into()], r"c:\datos\sub", false, true).is_none());
        assert!(plan_drop(&[r"C:\Datos".into()], r"C:\Datos2", false, true).is_some());
        assert!(same_drive(r"\\host\share\a", r"\\HOST\SHARE\b"));
        assert!(!same_drive(r"\\host\share\a", r"\\host\other\b"));
    }

    #[test]
    fn folder_names_and_multi() {
        let taken = [r"C:\x\Carpeta nueva", r"C:\x\Carpeta nueva (2)"];
        assert_eq!(
            new_folder_name(r"C:\x", |p| taken.contains(&p)),
            r"C:\x\Carpeta nueva (3)"
        );
        assert_eq!(new_folder_name(r"C:\x", |_| false), r"C:\x\Carpeta nueva");
        assert_eq!(
            multi(&["a".into(), "b".into()]),
            vec![b'a' as u16, 0, b'b' as u16, 0, 0]
        );
        assert_eq!(
            copy_flags(&[r"C:\x\a".into()], r"C:\x"),
            FOF_ALLOWUNDO | FOF_NOCONFIRMMKDIR | FOF_RENAMEONCOLLISION
        );
        assert_eq!(recycle_flags(), FOF_ALLOWUNDO | FOF_NOCONFIRMATION);
    }
}
