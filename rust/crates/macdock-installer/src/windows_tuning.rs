//! `WindowsPreferences.cs` (WindowsTuning) en seco: tabla de opciones,
//! validación de valores y formato del respaldo
//! `windows-settings-backup.tsv` (cabecera `MacDock.WindowsTuning/1`).
//! Nunca se escribe ningún ajuste real desde aquí.

pub const BACKUP_NAME: &str = "windows-settings-backup.tsv";
pub const HEADER: &str = "MacDock.WindowsTuning/1";
pub const INVALID_BACKUP: &str =
    "El respaldo de Windows no es válido. No se modificó ningún ajuste.";

pub const CPU: usize = 0;
pub const LID: usize = 1;
pub const SAVER: usize = 2;
pub const DIM: usize = 3;
pub const DISPLAY: usize = 4;
pub const SLEEP: usize = 5;
pub const EXTENSIONS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TuningOption {
    pub id: &'static str,
    pub title: &'static str,
    pub note: Option<&'static str>,
    pub group: Option<&'static str>,
    pub setting: Option<&'static str>,
}

const VIDEO: &str = "7516b95f-f776-4464-8c53-06167f40cc99";

/// `WindowsTuning.Options` verbatim (títulos, notas y GUID).
pub const OPTIONS: [TuningOption; 7] = [
    TuningOption {
        id: "processor",
        title: "Procesador máximo",
        note: Some("Limita el rendimiento máximo. El 99 % puede reducir el rendimiento y no garantiza desactivar Turbo Boost."),
        group: Some("54533251-82be-4824-96c1-47b60b740d00"),
        setting: Some("bc5038f7-23e0-4960-96da-33abaf5935ec"),
    },
    TuningOption {
        id: "lid",
        title: "Al cerrar la tapa",
        note: Some("Solo se ofrecen acciones admitidas. Si eliges no hacer nada, el equipo puede seguir activo con la tapa cerrada."),
        group: Some("4f971e89-eebd-4455-a8de-9e59040e7347"),
        setting: Some("5ca83367-6e45-459f-a27b-476b1d01c936"),
    },
    TuningOption {
        id: "saver",
        title: "Umbral de ahorro de energía",
        note: Some("Porcentaje de batería que activa automáticamente el ahorro."),
        group: Some("de830923-a562-41af-a086-e3a2c6bad2da"),
        setting: Some("e69653ca-cf7f-4f05-aa73-cb833fa90ad4"),
    },
    TuningOption {
        id: "dim",
        title: "Atenuar pantalla",
        note: Some("Segundos de inactividad antes de bajar el brillo. 0 desactiva el plazo."),
        group: Some(VIDEO),
        setting: Some("17aaa29b-8b43-4b94-aafe-35f64daaf1ee"),
    },
    TuningOption {
        id: "display",
        title: "Apagar pantalla",
        note: Some("Segundos de inactividad antes de apagar la pantalla. 0 desactiva el plazo."),
        group: Some(VIDEO),
        setting: Some("3c0bc021-c8a8-4e07-a973-6b14cbcb2b7e"),
    },
    TuningOption {
        id: "sleep",
        title: "Suspender",
        note: Some("Segundos de inactividad antes de suspender. 0 desactiva el plazo."),
        group: Some("238c9fa8-0aad-41ed-83f4-97be242c8f20"),
        setting: Some("29f6c1db-86da-48c5-9fdb-f2b67b1f44da"),
    },
    TuningOption {
        id: "extensions",
        title: "Mostrar extensiones de archivos",
        note: Some("Afecta a cómo el Explorador presenta los nombres, no cambia los archivos."),
        group: None,
        setting: None,
    },
];

/// `WindowsTuning.Valid`.
pub fn valid(id: usize, value: Option<u32>) -> bool {
    match value {
        None => id == EXTENSIONS,
        Some(v) => {
            if id == EXTENSIONS {
                v <= 1
            } else if id == LID {
                v <= 3
            } else {
                (id != CPU && id != SAVER) || v <= 100
            }
        }
    }
}

/// `WindowsTuning.Key`: plan\ttipo\tac|dc|user (plan en formato "D").
pub fn backup_key(plan_guid_d: &str, id: usize, battery: bool) -> String {
    let kind = if id == EXTENSIONS {
        "user"
    } else if battery {
        "dc"
    } else {
        "ac"
    };
    format!("{plan_guid_d}\t{}\t{kind}", OPTIONS[id].id)
}

