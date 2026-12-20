//! Agrupación de sesiones de Core Audio para el mezclador y la rueda del Dock.
//! Las entradas salen de `audio_sessions`; este módulo es puro y no toca COM.

#[derive(Clone, Debug, PartialEq)]
pub struct AudioRow {
    pub key: String,
    pub name: String,
    pub exe_path: String,
    pub aumid: String,
    pub pids: Vec<u32>,
    pub volume: f32,
    pub muted: bool,
    pub active: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RawSession {
    pub pid: u32,
    pub name: String,
    pub exe_path: String,
    pub aumid: String,
    pub volume: f32,
    pub muted: bool,
    pub active: bool,
}

pub fn group_key(session: &RawSession) -> String {
    let path = session.exe_path.trim().to_ascii_lowercase();
    if !path.is_empty() {
        path
    } else {
        format!("name:{}", session.name.to_ascii_lowercase())
    }
}

pub fn group_sessions(
    sessions: &[RawSession],
    per_session: bool,
    include_system: bool,
    hidden: &[String],
) -> Vec<AudioRow> {
    let hidden: Vec<String> = hidden
        .iter()
        .map(|h| h.trim().to_ascii_lowercase())
        .collect();
    let is_hidden = |name: &str, path: &str| {
        let name = name.to_ascii_lowercase();
        let path = path.to_ascii_lowercase();
        hidden
            .iter()
            .any(|h| h == &name || (!path.is_empty() && h == &path))
    };
    let mut out: Vec<AudioRow> = Vec::new();
    for session in sessions {
        if is_hidden(&session.name, &session.exe_path) {
            continue;
        }
        if session.pid == 0 && !include_system {
            continue;
        }
        let key = if per_session {
            format!("{}#{}", group_key(session), session.pid)
        } else {
            group_key(session)
        };
        if let Some(row) = out.iter_mut().find(|row| row.key == key) {
            let count = row.pids.len() as f32;
            row.volume = (row.volume * count + session.volume) / (count + 1.0);
            row.muted &= session.muted;
            row.active |= session.active;
            if row.aumid.is_empty() && !session.aumid.is_empty() {
                row.aumid = session.aumid.clone();
            }
            if !row.pids.contains(&session.pid) {
                row.pids.push(session.pid);
            }
        } else {
            out.push(AudioRow {
                key,
                name: session.name.clone(),
                exe_path: session.exe_path.clone(),
                aumid: session.aumid.clone(),
                pids: vec![session.pid],
                volume: session.volume,
                muted: session.muted,
                active: session.active,
            });
        }
    }
    out.sort_by(|a, b| {
        b.active
            .cmp(&a.active)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.key.cmp(&b.key))
    });
    out
}

pub fn audio_menu_labels(has_session: bool, muted: bool) -> Vec<&'static str> {
    if !has_session {
        Vec::new()
    } else {
        vec![
            "Volumen…",
            if muted { "Activar sonido" } else { "Silenciar" },
        ]
    }
}

pub fn app_session<'a>(rows: &'a [AudioRow], target: &str) -> Option<&'a AudioRow> {
    let target = target.trim().to_ascii_lowercase();
    rows.iter()
        .find(|row| !row.exe_path.is_empty() && row.exe_path.to_ascii_lowercase() == target)
}

pub fn wheel_step(volume: f32, delta: i32, step_percent: i32) -> f32 {
    if delta == 0 {
        return volume.clamp(0.0, 1.0);
    }
    let step = step_percent.clamp(1, 10) as f32 / 100.0;
    let direction = if delta > 0 { 1.0 } else { -1.0 };
    (volume + direction * step).clamp(0.0, 1.0)
}

pub fn osd_alpha(elapsed_ms: u64, duration_ms: u64) -> u8 {
    if duration_ms == 0 || elapsed_ms >= duration_ms {
        return 0;
    }
    let remain = duration_ms - elapsed_ms;
    let fade = 250u64.min(duration_ms / 4).max(1);
    if remain >= fade {
        255
    } else {
        (remain * 255 / fade) as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(pid: u32, name: &str, path: &str, volume: f32, muted: bool, active: bool) -> RawSession {
        RawSession {
            pid,
            name: name.into(),
            exe_path: path.into(),
            aumid: String::new(),
            volume,
            muted,
            active,
        }
    }

    #[test]
    fn groups_by_path_average_and_orders_active_first() {
        let sessions = vec![
            s(2, "Juego", "C:\\Games\\play.exe", 0.5, true, false),
            s(3, "Juego", "C:\\Games\\play.exe", 0.7, false, true),
            s(4, "Notas", "C:\\Apps\\notes.exe", 0.3, false, false),
            s(0, "Sistema", "", 0.1, false, false),
        ];
        let grouped = group_sessions(&sessions, false, false, &[]);
        assert_eq!(grouped.len(), 2);
        assert_eq!(grouped[0].name, "Juego");
        assert_eq!(grouped[0].pids, vec![2, 3]);
        assert!((grouped[0].volume - 0.6).abs() < 1e-6);
        assert!(!grouped[0].muted && grouped[0].active);
        let separate = group_sessions(&sessions, true, true, &[]);
        assert_eq!(separate.len(), 4);
        let hidden = group_sessions(&sessions, false, true, &["Juego".into()]);
        assert!(hidden.iter().all(|row| row.name != "Juego"));
        assert!(hidden.iter().any(|row| row.name == "Sistema"));
    }

    #[test]
    fn context_menu_entries_require_an_active_app_session() {
        assert!(audio_menu_labels(false, false).is_empty());
        assert_eq!(
            audio_menu_labels(true, false),
            vec!["Volumen…", "Silenciar"]
        );
        assert_eq!(
            audio_menu_labels(true, true),
            vec!["Volumen…", "Activar sonido"]
        );
        let rows = group_sessions(
            &[s(9, "Notas", "C:\\Apps\\notes.exe", 0.2, false, true)],
            false,
            false,
            &[],
        );
        assert_eq!(
            app_session(&rows, "c:\\apps\\notes.exe").map(|r| r.pids.clone()),
            Some(vec![9])
        );
        assert!(app_session(&rows, "C:\\Apps\\otra.exe").is_none());
    }

    #[test]
    fn wheel_steps_clamp_and_osd_fades() {
        assert!((wheel_step(0.90, 120, 5) - 0.95).abs() < 1e-6);
        assert!((wheel_step(0.97, 120, 5) - 1.0).abs() < 1e-6);
        assert_eq!(wheel_step(0.0, -120, 5), 0.0);
        assert!((wheel_step(0.5, 120, 99) - 0.6).abs() < 1e-6);
        assert_eq!(osd_alpha(0, 1500), 255);
        assert_eq!(osd_alpha(1500, 1500), 0);
        assert!(osd_alpha(1400, 1500) < 255);
    }
}
