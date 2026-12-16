//! `ShellIconRecovery.cs`: respaldo de los iconos azules de carpeta
//! (`carpetas-azules-respaldo.xml`, CLIXML de PowerShell), decisión
//! de recuperación y textos del flujo elevado. Solo lógica pura y
//! lectura del respaldo: ningún test toca el registro real.

use crate::{Original, RegValue};

pub const BACKUP_NAME: &str = "carpetas-azules-respaldo.xml";
pub const ARGUMENT: &str = "--restore-shell-icons";
pub const REQUEST_NAME: &str = "shell-icons-recovery.request";
pub const SHELL_ICONS_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Shell Icons";
pub const NAMES: [&str; 2] = ["3", "4"];
pub const ERR_INVALID: &str = "El respaldo de Carpetas azules no es válido o no está admitido.";
pub const ERR_MISMATCH: &str =
    "Los iconos actuales no coinciden con los modificados por MacDock. No se sobrescribieron.";
pub const ERR_NOT_CONFIRMED: &str =
    "No se confirmó la restauración de Carpetas azules. Se conserva el respaldo.";
pub const ERR_PUBLIC_FOLDER: &str = "No se pudo identificar la carpeta pública de Windows.";
pub const MSG_NO_PENDING: &str = "No hay iconos de Explorer pendientes de restaurar.";
pub const MSG_CONFIRM: &str = "Se restaurarán los dos valores respaldados de los iconos de Explorer. Windows pedirá permiso de administrador. ¿Continuar?";
pub const MSG_DONE: &str = "Se restauraron los iconos de Explorer.";

const CLIXML_NS: &str = "http://schemas.microsoft.com/powershell/2004/04";
const MAX_BACKUP: u64 = 65536;

#[derive(Clone, Debug, PartialEq)]
pub struct Backup {
    pub digest: String,
    pub values: [Option<Original>; 2],
}

fn err_invalid<T>() -> Result<T, String> {
    Err(ERR_INVALID.to_string())
}

// ---------- XML mínimo (CLIXML de Export-Clixml) ----------

#[derive(Debug)]
struct XmlElem {
    ns: String,
    local: String,
    attrs: Vec<(String, String)>,
    children: Vec<XmlElem>,
    text: String,
}

impl XmlElem {
    fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }
    fn is(&self, local: &str) -> bool {
        self.ns == CLIXML_NS && self.local == local
    }
}

struct XmlParser<'a> {
    s: &'a str,
    pos: usize,
}

type NsStack = Vec<(Option<String>, String)>;

