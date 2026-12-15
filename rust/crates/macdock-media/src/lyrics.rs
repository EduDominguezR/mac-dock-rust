//! `Lyrics.cs`: parser LRC (con `[offset:]` y palabras `<mm:ss.xx>`),
//! caché en disco `lyrics/<SHA256(artista\ntítulo)>.lrc` (32 entradas,
//! máx. 128 KiB) y carga vía un fetcher inyectado (la red real,
/// `lrclib.net` por HTTPS, queda pendiente en `native`/WinHTTP).
use crate::sha256;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

pub const MAX_LRC_BYTES: usize = 128 * 1024;
pub const CACHE_ENTRIES: usize = 32;

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub at: f64,
    pub text: String,
    pub words: Option<Vec<LyricWord>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LyricWord {
    pub at: f64,
    /// Índice (unidades UTF-16, como en C#) en `text` ya sin marcas.
    pub start: usize,
}

pub trait LyricsFetcher {
    /// Devuelve el texto `syncedLyrics` o `None` (cualquier fallo del
    /// original —red, JSON, tamaño— acaba en lista vacía).
    fn fetch_synced(
        &self,
        title: &str,
        artist: &str,
        cancelled: &dyn Fn() -> bool,
    ) -> Option<String>;
}

/// Fetcher real por WinHTTP a lrclib.net (como `Lyrics.Load`).
pub struct WinHttpLyricsFetcher;

impl LyricsFetcher for WinHttpLyricsFetcher {
    fn fetch_synced(
        &self,
        title: &str,
        artist: &str,
        cancelled: &dyn Fn() -> bool,
    ) -> Option<String> {
        if cancelled() {
            return None;
        }
        let url = format!(
            "https://lrclib.net/api/search?track_name={}&artist_name={}",
            crate::weather::escape_data_string(title),
            crate::weather::escape_data_string(artist)
        );
        let (status, body) = macdock_native::winhttp::get(&url, 3500, MAX_RESPONSE_BYTES)?;
        if status != 200 {
            return None;
        }
        let text = String::from_utf8_lossy(&body).to_string();
        let parsed = crate::json::parse(&text)?;
        let replies = parsed.as_array()?;
        for reply in replies {
            let Some(text) = reply.get("syncedLyrics").and_then(|v| v.as_str()) else {
                continue;
            };
            if text.is_empty() {
                continue;
            }
            let Some(r_title) = reply.get("trackName").and_then(|v| v.as_str()) else {
                continue;
            };
            let Some(r_artist) = reply.get("artistName").and_then(|v| v.as_str()) else {
                continue;
            };
            // OrdinalIgnoreCase ≈ minúsculas en la práctica para títulos.
            if r_title.to_lowercase() == title.to_lowercase()
                && r_artist.to_lowercase() == artist.to_lowercase()
            {
                return Some(text.to_string());
            }
        }
        None
    }
}

const MAX_RESPONSE_BYTES: usize = 512 * 1024;

/// Fetcher que nunca descarga: la caché sigue funcionando.
pub struct NoFetcher;
impl LyricsFetcher for NoFetcher {
    fn fetch_synced(&self, _t: &str, _a: &str, _c: &dyn Fn() -> bool) -> Option<String> {
        None
    }
}

fn stamp_seconds(chars: &[char], mut i: usize) -> Option<(f64, usize)> {
    // \[([0-9]{1,3}):([0-5][0-9])(?:[.:]([0-9]{1,3}))?\]
    if chars.get(i) != Some(&'[') {
        return None;
    }
    i += 1;
    let min_start = i;
    while matches!(chars.get(i), Some(c) if c.is_ascii_digit()) && i - min_start < 3 {
        i += 1;
    }
    if i == min_start {
        return None;
    }
    // El regex admite 1-3 dígitos y luego ':'; si hay 4 dígitos no casa.
    if matches!(chars.get(i), Some(c) if c.is_ascii_digit()) {
        return None;
    }
    let minutes: f64 = chars[min_start..i]
        .iter()
        .collect::<String>()
        .parse()
        .ok()?;
    if chars.get(i) != Some(&':') {
        return None;
    }
    i += 1;
    let sec_digits: &[char] = chars.get(i..i + 2).unwrap_or(&[]);
    if sec_digits.len() < 2
        || !sec_digits[0].is_ascii_digit()
        || !sec_digits[1].is_ascii_digit()
        || sec_digits[0] > '5'
    {
        return None;
    }
    let seconds: f64 = sec_digits.iter().collect::<String>().parse().ok()?;
    i += 2;
    let mut value = minutes * 60.0 + seconds;
    if matches!(chars.get(i), Some('.') | Some(':')) {
        i += 1;
        let frac_start = i;
        while matches!(chars.get(i), Some(c) if c.is_ascii_digit()) && i - frac_start < 3 {
            i += 1;
        }
        if i == frac_start {
            return None;
        }
        if matches!(chars.get(i), Some(c) if c.is_ascii_digit()) {
            return None;
        }
        let frac: String = chars[frac_start..i].iter().collect();
        let len = frac.len() as i32;
        let f: f64 = frac.parse().ok()?;
        value += f / 10f64.powi(len);
    }
    if chars.get(i) != Some(&']') {
        return None;
    }
    Some((value, i + 1))
}

