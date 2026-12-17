use super::box_at;
use macdock_battery::{PeripheralEntry, EXPIRED_MS, FRESH_MS};
use macdock_render::canvas::{Canvas, FontKind};

pub(super) const ROWS: usize = 4;

fn status(entry: &PeripheralEntry, now: i64) -> String {
    let status = entry.status_text(now, true);
    if entry.connected {
        status
    } else {
        format!("Desconectado · {status}")
    }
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
) {
    canvas.draw_text(
        "Batería de periféricos",
        FontKind::SemiBold,
        16.0 * s,
        box_at(s, 12.0, 7.0, 246.0, 28.0),
        fg,
        true,
    );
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
        let y = 39.0 + index as f32 * 34.0;
        let name = if entry.name.is_empty() {
            &entry.device_type
        } else {
            &entry.name
        };
        canvas.draw_text_named_default(
            name,
            "Segoe UI",
            13.0 * s,
            box_at(s, 14.0, y, 242.0, 18.0),
            fg,
            false,
            false,
            true,
        );
        canvas.draw_text_named_default(
            &status(entry, now),
            "Segoe UI",
            10.5 * s,
            box_at(s, 14.0, y + 16.0, 242.0, 16.0),
            fg,
            false,
            false,
            true,
        );
    }
    if entries.len() > ROWS {
        canvas.draw_text(
            &format!(
                "{}–{} de {} · rueda",
                offset + 1,
                (offset + ROWS).min(entries.len()),
                entries.len()
            ),
            FontKind::Medium,
            11.0 * s,
            box_at(s, 12.0, 175.0, 246.0, 20.0),
            fg,
            true,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battery_distinguishes_no_reading_stale_and_disconnected() {
        let mut entry = PeripheralEntry {
            connected: true,
            ..PeripheralEntry::new("mouse")
        };
        assert_eq!(status(&entry, 0), "Sin lectura");
        entry.percent = Some(74);
        assert_eq!(status(&entry, 0), "74%");
        assert_eq!(next_update(&[entry.clone()], FRESH_MS), Some(1));
        assert!(status(&entry, FRESH_MS + 1).starts_with("74% · Última lectura"));
        entry.connected = false;
        assert_eq!(status(&entry, EXPIRED_MS + 1), "Desconectado · Sin lectura");
        assert_eq!(next_update(&[entry], EXPIRED_MS + 1), None);
    }
}
