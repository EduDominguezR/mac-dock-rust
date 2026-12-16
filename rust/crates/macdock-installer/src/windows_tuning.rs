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

/// `WindowsTuning.IBackend`: lo que el motor necesita del sistema.
pub trait TuningBackend {
    fn active_plan(&self) -> String;
    fn unavailable(&self, id: usize, battery: bool) -> Option<String>;
    fn lid_actions(&self, plan: &str) -> i32;
    fn read(&self, plan: &str, id: usize, battery: bool) -> Result<Option<u32>, String>;
    fn write(&self, plan: &str, id: usize, battery: bool, value: Option<u32>)
        -> Result<(), String>;
    fn activate(&self, plan: &str) -> Result<(), String>;
}

const EMPTY_GUID: &str = "00000000-0000-0000-0000-000000000000";

const ERR_UNAVAILABLE: &str = "El ajuste ya no está disponible. Vuelve a abrir la sección.";
const ERR_CHANGED: &str = "El valor cambió en Windows. Vuelve a abrir la sección.";
const ERR_NO_ORIGINAL: &str = "No hay un original para restaurar.";
const ERR_NOT_ADMITTED: &str = "Windows no admite el valor seleccionado.";
const ERR_NOT_CONFIRMED: &str = "Windows no confirmó el valor.";
const ERR_NO_ROLLBACK: &str = "No se confirmó la reversión del cambio. El respaldo se conserva.";
const ERR_PLAN_CHANGED: &str = "El plan activo cambió. Vuelve a abrir la sección.";

/// `WindowsTuning.State`.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub plan: String,
    pub id: usize,
    pub lid_actions: i32,
    pub battery: bool,
    pub can_restore: bool,
    pub value: Option<u32>,
    pub unavailable: Option<String>,
}

/// `WindowsTuning`: lectura/cambio con respaldo TSV y reversión.
pub struct WindowsTuning {
    backend: Box<dyn TuningBackend>,
    backup_path: std::path::PathBuf,
}