fn word_stamp_seconds(chars: &[char], mut i: usize) -> Option<(f64, usize)> {
    if chars.get(i) != Some(&'<') {
        return None;
    }
    i += 1;
    let min_start = i;
    while matches!(chars.get(i), Some(c) if c.is_ascii_digit()) && i - min_start < 3 {
        i += 1;
    }
    if i == min_start || matches!(chars.get(i), Some(c) if c.is_ascii_digit()) {
        return None;
    }
    let minutes: f64 = chars[min_start..i]
        .iter()
        .collect::<String>()
        .parse()
        .ok()?;
    if chars.get(i) != Some(&':') {
        return None;
    }
    i += 1;
    let sd: &[char] = chars.get(i..i + 2).unwrap_or(&[]);
    if sd.len() < 2 || !sd[0].is_ascii_digit() || !sd[1].is_ascii_digit() || sd[0] > '5' {
        return None;
    }
    let seconds: f64 = sd.iter().collect::<String>().parse().ok()?;
    i += 2;
    let mut value = minutes * 60.0 + seconds;
    if matches!(chars.get(i), Some('.') | Some(':')) {
        i += 1;
        let fs = i;
        while matches!(chars.get(i), Some(c) if c.is_ascii_digit()) && i - fs < 3 {
            i += 1;
        }
        if i == fs || matches!(chars.get(i), Some(c) if c.is_ascii_digit()) {
            return None;
        }
        let frac: String = chars[fs..i].iter().collect();
        let len = frac.len() as i32;
        value += frac.parse::<f64>().ok()? / 10f64.powi(len);
    }
    if chars.get(i) != Some(&'>') {
        return None;
    }
    Some((value, i + 1))
}

fn offset_shift(text: &str) -> f64 {
    // (?im)^\[offset:([+-]?[0-9]{1,9})\](\s*)$  — primera coincidencia.
    for row in text.split('\n') {
        let row = row.strip_suffix('\r').unwrap_or(row);
        let Some(rest) = row.strip_prefix("[offset:") else {
            continue;
        };
        let Some(end) = rest.find(']') else { continue };
        if !rest[end + 1..].chars().all(|c| c.is_whitespace()) {
            continue;
        }
        let digits = &rest[..end];
        let body = digits.strip_prefix(['+', '-']).unwrap_or(digits);
        if body.is_empty() || body.len() > 9 || !body.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        if let Ok(v) = digits.parse::<i64>() {
            return v as f64 / 1000.0;
        }
    }
    0.0
}

fn utf16_prefix(chars: &[char], upto: usize) -> usize {
    chars[..upto].iter().map(|c| c.len_utf16()).sum()
}

