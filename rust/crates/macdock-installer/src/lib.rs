//! Respaldos del instalador en seco: `InstallerBackups.cs` (tabla de
//! valores instalados, parser de `.reg` UTF-16 heredados, plan de
//! restauración desde `setup-settings-backup.json` o desde `respaldo/`)
//! y el archivado de respaldos ya restaurados. **Nada escribe en el
//! registro**: esto solo construye el plan (etiqueta, ruta, nombre,
//! valor original) igual que `PrepareInstallerRestore`.

pub mod admin_restart;
pub mod legacy_rules;
pub mod setup;
pub mod setup_plan;
pub mod shell_icon_recovery;
pub mod windows_tuning;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const CV: &str = r"Software\Microsoft\Windows\CurrentVersion\";
pub const SETUP_FORMAT: &str = "MacDock.Setup/1";
pub const LEGACY_BACKUP: &str = "ajustes-respaldo.json";
pub const INSTALLER_BACKUP: &str = "setup-settings-backup.json";
pub const WINDOWS_TUNING_BACKUP: &str = "windows-settings-backup.tsv";
pub const SHELL_ICON_BACKUP: &str = "carpetas-azules-respaldo.xml";
pub const LEGACY_TRAY: &str = concat!(
    "Software\\Microsoft\\Windows\\CurrentVersion\\",
    r"Explorer\StuckRects3"
);
pub const MAX_BACKUP: usize = 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub enum RegValue {
    DWord(i32),
    Binary(Vec<u8>),
    Text(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Original {
    pub kind: &'static str, // "DWord" | "Binary" | "String" | "ExpandString"
    pub value: RegValue,
}

/// `Invalid()` de LegacySettings: `InvalidDataException` con este texto.
pub fn invalid(what: &str) -> String {
    format!("Respaldo no válido o no admitido: {what}.")
}

#[derive(Clone, Copy, Debug)]
pub struct InstallValue {
    pub group: &'static str,
    pub path_suffix: &'static str,
    pub name: &'static str,
}

impl InstallValue {
    pub fn path(&self) -> String {
        format!("{CV}{}", self.path_suffix)
    }
}

/// Tabla `InstalledValues` (InstallerBackups.cs), en el mismo orden.
pub const INSTALLED_VALUES: &[InstallValue] = &[
    InstallValue {
        group: "personalize",
        path_suffix: r"Themes\Personalize",
        name: "AppsUseLightTheme",
    },
    InstallValue {
        group: "personalize",
        path_suffix: r"Themes\Personalize",
        name: "SystemUsesLightTheme",
    },
    InstallValue {
        group: "personalize",
        path_suffix: r"Themes\Personalize",
        name: "EnableTransparency",
    },
    InstallValue {
        group: "advanced",
        path_suffix: r"Explorer\Advanced",
        name: "TaskbarAl",
    },
    InstallValue {
        group: "advanced",
        path_suffix: r"Explorer\Advanced",
        name: "ShowTaskViewButton",
    },
    InstallValue {
        group: "advanced",
        path_suffix: r"Explorer\Advanced",
        name: "TaskbarDa",
    },
    InstallValue {
        group: "advanced",
        path_suffix: r"Explorer\Advanced",
        name: "Start_IrisRecommendations",
    },
    InstallValue {
        group: "search",
        path_suffix: "Search",
        name: "SearchboxTaskbarMode",
    },
    InstallValue {
        group: "contentdelivery",
        path_suffix: "ContentDeliveryManager",
        name: "SubscribedContent-338388Enabled",
    },
    InstallValue {
        group: "contentdelivery",
        path_suffix: "ContentDeliveryManager",
        name: "SubscribedContent-338389Enabled",
    },
    InstallValue {
        group: "contentdelivery",
        path_suffix: "ContentDeliveryManager",
        name: "SystemPaneSuggestionsEnabled",
    },
];

pub const LEGACY_EXPORTS: [&str; 5] = [
    "advanced.reg",
    "personalize.reg",
    "search.reg",
    "contentdelivery.reg",
    "stuckrects.reg",
];

/// Un paso del plan de restauración (sin ejecutar).
#[derive(Clone, Debug, PartialEq)]
pub struct RestoreItem {
    pub label: String,
    pub path: String,
    pub name: String,
    pub original: Option<Original>,
}

#[derive(Default, Clone, Debug)]
pub struct RestorePlan {
    pub items: Vec<RestoreItem>,
}

fn eq_ignore_case(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// Lee un respaldo con las guardas de `LegacySettings.OpenBackup`:
/// sin enlaces, ≤ máximo, `None` si no existe.
pub fn open_backup(
    directory: &Path,
    filename: &str,
    maximum: usize,
) -> Result<Option<Vec<u8>>, String> {
    let path = directory.join(filename);
    if let Ok(meta) = std::fs::symlink_metadata(directory) {
        if meta.file_type().is_symlink() {
            return Err(invalid(filename));
        }
    }
    let Ok(meta) = std::fs::symlink_metadata(&path) else {
        return Ok(None);
    };
    if meta.file_type().is_symlink() || meta.is_dir() || meta.len() as usize > maximum {
        return Err(invalid(filename));
    }
    std::fs::read(&path)
        .map(Some)
        .map_err(|_| invalid(filename))
}

/// Decodifica UTF-16LE (con BOM si lo hay), como `StreamReader(Unicode)`.
pub fn decode_utf16le(bytes: &[u8]) -> String {
    let mut units: Vec<u16> = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0;
    if bytes.starts_with(&[0xFF, 0xFE]) {
        i = 2;
    }
    while i + 1 < bytes.len() {
        units.push(u16::from_le_bytes([bytes[i], bytes[i + 1]]));
        i += 2;
    }
    String::from_utf16_lossy(&units)
}

/// Parser de `LegacyReg` (InstallerBackups.cs): lee solo los valores que
/// MacDock respaldó de sus propios cambios dentro de exports antiguos.
pub fn parse_legacy_reg(
    text: &str,
    path: &str,
    names: &[&str],
) -> Result<Vec<(String, Original)>, String> {
    let mut lines = text.lines();
    match lines.next() {
        Some("Windows Registry Editor Version 5.00") => {}
        _ => return Err(invalid("*.reg")),
    }
    let root = format!("HKEY_CURRENT_USER\\{path}");
    let mut results: Vec<(String, Original)> = Vec::new();
    let mut section = false;
    let mut found_root = false;
    let mut iter = lines.peekable();
    while let Some(raw_line) = iter.next() {
        let mut line = raw_line.trim().to_string();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') {
            if !line.ends_with(']') {
                return Err(invalid("*.reg"));
            }
            let key = &line[1..line.len() - 1];
            section = eq_ignore_case(key, &root);
            if !section
                && !key
                    .to_lowercase()
                    .starts_with(&format!("{}\\ ", root.to_lowercase()).replace("\\ ", "\\"))
            {
                // `key.StartsWith(root + "\\", OrdinalIgnoreCase)`
                let prefix = format!("{root}\\");
                if key.len() < prefix.len() || !eq_ignore_case(&key[..prefix.len()], &prefix) {
                    return Err(invalid("*.reg"));
                }
            }
            found_root |= section;
            continue;
        }
        let border = line.find("\"=");
        let name: String = if line.starts_with('"') {
            match border {
                Some(b) if b > 0 => line[1..b].to_string(),
                _ => String::new(),
            }
        } else {
            String::new()
        };
        let mut value: Option<String> = if section && names.iter().any(|n| eq_ignore_case(n, &name))
        {
            border.map(|b| line[b + 2..].to_string())
        } else {
            None
        };
        while line.ends_with('\\') {
            let Some(next) = iter.next() else {
                return Err(invalid("*.reg"));
            };
            let next_trim = next.trim();
            if next_trim.starts_with('[') {
                return Err(invalid("*.reg"));
            }
            line = next_trim.to_string();
            if let Some(v) = &mut value {
                let kept = &v[..v.len().saturating_sub(1)];
                *v = format!("{kept}{line}");
            }
        }
        let Some(value) = value else { continue };
        if results.iter().any(|(n, _)| eq_ignore_case(n, &name)) {
            return Err(invalid("*.reg"));
        }
        let is_tray = eq_ignore_case(path, LEGACY_TRAY);
        if !is_tray
            && value.len() == 14
            && value.get(..6).is_some_and(|p| eq_ignore_case(p, "dword:"))
        {
            let number = u32::from_str_radix(&value[6..], 16).map_err(|_| invalid("*.reg"))?;
            results.push((
                name,
                Original {
                    kind: "DWord",
                    value: RegValue::DWord(number as i32),
                },
            ));
        } else if is_tray && value.get(..4).is_some_and(|p| eq_ignore_case(p, "hex:")) {
            let mut bytes = Vec::new();
            for piece in value[4..].split(',') {
                if piece.len() != 2 {
                    return Err(invalid("*.reg"));
                }
                bytes.push(u8::from_str_radix(piece, 16).map_err(|_| invalid("*.reg"))?);
            }
            if !(8..=256).contains(&bytes.len()) {
                return Err(invalid("*.reg"));
            }
            results.push((
                name,
                Original {
                    kind: "Binary",
                    value: RegValue::Binary(bytes),
                },
            ));
        } else {
            return Err(invalid("*.reg"));
        }
    }
    if !found_root {
        return Err(invalid("*.reg"));
    }
    Ok(results)
}

fn legacy_reg_file(
    directory: &Path,
    filename: &str,
    path: &str,
    names: &[&str],
) -> Result<Option<Vec<(String, Original)>>, String> {
    let Some(bytes) = open_backup(directory, filename, MAX_BACKUP)? else {
        return Ok(None);
    };
    let text = decode_utf16le(&bytes);
    // El original sustituye el nombre de archivo en el mensaje de error;
    // aquí el error ya es genérico de *.reg (diferencia cosmética anotada).
    parse_legacy_reg(&text, path, names).map(Some)
}

// ---------- JSON mínimo para setup-settings-backup.json ----------

#[derive(Clone, Debug, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Num(i64),
    Text(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

struct JsonParser<'a> {
    chars: Vec<char>,
    i: usize,
    src: &'a str,
}

impl<'a> JsonParser<'a> {
    fn new(src: &'a str) -> Self {
        JsonParser {
            chars: src.chars().collect(),
            i: 0,
            src,
        }
    }
    fn ws(&mut self) {
        while matches!(self.chars.get(self.i), Some(c) if c.is_whitespace()) {
            self.i += 1;
        }
    }
    fn peek(&self) -> Option<char> {
        self.chars.get(self.i).copied()
    }
    fn value(&mut self, depth: usize) -> Result<Json, String> {
        if depth > 8 {
            return Err(invalid(INSTALLER_BACKUP));
        }
        self.ws();
        match self.peek().ok_or_else(|| invalid(INSTALLER_BACKUP))? {
            '{' => {
                self.i += 1;
                let mut obj = Vec::new();
                loop {
                    self.ws();
                    if self.peek() == Some('}') {
                        self.i += 1;
                        break;
                    }
                    let Json::Text(key) = self.value(depth + 1)? else {
                        return Err(invalid(INSTALLER_BACKUP));
                    };
                    self.ws();
                    if self.peek() != Some(':') {
                        return Err(invalid(INSTALLER_BACKUP));
                    }
                    self.i += 1;
                    let value = self.value(depth + 1)?;
                    obj.push((key, value));
                    self.ws();
                    match self.peek() {
                        Some(',') => self.i += 1,
                        Some('}') => {
                            self.i += 1;
                            break;
                        }
                        _ => return Err(invalid(INSTALLER_BACKUP)),
                    }
                }
                Ok(Json::Object(obj))
            }
            '[' => {
                self.i += 1;
                let mut arr = Vec::new();
                loop {
                    self.ws();
                    if self.peek() == Some(']') {
                        self.i += 1;
                        break;
                    }
                    arr.push(self.value(depth + 1)?);
                    self.ws();
                    match self.peek() {
                        Some(',') => self.i += 1,
                        Some(']') => {
                            self.i += 1;
                            break;
                        }
                        _ => return Err(invalid(INSTALLER_BACKUP)),
                    }
                }
                Ok(Json::Array(arr))
            }
            '"' => {
                self.i += 1;
                let mut s = String::new();
                loop {
                    let c = self.peek().ok_or_else(|| invalid(INSTALLER_BACKUP))?;
                    self.i += 1;
                    match c {
                        '"' => break,
                        '\\' => {
                            let e = self.peek().ok_or_else(|| invalid(INSTALLER_BACKUP))?;
                            self.i += 1;
                            match e {
                                '"' => s.push('"'),
                                '\\' => s.push('\\'),
                                '/' => s.push('/'),
                                'b' => s.push('\u{0008}'),
                                'f' => s.push('\u{000C}'),
                                'n' => s.push('\n'),
                                'r' => s.push('\r'),
                                't' => s.push('\t'),
                                'u' => {
                                    let hex: String =
                                        self.chars.iter().skip(self.i).take(4).collect();
                                    if hex.len() < 4 {
                                        return Err(invalid(INSTALLER_BACKUP));
                                    }
                                    let code = u32::from_str_radix(&hex, 16)
                                        .map_err(|_| invalid(INSTALLER_BACKUP))?;
                                    self.i += 4;
                                    s.push(char::from_u32(code).unwrap_or('\u{FFFD}'));
                                }
                                _ => return Err(invalid(INSTALLER_BACKUP)),
                            }
                        }
                        _ => s.push(c),
                    }
                }
                Ok(Json::Text(s))
            }
            't' => {
                self.keyword("true")?;
                Ok(Json::Bool(true))
            }
            'f' => {
                self.keyword("false")?;
                Ok(Json::Bool(false))
            }
            'n' => {
                self.keyword("null")?;
                Ok(Json::Null)
            }
            c if c == '-' || c.is_ascii_digit() => {
                let start = self.i;
                if c == '-' {
                    self.i += 1;
                }
                while matches!(self.peek(), Some(d) if d.is_ascii_digit()) {
                    self.i += 1;
                }
                // Number() de LegacySettings solo acepta enteros (int/long):
                // un punto o exponente invalida el respaldo, como allí.
                if matches!(self.peek(), Some('.') | Some('e') | Some('E')) {
                    return Err(invalid(INSTALLER_BACKUP));
                }
                let text: String = self.chars[start..self.i].iter().collect();
                text.parse::<i64>()
                    .map(Json::Num)
                    .map_err(|_| invalid(INSTALLER_BACKUP))
            }
            _ => Err(invalid(INSTALLER_BACKUP)),
        }
    }
    fn keyword(&mut self, word: &str) -> Result<(), String> {
        for expected in word.chars() {
            if self.peek() != Some(expected) {
                return Err(invalid(INSTALLER_BACKUP));
            }
            self.i += 1;
        }
        Ok(())
    }
}

fn json_object_get<'a>(obj: &'a [(String, Json)], key: &str) -> Option<&'a Json> {
    obj.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

fn json_text(value: &Json) -> Result<String, String> {
    match value {
        Json::Text(s) if s.len() <= 4096 && !s.contains('\0') => Ok(s.clone()),
        _ => Err(invalid("texto")),
    }
}

fn json_number(value: &Json, min: i64, max: i64) -> Result<i64, String> {
    match value {
        Json::Num(n) if *n >= min && *n <= max => Ok(*n),
        _ => Err(invalid("entero")),
    }
}

fn read_original_dword(entry: &[(String, Json)]) -> Result<Option<Original>, String> {
    // ReadOriginal con allowed=DWord: existed=false exige value/kind null.
    let existed = match json_object_get(entry, "existed") {
        Some(Json::Bool(b)) => *b,
        _ => return Err(invalid("booleano")),
    };
    if !existed {
        if json_object_get(entry, "value") != Some(&Json::Null)
            || json_object_get(entry, "kind") != Some(&Json::Null)
        {
            return Err(invalid("valor ausente"));
        }
        return Ok(None);
    }
    let kind =
        json_text(json_object_get(entry, "kind").ok_or_else(|| invalid("tipo de registro"))?)?;
    if kind != "DWord" {
        return Err(invalid("tipo de registro"));
    }
    let raw = json_object_get(entry, "value").ok_or_else(|| invalid("entero"))?;
    let n = json_number(raw, i32::MIN as i64, u32::MAX as i64)?;
    Ok(Some(Original {
        kind: "DWord",
        value: RegValue::DWord(n as i32),
    }))
}

/// `InstallerBackups.PrepareInstallerRestore` (solo construye el plan).
pub fn prepare_installer_restore(directory: &Path) -> Result<RestorePlan, String> {
    let mut plan = RestorePlan::default();
    if let Some(bytes) = open_backup(directory, INSTALLER_BACKUP, MAX_BACKUP)? {
        let text = String::from_utf8_lossy(&bytes)
            .trim_start_matches('\u{FEFF}')
            .to_string();
        let mut parser = JsonParser::new(&text);
        let data = parser.value(0)?;
        parser.ws();
        if parser.i != parser.chars.len() {
            return Err(invalid(INSTALLER_BACKUP));
        }
        let entries: Vec<&[(String, Json)]> = match &data {
            Json::Object(obj) => vec![obj.as_slice()],
            Json::Array(items) => {
                if items.len() > 4096 {
                    return Err(invalid(INSTALLER_BACKUP));
                }
                let mut out = Vec::new();
                for item in items {
                    match item {
                        Json::Object(obj) => out.push(obj.as_slice()),
                        _ => return Err(invalid(INSTALLER_BACKUP)),
                    }
                }
                out
            }
            _ => return Err(invalid(INSTALLER_BACKUP)),
        };
        let _ = parser.src;
        if entries.len() != INSTALLED_VALUES.len() {
            return Err(invalid(INSTALLER_BACKUP));
        }
        let mut seen: Vec<usize> = Vec::new();
        let mut by_index: BTreeMap<usize, RestoreItem> = BTreeMap::new();
        for entry in &entries {
            // Shape: exactamente t,path,name,existed,kind,value.
            let fields = ["t", "path", "name", "existed", "kind", "value"];
            if entry.len() != fields.len()
                || !fields.iter().all(|f| json_object_get(entry, f).is_some())
            {
                return Err(invalid("campos JSON"));
            }
            let path_text = json_text(json_object_get(entry, "path").unwrap())?;
            let name_text = json_text(json_object_get(entry, "name").unwrap())?;
            let Some(idx) = INSTALLED_VALUES.iter().position(|x| {
                eq_ignore_case(&x.path(), &path_text) && eq_ignore_case(x.name, &name_text)
            }) else {
                return Err(invalid(INSTALLER_BACKUP));
            };
            let t = json_text(json_object_get(entry, "t").unwrap())?;
            if t != SETUP_FORMAT || seen.contains(&idx) {
                return Err(invalid(INSTALLER_BACKUP));
            }
            seen.push(idx);
            let item = &INSTALLED_VALUES[idx];
            by_index.insert(
                idx,
                RestoreItem {
                    label: format!("Instalación ({})", item.name),
                    path: item.path(),
                    name: item.name.to_string(),
                    original: read_original_dword(entry)?,
                },
            );
        }
        plan.items = by_index.into_values().collect();
        return Ok(plan);
    }

    // Respaldo heredado: exports .reg por grupo (+ bandeja de tareas).
    let legacy_dir = directory.join("respaldo");
    let mut groups: Vec<&str> = Vec::new();
    for item in INSTALLED_VALUES {
        if !groups.contains(&item.group) {
            groups.push(item.group);
        }
    }
    for group in groups {
        let first_path = INSTALLED_VALUES
            .iter()
            .find(|x| x.group == group)
            .unwrap()
            .path();
        let names: Vec<&str> = INSTALLED_VALUES
            .iter()
            .filter(|x| x.group == group)
            .map(|x| x.name)
            .collect();
        let Some(data) =
            legacy_reg_file(&legacy_dir, &format!("{group}.reg"), &first_path, &names)?
        else {
            continue;
        };
        for item in INSTALLED_VALUES.iter().filter(|x| x.group == group) {
            let original = data
                .iter()
                .find(|(n, _)| eq_ignore_case(n, item.name))
                .map(|(_, o)| o.clone());
            plan.items.push(RestoreItem {
                label: format!("Instalación ({})", item.name),
                path: item.path(),
                name: item.name.to_string(),
                original,
            });
        }
    }
    if let Some(data) = legacy_reg_file(&legacy_dir, "stuckrects.reg", LEGACY_TRAY, &["Settings"])?
    {
        if let Some((_, original)) = data.iter().find(|(n, _)| eq_ignore_case(n, "Settings")) {
            plan.items.push(RestoreItem {
                label: "Configuración de la barra de tareas".to_string(),
                path: LEGACY_TRAY.to_string(),
                name: "Settings".to_string(),
                original: Some(original.clone()),
            });
        }
    }
    Ok(plan)
}

fn guid_n() -> String {
    // Guid.NewGuid().ToString("N"): 32 hex. Aleatoriedad suficiente para un
    // sufijo de archivo: tiempo + pid + contador.
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let mut x = t ^ ((std::process::id() as u64) << 32) ^ n.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mut out = String::with_capacity(32);
    for _ in 0..4 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        out.push_str(&format!("{:016x}", x));
    }
    out.chars().take(32).collect()
}

