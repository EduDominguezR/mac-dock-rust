use super::box_at;
use macdock_battery::{PeripheralEntry, EXPIRED_MS, FRESH_MS};
use macdock_render::canvas::{Canvas, FontKind};

pub(super) const ROWS: usize = 4;
pub(super) const SIZE: (i32, i32) = (264, 306);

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

fn system_reading(system: Option<(i32, bool, bool)>) -> Option<(Option<i32>, bool)> {
    let (percent, charging, present) = system?;
    present.then_some(((0..=100).contains(&percent).then_some(percent), charging))
}

pub(super) fn capacity(system: Option<(i32, bool, bool)>) -> usize {
    ROWS - usize::from(system_reading(system).is_some())
}

fn cell_origin(index: usize) -> (f32, f32) {
    (
        16.0 + (index % 2) as f32 * 116.0,
        72.0 + (index / 2) as f32 * 110.0,
    )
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
    let (muted, track, charge) = if fg & 0xff > 128 {
        (0xffabb1b5, 0xff363c3e, 0xffff7067)
    } else {
        (0xff50565c, 0xffdcdfdf, 0xffa72d28)
    };
    canvas.draw_text(
        "Baterías",
        FontKind::SemiBold,
        16.0 * s,
        box_at(s, 24.0, 21.0, 216.0, 27.0),
        fg,
        false,
    );
    let system = system_reading(system);
    if entries.is_empty() && system.is_none() {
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
    let draw_cell = |index, name: &str, reading: Option<i32>, detail: &str, glyph| {
        let (x, y) = cell_origin(index);
        let ring_x = ((x + 31.0) * s) as i32;
        let ring_y = ((y + 4.0) * s) as i32;
        let diameter = (54.0 * s) as i32;
        canvas.stroke_ellipse(track, 5.0 * s, ring_x, ring_y, diameter, diameter);
        if let Some(percent) = reading.filter(|p| *p > 0) {
            canvas.draw_arc(
                charge,
                5.0 * s,
                ring_x,
                ring_y,
                diameter,
                diameter,
                -90.0,
                (percent as f32 * 3.6).min(359.9),
            );
        }
        if let Some(glyph) = glyph {
            macdock_battery::ring::draw_glyph(
                canvas,
                glyph,
                (x + 45.0) * s,
                (y + 18.0) * s,
                26.0 * s,
                26.0 * s,
                fg,
                2.4 * s,
            );
        } else {
            canvas.stroke_rounded_rect(
                fg,
                2.4 * s,
                box_at(s, x + 47.0, y + 21.0, 22.0, 15.0),
                2.0 * s,
            );
            canvas.fill_rect_f(fg, (x + 43.0) * s, (y + 38.0) * s, 30.0 * s, 2.0 * s);
        }
        let percent = reading
            .map(|p| format!("{p}%"))
            .unwrap_or_else(|| "–".into());
        canvas.draw_text(
            &percent,
            FontKind::SemiBold,
            16.0 * s,
            box_at(s, x, y + 62.0, 116.0, 19.0),
            fg,
            true,
        );
        canvas.draw_text(
            name,
            FontKind::Regular,
            12.0 * s,
            box_at(s, x, y + 81.0, 116.0, 14.0),
            muted,
            true,
        );
        canvas.draw_text(
            detail,
            FontKind::Regular,
            10.0 * s,
            box_at(s, x, y + 95.0, 116.0, 14.0),
            muted,
            true,
        );
    };
    if let Some((percent, charging)) = system {
        let detail = if charging {
            "Cargando"
        } else if percent.is_none() {
            "Sin lectura"
        } else {
            ""
        };
        draw_cell(0, "Este equipo", percent, detail, None);
    }
    let first = usize::from(system.is_some());
    let visible = ROWS - first;
    let offset = offset.min(entries.len().saturating_sub(visible));
    for (index, entry) in entries.iter().skip(offset).take(visible).enumerate() {
        let name = if entry.name.is_empty() {
            &entry.device_type
        } else {
            &entry.name
        };
        let status = status(entry, now);
        let detail = if status.starts_with(|c: char| c.is_ascii_digit()) {
            status.split_once(" · ").map_or("", |(_, tail)| tail)
        } else {
            &status
        };
        draw_cell(
            first + index,
            name,
            entry.display_percent(now),
            detail,
            Some(entry.glyph),
        );
    }
    if entries.len() > visible {
        canvas.draw_text(
            &format!(
                "{}-{} de {} · rueda",
                offset + 1,
                (offset + visible).min(entries.len()),
                entries.len()
            ),
            FontKind::Medium,
            11.0 * s,
            box_at(s, 12.0, 50.0, 240.0, 18.0),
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
        assert_eq!(system_reading(None), None);
        assert_eq!(system_reading(Some((80, true, false))), None);
        assert_eq!(system_reading(Some((-1, false, true))), Some((None, false)));
        assert_eq!(
            system_reading(Some((81, true, true))),
            Some((Some(81), true))
        );
        assert_eq!(cell_origin(0), (16.0, 72.0));
        assert_eq!(cell_origin(1), (132.0, 72.0));
        assert_eq!(cell_origin(2), (16.0, 182.0));
    }
}