/// `Lyrics.Parse`.
pub fn parse(text: &str) -> Vec<Line> {
    if text.is_empty() {
        return Vec::new();
    }
    let shift = offset_shift(text);
    let mut out: Vec<Line> = Vec::new();
    for row in text.split('\n') {
        let chars: Vec<char> = row.chars().collect();
        let mut stamps: Vec<f64> = Vec::new();
        let mut pos = 0usize;
        while let Some((secs, next)) = stamp_seconds(&chars, pos) {
            stamps.push(secs);
            pos = next;
        }
        if stamps.is_empty() {
            continue;
        }
        let raw_words: String = chars[pos..].iter().collect();
        let words_trimmed = raw_words.trim().to_string();
        let wchars: Vec<char> = words_trimmed.chars().collect();
        let mut timed: Vec<LyricWord> = Vec::new();
        let mut cleaned: Vec<char> = Vec::new();
        let mut removed_utf16 = 0usize;
        let mut i = 0usize;
        while i < wchars.len() {
            if let Some((secs, next)) = word_stamp_seconds(&wchars, i) {
                let start = utf16_prefix(&wchars, i) - removed_utf16;
                timed.push(LyricWord {
                    at: secs + shift,
                    start,
                });
                removed_utf16 += utf16_prefix(&wchars[i..next], next - i);
                i = next;
            } else {
                cleaned.push(wchars[i]);
                i += 1;
            }
        }
        let words = if timed.is_empty() {
            words_trimmed.clone()
        } else {
            cleaned.iter().collect()
        };
        let timing = if timed.is_empty() { None } else { Some(timed) };
        for secs in &stamps {
            out.push(Line {
                at: (secs + shift).max(0.0),
                text: words.clone(),
                words: timing.clone(),
            });
        }
    }
    out.sort_by(|a, b| a.at.partial_cmp(&b.at).unwrap_or(std::cmp::Ordering::Equal));
    out
}

fn cache_file_name(title: &str, artist: &str) -> String {
    let digest = sha256::sha256(format!("{artist}\n{title}").as_bytes());
    format!("{}.lrc", sha256::bit_converter_string(&digest))
}

fn is_cached_name(name: &str) -> bool {
    // \A(?:[0-9A-F]{2}-){31}[0-9A-F]{2}\.lrc\z
    let Some(hash) = name.strip_suffix(".lrc") else {
        return false;
    };
    let parts: Vec<&str> = hash.split('-').collect();
    parts.len() == 32
        && parts.iter().all(|p| {
            p.len() == 2
                && p.bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_lowercase())
        })
}

fn folder_of(directory: &Path) -> PathBuf {
    directory.join("lyrics")
}

/// `Lyrics.CachedFiles` (con la guarda de enlaces simbólicos).
fn cached_files(directory: &Path) -> Result<Vec<PathBuf>, String> {
    let folder = folder_of(directory);
    let mut dir: Option<&Path> = Some(&folder);
    while let Some(d) = dir {
        if let Ok(meta) = std::fs::symlink_metadata(d) {
            if meta.file_type().is_symlink() {
                return Err("La carpeta de letras contiene un enlace.".to_string());
            }
        }
        dir = d.parent();
        // El original sube hasta la raíz; en la práctica solo importan los
        // ancestros dentro de la carpeta de datos, pero replicamos el bucle.
        if dir.is_none() {
            break;
        }
    }
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    let Ok(entries) = std::fs::read_dir(&folder) else {
        return Ok(files);
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_link = entry.file_type().map(|t| t.is_symlink()).unwrap_or(false);
        if is_link {
            continue;
        }
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if is_cached_name(name) {
                files.push(path);
            }
        }
    }
    Ok(files)
}

/// Caché de letras con generación (equivalente a `CacheGate` +
/// `cacheGeneration` de `Lyrics.cs`).
#[derive(Default)]
pub struct LyricsCache {
    generation: Mutex<u64>,
}

