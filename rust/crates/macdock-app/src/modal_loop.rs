use macdock_native::window::{pump_for, wait_for_message};
use std::cell::RefCell;
use std::ops::ControlFlow;

type DockService = Box<dyn FnMut() -> ControlFlow<(), Option<u32>>>;

thread_local! {
    static DOCK_SERVICE: RefCell<Option<DockService>> = const { RefCell::new(None) };
}

pub(crate) struct DockServiceGuard;

impl DockServiceGuard {
    pub(crate) fn install(service: DockService) -> Self {
        DOCK_SERVICE.with(|slot| {
            let mut slot = slot.borrow_mut();
            assert!(slot.is_none());
            *slot = Some(service);
        });
        Self
    }
}

impl Drop for DockServiceGuard {
    fn drop(&mut self) {
        DOCK_SERVICE.with(|slot| drop(slot.borrow_mut().take()));
    }
}

fn service_plan(timeout: u32) -> ControlFlow<(), u32> {
    DOCK_SERVICE.with(|slot| {
        // A Win32 call in the tick can synchronously dispatch another message.
        let Ok(mut slot) = slot.try_borrow_mut() else {
            return ControlFlow::Continue(timeout);
        };
        match slot.as_mut().map(|service| service()) {
            Some(ControlFlow::Break(())) => ControlFlow::Break(()),
            Some(ControlFlow::Continue(Some(wake))) => ControlFlow::Continue(timeout.min(wake)),
            _ => ControlFlow::Continue(timeout),
        }
    })
}

pub(crate) fn pump(timeout: u32) -> bool {
    let ControlFlow::Continue(timeout) = service_plan(timeout) else {
        return false;
    };
    if wait_for_message(Some(timeout)) {
        pump_for(0, &mut || {});
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dock_deadline_and_yield_apply_only_while_registered() {
        let mut calls = 0;
        let service = DockServiceGuard::install(Box::new(move || {
            calls += 1;
            match calls {
                1 => ControlFlow::Continue(Some(16)),
                2 => ControlFlow::Continue(None),
                _ => ControlFlow::Break(()),
            }
        }));
        assert_eq!(service_plan(250), ControlFlow::Continue(16));
        assert_eq!(service_plan(120), ControlFlow::Continue(120));
        assert_eq!(service_plan(250), ControlFlow::Break(()));
        drop(service);
        assert_eq!(service_plan(250), ControlFlow::Continue(250));
    }
}
