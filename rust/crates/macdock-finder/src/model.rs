//! Modelo puro del Finder (`Finder.cs`): filtros de carpeta, búsqueda
//! con tipo/fecha, ordenación (carpetas primero) y favoritos.

pub const TYPE_LABELS: [&str; 7] = [
    "Todo tipo",
    "Carpetas",
    "Imágenes",
    "Documentos",
    "Audio",
    "Vídeo",
    "Código",
];
pub const DATE_LABELS: [&str; 5] = [
    "Cualquier fecha",
    "Últimas 24 horas",
    "Últimos 7 días",
    "Últimos 30 días",
    "Este año",
];
pub const SCOPE_LABELS: [&str; 2] = ["Carpeta y subcarpetas", "Solo esta carpeta"];
pub const SORT_NAMES: [&str; 4] = ["Nombre", "Fecha de modificación", "Tipo", "Tamaño"];
pub const FAVORITE_LIMIT: usize = 30;
pub const INDIVIDUAL_IMAGE_LIMIT: usize = 400;

pub const ATTR_HIDDEN: u32 = 0x02;
pub const ATTR_SYSTEM: u32 = 0x04;

#[derive(Clone, Debug)]
pub struct EntryInfo {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub modified_ms: i64,
    pub size: i64, // -1 en carpetas
    pub type_name: String,
}

/// Predicado de `FolderEntries` (Finder.cs:338).
pub fn folder_entry_visible(name: &str, _is_dir: bool, attrs: u32, show_hidden: bool) -> bool {
    if attrs & ATTR_SYSTEM != 0 {
        return false;
    }
    if !show_hidden && (attrs & ATTR_HIDDEN != 0 || name.starts_with('.')) {
        return false;
    }
    true
}

/// `TypeMatches` (Finder.cs:534): type 0 = todo (lo filtra el llamador).
pub fn type_matches(ext: &str, is_dir: bool, ty: i32) -> bool {
    if ty == 1 {
        return is_dir;
    }
    if is_dir {
        return false;
    }
    let list = match ty {
        2 => ".png .jpg .jpeg .gif .bmp .webp .heic .tif .tiff .svg",
        3 => ".txt .md .pdf .doc .docx .xls .xlsx .ppt .pptx .odt .rtf .csv .epub",
        4 => ".mp3 .wav .flac .m4a .aac .ogg .wma",
        5 => ".mp4 .mov .mkv .avi .wmv .webm .m4v",
        _ => ".cs .js .ts .py .java .c .h .cpp .hpp .json .xml .html .css .ps1 .sh .bat .ini .yml .yaml .sql",
    };
    let ext_lower = ext.to_lowercase();
    list.split(' ').any(|t| t == ext_lower)
}

pub fn extension_of(name: &str) -> &str {
    match name.rfind('.') {
        Some(i) if i > 0 => &name[i..],
        _ => "",
    }
}

/// `SearchMatch` (Finder.cs:521). `from_ms` = umbral de fecha (None si date==0).
pub fn search_match(
    name: &str,
    is_dir: bool,
    modified_ms: i64,
    query: &str,
    ty: i32,
    from_ms: Option<i64>,
) -> bool {
    if !query.is_empty() && !name.to_lowercase().contains(&query.to_lowercase()) {
        return false;
    }
    if ty != 0 && !type_matches(extension_of(name), is_dir, ty) {
        return false;
    }
    if let Some(from) = from_ms {
        if modified_ms < from {
            return false;
        }
    }
    true
}

/// Umbral de fecha de `SearchMatch` en ms desde epoch (local, aproximado
/// por días de 86400000 ms como `DateTime.AddDays`).
pub fn date_threshold_ms(date_index: i32, now_ms: i64, jan1_ms_of_now_year: i64) -> Option<i64> {
    match date_index {
        1 => Some(now_ms - 86_400_000),
        2 => Some(now_ms - 7 * 86_400_000),
        3 => Some(now_ms - 30 * 86_400_000),
        4 => Some(jan1_ms_of_now_year),
        _ => None,
    }
}

/// `Results(count)`.
pub fn results_text(count: usize) -> String {
    if count == 1 {
        "1 resultado".to_string()
    } else {
        format!("{count} resultados")
    }
}

/// Filtro rápido de la caja de búsqueda (sin subcarpetas).
pub fn filter_by_name<'a>(entries: &'a [EntryInfo], query: &str) -> Vec<&'a EntryInfo> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return entries.iter().collect();
    }
    entries
        .iter()
        .filter(|e| e.name.to_lowercase().contains(&q))
        .collect()
}

/// Estado de ordenación (`SortBy`/`SetSort`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SortState {
    pub col: usize,
    pub desc: bool,
}