fn decode_entities(text: &str) -> Result<String, String> {
    if !text.contains('&') {
        return Ok(text.to_string());
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let semi = rest[i..].find(';').ok_or_else(|| ERR_INVALID.to_string())?;
        let ent = &rest[i + 1..i + semi];
        let ch = match ent {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            _ if ent.starts_with("#x") || ent.starts_with("#X") => {
                let n = u32::from_str_radix(&ent[2..], 16).map_err(|_| ERR_INVALID.to_string())?;
                char::from_u32(n).ok_or_else(|| ERR_INVALID.to_string())?
            }
            _ if ent.starts_with('#') => {
                let n: u32 = ent[1..].parse().map_err(|_| ERR_INVALID.to_string())?;
                char::from_u32(n).ok_or_else(|| ERR_INVALID.to_string())?
            }
            _ => return Err(ERR_INVALID.to_string()),
        };
        out.push(ch);
        rest = &rest[i + semi + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

impl<'a> XmlParser<'a> {
    fn rest(&self) -> &'a str {
        &self.s[self.pos..]
    }

    fn skip_misc(&mut self) -> Result<(), String> {
        loop {
            let r = self.rest().trim_start();
            self.pos = self.s.len() - r.len();
            if r.starts_with("<?") {
                let end = r.find("?>").ok_or_else(|| ERR_INVALID.to_string())?;
                self.pos += end + 2;
            } else if r.starts_with("<!--") {
                let end = r.find("-->").ok_or_else(|| ERR_INVALID.to_string())?;
                self.pos += end + 3;
            } else if r.starts_with("<!") {
                return Err(ERR_INVALID.to_string());
            } else {
                return Ok(());
            }
        }
    }

    fn read_name(&mut self) -> Result<String, String> {
        let start = self.pos;
        while self.pos < self.s.len() {
            let c = self.s.as_bytes()[self.pos] as char;
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | ':') {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == start {
            return Err(ERR_INVALID.to_string());
        }
        Ok(self.s[start..self.pos].to_string())
    }

    fn skip_ws(&mut self) {
        while self.pos < self.s.len() && self.s.as_bytes()[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn parse_element(&mut self, stack: &mut NsStack) -> Result<XmlElem, String> {
        if !self.rest().starts_with('<') || self.rest().starts_with("</") {
            return Err(ERR_INVALID.to_string());
        }
        self.pos += 1;
        let qname = self.read_name()?;
        let mut attrs: Vec<(String, String)> = Vec::new();
        let self_closing;
        loop {
            self.skip_ws();
            if self.rest().starts_with("/>") {
                self.pos += 2;
                self_closing = true;
                break;
            }
            if self.rest().starts_with('>') {
                self.pos += 1;
                self_closing = false;
                break;
            }
            if self.pos >= self.s.len() {
                return Err(ERR_INVALID.to_string());
            }
            let aname = self.read_name()?;
            self.skip_ws();
            if !self.rest().starts_with('=') {
                return Err(ERR_INVALID.to_string());
            }
            self.pos += 1;
            self.skip_ws();
            let quote = self
                .rest()
                .chars()
                .next()
                .filter(|c| *c == '"' || *c == '\'')
                .ok_or_else(|| ERR_INVALID.to_string())?;
            self.pos += 1;
            let vstart = self.pos;
            let vend = self
                .rest()
                .find(quote)
                .ok_or_else(|| ERR_INVALID.to_string())?;
            let raw = &self.s[vstart..vstart + vend];
            self.pos = vstart + vend + 1;
            attrs.push((aname, decode_entities(raw)?));
        }
        // Declaraciones de espacio de nombres de este elemento.
        let pushed_start = stack.len();
        for (n, v) in &attrs {
            if n == "xmlns" {
                stack.push((None, v.clone()));
            } else if let Some(prefix) = n.strip_prefix("xmlns:") {
                stack.push((Some(prefix.to_string()), v.clone()));
            }
        }
        let (ns, local) = resolve_qname(&qname, stack);
        let mut elem = XmlElem {
            ns,
            local,
            attrs,
            children: Vec::new(),
            text: String::new(),
        };
        if !self_closing {
            loop {
                let r = self.rest();
                if r.is_empty() {
                    return Err(ERR_INVALID.to_string());
                }
                if let Some(after) = r.strip_prefix("</") {
                    self.pos += 2;
                    let cname = self.read_name()?;
                    self.skip_ws();
                    if !self.rest().starts_with('>') || cname != qname {
                        return Err(ERR_INVALID.to_string());
                    }
                    self.pos += 1;
                    let _ = after;
                    break;
                } else if r.starts_with("<!--") {
                    let end = r.find("-->").ok_or_else(|| ERR_INVALID.to_string())?;
                    self.pos += end + 3;
                } else if r.starts_with("<?") {
                    let end = r.find("?>").ok_or_else(|| ERR_INVALID.to_string())?;
                    self.pos += end + 2;
                } else if r.starts_with("<!") {
                    return Err(ERR_INVALID.to_string());
                } else if r.starts_with('<') {
                    let child = self.parse_element(stack)?;
                    elem.children.push(child);
                } else {
                    let end = r.find('<').unwrap_or(r.len());
                    let raw = &r[..end];
                    self.pos += end;
                    elem.text.push_str(&decode_entities(raw)?);
                }
            }
        }
        stack.truncate(pushed_start);
        Ok(elem)
    }
}

fn resolve_qname(qname: &str, stack: &NsStack) -> (String, String) {
    let lookup = |prefix: Option<&str>| -> String {
        stack
            .iter()
            .rev()
            .find(|(p, _)| p.as_deref() == prefix)
            .map(|(_, uri)| uri.clone())
            .unwrap_or_default()
    };
    match qname.split_once(':') {
        Some((prefix, local)) => (lookup(Some(prefix)), local.to_string()),
        None => (lookup(None), qname.to_string()),
    }
}

fn parse_xml(text: &str) -> Result<XmlElem, String> {
    let mut p = XmlParser { s: text, pos: 0 };
    p.skip_misc()?;
    let root = p.parse_element(&mut Vec::new())?;
    p.skip_misc()?;
    if p.pos != text.len() {
        return Err(ERR_INVALID.to_string());
    }
    Ok(root)
}

// ---------- Parseo CLIXML (espejo de Parse/Single/Property/Scalar/Absent) ----------

fn single<'a>(node: &'a XmlElem, local: &str) -> Result<&'a XmlElem, String> {
    let mut found = node.children.iter().filter(|c| c.is(local));
    let first = found.next().ok_or_else(|| ERR_INVALID.to_string())?;
    if found.next().is_some() {
        return Err(ERR_INVALID.to_string());
    }
    Ok(first)
}

fn property<'a>(fields: &'a [XmlElem], name: &str) -> Result<&'a XmlElem, String> {
    let mut found = fields.iter().filter(|f| f.attr("N") == Some(name));
    let first = found.next().ok_or_else(|| ERR_INVALID.to_string())?;
    if found.next().is_some() {
        return Err(ERR_INVALID.to_string());
    }
    Ok(first)
}

fn scalar(el: &XmlElem, local: &str) -> Result<String, String> {
    if !el.is(local) || !el.children.is_empty() || el.text.chars().count() > 512 {
        return err_invalid();
    }
    Ok(el.text.clone())
}

fn descendants<'a>(el: &'a XmlElem, out: &mut Vec<&'a XmlElem>) {
    for c in &el.children {
        out.push(c);
        descendants(c, out);
    }
}

