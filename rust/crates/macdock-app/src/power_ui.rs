//! `PowerActions.cs` en runtime: confirmación modal (Cancelar/Sí por
//! defecto No), antirrebote de 1,5 s y mensaje de fallo sobre el
//! backend real de `macdock-native`. Las pruebas nunca llaman aquí.

use macdock_core::power::{confirm_text, confirm_title, PowerActions, PowerBackend, PowerKind};
use std::cell::RefCell;

struct WindowsBackend;

impl PowerBackend for WindowsBackend {
    fn lock(&mut self) -> bool {
        macdock_native::win32::power_perform(0)
    }
    fn suspend(&mut self) -> bool {
        macdock_native::win32::power_perform(1)
    }
    fn restart(&mut self) -> bool {
        macdock_native::win32::power_perform(2)
    }
    fn shutdown(&mut self) -> bool {
        macdock_native::win32::power_perform(3)
    }
    fn logoff(&mut self) -> bool {
        macdock_native::win32::power_perform(4)
    }
    fn sleep_supported(&self) -> bool {
        macdock_native::sys::sleep_supported()
    }
}

thread_local! {
    static ACTIONS: RefCell<PowerActions<WindowsBackend>> =
        RefCell::new(PowerActions::new(WindowsBackend));
}

pub fn can_suspend() -> bool {
    ACTIONS.with(|a| a.borrow().can_suspend())
}

pub fn request(kind: PowerKind) -> bool {
    ACTIONS.with(|a| {
        a.borrow_mut().request(
            kind,
            &|| crate::anim_engine::now_ms(),
            &|k| macdock_native::win32::message_box_yes_no(confirm_text(k), confirm_title(k)),
            &mut |msg| macdock_native::win32::message_box_warning(msg, "EDRIONYX"),
            &mut || {},
        )
    })
}