impl WindowsTuning {
    pub fn new<B: TuningBackend + 'static>(directory: &std::path::Path, backend: B) -> Self {
        Self {
            backend: Box::new(backend),
            backup_path: directory.join(BACKUP_NAME),
        }
    }

    /// `Load`: respaldo actual; si el fichero no existe, lista vacía.
    pub fn load_backup(&self) -> Result<Vec<(String, Option<u32>)>, String> {
        let bytes = match std::fs::read(&self.backup_path) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e.to_string()),
        };
        if bytes.len() > 65536 {
            return Err(INVALID_BACKUP.to_string());
        }
        let text = std::str::from_utf8(&bytes).map_err(|_| INVALID_BACKUP.to_string())?;
        parse_backup(text)
    }

    /// `Read`: estado de las siete opciones para batería o corriente.
    pub fn read_states(&self, battery_mode: bool) -> Result<Vec<State>, String> {
        let originals = self.load_backup()?;
        let plan = self.backend.active_plan().trim().to_lowercase();
        let mut states = Vec::with_capacity(OPTIONS.len());
        for id in 0..OPTIONS.len() {
            let state_plan = if id == EXTENSIONS {
                EMPTY_GUID.to_string()
            } else {
                plan.clone()
            };
            let battery = id != EXTENSIONS && battery_mode;
            let mut state = State {
                plan: state_plan.clone(),
                id,
                lid_actions: 0,
                battery,
                can_restore: false,
                value: None,
                unavailable: None,
            };
            state.unavailable = if id != EXTENSIONS && plan.is_empty() {
                Some("Windows no informó de un plan activo.".to_string())
            } else {
                self.backend.unavailable(id, battery)
            };
            if state.unavailable.is_some() {
                states.push(state);
                continue;
            }
            state.value = self.backend.read(&state_plan, id, battery)?;
            if (id != EXTENSIONS && state.value.is_none()) || !valid(id, state.value) {
                state.unavailable =
                    Some("Windows no ofrece este valor en el plan o equipo actual.".to_string());
                states.push(state);
                continue;
            }
            if id == LID {
                state.lid_actions = self.backend.lid_actions(&plan);
                if state.lid_actions & 7 == 0 {
                    state.unavailable =
                        Some("Windows no informó de acciones de tapa disponibles.".to_string());
                }
            }
            let key = backup_key(&state_plan, id, battery);
            if let Some((_, original)) = originals.iter().find(|(k, _)| k == &key) {
                state.can_restore = *original != state.value
                    && (id != LID
                        || match original {
                            Some(v) => (state.lid_actions & (1 << *v)) != 0,
                            None => false,
                        });
            }
            states.push(state);
        }
        Ok(states)
    }

    fn ensure_plan(&self, state: &State) -> Result<(), String> {
        if state.id != EXTENSIONS
            && (state.plan.is_empty()
                || self.backend.active_plan().trim().to_lowercase() != state.plan)
        {
            return Err(ERR_PLAN_CHANGED.to_string());
        }
        Ok(())
    }

    /// `Change`: confirma el valor, guarda respaldo y revierte si falla.
    pub fn change(&self, state: &State, value: Option<u32>, restore: bool) -> Result<(), String> {
        let id = state.id;
        let power = id != EXTENSIONS;
        self.ensure_plan(state)?;
        if state.unavailable.is_some() || self.backend.unavailable(id, state.battery).is_some() {
            return Err(ERR_UNAVAILABLE.to_string());
        }
        let current = self.backend.read(&state.plan, id, state.battery)?;
        if current != state.value || !valid(id, current) {
            return Err(ERR_CHANGED.to_string());
        }
        let mut originals = self.load_backup()?;
        let key = backup_key(&state.plan, id, state.battery);
        let value = if restore {
            match originals.iter().find(|(k, _)| k == &key) {
                Some((_, original)) => *original,
                None => return Err(ERR_NO_ORIGINAL.to_string()),
            }
        } else {
            value
        };
        if !valid(id, value) {
            return Err(ERR_NOT_ADMITTED.to_string());
        }
        if !restore && (value.is_none() || (id == LID && value.unwrap_or(0) > 2)) {
            return Err(ERR_NOT_ADMITTED.to_string());
        }
        if id == LID && (self.backend.lid_actions(&state.plan) & (1i32 << value.unwrap_or(0))) == 0
        {
            return Err(ERR_NOT_ADMITTED.to_string());
        }
        if current == value {
            return Ok(());
        }
        if !originals.iter().any(|(k, _)| k == &key) {
            originals.push((key, current));
            self.save_backup(&originals)?;
        }
        self.ensure_plan(state)?;
        self.backend.write(&state.plan, id, state.battery, value)?;
        let apply = (|| -> Result<(), String> {
            self.ensure_plan(state)?;
            if power {
                self.backend.activate(&state.plan)?;
            }
            if self.backend.read(&state.plan, id, state.battery)? != value {
                return Err(ERR_NOT_CONFIRMED.to_string());
            }
            Ok(())
        })();
        if let Err(apply_error) = apply {
            let rollback = (|| -> Result<(), String> {
                if self.backend.read(&state.plan, id, state.battery)? == value {
                    self.backend
                        .write(&state.plan, id, state.battery, current)?;
                    if power && self.backend.active_plan().trim().to_lowercase() == state.plan {
                        self.backend.activate(&state.plan)?;
                    }
                }
                Ok(())
            })();
            if rollback.is_err() {
                return Err(ERR_NO_ROLLBACK.to_string());
            }
            return Err(apply_error);
        }
        Ok(())
    }

    /// `Save`: respaldo TSV temporal + reemplazo atómico, tope 64 KiB.
    fn save_backup(&self, entries: &[(String, Option<u32>)]) -> Result<(), String> {
        use std::io::Write;
        let text = serialize_backup(entries);
        if text.len() > 65536 {
            return Err("El respaldo de Windows superaría su tamaño permitido.".to_string());
        }
        let parent = self
            .backup_path
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."));
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let temp = self.backup_path.with_extension(format!(
            "{}.{}.nuevo",
            std::process::id(),
            next_temp_id()
        ));
        let result = (|| -> Result<(), String> {
            let mut file = std::fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&temp)
                .map_err(|e| e.to_string())?;
            file.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
            file.sync_all().map_err(|e| e.to_string())?;
            drop(file);
            std::fs::rename(&temp, &self.backup_path).map_err(|e| e.to_string())
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&temp);
        }
        result
    }

    /// `PrepareRestore`: restaura los originales y devuelve los errores.
    pub fn restore_backup(&self) -> Result<Vec<String>, String> {
        let originals = self.load_backup()?;
        let mut errors = Vec::new();
        for (key, value) in originals {
            let parts: Vec<&str> = key.split('\t').collect();
            if parts.len() != 3 {
                continue;
            }
            let id = match OPTIONS.iter().position(|o| o.id == parts[1]) {
                Some(id) => id,
                None => continue,
            };
            let plan = parts[0].to_lowercase();
            let battery = parts[2] == "dc";
            let outcome = (|| -> Result<(), String> {
                let current = self.backend.read(&plan, id, battery)?;
                if id != EXTENSIONS && current.is_none() {
                    return Err("El plan o el valor original ya no está disponible.".to_string());
                }
                if current != value {
                    self.backend.write(&plan, id, battery, value)?;
                }
                if id != EXTENSIONS && self.backend.active_plan().trim().to_lowercase() == plan {
                    self.backend.activate(&plan)?;
                }
                if self.backend.read(&plan, id, battery)? != value {
                    return Err("Windows no confirmó la restauración.".to_string());
                }
                Ok(())
            })();
            if let Err(message) = outcome {
                errors.push(format!("{} ({}): {}", OPTIONS[id].title, parts[2], message));
            }
        }
        Ok(errors)
    }
}