fn absent(el: &XmlElem, root: &XmlElem) -> bool {
    let mut target = el;
    if el.is("Nil") {
        return el.children.is_empty() && el.text.is_empty();
    }
    if el.is("Ref") && el.children.is_empty() && el.text.is_empty() {
        let Some(id) = el.attr("RefId") else {
            return false;
        };
        let mut all = Vec::new();
        descendants(root, &mut all);
        let refs: Vec<&&XmlElem> = all
            .iter()
            .filter(|e| e.is("Obj") && e.attr("RefId") == Some(id))
            .collect();
        if refs.len() != 1 {
            return false;
        }
        target = refs[0];
    }
    target.is("Obj")
        && target.attr("RefId").is_some()
        && target.children.iter().all(|c| c.is("TN") || c.is("TNRef"))
        && target.text.chars().all(|c| c.is_whitespace())
}

/// `_xHHHH_` de CLIXML → unidades UTF-16 (`Decode` del juez).
pub fn decode_x(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut units: Vec<u16> = Vec::with_capacity(value.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'_'
            && i + 6 < bytes.len()
            && bytes[i + 1] == b'x'
            && bytes[i + 6] == b'_'
            && bytes[i + 2..i + 6].iter().all(|b| b.is_ascii_hexdigit())
        {
            let hex = std::str::from_utf8(&bytes[i + 2..i + 6]).unwrap_or("0");
            units.push(u16::from_str_radix(hex, 16).unwrap_or(0));
            i += 7;
        } else {
            let ch_len = value[i..].chars().next().map(char::len_utf8).unwrap_or(1);
            for u in value[i..i + ch_len].encode_utf16() {
                units.push(u);
            }
            i += ch_len;
        }
    }
    String::from_utf16_lossy(&units)
}

fn leading_sign_int(text: &str) -> bool {
    let digits = text
        .strip_prefix('+')
        .or_else(|| text.strip_prefix('-'))
        .unwrap_or(text);
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) && text.parse::<i32>().is_ok()
}

/// ¿La ruta de icono es de fijos de Windows? (`TrustedIcon` del juez;
/// `windows_dir`/`system_dir` inyectados para poder probar).
pub fn trusted_icon(icon: &str, expand: bool, windows_dir: &str, system_dir: &str) -> bool {
    if icon.is_empty() {
        return true;
    }
    if icon.chars().any(|c| c.is_control()) {
        return false;
    }
    let Some(split) = icon.rfind(',') else {
        return false;
    };
    if split == 0 || !leading_sign_int(&icon[split + 1..]) {
        return false;
    }
    let mut path = &icon[..split];
    if path.len() > 2 && path.starts_with('"') && path.ends_with('"') {
        path = &path[1..path.len() - 1];
    }
    let win = windows_dir.trim_end_matches('\\');
    let expanded;
    if expand && path.len() > 13 && path[..13].eq_ignore_ascii_case("%SystemRoot%\\") {
        expanded = format!("{}{}", win, &path[12..]);
        path = &expanded;
    }
    if path.eq_ignore_ascii_case(&format!("{win}\\explorer.exe")) {
        return true;
    }
    let sys = system_dir.trim_end_matches('\\');
    ["shell32.dll", "imageres.dll", "moricons.dll"]
        .iter()
        .any(|name| path.eq_ignore_ascii_case(&format!("{sys}\\{name}")))
}