fn is_guid_d(s: &str) -> bool {
    // Guid.TryParseExact "D": 8-4-4-4-12 hex con guiones.
    let parts: Vec<&str> = s.split('-').collect();
    parts.len() == 5
        && [8usize, 4, 4, 4, 12]
            .iter()
            .zip(parts.iter())
            .all(|(len, p)| p.len() == *len && p.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// `WindowsTuning.Load` (texto ya decodificado; el ≤65536 lo aplica el llamador).
pub fn parse_backup(text: &str) -> Result<Vec<(String, Option<u32>)>, String> {
    let invalid = || INVALID_BACKUP.to_string();
    let mut lines = text.lines();
    if lines.next() != Some(HEADER) {
        return Err(invalid());
    }
    let mut out: Vec<(String, Option<u32>)> = Vec::new();
    for line in lines {
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() != 4 || !is_guid_d(parts[0]) {
            return Err(invalid());
        }
        let Some(id) = OPTIONS.iter().position(|o| o.id == parts[1]) else {
            return Err(invalid());
        };
        let battery = parts[2] == "dc";
        let plan_empty = parts[0].eq_ignore_ascii_case("00000000-0000-0000-0000-000000000000");
        let bad = if id == EXTENSIONS {
            !plan_empty || parts[2] != "user"
        } else {
            plan_empty || (!battery && (parts[2] != "ac" || id == SAVER))
        };
        if bad {
            return Err(invalid());
        }
        let value: Option<u32> = if parts[3] == "-" {
            None
        } else {
            // NumberStyles.None: solo dígitos, sin signo ni espacios.
            if parts[3].is_empty() || !parts[3].bytes().all(|b| b.is_ascii_digit()) {
                return Err(invalid());
            }
            Some(parts[3].parse::<u32>().map_err(|_| invalid())?)
        };
        if !valid(id, value) {
            return Err(invalid());
        }
        let key = backup_key(&parts[0].to_lowercase(), id, battery);
        if out.iter().any(|(k, _)| k == &key) {
            return Err(invalid());
        }
        out.push((key, value));
    }
    Ok(out)
}

/// `WindowsTuning.Save` (sin escribir: el llamador persiste con flush).
pub fn serialize_backup(entries: &[(String, Option<u32>)]) -> String {
    let mut text = format!("{HEADER}\r\n");
    for (key, value) in entries {
        let v = value
            .map(|n| n.to_string())
            .unwrap_or_else(|| "-".to_string());
        text.push_str(key);
        text.push('\t');
        text.push_str(&v);
        text.push_str("\r\n");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAN: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";

    #[test]
    fn options_table() {
        assert_eq!(OPTIONS.len(), 7);
        assert_eq!(OPTIONS[CPU].title, "Procesador máximo");
        assert_eq!(
            OPTIONS[DIM].group, OPTIONS[DISPLAY].group,
            "mismo grupo de vídeo"
        );
        assert_eq!(OPTIONS[EXTENSIONS].group, None);
    }

    #[test]
    fn valid_ranges() {
        assert!(valid(EXTENSIONS, None));
        assert!(!valid(CPU, None));
        assert!(valid(EXTENSIONS, Some(1)));
        assert!(!valid(EXTENSIONS, Some(2)));
        assert!(valid(LID, Some(3)));
        assert!(!valid(LID, Some(4)));
        assert!(valid(CPU, Some(100)));
        assert!(!valid(CPU, Some(101)));
        assert!(valid(SAVER, Some(20)));
        assert!(valid(DIM, Some(999_999)), "sin tope: segundos");
    }

    #[test]
    fn backup_roundtrip_and_rejects() {
        let entries = vec![
            (backup_key(PLAN, CPU, false), Some(99)),
            (backup_key(PLAN, SAVER, true), Some(20)),
            (
                backup_key("00000000-0000-0000-0000-000000000000", EXTENSIONS, false),
                Some(1),
            ),
        ];
        let text = serialize_backup(&entries);
        assert!(text.starts_with("MacDock.WindowsTuning/1\r\n"));
        assert_eq!(parse_backup(&text).unwrap(), entries);

        // Saver en AC es inválido (solo DC, como en el original).
        let bad = format!("{HEADER}\n{PLAN}\tsaver\tac\t20\n");
        assert!(parse_backup(&bad).is_err());
        // Valor fuera de rango para CPU.
        let bad = format!("{HEADER}\n{PLAN}\tprocessor\tdc\t120\n");
        assert!(parse_backup(&bad).is_err());
        // Duplicado.
        let dup = format!("{HEADER}\n{PLAN}\tprocessor\tdc\t50\n{PLAN}\tprocessor\tdc\t60\n");
        assert!(parse_backup(&dup).is_err());
        // Cabecera distinta.
        assert!(parse_backup("otra cosa\n").is_err());
        assert_eq!(parse_backup(HEADER).unwrap().len(), 0);
    }
}
