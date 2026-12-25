use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const SLOTS: u64 = 192;
const MAX_ICON_SIDE: i32 = 96;
const MAX_HEADER: usize = 8 * 1024;

pub(super) type Pixels = (i32, i32, Vec<u32>);

pub(super) fn load(
    directory: &Path,
    source: &str,
    size: i32,
    write_cache: bool,
    extract: impl FnOnce() -> Option<Pixels>,
) -> Option<Pixels> {
    let key = cache_key(source, size);
    if let Some((slot, header)) = &key {
        if let Some(icon) = read(&slot_path(directory, *slot, "bin"), header) {
            return Some(icon);
        }
    }
    let icon = extract()?;
    if let Some((slot, header)) = key.filter(|_| write_cache) {
        if pixel_count(icon.0, icon.1) == Some(icon.2.len()) {
            let _ = write(directory, slot, &header, &icon);
        }
    }
    Some(icon)
}

fn cache_key(source: &str, size: i32) -> Option<(u64, Vec<u8>)> {
    let stamp = if macdock_native::shell_com::packaged_path_valid(source) {
        package_stamp(source)?
    } else {
        super::shortcut_name_stamp(Path::new(source))?
    };
    let header = format!("1\t{size}\t{stamp}\t{source}\n").into_bytes();
    if header.len() > MAX_HEADER {
        return None;
    }
    let mut hasher = DefaultHasher::new();
    (source, size).hash(&mut hasher);
    Some((hasher.finish() % SLOTS, header))
}

fn package_stamp(source: &str) -> Option<String> {
    let name = source.strip_prefix(macdock_native::shell_com::PACKAGED_PREFIX)?;
    let family = name.split('!').next()?;
    if family.is_empty() || family.contains(['\\', '/', '.']) {
        return None;
    }
    let directory = Path::new(&std::env::var_os("LOCALAPPDATA")?)
        .join("Packages")
        .join(family);
    let metadata = directory.metadata().ok()?;
    let modified = metadata
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?;
    Some(format!("{}:{}", metadata.len(), modified.as_nanos()))
}

fn pixel_count(w: i32, h: i32) -> Option<usize> {
    ((1..=MAX_ICON_SIDE).contains(&w) && (1..=MAX_ICON_SIDE).contains(&h)).then(|| (w * h) as usize)
}

fn slot_path(directory: &Path, slot: u64, extension: &str) -> PathBuf {
    directory.join(format!("{slot}.{extension}"))
}

fn read(path: &Path, header: &[u8]) -> Option<Pixels> {
    let mut file = std::fs::File::open(path).ok()?;
    let mut stored = vec![0; header.len()];
    file.read_exact(&mut stored).ok()?;
    if stored != header {
        return None;
    }
    let mut dimensions = [0; 2];
    file.read_exact(&mut dimensions).ok()?;
    let (w, h) = (i32::from(dimensions[0]), i32::from(dimensions[1]));
    let count = pixel_count(w, h)?;
    if file.metadata().ok()?.len() != (header.len() + 2 + 4 * count) as u64 {
        return None;
    }
    let mut bytes = vec![0; 4 * count];
    file.read_exact(&mut bytes).ok()?;
    let pixels = bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|pixel| u32::from_le_bytes(*pixel))
        .collect();
    Some((w, h, pixels))
}

fn write(directory: &Path, slot: u64, header: &[u8], icon: &Pixels) -> std::io::Result<()> {
    std::fs::create_dir_all(directory)?;
    let pending = slot_path(directory, slot, "tmp");
    {
        let mut file = std::io::BufWriter::new(std::fs::File::create(&pending)?);
        file.write_all(header)?;
        file.write_all(&[icon.0 as u8, icon.1 as u8])?;
        for pixel in &icon.2 {
            file.write_all(&pixel.to_le_bytes())?;
        }
        file.flush()?;
    }
    std::fs::rename(pending, slot_path(directory, slot, "bin"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuses_pixels_only_for_unchanged_source_and_size() {
        let directory = std::env::temp_dir().join(format!("macdock-iconos-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let source = directory.join("icono.ico");
        std::fs::write(&source, b"original").unwrap();
        let source = source.to_str().unwrap();
        let icon = (1, 1, vec![0xff12_3456]);
        assert_eq!(
            load(&directory, source, 48, true, || Some(icon.clone())),
            Some(icon.clone())
        );
        assert_eq!(
            load(&directory, source, 48, true, || panic!(
                "se perdió el icono guardado"
            )),
            Some(icon)
        );
        assert_eq!(load(&directory, source, 60, false, || None), None);
        std::fs::write(source, b"archivo nuevo").unwrap();
        assert_eq!(load(&directory, source, 48, false, || None), None);
        std::fs::remove_file(source).unwrap();
        assert_eq!(load(&directory, source, 48, false, || None), None);
        std::fs::remove_dir_all(directory).unwrap();
    }
}
