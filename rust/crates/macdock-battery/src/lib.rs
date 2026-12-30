//! Baterías: `BatteryHub.cs` (modelo + escaneo con plazo/dedup),
//! `PeripheralBattery.cs` (estado y anillos: lógica pura),
//! `PnpBatteryProvider.cs` (`Kind`) y `DeviceDrawer.DisplayName`.
//! La lectura PnP en sí (cfgmgr32) vive en `macdock-native`.
//!
//! Los tiempos se manejan en milisegundos (i64) en vez de `DateTime` para
//! poder probar la lógica sin reloj real; los umbrales son los mismos:
//! lectura fresca 5 min, caducada 30 min, retención 24 h.

pub mod gamma;
pub mod pnp;
pub mod popup;
pub mod ring;

use std::collections::HashMap;

pub const SCAN_TIMEOUT_MS: u64 = 2000;

#[derive(Clone, Debug, PartialEq)]
pub struct DeviceBattery {
    pub id: String,
    pub nombre: String,
    pub tipo: String,
    pub porcentaje: Option<i32>,
    pub nivel: Option<String>,
    pub esta_cargando: Option<bool>,
    pub origen: String,
    /// Momento de lectura (ms unix). `DeviceBattery` pone `UtcNow`.
    pub fecha_lectura_ms: i64,
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

impl DeviceBattery {
    pub fn new(
        id: &str,
        nombre: &str,
        tipo: &str,
        porcentaje: Option<i32>,
        nivel: Option<String>,
        cargando: Option<bool>,
        origen: &str,
    ) -> Self {
        Self::at(
            id,
            nombre,
            tipo,
            porcentaje,
            nivel,
            cargando,
            origen,
            now_ms(),
        )
    }

    #[allow(clippy::too_many_arguments)] // espejo del ctor de DeviceBattery
    pub fn at(
        id: &str,
        nombre: &str,
        tipo: &str,
        porcentaje: Option<i32>,
        nivel: Option<String>,
        cargando: Option<bool>,
        origen: &str,
        fecha_lectura_ms: i64,
    ) -> Self {
        DeviceBattery {
            id: id.to_string(),
            nombre: nombre.to_string(),
            tipo: tipo.to_string(),
            porcentaje: porcentaje.map(|p| p.clamp(0, 100)),
            nivel,
            esta_cargando: cargando,
            origen: origen.to_string(),
            fecha_lectura_ms,
        }
    }
}

/// Proveedor de baterías. `scan` devuelve lecturas perezosas porque el
/// hub comprueba el plazo (2 s) *entre* lecturas, como el original.
pub trait BatteryProvider {
    fn name(&self) -> &str;
    fn scan<'a>(&'a self) -> Box<dyn Iterator<Item = DeviceBattery> + 'a>;
}

/// `BatteryHub.Scan`: dedup por id sin distinción de mayúsculas (gana la
/// primera, salvo que la anterior no tuviera porcentaje y la nueva sí),
/// plazo de 2000 ms por proveedor comprobado entre lecturas.
pub fn scan_hub(
    providers: &[&dyn BatteryProvider],
    cancelled: &dyn Fn() -> bool,
    clock_ms: &dyn Fn() -> u64,
    errors: &mut Vec<String>,
) -> Vec<DeviceBattery> {
    // Clave en minúsculas (~OrdinalIgnoreCase para ids ASCII de PnP).
    let mut found: HashMap<String, DeviceBattery> = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    for provider in providers {
        if cancelled() {
            break;
        }
        let started = clock_ms();
        let timed_out = |clock_ms: &dyn Fn() -> u64, started: u64| {
            clock_ms().saturating_sub(started) >= SCAN_TIMEOUT_MS
        };
        let mut iter = provider.scan();
        loop {
            if cancelled() || timed_out(clock_ms, started) {
                break;
            }
            let Some(reading) = iter.next() else { break };
            if cancelled() || timed_out(clock_ms, started) {
                break;
            }
            if reading.id.trim().is_empty() {
                continue;
            }
            let key = reading.id.to_lowercase();
            match found.get(&key) {
                None => {
                    order.push(key.clone());
                    found.insert(key, reading);
                }
                Some(previous) => {
                    if previous.porcentaje.is_none() && reading.porcentaje.is_some() {
                        found.insert(key, reading);
                    }
                }
            }
        }
        if !cancelled() && timed_out(clock_ms, started) {
            errors.push(format!("{}: tiempo de lectura agotado.", provider.name()));
        }
    }
    order.iter().filter_map(|k| found.remove(k)).collect()
}