/// Parsea el texto CLIXML del respaldo (sin digest).
pub fn parse_backup(
    text: &str,
    windows_dir: &str,
    system_dir: &str,
) -> Result<[Option<Original>; 2], String> {
    let root = parse_xml(text)?;
    if !root.is("Objs") || root.attr("Version") != Some("1.1.0.1") {
        return err_invalid();
    }
    if root.children.len() != 1 || !root.children[0].is("Obj") {
        return err_invalid();
    }
    let list = single(&root.children[0], "LST")?;
    let entries = &list.children;
    if entries.len() != 2 {
        return err_invalid();
    }
    let mut values: [Option<Original>; 2] = [None, None];
    for (i, entry) in entries.iter().enumerate() {
        if !entry.is("Obj") {
            return err_invalid();
        }
        let ms = single(entry, "MS")?;
        let fields = &ms.children;
        if fields.len() != 4 {
            return err_invalid();
        }
        let name = scalar(property(fields, "Name")?, "S")?;
        let exists = scalar(property(fields, "Exists")?, "B")?;
        let kind_el = property(fields, "Kind")?;
        let value_el = property(fields, "Value")?;
        if name != NAMES[i] {
            return err_invalid();
        }
        if exists == "false" {
            if !absent(kind_el, &root) || !absent(value_el, &root) {
                return err_invalid();
            }
            continue;
        }
        if exists != "true" {
            return err_invalid();
        }
        let kind = scalar(kind_el, "I32")?;
        if kind != "1" && kind != "2" {
            return err_invalid();
        }
        let decoded = decode_x(&scalar(value_el, "S")?);
        if !trusted_icon(&decoded, kind == "2", windows_dir, system_dir) {
            return err_invalid();
        }
        values[i] = Some(Original {
            kind: if kind == "1" {
                "String"
            } else {
                "ExpandString"
            },
            value: RegValue::Text(decoded),
        });
    }
    Ok(values)
}

/// `Read`: guardas de `OpenBackup` + parseo + digest SHA-256/base64.
/// Sin fichero devuelve `Ok(None)`.
pub fn read_backup(
    directory: &str,
    windows_dir: &str,
    system_dir: &str,
) -> Result<Option<Backup>, String> {
    let dir_meta = std::fs::symlink_metadata(directory).map_err(|_| crate::invalid(BACKUP_NAME))?;
    if dir_meta.file_type().is_symlink() {
        return Err(crate::invalid(BACKUP_NAME));
    }
    let path = std::path::Path::new(directory).join(BACKUP_NAME);
    let meta = match std::fs::symlink_metadata(&path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(crate::invalid(BACKUP_NAME)),
    };
    let ft = meta.file_type();
    if ft.is_symlink() || ft.is_dir() || meta.len() > MAX_BACKUP {
        return Err(crate::invalid(BACKUP_NAME));
    }
    let bytes = std::fs::read(&path).map_err(|_| crate::invalid(BACKUP_NAME))?;
    if bytes.len() as u64 > MAX_BACKUP {
        return Err(crate::invalid(BACKUP_NAME));
    }
    let text = String::from_utf8_lossy(&bytes);
    let values = parse_backup(&text, windows_dir, system_dir)?;
    let digest = macdock_native::sys::base64_encode(&macdock_media::sha256::sha256(&bytes));
    Ok(Some(Backup { digest, values }))
}

/// `Original` desde el valor crudo del registro (sin expandir):
/// SZ/EXPAND → texto UTF-16, DWORD → i32 LE, resto → binario.
pub fn original_from_raw(kind: u32, bytes: &[u8]) -> Original {
    match kind {
        1 | 2 => {
            let words: Vec<u16> = bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .take_while(|w| *w != 0)
                .collect();
            Original {
                kind: if kind == 1 { "String" } else { "ExpandString" },
                value: RegValue::Text(String::from_utf16_lossy(&words)),
            }
        }
        4 => {
            let mut b = [0u8; 4];
            b[..bytes.len().min(4)].copy_from_slice(&bytes[..bytes.len().min(4)]);
            Original {
                kind: "DWord",
                value: RegValue::DWord(i32::from_le_bytes(b)),
            }
        }
        _ => Original {
            kind: "Binary",
            value: RegValue::Binary(bytes.to_vec()),
        },
    }
}