impl LyricsCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn folder(directory: &Path) -> PathBuf {
        folder_of(directory)
    }

    pub fn has_cache(&self, directory: &Path) -> bool {
        cached_files(directory)
            .map(|f| !f.is_empty())
            .unwrap_or(false)
    }

    pub fn clear(&self, directory: &Path) {
        let mut gen = self.generation.lock().unwrap();
        *gen += 1;
        drop(gen);
        if let Ok(files) = cached_files(directory) {
            for f in files {
                let _ = std::fs::remove_file(f);
            }
        }
    }

    /// `Lyrics.Load` con el transporte inyectado.
    pub fn load(
        &self,
        data_dir: &Path,
        title: &str,
        artist: &str,
        cancelled: &dyn Fn() -> bool,
        fetcher: &dyn LyricsFetcher,
    ) -> Vec<Line> {
        let folder = folder_of(data_dir);
        let path = folder.join(cache_file_name(title, artist));
        let version = *self.generation.lock().unwrap();
        if let Ok(files) = cached_files(data_dir) {
            if files.iter().any(|f| f == &path) {
                if let Ok(meta) = std::fs::metadata(&path) {
                    if meta.len() as usize <= MAX_LRC_BYTES {
                        if let Ok(bytes) = std::fs::read(&path) {
                            let text = String::from_utf8_lossy(&bytes)
                                .trim_start_matches('\u{FEFF}')
                                .to_string();
                            return parse(&text);
                        }
                    }
                }
            }
        }
        let title_units: usize = title.chars().map(|c| c.len_utf16()).sum();
        let artist_units: usize = artist.chars().map(|c| c.len_utf16()).sum();
        if cancelled() || title_units > 512 || artist_units > 512 {
            return Vec::new();
        }
        let Some(text) = fetcher.fetch_synced(title, artist, cancelled) else {
            return Vec::new();
        };
        if text.len() + 3 > MAX_LRC_BYTES {
            return Vec::new();
        }
        let lines = parse(&text);
        if lines.is_empty() || cancelled() {
            return lines;
        }
        let current = *self.generation.lock().unwrap();
        if current == version && !cancelled() {
            write_cache(&folder, &path, &text);
        }
        lines
    }
}

fn write_cache(folder: &Path, path: &Path, text: &str) {
    let Ok(mut files) = cached_files_path(folder) else {
        return;
    };
    if std::fs::create_dir_all(folder).is_err() {
        return;
    }
    if let Ok(meta) = std::fs::symlink_metadata(path) {
        if meta.file_type().is_symlink() {
            return;
        }
    }
    files.sort_by_key(|p| {
        std::fs::metadata(p)
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH)
    });
    files.reverse();
    for old in files.iter().skip(CACHE_ENTRIES - 1) {
        let _ = std::fs::remove_file(old);
    }
    let _ = std::fs::write(path, text);
}

fn cached_files_path(folder: &Path) -> Result<Vec<PathBuf>, String> {
    // Reutiliza la validación buscando en el padre de `lyrics`.
    let parent = folder.parent().unwrap_or(folder);
    cached_files(parent)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeText(&'static str);
    impl LyricsFetcher for FakeText {
        fn fetch_synced(&self, _t: &str, _a: &str, _c: &dyn Fn() -> bool) -> Option<String> {
            Some(self.0.to_string())
        }
    }

    #[test]
    fn parse_stamps_offset_and_words() {
        let text = "[offset:-500]\n[ti:algo]\n[00:10.00]Primera línea\n[00:05.50][00:07.25]Segunda <00:20.00>palabra <00:21.5>otra\nlínea sin marca";
        let lines = parse(text);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].at, 5.0);
        assert_eq!(
            lines[0].text,
            "Segunda <00:20.00>palabra <00:21.5>otra"
                .replace("<00:20.00>", "")
                .replace("<00:21.5>", "")
        );
        assert_eq!(lines[1].at, 6.75);
        assert_eq!(lines[2].at, 9.5);
        let words = lines[0].words.clone().expect("palabras temporales");
        assert_eq!(words.len(), 2);
        assert_eq!(words[0].at, 19.5);
        assert_eq!(words[0].start, "Segunda ".len());
        assert_eq!(words[1].start, "Segunda palabra ".len());
    }

    #[test]
    fn parse_clamps_negative_with_offset() {
        let lines = parse("[offset:-20000]\n[00:10.00]Hola");
        assert_eq!(lines[0].at, 0.0);
        assert!(parse("").is_empty());
        assert!(parse("[99:99]mal").is_empty());
    }

    #[test]
    fn cache_roundtrip_and_clear_generation() {
        let dir = std::env::temp_dir().join(format!("macdock-lyrics-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let cache = LyricsCache::new();
        let lines = cache.load(
            &dir,
            "Título",
            "Artista",
            &|| false,
            &FakeText("[00:01.00]Hola"),
        );
        assert_eq!(lines.len(), 1);
        assert!(cache.has_cache(&dir));
        // Segunda carga: desde caché (fetcher que fallaría).
        let lines2 = cache.load(&dir, "Título", "Artista", &|| false, &NoFetcher);
        assert_eq!(lines2.len(), 1);
        cache.clear(&dir);
        assert!(!cache.has_cache(&dir));
        assert!(cache
            .load(&dir, "Otro", "Artista", &|| true, &FakeText("[00:01.00]X"))
            .is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
