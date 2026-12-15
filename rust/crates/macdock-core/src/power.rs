//! `PowerActions.cs`: única ruta para bloquear/suspender/reiniciar/
//! apagar/cerrar sesión. La confirmación es inyectable (en pruebas se
//! sustituye; nunca se muestran diálogos reales al probar) y el backend
//! de Windows vive en `macdock-native`/`macdock-app`. Nunca ejecutar
//! acciones reales en pruebas.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerKind {
    Lock,
    Suspend,
    Restart,
    Shutdown,
    Logoff,
}

pub fn power_label(kind: PowerKind) -> &'static str {
    match kind {
        PowerKind::Lock => "bloquear la pantalla",
        PowerKind::Suspend => "suspender el equipo",
        PowerKind::Restart => "reiniciar el equipo",
        PowerKind::Shutdown => "apagar el equipo",
        PowerKind::Logoff => "cerrar la sesión",
    }
}

pub fn confirm_title(kind: PowerKind) -> &'static str {
    match kind {
        PowerKind::Restart => "Reiniciar el equipo",
        PowerKind::Shutdown => "Apagar el equipo",
        _ => "Cerrar sesión",
    }
}

pub fn confirm_text(kind: PowerKind) -> &'static str {
    match kind {
        PowerKind::Restart => {
            "Se reiniciará el equipo.\n\nGuarda tu trabajo: Windows pedirá a las aplicaciones abiertas que lo guarden. Si alguna lo impide, Windows mostrará su aviso habitual."
        }
        PowerKind::Shutdown => {
            "Se apagará el equipo.\n\nGuarda tu trabajo: Windows pedirá a las aplicaciones abiertas que lo guarden. Si alguna lo impide, Windows mostrará su aviso habitual."
        }
        _ => "Se cerrará la sesión de Windows.\n\nGuarda tu trabajo antes de continuar.",
    }
}

pub fn needs_confirm(kind: PowerKind) -> bool {
    matches!(
        kind,
        PowerKind::Restart | PowerKind::Shutdown | PowerKind::Logoff
    )
}

pub trait PowerBackend {
    fn lock(&mut self) -> bool;
    fn suspend(&mut self) -> bool;
    fn restart(&mut self) -> bool;
    fn shutdown(&mut self) -> bool;
    fn logoff(&mut self) -> bool;
    fn sleep_supported(&self) -> bool;
}

/// Estado de `PowerActions` (antirrebote de 1,5 s por acción repetida).
pub struct PowerActions<B: PowerBackend> {
    pub backend: B,
    last_kind: Option<PowerKind>,
    last_at_ms: i64,
}

impl<B: PowerBackend> PowerActions<B> {
    pub fn new(backend: B) -> Self {
        PowerActions {
            backend,
            last_kind: None,
            last_at_ms: 0,
        }
    }

    pub fn can_suspend(&self) -> bool {
        self.backend.sleep_supported()
    }