impl SortState {
    pub fn click_column(&mut self, col: usize) {
        if col >= SORT_NAMES.len() {
            return;
        }
        if col == self.col {
            self.desc = !self.desc;
        } else {
            self.col = col;
            self.desc = col == 1 || col == 3;
        }
    }
    pub fn set(&mut self, col: usize, desc: bool) {
        self.col = col;
        self.desc = desc;
    }
}

fn sort_key<'a>(e: &'a EntryInfo, col: usize) -> SortKey<'a> {
    match col {
        1 => SortKey::Time(e.modified_ms),
        2 => SortKey::Text(&e.type_name),
        3 => SortKey::Size(if e.is_dir { -1 } else { e.size }),
        _ => SortKey::Text(&e.name),
    }
}

#[derive(PartialEq)]
enum SortKey<'a> {
    Time(i64),
    Size(i64),
    Text(&'a str),
}

impl SortKey<'_> {
    fn cmp_key(&self, other: &SortKey<'_>) -> std::cmp::Ordering {
        match (self, other) {
            (SortKey::Time(a), SortKey::Time(b)) => a.cmp(b),
            (SortKey::Size(a), SortKey::Size(b)) => a.cmp(b),
            (SortKey::Text(a), SortKey::Text(b)) => a.to_lowercase().cmp(&b.to_lowercase()),
            _ => std::cmp::Ordering::Equal,
        }
    }
}

/// `Ordered`: carpetas primero (estable), luego la clave asc/desc.
pub fn ordered(entries: &[EntryInfo], sort: SortState) -> Vec<EntryInfo> {
    let mut out: Vec<EntryInfo> = entries.to_vec();
    // Orden estable por clave primero, luego carpetas delante (equivalente
    // a OrderByDescending(dir).ThenBy(key), que es estable).
    out.sort_by(|a, b| {
        let ord = sort_key(a, sort.col).cmp_key(&sort_key(b, sort.col));
        if sort.desc {
            ord.reverse()
        } else {
            ord
        }
    });
    out.sort_by_key(|e| std::cmp::Reverse(e.is_dir));
    out
}

/// `FolderTitle`: Escritorio/Descargas por ruta exacta, si no el nombre.
pub fn folder_title(
    path: &str,
    desktop_dir: &str,
    user_profile: &str,
    downloads_dir: &str,
) -> String {
    let trimmed = path.trim_end_matches('\\');
    if trimmed.eq_ignore_ascii_case(desktop_dir) {
        return "Escritorio".to_string();
    }
    let downloads = format!("{}\\Downloads", user_profile.trim_end_matches('\\'));
    if trimmed.eq_ignore_ascii_case(&downloads) || trimmed.eq_ignore_ascii_case(downloads_dir) {
        return "Descargas".to_string();
    }
    let name = trimmed.rsplit('\\').next().unwrap_or("");
    if name.is_empty() {
        trimmed.to_string()
    } else {
        name.to_string()
    }
}

/// `FavoritePath`: normaliza y valida una ruta de favorito.
pub fn favorite_path(path: &str) -> Option<String> {
    if path.trim().is_empty()
        || path
            .chars()
            .any(|c| matches!(c, '<' | '>' | '"' | '|' | '?' | '*') || (c as u32) < 0x20)
    {
        return None;
    }
    let replaced = path.replace('/', "\\");
    let is_unc = replaced.starts_with("\\\\");
    let is_drive = replaced.len() >= 3
        && replaced.as_bytes()[1] == b':'
        && replaced.as_bytes()[2] == b'\\'
        && replaced.as_bytes()[0].is_ascii_alphabetic();
    if !is_unc && !is_drive {
        return None;
    }
    if replaced.starts_with("\\\\.\\") || replaced.starts_with("\\\\?\\") {
        return None;
    }
    let root_len = if is_unc {
        // \\servidor\recurso\
        let rest = &replaced[2..];
        match rest.find('\\') {
            Some(first) => match rest[first + 1..].find('\\') {
                Some(second) => 2 + first + 1 + second + 1,
                None => replaced.len(),
            },
            None => replaced.len(),
        }
    } else {
        3
    };
    let trimmed = replaced.trim_end_matches('\\');
    if trimmed.chars().count() < root_len {
        Some(replaced[..root_len].to_string())
    } else {
        Some(trimmed.to_string())
    }
}

/// Lee `favoritos.txt`: rutas válidas, sin duplicados (sin caso), máx 30.
pub fn parse_favorites(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let Some(p) = favorite_path(line) else {
            continue;
        };
        if out.iter().any(|q| q.eq_ignore_ascii_case(&p)) {
            continue;
        }
        out.push(p);
        if out.len() >= FAVORITE_LIMIT {
            break;
        }
    }
    out
}