/// `PnpBatteryProvider.Kind` + `DeviceGlyph` comparten vocabulario.
pub fn device_kind(node_id: &str, name: &str) -> &'static str {
    let label = name.to_lowercase();
    if label.contains("mouse") || label.contains("ratón") {
        "Ratón"
    } else if label.contains("keyboard") || label.contains("teclado") {
        "Teclado"
    } else if label.contains("gamepad")
        || label.contains("xbox")
        || label.contains("dualsense")
        || label.contains("controller")
        || label.contains("mando")
    {
        "Mando"
    } else if label.contains("headphone")
        || label.contains("headset")
        || label.contains("earbuds")
        || label.contains("auricular")
        || node_id.to_lowercase().contains("0000111e")
        || node_id.to_lowercase().contains("0000111f")
    {
        "Auriculares"
    } else {
        "Bluetooth"
    }
}

/// `DeviceDrawer.DisplayName`: quita el sufijo « (Realtek…)» y similares.
pub fn display_name(name: &str) -> String {
    if name.is_empty() || !name.ends_with(')') {
        return name.to_string();
    }
    let chars: Vec<char> = name.chars().collect();
    let mut depth: i32 = 0;
    let mut i = chars.len() - 1;
    while i > 0 {
        if chars[i] == ')' {
            depth += 1;
        } else if chars[i] == '(' {
            depth -= 1;
            if depth == 0 {
                if chars[i - 1] != ' ' {
                    break;
                }
                let tail: String = chars[i + 1..chars.len() - 1]
                    .iter()
                    .collect::<String>()
                    .to_lowercase();
                if tail.contains("realtek")
                    || tail.contains("intel(")
                    || tail.contains("nvidia")
                    || tail.contains("usb audio")
                    || tail.contains("high definition audio")
                    || tail.contains("audio device")
                    || tail.contains("virtual audio")
                    || tail.contains("virtual cable")
                    || tail.contains("audio codec")
                {
                    return chars[..i].iter().collect::<String>().trim_end().to_string();
                }
                break;
            }
        }
        i -= 1;
    }
    name.to_string()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceGlyph {
    Speaker,
    Headset,
    Wifi,
    Keyboard,
    Mouse,
    Device,
    Gamepad,
}

/// `PeripheralState.GlyphFor`.
pub fn glyph_for(glyph_type: &str, name: &str) -> DeviceGlyph {
    let text = format!("{glyph_type} {name}").to_lowercase();
    if text.contains("ratón") || text.contains("mouse") {
        DeviceGlyph::Mouse
    } else if text.contains("teclado") || text.contains("keyboard") {
        DeviceGlyph::Keyboard
    } else if text.contains("auricular")
        || text.contains("headset")
        || text.contains("headphone")
        || text.contains("earbud")
    {
        DeviceGlyph::Headset
    } else if text.contains("mando")
        || text.contains("gamepad")
        || text.contains("controller")
        || text.contains("xbox")
        || text.contains("dualsense")
    {
        DeviceGlyph::Gamepad
    } else if text.contains("altavoz") || text.contains("speaker") || text.contains("audio") {
        DeviceGlyph::Speaker
    } else {
        DeviceGlyph::Device
    }
}

pub const FRESH_MS: i64 = 5 * 60 * 1000;
pub const EXPIRED_MS: i64 = 30 * 60 * 1000;
pub const KEEP_MS: i64 = 24 * 60 * 60 * 1000;

#[derive(Clone, Debug, PartialEq)]
pub struct PeripheralEntry {
    pub id: String,
    pub name: String,
    pub device_type: String,
    pub glyph: DeviceGlyph,
    pub percent: Option<i32>,
    pub charging: Option<bool>,
    pub last_seen_ms: i64,
    pub connected: bool,
}

impl PeripheralEntry {
    pub fn new(id: &str) -> Self {
        PeripheralEntry {
            id: id.to_string(),
            name: String::new(),
            device_type: String::new(),
            glyph: DeviceGlyph::Device,
            percent: None,
            charging: None,
            last_seen_ms: 0,
            connected: false,
        }
    }
    pub fn age(&self, now_ms: i64) -> i64 {
        now_ms - self.last_seen_ms
    }
    pub fn display_percent(&self, now_ms: i64) -> Option<i32> {
        if self.age(now_ms) > EXPIRED_MS {
            None
        } else {
            self.percent
        }
    }
    /// 0 actual, 1 obsoleto, 2 caducado.
    pub fn bucket(&self, now_ms: i64) -> i32 {
        if self.age(now_ms) > EXPIRED_MS {
            2
        } else if !self.connected || self.age(now_ms) > FRESH_MS {
            1
        } else {
            0
        }
    }
    pub fn stale(&self, now_ms: i64) -> bool {
        self.bucket(now_ms) != 0
    }
    /// `PeripheralEntry.StatusText` (textos exactos en español).
    pub fn status_text(&self, now_ms: i64, include_percent: bool) -> String {
        let pct = self.display_percent(now_ms);
        let level = pct.map(|p| format!("{p}%"));
        if !self.connected || self.age(now_ms) > FRESH_MS {
            if self.age(now_ms) > EXPIRED_MS {
                return "Sin lectura".to_string();
            }
            let mut minutes = (self.age(now_ms) / 60_000) as i32;
            if minutes < 1 {
                minutes = 1;
            }
            let prefix = if include_percent {
                level
                    .as_deref()
                    .map(|l| format!("{l} · "))
                    .unwrap_or_default()
            } else {
                String::new()
            };
            return format!("{prefix}Última lectura hace {minutes} min");
        }
        if self.charging == Some(true) {
            let prefix = if include_percent {
                level
                    .as_deref()
                    .map(|l| format!("{l} · "))
                    .unwrap_or_default()
            } else {
                String::new()
            };
            return format!("{prefix}Cargando");
        }
        if !include_percent {
            return "Conectado".to_string();
        }
        level.unwrap_or_else(|| "Sin lectura".to_string())
    }
}

fn main_device(d: &DeviceBattery) -> bool {
    d.id == "isla-sistema"
        || d.tipo == "Equipo"
        || d.nombre.to_lowercase().contains("batería del equipo")
}

/// `PeripheralState`: acumulación de lecturas con firma de repintado.
#[derive(Default, Clone, Debug)]
pub struct PeripheralState {
    pub entries: Vec<PeripheralEntry>,
    signature: String,
}

impl PeripheralState {
    pub fn clear(&mut self) {
        self.entries.clear();
        self.signature.clear();
    }

    pub fn apply(&mut self, readings: &[DeviceBattery], now_ms: i64) {
        let mut seen: Vec<String> = Vec::new();
        for d in readings {
            if d.id.is_empty() || main_device(d) {
                continue;
            }
            let idx = match self
                .entries
                .iter()
                .position(|e| e.id.eq_ignore_ascii_case(&d.id))
            {
                Some(i) => i,
                None => {
                    self.entries.push(PeripheralEntry::new(&d.id));
                    self.entries.len() - 1
                }
            };
            let e = &mut self.entries[idx];
            e.name = display_name(&d.nombre);
            if e.name.is_empty() {
                e.name = "Periférico".to_string();
            }
            e.device_type = d.tipo.clone();
            e.glyph = glyph_for(&d.tipo, &e.name.clone());
            e.percent = d.porcentaje;
            e.charging = d.esta_cargando;
            e.last_seen_ms = now_ms;
            e.connected = true;
            seen.push(d.id.clone());
        }
        for e in self.entries.iter_mut() {
            if !seen.iter().any(|s| s.eq_ignore_ascii_case(&e.id)) {
                e.connected = false;
            }
        }
        let mut i = self.entries.len();
        while i > 0 {
            i -= 1;
            let e = &self.entries[i];
            if !e.connected && now_ms - e.last_seen_ms > KEEP_MS {
                self.entries.remove(i);
            }
        }
        self.signature = self.signature(now_ms);
    }

    fn signature(&self, now_ms: i64) -> String {
        let mut text = String::new();
        for e in &self.entries {
            text.push_str(&e.id);
            text.push(if e.connected { '1' } else { '0' });
            text.push(char::from_digit(e.bucket(now_ms) as u32, 10).unwrap_or('?'));
            text.push('|');
        }
        text
    }

    pub fn needs_repaint(&mut self, now_ms: i64) -> bool {
        let next = self.signature(now_ms);
        if next == self.signature {
            return false;
        }
        self.signature = next;
        true
    }
}

/// RGBA con alfa 255 salvo `Color.Empty` (0,0,0,0) de PaletteChoices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8, pub u8);

pub const PALETTE: [Rgb; 8] = [
    Rgb(255, 46, 158, 91),
    Rgb(255, 31, 143, 143),
    Rgb(255, 47, 127, 209),
    Rgb(255, 110, 124, 212),
    Rgb(255, 158, 116, 202),
    Rgb(255, 212, 92, 146),
    Rgb(255, 210, 105, 30),
    Rgb(255, 169, 135, 0),
];

/// `PeripheralRing.AutoColor`.
pub fn auto_color(percent: Option<i32>, light: bool) -> Rgb {
    let Some(p) = percent else {
        return if light {
            Rgb(255, 120, 120, 128)
        } else {
            Rgb(255, 170, 170, 180)
        };
    };
    if p <= 10 {
        if light {
            Rgb(255, 214, 54, 48)
        } else {
            Rgb(255, 255, 99, 92)
        }
    } else if p <= 20 {
        if light {
            Rgb(255, 176, 105, 0)
        } else {
            Rgb(255, 255, 179, 64)
        }
    } else if light {
        Rgb(255, 28, 132, 76)
    } else {
        Rgb(255, 64, 200, 120)
    }
}

pub fn color_for(entry: &PeripheralEntry, mode: i32, light: bool, now_ms: i64) -> Rgb {
    if (1..=PALETTE.len() as i32).contains(&mode) {
        return PALETTE[(mode - 1) as usize];
    }
    auto_color(entry.display_percent(now_ms), light)
}

fn channel(value: u8) -> f64 {
    let v = value as f64 / 255.0;
    if v <= 0.03928 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

pub fn luminance(c: Rgb) -> f64 {
    0.2126 * channel(c.1) + 0.7152 * channel(c.2) + 0.0722 * channel(c.3)
}

pub fn contrast(first: Rgb, second: Rgb) -> f64 {
    let (mut a, mut b) = (luminance(first), luminance(second));
    if a < b {
        std::mem::swap(&mut a, &mut b);
    }
    (a + 0.05) / (b + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake(&'static str, Vec<DeviceBattery>);
    impl BatteryProvider for Fake {
        fn name(&self) -> &str {
            self.0
        }
        fn scan<'a>(&'a self) -> Box<dyn Iterator<Item = DeviceBattery> + 'a> {
            Box::new(self.1.iter().cloned())
        }
    }

    #[test]
    fn hub_dedups_and_prefers_percent() {
        let p1 = Fake(
            "P1",
            vec![
                DeviceBattery::at("dev1", "A", "Bluetooth", None, None, None, "P1", 0),
                DeviceBattery::at("DEV1", "A", "Bluetooth", Some(80), None, None, "P1", 0),
                DeviceBattery::at("dev2", "B", "Bluetooth", Some(50), None, None, "P1", 0),
                DeviceBattery::at("  ", "X", "Bluetooth", Some(1), None, None, "P1", 0),
            ],
        );
        let mut errors = Vec::new();
        let out = scan_hub(&[&p1], &|| false, &|| 0, &mut errors);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].porcentaje, Some(80));
        assert!(errors.is_empty());
    }

    #[test]
    fn percent_clamped_on_construct() {
        let d = DeviceBattery::at("x", "X", "Bluetooth", Some(150), None, None, "P", 0);
        assert_eq!(d.porcentaje, Some(100));
    }

    #[test]
    fn kind_and_glyph_and_display_name() {
        assert_eq!(device_kind("BTHENUM\\DEV_X", "Ratón Logitech"), "Ratón");
        assert_eq!(device_kind("", "Teclado"), "Teclado");
        assert_eq!(device_kind("x0000111e", "Algo"), "Auriculares");
        assert_eq!(device_kind("", "Altavoz"), "Bluetooth");
        assert_eq!(glyph_for("Ratón", "x"), DeviceGlyph::Mouse);
        assert_eq!(
            glyph_for("Bluetooth", "Auriculares BT"),
            DeviceGlyph::Headset
        );
        assert_eq!(
            display_name("Auriculares (Realtek(R) Audio)"),
            "Auriculares"
        );
        assert_eq!(display_name("Cosa (otra)"), "Cosa (otra)");
        assert_eq!(display_name("Sin paréntesis"), "Sin paréntesis");
    }

    #[test]
    fn entry_status_texts() {
        let mut e = PeripheralEntry::new("d1");
        e.percent = Some(42);
        e.connected = true;
        e.last_seen_ms = 0;
        assert_eq!(e.status_text(60_000, true), "42%");
        assert_eq!(e.status_text(60_000, false), "Conectado");
        e.charging = Some(true);
        assert_eq!(e.status_text(60_000, true), "42% · Cargando");
        e.charging = None;
        assert_eq!(
            e.status_text(10 * 60_000, true),
            "42% · Última lectura hace 10 min"
        );
        assert_eq!(e.status_text(31 * 60_000, true), "Sin lectura");
        assert_eq!(e.bucket(31 * 60_000), 2);
    }

    #[test]
    fn state_apply_and_repaint_signature() {
        let reading = DeviceBattery::at(
            "d1",
            "Ratón (USB Audio)",
            "Ratón",
            Some(66),
            None,
            Some(false),
            "P",
            0,
        );
        let main = DeviceBattery::at(
            "isla-sistema",
            "Equipo",
            "Equipo",
            Some(90),
            None,
            None,
            "P",
            0,
        );
        let mut st = PeripheralState::default();
        st.apply(&[reading.clone(), main], 1000);
        assert_eq!(st.entries.len(), 1);
        assert_eq!(st.entries[0].name, "Ratón");
        assert!(!st.needs_repaint(1000));
        assert!(st.needs_repaint(6 * 60_000));
    }

    #[test]
    fn colors_and_contrast() {
        assert_eq!(auto_color(None, true), Rgb(255, 120, 120, 128));
        assert_eq!(auto_color(Some(5), false), Rgb(255, 255, 99, 92));
        assert_eq!(auto_color(Some(15), true), Rgb(255, 176, 105, 0));
        assert_eq!(auto_color(Some(80), true), Rgb(255, 28, 132, 76));
        let c = contrast(Rgb(255, 255, 255, 255), Rgb(255, 0, 0, 0));
        assert!((c - 21.0).abs() < 0.01, "contraste blanco/negro = {c}");
    }
}
