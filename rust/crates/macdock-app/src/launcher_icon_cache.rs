use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const SLOTS: u64 = 192;
const MAX_ICON_SIDE: i32 = 96;
const MAX_HEADER: usize = 8 * 1024;
const PACK_MAGIC: &[u8; 4] = b"MDPK";
const PACK_VERSION: u32 = 1;
const MAX_PACK_ICONS: usize = 64;
const MAX_PACK_BYTES: usize = 8 * 1024 * 1024;

pub(super) type Pixels = (i32, i32, Vec<u32>);

pub(super) fn pack_path(directory: &Path, size: i32) -> PathBuf {
    directory.join(format!("pack-{size}.bin"))
}

fn read_u16(buf: &[u8], pos: &mut usize) -> Option<u16> {
    let end = pos.checked_add(2)?;
    let bytes: [u8; 2] = buf.get(*pos..end)?.try_into().ok()?;
    *pos = end;
    Some(u16::from_le_bytes(bytes))
}

fn read_u32(buf: &[u8], pos: &mut usize) -> Option<u32> {
    let end = pos.checked_add(4)?;
    let bytes: [u8; 4] = buf.get(*pos..end)?.try_into().ok()?;
    *pos = end;
    Some(u32::from_le_bytes(bytes))
}

fn read_i32(buf: &[u8], pos: &mut usize) -> Option<i32> {
    let end = pos.checked_add(4)?;
    let bytes: [u8; 4] = buf.get(*pos..end)?.try_into().ok()?;
    *pos = end;
    Some(i32::from_le_bytes(bytes))
}

fn read_str(buf: &[u8], pos: &mut usize) -> Option<String> {
    let len = usize::from(read_u16(buf, pos)?);
    let end = pos.checked_add(len)?;
    let s = std::str::from_utf8(buf.get(*pos..end)?).ok()?;
    *pos = end;
    Some(s.to_owned())
}

/// Lee todo el paquete secuencial de iconos preescalados para una página.
/// Una sola apertura y una sola lectura secuencial; sin `metadata()` por icono.
pub(super) fn read_pack(
    directory: &Path,
    size: i32,
    language: u16,
    show_system_tools: bool,
    expected_stamp: Option<&str>,
) -> Option<(String, Vec<(String, Pixels)>)> {
    let path = pack_path(directory, size);
    let meta = std::fs::metadata(&path).ok()?;
    if meta.len() > MAX_PACK_BYTES as u64 {
        return None;
    }
    let buf = std::fs::read(&path).ok()?;
    if buf.get(0..4)? != PACK_MAGIC {
        return None;
    }
    let mut pos = 4;
    if read_u32(&buf, &mut pos)? != PACK_VERSION {
        return None;
    }
    if read_u16(&buf, &mut pos)? != language {
        return None;
    }
    if read_i32(&buf, &mut pos)? != size {
        return None;
    }
    let tools = *buf.get(pos)?;
    pos += 1;
    if (tools != 0) != show_system_tools {
        return None;
    }
    let stamp = read_str(&buf, &mut pos)?;
    if let Some(expected) = expected_stamp {
        if stamp != expected {
            return None;
        }
    }
    let count = usize::try_from(read_u32(&buf, &mut pos)?).ok()?;
    if count > MAX_PACK_ICONS {
        return None;
    }
    let mut items = Vec::with_capacity(count);
    for _ in 0..count {
        let item_path = read_str(&buf, &mut pos)?;
        let w = i32::from(read_u16(&buf, &mut pos)?);
        let h = i32::from(read_u16(&buf, &mut pos)?);
        let px_count = pixel_count(w, h)?;
        let byte_len = px_count.checked_mul(4)?;
        let end = pos.checked_add(byte_len)?;
        let raw = buf.get(pos..end)?;
        pos = end;
        let pixels = raw
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| u32::from_le_bytes(*p))
            .collect();
        items.push((item_path, (w, h, pixels)));
    }
    (pos == buf.len()).then_some((stamp, items))
}