/// Glifos de la barra lateral (privados Segoe MDL2) en el orden de ReadSidebar.
pub const SIDEBAR_GLYPHS: [&str; 7] = [
    "\u{E80F}", "\u{E7F4}", "\u{E896}", "\u{E8A5}", "\u{EB9F}", "\u{E714}", "\u{E8D6}",
];
pub const GLYPH_FOLDER: &str = "\u{E8B7}";
pub const GLYPH_DRIVE: &str = "\u{EDA2}";
pub const GLYPH_RECYCLE: &str = "\u{E74D}";

#[derive(Clone, Debug, PartialEq)]
pub struct SideItem {
    pub title: String,
    pub path: String,
    pub glyph: String,
    pub favorite: bool,
    pub missing: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, is_dir: bool, modified: i64, size: i64, ty: &str) -> EntryInfo {
        EntryInfo {
            name: name.into(),
            path: format!(r"C:\x\{name}"),
            is_dir,
            modified_ms: modified,
            size,
            type_name: ty.into(),
        }
    }

    #[test]
    fn visibility_and_types() {
        assert!(folder_entry_visible("a.txt", false, 0, false));
        assert!(!folder_entry_visible(".oculto", false, 0, false));
        assert!(folder_entry_visible(".oculto", false, 0, true));
        assert!(!folder_entry_visible("sys.txt", false, ATTR_SYSTEM, true));
        assert!(type_matches(".png", false, 2));
        assert!(!type_matches(".png", false, 3));
        assert!(type_matches("", true, 1));
        assert!(!type_matches(".mp3", true, 4));
        assert!(type_matches(".PY", false, 6));
        assert!(!type_matches("", false, 2));
        assert_eq!(results_text(1), "1 resultado");
        assert_eq!(results_text(7), "7 resultados");
    }

    #[test]
    fn search_and_dates() {
        assert!(search_match("Foto.JPG", false, 1000, "foto", 2, Some(0)));
        assert!(!search_match("Foto.JPG", false, 1000, "foto", 3, Some(0)));
        assert!(search_match("carpeta", true, 1000, "", 1, None));
        assert!(!search_match("viejo.txt", false, 10, "", 0, Some(1000)));
        assert_eq!(
            date_threshold_ms(1, 100_000_000, 0),
            Some(100_000_000 - 86_400_000)
        );
        assert_eq!(date_threshold_ms(0, 100, 0), None);
    }

    #[test]
    fn ordering_dirs_first() {
        let entries = vec![
            entry("b.txt", false, 300, 20, "Texto"),
            entry("carpeta", true, 100, -1, "Carpeta"),
            entry("a.txt", false, 200, 10, "Texto"),
        ];
        let by_name = ordered(&entries, SortState::default());
        assert_eq!(by_name[0].name, "carpeta");
        assert_eq!(by_name[1].name, "a.txt");
        let by_size_desc = ordered(&entries, SortState { col: 3, desc: true });
        assert_eq!(
            by_size_desc[0].name, "carpeta",
            "las carpetas van primero siempre"
        );
        assert_eq!(by_size_desc[1].name, "b.txt");
        let mut st = SortState::default();
        st.click_column(1);
        assert_eq!((st.col, st.desc), (1, true), "fecha empieza descendente");
        st.click_column(1);
        assert!(!st.desc);
        st.click_column(2);
        assert_eq!((st.col, st.desc), (2, false));
    }

    #[test]
    fn favorites_parse() {
        assert_eq!(
            favorite_path(r"C:\Users\x\Docs"),
            Some(r"C:\Users\x\Docs".into())
        );
        assert_eq!(favorite_path("C:/Users/x"), Some(r"C:\Users\x".into()));
        assert_eq!(
            favorite_path(r"\\servidor\recurso\carpeta"),
            Some(r"\\servidor\recurso\carpeta".into())
        );
        assert_eq!(favorite_path(r"\\.\C:\x"), None);
        assert_eq!(favorite_path("relativa\\x"), None);
        assert_eq!(favorite_path("C:\\"), Some(r"C:\".into()));
        let text = "C:\\a\nc:\\A\nmal\\ruta\nD:\\b\n";
        assert_eq!(
            parse_favorites(text),
            vec![r"C:\a".to_string(), r"D:\b".to_string()]
        );
        assert_eq!(
            folder_title(
                r"C:\Users\u\Desktop",
                r"C:\Users\u\Desktop",
                r"C:\Users\u",
                r"C:\Users\u\Downloads"
            ),
            "Escritorio"
        );
        assert_eq!(
            folder_title(r"C:\Users\u\Downloads", "", r"C:\Users\u", ""),
            "Descargas"
        );
        assert_eq!(folder_title(r"C:\algo\MiCarpeta", "", "", ""), "MiCarpeta");
    }
}