/// `LegacySettings.Same`: None==None, tipo igual y valor igual.
pub fn same_original(a: Option<&Original>, b: Option<&Original>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a.kind == b.kind && a.value == b.value,
        _ => false,
    }
}

/// Valor instalado por MacDock (`MacDockIcon` del juez) en la carpeta pública.
pub fn macdock_icon_value(public_dir: &str) -> String {
    let base = public_dir.trim_end_matches('\\');
    format!("{base}\\MacDock\\carpeta-azul.ico,0")
}

/// ¿Los iconos actuales difieren del respaldo y coinciden con los
/// instalados por MacDock? Error si no coinciden con ninguno.
/// (`NeedsRecovery` del juez, con la lectura inyectada.)
pub fn needs_recovery(
    backup: &Backup,
    read: &dyn Fn(&str) -> Option<Original>,
    installed: &Original,
) -> Result<bool, String> {
    let mut needed = false;
    for (i, name) in NAMES.iter().enumerate() {
        let current = read(name);
        if same_original(current.as_ref(), backup.values[i].as_ref()) {
            continue;
        }
        let mismatch = match (&current, &installed.value) {
            (Some(c), RegValue::Text(installed_text)) => {
                c.kind != installed.kind
                    || !matches!(&c.value, RegValue::Text(cur) if cur.eq_ignore_ascii_case(installed_text))
            }
            _ => true,
        };
        if mismatch {
            return Err(ERR_MISMATCH.to_string());
        }
        needed = true;
    }
    Ok(needed)
}

/// Texto del fichero de solicitud elevado: `"<pid>\n<digest>"`.
pub fn request_text(pid: u32, digest: &str) -> String {
    format!("{pid}\n{digest}")
}

/// Parsea la solicitud: PID de solo dígitos (sin signo) y el resto
/// exactamente el digest. Devuelve el PID del solicitante.
pub fn parse_request(text: &str, digest: &str) -> Option<u32> {
    let (first, rest) = text.split_once('\n')?;
    let pid_text = first.trim_end_matches('\r');
    if pid_text.is_empty() || !pid_text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let pid: i32 = pid_text.parse().ok()?;
    if rest != digest {
        return None;
    }
    Some(pid as u32)
}

/// Edad válida de la solicitud: entre 0 y 3 minutos (del juez).
pub fn request_age_ok(modified: std::time::SystemTime, now: std::time::SystemTime) -> bool {
    match now.duration_since(modified) {
        Ok(age) => age <= std::time::Duration::from_secs(180),
        Err(_) => false,
    }
}