/// Escribe atómicamente el paquete secuencial de iconos preescalados.
pub(super) fn write_pack(
    directory: &Path,
    size: i32,
    language: u16,
    show_system_tools: bool,
    stamp: &str,
    icons: &[(String, Pixels)],
) -> std::io::Result<()> {
    let stamp_bytes = stamp.as_bytes();
    if stamp_bytes.len() > usize::from(u16::MAX) {
        return Ok(());
    }
    std::fs::create_dir_all(directory)?;
    let pending = directory.join(format!("pack-{size}.tmp"));
    let mut buf = Vec::with_capacity(
        icons.len().min(MAX_PACK_ICONS) * (size.max(1) as usize * size.max(1) as usize * 4 + 64)
            + 64,
    );
    buf.extend_from_slice(PACK_MAGIC);
    buf.extend_from_slice(&PACK_VERSION.to_le_bytes());
    buf.extend_from_slice(&language.to_le_bytes());
    buf.extend_from_slice(&size.to_le_bytes());
    buf.push(u8::from(show_system_tools));
    buf.extend_from_slice(&(stamp_bytes.len() as u16).to_le_bytes());
    buf.extend_from_slice(stamp_bytes);
    let mut written = 0u32;
    let count_pos = buf.len();
    buf.extend_from_slice(&0u32.to_le_bytes());
    for (path, (w, h, pixels)) in icons.iter().take(MAX_PACK_ICONS) {
        let path_bytes = path.as_bytes();
        if path_bytes.is_empty() || path_bytes.len() > usize::from(u16::MAX) {
            continue;
        }
        if pixel_count(*w, *h) != Some(pixels.len()) {
            continue;
        }
        let add = 2 + path_bytes.len() + 4 + pixels.len() * 4;
        if buf.len().saturating_add(add) > MAX_PACK_BYTES {
            break;
        }
        buf.extend_from_slice(&(path_bytes.len() as u16).to_le_bytes());
        buf.extend_from_slice(path_bytes);
        buf.extend_from_slice(&(*w as u16).to_le_bytes());
        buf.extend_from_slice(&(*h as u16).to_le_bytes());
        for pixel in pixels {
            buf.extend_from_slice(&pixel.to_le_bytes());
        }
        written += 1;
    }
    buf[count_pos..count_pos + 4].copy_from_slice(&written.to_le_bytes());
    std::fs::write(&pending, &buf)?;
    std::fs::rename(pending, pack_path(directory, size))
}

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

    #[test]
    fn pack_round_trips_and_invalidates_by_stamp_language_size_and_tools() {
        let directory = std::env::temp_dir().join(format!("macdock-pack-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        let icons = vec![
            ("C:\\a.lnk".to_owned(), (2, 2, vec![0xff01_0203; 4])),
            ("C:\\b.lnk".to_owned(), (1, 1, vec![0xff04_0506])),
        ];
        write_pack(&directory, 48, 0x0C0A, false, "stamp-1", &icons).unwrap();
        assert_eq!(
            read_pack(&directory, 48, 0x0C0A, false, Some("stamp-1")),
            Some(("stamp-1".to_owned(), icons.clone()))
        );
        assert_eq!(
            read_pack(&directory, 48, 0x0C0A, false, Some("stamp-2")),
            None
        );
        assert_eq!(read_pack(&directory, 48, 0x0409, false, None), None);
        assert_eq!(read_pack(&directory, 60, 0x0C0A, false, None), None);
        assert_eq!(read_pack(&directory, 48, 0x0C0A, true, None), None);
        let path = pack_path(&directory, 48);
        let full = std::fs::read(&path).unwrap();
        std::fs::write(&path, &full[..full.len() - 1]).unwrap();
        assert_eq!(read_pack(&directory, 48, 0x0C0A, false, None), None);
        std::fs::remove_dir_all(directory).unwrap();
    }
}