fn next_temp_id() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    nanos ^ (n.wrapping_mul(0x9E37_79B9_7F4A_7C15))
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

    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::path::PathBuf;
    use std::rc::Rc;

    #[derive(Default)]
    struct MockState {
        plan: String,
        values: HashMap<(usize, bool), Option<u32>>,
        unavailable: HashMap<(usize, bool), String>,
        lid_actions: i32,
        writes: Vec<(usize, bool, Option<u32>)>,
        activations: Vec<String>,
        fail_write: bool,
        fail_activate: usize,
    }

    struct MockBackend {
        state: Rc<RefCell<MockState>>,
    }

    impl TuningBackend for MockBackend {
        fn active_plan(&self) -> String {
            self.state.borrow().plan.clone()
        }
        fn unavailable(&self, id: usize, battery: bool) -> Option<String> {
            self.state.borrow().unavailable.get(&(id, battery)).cloned()
        }
        fn lid_actions(&self, _plan: &str) -> i32 {
            self.state.borrow().lid_actions
        }
        fn read(&self, _plan: &str, id: usize, battery: bool) -> Result<Option<u32>, String> {
            let st = self.state.borrow();
            Ok(st.values.get(&(id, battery)).cloned().flatten())
        }
        fn write(
            &self,
            _plan: &str,
            id: usize,
            battery: bool,
            value: Option<u32>,
        ) -> Result<(), String> {
            let mut st = self.state.borrow_mut();
            if st.fail_write {
                return Err("write fail".to_string());
            }
            st.writes.push((id, battery, value));
            st.values.insert((id, battery), value);
            Ok(())
        }
        fn activate(&self, plan: &str) -> Result<(), String> {
            let mut st = self.state.borrow_mut();
            if st.fail_activate > 0 {
                st.fail_activate -= 1;
                return Err("activate fail".to_string());
            }
            st.activations.push(plan.to_string());
            st.plan = plan.to_string();
            Ok(())
        }
    }

    fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "macdock-wt-{}-{}",
            std::process::id(),
            next_temp_id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn mock_with_values() -> (Rc<RefCell<MockState>>, WindowsTuning, PathBuf) {
        let dir = temp_dir();
        let mut vals = HashMap::new();
        for battery in [false, true] {
            vals.insert((CPU, battery), Some(99));
            vals.insert((LID, battery), Some(1));
            vals.insert((SAVER, battery), Some(20));
            vals.insert((DIM, battery), Some(60));
            vals.insert((DISPLAY, battery), Some(300));
            vals.insert((SLEEP, battery), Some(0));
            vals.insert((EXTENSIONS, false), Some(1));
        }
        let state = Rc::new(RefCell::new(MockState {
            plan: PLAN.to_string(),
            values: vals,
            unavailable: HashMap::from([(
                (SAVER, false),
                "El umbral automático solo se aplica con batería.".to_string(),
            )]),
            lid_actions: 7,
            ..Default::default()
        }));
        let tuning = WindowsTuning::new(
            &dir,
            MockBackend {
                state: state.clone(),
            },
        );
        (state, tuning, dir)
    }

    #[test]
    fn read_states_availability_and_can_restore() {
        let (state, tuning, dir) = mock_with_values();
        let states = tuning.read_states(false).unwrap();
        assert_eq!(states.len(), 7);
        assert_eq!(states[CPU].plan, PLAN);
        assert_eq!(states[CPU].value, Some(99));
        assert_eq!(states[EXTENSIONS].plan, EMPTY_GUID);
        assert!(states[SAVER].unavailable.is_some());
        assert_eq!(states[LID].lid_actions, 7);
        assert!(!states[CPU].can_restore);

        // Respaldo con original distinto: se puede restaurar.
        let entries = vec![
            (backup_key(PLAN, CPU, false), Some(100)),
            (backup_key(PLAN, LID, false), Some(0)),
        ];
        std::fs::write(dir.join(BACKUP_NAME), serialize_backup(&entries).as_bytes()).unwrap();
        let states = tuning.read_states(false).unwrap();
        assert!(states[CPU].can_restore);
        assert!(states[LID].can_restore);

        // Si la tapa no admite la acción original, no se puede restaurar.
        state.borrow_mut().lid_actions = 6;
        let states = tuning.read_states(false).unwrap();
        assert!(!states[LID].can_restore);

        // Sin acciones de tapa: la opción queda no disponible.
        state.borrow_mut().lid_actions = 0;
        let states = tuning.read_states(false).unwrap();
        assert!(states[LID].unavailable.is_some());

        // Sin plan activo: las de energía no disponibles; extensiones sí.
        state.borrow_mut().plan.clear();
        let states = tuning.read_states(false).unwrap();
        for st in &states[..6] {
            assert_eq!(
                st.unavailable.as_deref(),
                Some("Windows no informó de un plan activo.")
            );
            assert!(st.value.is_none());
        }
        assert_eq!(states[EXTENSIONS].value, Some(1));
        assert!(states[EXTENSIONS].unavailable.is_none());

        // Valor fuera de rango en el sistema: no disponible.
        state.borrow_mut().plan = PLAN.to_string();
        state.borrow_mut().values.insert((CPU, false), Some(101));
        let states = tuning.read_states(false).unwrap();
        assert_eq!(
            states[CPU].unavailable.as_deref(),
            Some("Windows no ofrece este valor en el plan o equipo actual.")
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn change_saves_backup_confirms_and_restores() {
        let (state, tuning, dir) = mock_with_values();
        let before = tuning.read_states(false).unwrap();
        let cpu = before[CPU].clone();
        tuning.change(&cpu, Some(50), false).unwrap();
        assert_eq!(state.borrow().writes.last(), Some(&(CPU, false, Some(50))));
        assert_eq!(state.borrow().activations, vec![PLAN.to_string()]);
        let text = std::fs::read_to_string(dir.join(BACKUP_NAME)).unwrap();
        assert_eq!(
            parse_backup(&text).unwrap(),
            vec![(backup_key(PLAN, CPU, false), Some(99))]
        );
        // Un segundo cambio no pisa el original.
        let after = tuning.read_states(false).unwrap();
        assert_eq!(after[CPU].value, Some(50));
        assert!(after[CPU].can_restore);
        tuning.change(&after[CPU], Some(40), false).unwrap();
        let text = std::fs::read_to_string(dir.join(BACKUP_NAME)).unwrap();
        assert_eq!(
            parse_backup(&text).unwrap(),
            vec![(backup_key(PLAN, CPU, false), Some(99))]
        );

        // Restaurar vuelve al original y desactiva can_restore.
        let current = tuning.read_states(false).unwrap();
        tuning.change(&current[CPU], None, true).unwrap();
        assert_eq!(state.borrow().writes.last(), Some(&(CPU, false, Some(99))));
        let restored = tuning.read_states(false).unwrap();
        assert_eq!(restored[CPU].value, Some(99));
        assert!(!restored[CPU].can_restore);

        // Extensiones: respaldo user con GUID vacío.
        let ext = tuning.read_states(false).unwrap()[EXTENSIONS].clone();
        tuning.change(&ext, Some(0), false).unwrap();
        let keys = parse_backup(&std::fs::read_to_string(dir.join(BACKUP_NAME)).unwrap()).unwrap();
        assert!(keys.contains(&(backup_key(EMPTY_GUID, EXTENSIONS, false), Some(1))));
        let ext = tuning.read_states(false).unwrap()[EXTENSIONS].clone();
        tuning.change(&ext, None, true).unwrap();
        assert_eq!(
            tuning.read_states(false).unwrap()[EXTENSIONS].value,
            Some(1)
        );

        // Cambiar al mismo valor no escribe ni toca el respaldo.
        let cpu = tuning.read_states(false).unwrap()[CPU].clone();
        let writes_before = state.borrow().writes.len();
        tuning.change(&cpu, Some(99), false).unwrap();
        assert_eq!(state.borrow().writes.len(), writes_before);

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn change_rejects_changed_plan_value_and_invalid_inputs() {
        let (state, tuning, dir) = mock_with_values();
        let states = tuning.read_states(false).unwrap();
        let cpu = states[CPU].clone();

        let mut stale_plan = cpu.clone();
        stale_plan.plan = "11111111-2222-3333-4444-555555555555".to_string();
        assert_eq!(
            tuning.change(&stale_plan, Some(50), false).unwrap_err(),
            ERR_PLAN_CHANGED
        );
        // Si el plan activo cambia entre leer y aplicar, se rechaza.
        state.borrow_mut().plan = "11111111-2222-3333-4444-555555555555".to_string();
        assert_eq!(
            tuning.change(&cpu, Some(50), false).unwrap_err(),
            ERR_PLAN_CHANGED
        );
        state.borrow_mut().plan = PLAN.to_string();

        // El valor actual difiere del leído.
        match state.borrow_mut().values.insert((CPU, false), Some(80)) {
            Some(_) => {}
            None => panic!("valor ausente"),
        }
        assert_eq!(
            tuning.change(&cpu, Some(50), false).unwrap_err(),
            ERR_CHANGED
        );
        state.borrow_mut().values.insert((CPU, false), Some(99));

        // Restaurar sin original en respaldo.
        assert_eq!(
            tuning.change(&cpu, None, true).unwrap_err(),
            ERR_NO_ORIGINAL
        );
        // Valores no admitidos.
        assert_eq!(
            tuning.change(&cpu, Some(101), false).unwrap_err(),
            ERR_NOT_ADMITTED
        );
        let lid = states[LID].clone();
        assert_eq!(
            tuning.change(&lid, Some(3), false).unwrap_err(),
            ERR_NOT_ADMITTED
        );
        state.borrow_mut().lid_actions = 3;
        assert_eq!(
            tuning.change(&lid, Some(2), false).unwrap_err(),
            ERR_NOT_ADMITTED
        );
        state.borrow_mut().lid_actions = 7;
        let ext = states[EXTENSIONS].clone();
        assert_eq!(
            tuning.change(&ext, None, false).unwrap_err(),
            ERR_NOT_ADMITTED
        );
        // Opción no disponible.
        let saver = states[SAVER].clone();
        assert_eq!(
            tuning.change(&saver, Some(10), false).unwrap_err(),
            ERR_UNAVAILABLE
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn change_rolls_back_and_preserves_backup() {
        let (state, tuning, dir) = mock_with_values();
        let cpu = tuning.read_states(false).unwrap()[CPU].clone();
        // Falla la activación una vez: revierte al original y confirma.
        state.borrow_mut().fail_activate = 1;
        assert_eq!(
            tuning.change(&cpu, Some(50), false).unwrap_err(),
            "activate fail"
        );
        assert_eq!(state.borrow().values.get(&(CPU, false)), Some(&Some(99)));
        let disk = std::fs::read_to_string(dir.join(BACKUP_NAME)).unwrap();
        assert_eq!(
            parse_backup(&disk).unwrap(),
            vec![(backup_key(PLAN, CPU, false), Some(99))]
        );
        // Falla también la activación de reversión.
        state.borrow_mut().fail_activate = 2;
        assert_eq!(
            tuning.change(&cpu, Some(50), false).unwrap_err(),
            ERR_NO_ROLLBACK
        );
        // Error de escritura directo.
        state.borrow_mut().fail_write = true;
        assert_eq!(
            tuning.change(&cpu, Some(50), false).unwrap_err(),
            "write fail"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn backup_limits_and_restore_backup_errors() {
        let (state, tuning, dir) = mock_with_values();
        let path = dir.join(BACKUP_NAME);
        std::fs::write(&path, "basura\n").unwrap();
        assert_eq!(tuning.load_backup().unwrap_err(), INVALID_BACKUP);
        std::fs::write(&path, vec![b'a'; 65537]).unwrap();
        assert_eq!(tuning.load_backup().unwrap_err(), INVALID_BACKUP);

        let entries = vec![
            (backup_key(PLAN, CPU, false), Some(90)),
            (backup_key(EMPTY_GUID, EXTENSIONS, false), Some(0)),
        ];
        std::fs::write(&path, serialize_backup(&entries)).unwrap();
        assert_eq!(tuning.load_backup().unwrap(), entries);
        assert!(tuning.restore_backup().unwrap().is_empty());
        assert_eq!(state.borrow().values.get(&(CPU, false)), Some(&Some(90)));
        assert_eq!(
            state.borrow().values.get(&(EXTENSIONS, false)),
            Some(&Some(0))
        );

        // Error de escritura en una entrada: se informa con título y tipo.
        let entries = vec![(backup_key(PLAN, CPU, false), Some(90))];
        std::fs::write(&path, serialize_backup(&entries)).unwrap();
        state.borrow_mut().values.insert((CPU, false), Some(50));
        state.borrow_mut().fail_write = true;
        let errors = tuning.restore_backup().unwrap();
        assert_eq!(errors.len(), 1);
        assert!(errors[0].starts_with("Procesador máximo (ac): "));
        let _ = std::fs::remove_dir_all(dir);
    }
}