fn move_if_exists(path: &Path) -> bool {
    if path.exists() {
        let dest = PathBuf::from(format!("{}.{}.restaurado", path.display(), guid_n()));
        std::fs::rename(path, dest).is_ok()
    } else {
        false
    }
}

/// `InstallerBackups.ArchiveRestoredBackups`.
pub fn archive_restored_backups(directory: &Path, keep_shell_icons: bool) -> usize {
    let mut moved = 0;
    let mut paths: Vec<PathBuf> = vec![
        directory.join(LEGACY_BACKUP),
        directory.join(WINDOWS_TUNING_BACKUP),
        directory.join(INSTALLER_BACKUP),
    ];
    if !keep_shell_icons {
        paths.push(directory.join(SHELL_ICON_BACKUP));
    }
    if !directory.join(INSTALLER_BACKUP).exists() {
        for name in LEGACY_EXPORTS {
            paths.push(directory.join("respaldo").join(name));
        }
    }
    for p in paths {
        if move_if_exists(&p) {
            moved += 1;
        }
    }
    moved
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utf16le(s: &str) -> Vec<u8> {
        let mut out = vec![0xFF, 0xFE];
        for u in s.encode_utf16() {
            out.extend_from_slice(&u.to_le_bytes());
        }
        out
    }

    #[test]
    fn parse_legacy_reg_dword_and_tray() {
        let text = "Windows Registry Editor Version 5.00\r\n\r\n\
            [HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced]\r\n\
            \"TaskbarAl\"=dword:00000001\r\n\"Otra\"=dword:00000002\r\n";
        let path = INSTALLED_VALUES[3].path();
        let got = parse_legacy_reg(text, &path, &["TaskbarAl"]).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].1.value, RegValue::DWord(1));

        let tray = "Windows Registry Editor Version 5.00\r\n\
            [HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StuckRects3]\r\n\
            \"Settings\"=hex:01,02,03,04,05,06,07,08\r\n";
        let got = parse_legacy_reg(tray, LEGACY_TRAY, &["Settings"]).unwrap();
        assert_eq!(
            got[0].1.value,
            RegValue::Binary(vec![1, 2, 3, 4, 5, 6, 7, 8])
        );
    }

    #[test]
    fn legacy_reg_rejects_bad_files() {
        assert!(parse_legacy_reg("basura", "X", &[]).is_err());
        let no_root = "Windows Registry Editor Version 5.00\r\n[HKLM\\Software]\r\n";
        assert!(parse_legacy_reg(no_root, "Software", &[]).is_err());
    }

    #[test]
    fn prepare_from_legacy_files() {
        let dir = std::env::temp_dir().join(format!("macdock-inst-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let legacy = dir.join("respaldo");
        std::fs::create_dir_all(&legacy).unwrap();
        let advanced = "Windows Registry Editor Version 5.00\r\n\
            [HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced]\r\n\
            \"TaskbarAl\"=dword:00000000\r\n";
        std::fs::write(legacy.join("advanced.reg"), utf16le(advanced)).unwrap();
        let plan = prepare_installer_restore(&dir).unwrap();
        assert_eq!(plan.items.len(), 4);
        assert_eq!(plan.items[0].name, "TaskbarAl");
        assert_eq!(
            plan.items[0].original.as_ref().unwrap().value,
            RegValue::DWord(0)
        );
        assert!(plan.items[1].original.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn prepare_from_json() {
        let dir = std::env::temp_dir().join(format!("macdock-inst-json-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut entries = Vec::new();
        for item in INSTALLED_VALUES {
            entries.push(format!(
                "{{\"t\":\"MacDock.Setup/1\",\"path\":\"{}\",\"name\":\"{}\",\"existed\":true,\"kind\":\"DWord\",\"value\":1}}",
                item.path().replace('\\', "\\\\"),
                item.name
            ));
        }
        let json = format!("[{}]", entries.join(","));
        std::fs::write(dir.join(INSTALLER_BACKUP), json).unwrap();
        let plan = prepare_installer_restore(&dir).unwrap();
        assert_eq!(plan.items.len(), INSTALLED_VALUES.len());
        assert_eq!(plan.items[0].label, "Instalación (AppsUseLightTheme)");
        // Respaldo con conteo incorrecto: inválido.
        std::fs::write(dir.join(INSTALLER_BACKUP), "[]").unwrap();
        assert!(prepare_installer_restore(&dir).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn archive_moves_restored() {
        let dir = std::env::temp_dir().join(format!("macdock-inst-arch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(INSTALLER_BACKUP), "{}").unwrap();
        std::fs::write(dir.join(LEGACY_BACKUP), "{}").unwrap();
        assert_eq!(archive_restored_backups(&dir, false), 2);
        assert!(!dir.join(INSTALLER_BACKUP).exists());
        let restored: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".restaurado"))
            .collect();
        assert_eq!(restored.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
