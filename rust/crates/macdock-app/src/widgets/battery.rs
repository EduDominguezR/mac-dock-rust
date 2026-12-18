use super::box_at;
use macdock_battery::{PeripheralEntry, EXPIRED_MS, FRESH_MS};
use macdock_render::canvas::{Canvas, FontKind};

pub(super) const ROWS: usize = 4;

fn status(entry: &PeripheralEntry, now: i64) -> String {
    if !entry.connected || entry.age(now) > FRESH_MS {
        let text = entry.status_text(now, true);
        if entry.connected {
            return text;
        }
        return format!("Desconectado · {text}");
    }
    match (entry.percent, entry.charging) {
        (Some(percent), Some(true)) => format!("{percent}% · Cargando"),
        (Some(percent), Some(false)) => format!("{percent}% · Conectado"),
        (Some(percent), None) => format!("{percent}% · Carga no disponible"),
        (None, Some(true)) => "Cargando".into(),
        (None, Some(false)) => "Conectado · Sin lectura".into(),
        (None, None) => "Sin lectura".into(),
    }
}

fn system_line(system: Option<(i32, bool, bool)>) -> Option<String> {
    let (percent, charging, present) = system?;
    if !present || percent < 0 {
        return None;
    }
    Some(if charging {
        format!("Este equipo: {percent}% · Cargando")
    } else {
        format!("Este equipo: {percent}%")
    })
}

pub(super) fn next_update(entries: &[PeripheralEntry], now: i64) -> Option<u32> {
    entries
        .iter()
        .filter_map(|entry| {
            let age = entry.age(now).max(0);
            if age > EXPIRED_MS {
                return None;
            }
            let delay = if !entry.connected || age > FRESH_MS {
                (60_000 - age % 60_000).min(EXPIRED_MS + 1 - age)
            } else {
                FRESH_MS + 1 - age
            };
            Some(delay as u32)
        })
        .min()
}

pub(super) fn draw(
    canvas: &Canvas,
    s: f32,
    entries: &[PeripheralEntry],
    offset: usize,
    now: i64,
    fg: u32,
    system: Option<(i32, bool, bool)>,
) {
    canvas.draw_text(
        "Batería de periféricos",
        FontKind::SemiBold,
        16.0 * s,
        box_at(s, 12.0, 3.0, 246.0, 22.0),
        fg,
        true,
    );
    if let Some(line) = system_line(system) {
        canvas.draw_text(
            &line,
            FontKind::Medium,
            10.5 * s,
            box_at(s, 12.0, 22.0, 246.0, 16.0),
            fg,
            true,
        );
    }
    if entries.is_empty() {
        canvas.draw_text(
            "No hay periféricos detectados",
            FontKind::Regular,
            14.0 * s,
            box_at(s, 10.0, 67.0, 250.0, 66.0),
            fg,
            true,
        );
        return;
    }
    for (index, entry) in entries.iter().skip(offset).take(ROWS).enumerate() {
        let y = 40.0 + index as f32 * 33.0;
        let name = if entry.name.is_empty() {
            &entry.device_type
        } else {
            &entry.name
        };
        canvas.draw_text_named_default(
            name,
            "Segoe UI",
            13.0 * s,
            box_at(s, 14.0, y, 242.0, 17.0),
            fg,
            false,
            false,
            true,
        );
        canvas.draw_text_named_default(
            &status(entry, now),
            "Segoe UI",
            10.5 * s,
            box_at(s, 14.0, y + 15.0, 242.0, 16.0),
            fg,
            false,
            false,
            true,
        );
    }
    if entries.len() > ROWS {
        canvas.draw_text(
            &format!(
                "{}-{} de {} · rueda",
                offset + 1,
                (offset + ROWS).min(entries.len()),
                entries.len()
            ),
            FontKind::Medium,
            11.0 * s,
            box_at(s, 12.0, 172.0, 246.0, 18.0),
            fg,
            true,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make(percent: Option<i32>, charging: Option<bool>) -> PeripheralEntry {
        PeripheralEntry {
            connected: true,
            percent,
            charging,
            ..PeripheralEntry::new("mouse")
        }
    }

    #[test]
    fn battery_distinguishes_reading_charging_unavailable_and_disconnected() {
        let mut entry = make(None, None);
        assert_eq!(status(&entry, 0), "Sin lectura");
        entry = make(Some(74), Some(true));
        assert_eq!(status(&entry, 0), "74% · Cargando");
        assert_eq!(status(&entry, FRESH_MS), "74% · Cargando");
        assert!(status(&entry, FRESH_MS + 1).starts_with("74% · Última lectura"));
        assert_eq!(status(&entry, EXPIRED_MS + 1), "Sin lectura");
        entry.charging = None;
        assert_eq!(status(&entry, 0), "74% · Carga no disponible");
        entry.charging = Some(false);
        assert_eq!(status(&entry, 0), "74% · Conectado");
        entry.charging = Some(true);
        entry.connected = false;
        assert_eq!(status(&entry, EXPIRED_MS + 1), "Desconectado · Sin lectura");
        assert!(!status(&entry, 0).contains("Cargando"));
        assert_eq!(next_update(&[entry], EXPIRED_MS + 1), None);
        let fresh = PeripheralEntry {
            connected: true,
            percent: Some(50),
            charging: Some(true),
            ..PeripheralEntry::new("keyboard")
        };
        assert_eq!(status(&fresh, FRESH_MS), "50% · Cargando");
        assert_eq!(next_update(&[fresh], FRESH_MS), Some(1));
    }

    #[test]
    fn system_battery_is_separate_from_peripherals() {
        assert_eq!(system_line(None), None);
        assert_eq!(system_line(Some((80, true, false))), None);
        assert_eq!(system_line(Some((-1, false, true))), None);
        assert_eq!(
            system_line(Some((85, false, true))).as_deref(),
            Some("Este equipo: 85%")
        );
        assert_eq!(
            system_line(Some((81, true, true))).as_deref(),
            Some("Este equipo: 81% · Cargando")
        );
    }
}
