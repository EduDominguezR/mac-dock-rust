//! `PnpBatteryProvider.cs`: lectura de baterías Bluetooth presentes vía
//! cfgmgr32 (a través de `macdock-native`). A diferencia del original
//! (iterador perezoso con `yield`), aquí se materializa la lista; el
//! plazo de 2 s se aplica dentro del barrido, entre dispositivos, y
//! devuelve las lecturas parciales recogidas hasta el límite.

use super::{device_kind, BatteryProvider, DeviceBattery};
use macdock_native::{present_bt_ids, Guid, GuidWithPid};

const NAME: &str = "Bluetooth (PnP)";

#[derive(Default, Clone)]
pub struct PnpBatteryProvider;

fn key(guid: &str, pid: u32) -> GuidWithPid {
    GuidWithPid {
        guid: Guid::parse(guid).expect("GUID fijo"),
        pid,
    }
}

/// Claves de propiedad de PnpBatteryProvider.cs.
pub fn battery_key() -> GuidWithPid {
    key("104EA319-6EE2-4701-BD47-8DDBF425BBE5", 2)
}
pub fn container_key() -> GuidWithPid {
    key("8C7ED206-3F8A-4827-B3AB-AE9E1FAEFC6C", 2)
}
pub fn friendly_name_key() -> GuidWithPid {
    key("A45C254E-DF1C-4EFD-8020-67D146A850E0", 14)
}
pub fn description_key() -> GuidWithPid {
    key("A45C254E-DF1C-4EFD-8020-67D146A850E0", 2)
}

fn read_name(node: u32, key: &GuidWithPid, data: &mut [u8]) -> Option<String> {
    let length = macdock_native::get_devnode_property(node, key, 18, data);
    if length < 2 || !length.is_multiple_of(2) {
        return None;
    }
    let units: Vec<u16> = data[..length]
        .chunks(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    let text = String::from_utf16_lossy(&units)
        .trim_end_matches('\0')
        .trim()
        .to_string();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

fn stable_id(node: u32, id: &str, data: &mut [u8]) -> String {
    if macdock_native::get_devnode_property(node, &container_key(), 13, data) == 16 {
        let container = Guid::from_bytes_le(&data[..16]);
        if !container.is_empty() {
            return format!("container:{}", container.to_string_d());
        }
    }
    format!("pnp:{id}")
}

fn deadline_exceeded(
    start: std::time::Instant,
    now: std::time::Instant,
    limit: std::time::Duration,
) -> bool {
    now.duration_since(start) >= limit
}

// `PnpBatteryProvider.Scan()` materializado: primero los dispositivos
// raíz (`DEV_`), luego el resto con lectura de batería. El barrido se
// corta a los 2 s del hub (`SCAN_TIMEOUT_MS`), entre dispositivos.
pub fn scan_pnp() -> Result<Vec<DeviceBattery>, String> {
    scan_pnp_within(std::time::Duration::from_millis(super::SCAN_TIMEOUT_MS))
}

fn scan_pnp_within(limit: std::time::Duration) -> Result<Vec<DeviceBattery>, String> {
    let started = std::time::Instant::now();
    let mut roots: Vec<(String, String)> = Vec::new();
    let mut readings: Vec<DeviceBattery> = Vec::new();
    let mut data = [0u8; 512];
    for id in present_bt_ids()? {
        if deadline_exceeded(started, std::time::Instant::now(), limit) {
            break;
        }
        let upper = id.to_uppercase();
        if !upper.starts_with("BTHENUM\\")
            && !upper.starts_with("BTHLE\\")
            && !upper.starts_with("BTHLEDEVICE\\")
        {
            continue;
        }
        let Some(node) = macdock_native::locate_devnode(&id) else {
            continue;
        };
        let length = macdock_native::get_devnode_property(node, &battery_key(), 3, &mut data);
        let percent: Option<i32> = if length == 1 && data[0] <= 100 {
            Some(data[0] as i32)
        } else {
            None
        };
        let root = upper.starts_with("BTHENUM\\DEV_") || upper.starts_with("BTHLE\\DEV_");
        if !root && percent.is_none() {
            continue;
        }
        let stable = stable_id(node, &id, &mut data);
        let name = read_name(node, &friendly_name_key(), &mut data)
            .or_else(|| read_name(node, &description_key(), &mut data))
            .unwrap_or_else(|| "Periférico Bluetooth".to_string());
        if root {
            match roots
                .iter_mut()
                .find(|(k, _)| k.eq_ignore_ascii_case(&stable))
            {
                Some(slot) => slot.1 = name.clone(),
                None => roots.push((stable.clone(), name.clone())),
            }
        }
        if let Some(p) = percent {
            if !readings.iter().any(|r| r.id.eq_ignore_ascii_case(&stable)) {
                readings.push(DeviceBattery::new(
                    &stable,
                    &name,
                    device_kind(&id, &name),
                    Some(p),
                    None,
                    None,
                    NAME,
                ));
            }
        }
    }
    let mut out: Vec<DeviceBattery> = Vec::new();
    for (stable, name) in roots {
        let pos = readings
            .iter()
            .position(|r| r.id.eq_ignore_ascii_case(&stable));
        let reading = pos.map(|i| readings.remove(i));
        let tipo = match &reading {
            None => device_kind("", &name).to_string(),
            Some(r) if r.tipo == "Bluetooth" => device_kind("", &name).to_string(),
            Some(r) => r.tipo.clone(),
        };
        out.push(DeviceBattery::new(
            &stable,
            &name,
            &tipo,
            reading.and_then(|r| r.porcentaje),
            None,
            None,
            NAME,
        ));
    }
    out.extend(readings);
    Ok(out)
}

impl BatteryProvider for PnpBatteryProvider {
    fn name(&self) -> &str {
        NAME
    }
    fn scan<'a>(&'a self) -> Box<dyn Iterator<Item = DeviceBattery> + 'a> {
        // Los errores de cfgmgr32 se propagan como lista vacía y se anotan
        // en stderr por el llamador vía `scan_pnp` directo (BatteryHub.Probe).
        match scan_pnp() {
            Ok(readings) => Box::new(readings.into_iter()),
            Err(_) => Box::new(std::iter::empty()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_deadline_boundary() {
        let t0 = std::time::Instant::now();
        let limit = std::time::Duration::from_millis(2000);
        assert!(!deadline_exceeded(
            t0,
            t0 + std::time::Duration::from_millis(1999),
            limit
        ));
        assert!(deadline_exceeded(
            t0,
            t0 + std::time::Duration::from_millis(2000),
            limit
        ));
    }
}