/// `Setup.UserRegistration`: el exe vive en la carpeta real de datos.
pub fn user_registration(exe_dir: &str, real_dir: &str) -> bool {
    exe_dir.eq_ignore_ascii_case(real_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIN: &str = r"C:\Windows";
    const SYS: &str = r"C:\Windows\System32";

    fn clixml(entry4_exists: bool) -> String {
        let second = if entry4_exists {
            r#"<Obj><MS><S N="Name">4</S><B N="Exists">true</B><I32 N="Kind">1</I32><S N="Value">C:\Windows\explorer.exe,0</S></MS></Obj>"#
        } else {
            r#"<Obj><MS><S N="Name">4</S><B N="Exists">false</B><Nil N="Kind" /><Nil N="Value" /></MS></Obj>"#
        };
        format!(
            r#"<Objs Version="1.1.0.1" xmlns="http://schemas.microsoft.com/powershell/2004/04"><Obj><LST><Obj><MS><S N="Name">3</S><B N="Exists">true</B><I32 N="Kind">2</I32><S N="Value">%SystemRoot%\system32\imageres.dll,0</S></MS></Obj>{second}</LST></Obj></Objs>"#
        )
    }

    #[test]
    fn parse_backup_values_and_absent() {
        let values = parse_backup(&clixml(true), WIN, SYS).unwrap();
        assert_eq!(values[0].as_ref().unwrap().kind, "ExpandString");
        assert_eq!(
            values[0].as_ref().unwrap().value,
            RegValue::Text(r"%SystemRoot%\system32\imageres.dll,0".to_string())
        );
        assert_eq!(values[1].as_ref().unwrap().kind, "String");

        let values = parse_backup(&clixml(false), WIN, SYS).unwrap();
        assert!(values[0].is_some());
        assert!(values[1].is_none());
    }

    #[test]
    fn parse_backup_rejects() {
        // Versión distinta.
        let bad = clixml(true).replace("1.1.0.1", "9.9");
        assert!(parse_backup(&bad, WIN, SYS).is_err());
        // Icono de DLL de usuario (no confiable).
        let bad = clixml(true).replace(r"C:\Windows\explorer.exe", r"C:\Temp\evil.dll");
        assert!(parse_backup(&bad, WIN, SYS).is_err());
        // Directorio raíz equivocado.
        assert!(parse_backup("<Objs />", WIN, SYS).is_err());
        // XML roto.
        assert!(parse_backup("<Objs", WIN, SYS).is_err());
    }

    #[test]
    fn trusted_icon_rules() {
        assert!(trusted_icon("", false, WIN, SYS));
        assert!(trusted_icon(r"C:\Windows\explorer.exe,-1", false, WIN, SYS));
        assert!(trusted_icon(
            r#""C:\Windows\explorer.exe",0"#,
            false,
            WIN,
            SYS
        ));
        assert!(trusted_icon(
            r"%SystemRoot%\system32\shell32.dll,3",
            true,
            WIN,
            SYS
        ));
        assert!(!trusted_icon(r"%SystemRoot%\evil.dll,0", true, WIN, SYS));
        assert!(!trusted_icon(r"C:\Windows\explorer.exe", false, WIN, SYS));
        assert!(!trusted_icon(
            "C:\\Windows\\explorer.exe, 1",
            false,
            WIN,
            SYS
        ));
        assert!(!trusted_icon(
            "C:\\Windows\\explorer.exe,x",
            false,
            WIN,
            SYS
        ));
    }

    #[test]
    fn decode_x_and_request_helpers() {
        assert_eq!(decode_x(r"A_x0042_C"), "ABC");
        assert_eq!(decode_x("_xD83D__xDE00_"), "\u{1F600}");
        assert_eq!(request_text(42, "abc"), "42\nabc");
        assert_eq!(parse_request("42\nabc", "abc"), Some(42));
        assert_eq!(parse_request("42\r\nabc", "abc"), Some(42));
        assert_eq!(parse_request("-1\nabc", "abc"), None);
        assert_eq!(parse_request(" 42\nabc", "abc"), None);
        assert_eq!(parse_request("42\nxyz", "abc"), None);
        assert_eq!(parse_request("42", "abc"), None);
        let now = std::time::SystemTime::now();
        assert!(request_age_ok(now, now));
        assert!(request_age_ok(
            now - std::time::Duration::from_secs(180),
            now
        ));
        assert!(!request_age_ok(
            now - std::time::Duration::from_secs(181),
            now
        ));
        assert!(!request_age_ok(
            now + std::time::Duration::from_secs(1),
            now
        ));
    }

    #[test]
    fn needs_recovery_decisions() {
        let backup = Backup {
            digest: "d".into(),
            values: [
                Some(Original {
                    kind: "ExpandString",
                    value: RegValue::Text(r"%SystemRoot%\system32\imageres.dll,0".into()),
                }),
                None,
            ],
        };
        let installed = Original {
            kind: "String",
            value: RegValue::Text(macdock_icon_value(r"C:\ProgramData")),
        };
        assert_eq!(
            macdock_icon_value(r"C:\ProgramData\"),
            r"C:\ProgramData\MacDock\carpeta-azul.ico,0"
        );
        // Todo igual al respaldo: no hace falta.
        let read = |name: &str| match name {
            "3" => backup.values[0].clone(),
            _ => None,
        };
        assert_eq!(needs_recovery(&backup, &read, &installed), Ok(false));
        // Valor actual = el instalado por MacDock: hace falta.
        let read2 = |name: &str| match name {
            "3" => Some(installed.clone()),
            _ => None,
        };
        assert_eq!(needs_recovery(&backup, &read2, &installed), Ok(true));
        // Valor ajeno: error sin sobrescribir.
        let read3 = |_name: &str| {
            Some(Original {
                kind: "String",
                value: RegValue::Text("otra cosa".into()),
            })
        };
        assert_eq!(
            needs_recovery(&backup, &read3, &installed),
            Err(ERR_MISMATCH.to_string())
        );
        assert!(user_registration(
            r"C:\Users\x\AppData\Local\MacDock",
            r"c:\users\X\appdata\local\macdock"
        ));
        assert!(!user_registration(
            r"C:\Temp",
            r"C:\Users\x\AppData\Local\MacDock"
        ));
        let raw = original_from_raw(1, &[72, 0, 105, 0, 0, 0]);
        assert_eq!(raw.value, RegValue::Text("Hi".into()));
    }
}