    pub fn request(
        &mut self,
        kind: PowerKind,
        clock_ms: &dyn Fn() -> i64,
        confirm: &dyn Fn(PowerKind) -> bool,
        message: &mut dyn FnMut(&str),
        close_ui: &mut dyn FnMut(),
    ) -> bool {
        let now = clock_ms();
        if self.last_kind == Some(kind) && now - self.last_at_ms < 1500 {
            return false;
        }
        if kind == PowerKind::Suspend && !self.backend.sleep_supported() {
            message(
                "Este equipo no admite suspensión (S3 ni suspensión moderna).\n\n\
                 No se envió la orden para evitar que Windows hiberne o apague el equipo.",
            );
            return false;
        }
        if needs_confirm(kind) && !confirm(kind) {
            return false;
        }
        let started = clock_ms();
        close_ui();
        let mut ok = match kind {
            PowerKind::Lock => self.backend.lock(),
            PowerKind::Suspend => self.backend.suspend(),
            PowerKind::Restart => self.backend.restart(),
            PowerKind::Shutdown => self.backend.shutdown(),
            PowerKind::Logoff => self.backend.logoff(),
        };
        // Si el equipo se suspendió y volvió, la llamada puede dar false
        // tras un tiempo: se considera éxito pasados 1500 ms.
        if kind == PowerKind::Suspend && !ok && clock_ms() - started > 1500 {
            ok = true;
        }
        if !ok {
            message(&format!(
                "No se pudo {}. El equipo no ha cambiado de estado.",
                power_label(kind)
            ));
            return false;
        }
        self.last_kind = Some(kind);
        self.last_at_ms = clock_ms();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[derive(Default)]
    struct Fake {
        calls: Vec<&'static str>,
        result: bool,
        sleep: bool,
    }

    impl PowerBackend for Fake {
        fn lock(&mut self) -> bool {
            self.calls.push("lock");
            self.result
        }
        fn suspend(&mut self) -> bool {
            self.calls.push("suspend");
            self.result
        }
        fn restart(&mut self) -> bool {
            self.calls.push("restart");
            self.result
        }
        fn shutdown(&mut self) -> bool {
            self.calls.push("shutdown");
            self.result
        }
        fn logoff(&mut self) -> bool {
            self.calls.push("logoff");
            self.result
        }
        fn sleep_supported(&self) -> bool {
            self.sleep
        }
    }

    fn run<B: PowerBackend>(
        actions: &mut PowerActions<B>,
        kind: PowerKind,
        now: &Cell<i64>,
        confirm_ok: bool,
        messages: &mut Vec<String>,
    ) -> bool {
        let mut push = |m: &str| messages.push(m.to_string());
        actions.request(kind, &|| now.get(), &|_| confirm_ok, &mut push, &mut || {})
    }

    #[test]
    fn en1_cases() {
        // Una llamada con éxito.
        let now = Cell::new(10_000);
        let mut msgs = Vec::new();
        let mut a = PowerActions::new(Fake {
            result: true,
            sleep: true,
            ..Default::default()
        });
        assert!(run(&mut a, PowerKind::Lock, &now, true, &mut msgs));
        assert_eq!(a.backend.calls, ["lock"]);
        // Doble clic en <1,5 s: no repite.
        assert!(!run(&mut a, PowerKind::Lock, &now, true, &mut msgs));
        assert_eq!(a.backend.calls.len(), 1);
        now.set(12_000);
        assert!(run(&mut a, PowerKind::Lock, &now, true, &mut msgs));
        assert_eq!(a.backend.calls.len(), 2);

        // Cancelar en la confirmación: 0 llamadas al sistema.
        let mut a = PowerActions::new(Fake {
            result: true,
            sleep: true,
            ..Default::default()
        });
        assert!(!run(&mut a, PowerKind::Shutdown, &now, false, &mut msgs));
        assert!(a.backend.calls.is_empty());

        // Sin S3/AoAc: no llama a suspender y avisa.
        let mut a = PowerActions::new(Fake {
            result: true,
            sleep: false,
            ..Default::default()
        });
        assert!(!run(&mut a, PowerKind::Suspend, &now, true, &mut msgs));
        assert!(a.backend.calls.is_empty());
        assert!(msgs.last().unwrap().contains("no admite suspensión"));

        // Fallo del sistema: avisa con la etiqueta exacta.
        let mut a = PowerActions::new(Fake {
            result: false,
            sleep: true,
            ..Default::default()
        });
        assert!(!run(&mut a, PowerKind::Restart, &now, true, &mut msgs));
        assert_eq!(
            msgs.last().unwrap(),
            "No se pudo reiniciar el equipo. El equipo no ha cambiado de estado."
        );
    }

    #[test]
    fn labels_and_texts() {
        assert_eq!(power_label(PowerKind::Logoff), "cerrar la sesión");
        assert_eq!(confirm_title(PowerKind::Restart), "Reiniciar el equipo");
        assert!(confirm_text(PowerKind::Shutdown).contains("apagará el equipo"));
        assert!(!needs_confirm(PowerKind::Lock));
    }
}
