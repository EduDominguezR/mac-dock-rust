use macdock_native::tray_worker::{monitor_at, visible_overflow_at, Reply, Request, Worker};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Closed,
    Opening,
    Open,
    Closing,
    Unavailable,
    Timeout,
}

pub struct Controller {
    pub phase: Phase,
    pub window: Option<isize>,
    pub error: Option<String>,
    pub monitor: Option<String>,
    pub uia_result: bool,
    pub placement: Option<(macdock_native::Rect, macdock_native::Rect)>,
    pub diagnostics: Vec<String>,
    pub diagnostic: bool,
    id: u64,
    intent: bool,
    anchor: (i32, i32),
    submitted_monitor: isize,
    deadline: Option<Instant>,
    in_flight: bool,
    expired: Option<u64>,
    observe_pending: bool,
    observing: bool,
    clicked_during_observation: bool,
    worker: Option<Worker>,
}

impl Default for Controller {
    fn default() -> Self {
        Self {
            phase: Phase::Closed,
            window: None,
            error: None,
            monitor: None,
            uia_result: false,
            placement: None,
            diagnostics: Vec::new(),
            diagnostic: false,
            id: 0,
            intent: false,
            anchor: (0, 0),
            submitted_monitor: 0,
            deadline: None,
            in_flight: false,
            expired: None,
            observe_pending: false,
            observing: false,
            clicked_during_observation: false,
            worker: None,
        }
    }
}

impl Controller {
    pub fn active(&self) -> bool {
        self.window.is_some() || matches!(self.phase, Phase::Opening | Phase::Closing)
    }

    pub fn wake_ms(&self, now: Instant) -> Option<u64> {
        self.deadline
            .map(|d| d.saturating_duration_since(now).as_millis().max(1) as u64)
    }

    pub fn click(&mut self, anchor: (i32, i32), notify: isize) {
        if !self.in_flight && self.worker.as_ref().is_some_and(Worker::busy) {
            self.error
                .get_or_insert_with(|| "Trabajador de bandeja ocupado".into());
            return;
        }
        if self.anchor != anchor && monitor_at(self.anchor) != monitor_at(anchor) {
            self.window = visible_overflow_at(anchor);
            self.intent = self.window.is_some();
        }
        self.intent = !self.intent;
        self.anchor = anchor;
        self.error = None;
        self.clicked_during_observation |= self.observing;
        if !self.in_flight {
            self.submit(Some(self.intent), notify);
        }
    }

    fn submit(&mut self, desired: Option<bool>, notify: isize) {
        if self.worker.is_none() {
            match Worker::start() {
                Ok(worker) => self.worker = Some(worker),
                Err(error) => {
                    self.error = Some(error.to_string());
                    self.phase = Phase::Unavailable;
                    self.intent = self.window.is_some();
                    return;
                }
            }
        }
        self.id = self.id.wrapping_add(1);
        let request = Request {
            id: self.id,
            anchor: self.anchor,
            desired,
            notify,
            diagnostic: self.diagnostic,
        };
        if self.worker.as_ref().is_some_and(|w| w.request(request)) {
            self.in_flight = true;
            self.submitted_monitor = monitor_at(self.anchor);
            self.observing = desired.is_none();
            self.clicked_during_observation = false;
            self.deadline = Some(Instant::now() + Duration::from_secs(5));
            if let Some(open) = desired {
                self.phase = if open { Phase::Opening } else { Phase::Closing };
            }
        } else {
            self.error = Some("Trabajador de bandeja ocupado".into());
            self.intent = self.window.is_some();
            self.phase = if self.intent {
                Phase::Open
            } else {
                Phase::Unavailable
            };
        }
    }

    fn accept(&mut self, reply: Reply) -> bool {
        if reply.id != self.id {
            return false;
        }
        self.in_flight = false;
        self.deadline = None;
        self.window = reply.window;
        self.monitor = reply.monitor;
        self.uia_result = reply.invoked;
        self.placement = reply.placement;
        self.diagnostics = reply.diagnostics;
        self.error = reply.error;
        if self.observing && !self.clicked_during_observation {
            self.intent = self.window.is_some();
        }
        self.observing = false;
        self.phase = if self.window.is_some() {
            Phase::Open
        } else if self.error.is_some() {
            Phase::Unavailable
        } else {
            Phase::Closed
        };
        if self.error.is_some() {
            self.intent = self.window.is_some();
            return false;
        }
        self.intent != self.window.is_some()
    }

    pub fn pump(&mut self, notify: isize) {
        while let Some(reply) = self.worker.as_ref().and_then(Worker::receive) {
            if self.expired == Some(reply.id) {
                self.expired = None;
                if !self.in_flight {
                    let error = if monitor_at(self.anchor) == self.submitted_monitor {
                        reply.error
                    } else {
                        None
                    };
                    self.recover_after_timeout(visible_overflow_at(self.anchor), error);
                }
                continue;
            }
            let anchor = self.anchor;
            if self.accept_on_monitor(reply, monitor_at(anchor), || visible_overflow_at(anchor)) {
                self.submit(Some(self.intent), notify);
            }
        }
        if self.deadline.is_some_and(|d| Instant::now() >= d) {
            let window = visible_overflow_at(self.anchor);
            self.expire(window);
        }
        if self.observe_pending
            && !self.in_flight
            && !self.worker.as_ref().is_some_and(Worker::busy)
        {
            self.observe_pending = false;
            self.submit(None, notify);
        }
    }

    fn accept_on_monitor(
        &mut self,
        mut reply: Reply,
        monitor: isize,
        visible: impl FnOnce() -> Option<isize>,
    ) -> bool {
        if reply.id != self.id {
            return false;
        }
        if monitor != self.submitted_monitor {
            reply.window = visible();
            reply.monitor = None;
            reply.invoked = false;
            reply.error = None;
            reply.placement = None;
        }
        self.accept(reply)
    }

    fn reconcile_visible(&mut self, window: Option<isize>, without_window: Phase) {
        self.window = window;
        self.intent = window.is_some();
        self.phase = if self.intent {
            Phase::Open
        } else {
            without_window
        };
    }

    fn recover_after_timeout(&mut self, window: Option<isize>, error: Option<String>) {
        self.error = if window.is_some() { None } else { error };
        let without_window = if self.error.is_some() {
            Phase::Unavailable
        } else {
            Phase::Closed
        };
        self.reconcile_visible(window, without_window);
    }

    fn expire(&mut self, window: Option<isize>) {
        self.expired = Some(self.id);
        self.id = self.id.wrapping_add(1);
        if let Some(worker) = &self.worker {
            worker.invalidate(self.id);
        }
        self.deadline = None;
        self.in_flight = false;
        self.observing = false;
        self.error = Some("UI Automation no respondió dentro del plazo".into());
        self.reconcile_visible(window, Phase::Timeout);
    }

    pub fn event(&mut self, event: u32, hwnd: isize, notify: isize) {
        if self.id == 0 || !matches!(event, 3 | 0x8002 | 0x8003) {
            return;
        }
        if hwnd == 0
            || (Some(hwnd) != self.window
                && !macdock_native::tray_worker::overflow_class(
                    &macdock_native::win32::class_name(hwnd),
                ))
        {
            return;
        }
        self.observe_pending = true;
        self.pump(notify);
    }

    pub fn invalidate(&mut self) {
        self.id = self.id.wrapping_add(1);
        if let Some(worker) = &self.worker {
            worker.invalidate(self.id);
        }
        self.phase = Phase::Closed;
        self.window = None;
        self.error = None;
        self.intent = false;
        self.in_flight = false;
        self.expired = None;
        self.deadline = None;
        self.observe_pending = false;
        self.observing = false;
        self.clicked_during_observation = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reply(id: u64, window: Option<isize>, error: Option<&str>) -> Reply {
        Reply {
            id,
            window,
            error: error.map(str::to_owned),
            monitor: None,
            invoked: true,
            placement: None,
            diagnostics: Vec::new(),
        }
    }

    #[test]
    fn timeout_preserves_visibility_and_discards_obsolete_generation() {
        let mut state = Controller::default();
        for round in 0..300 {
            state.id = round * 4 + 1;
            let old_id = state.id;
            state.in_flight = true;
            state.phase = Phase::Opening;
            state.deadline = Some(Instant::now());
            let visible = (round % 2 == 0).then_some(7);
            state.expire(visible);
            assert_ne!(state.id, old_id);
            assert!(!state.in_flight && state.deadline.is_none());
            assert_eq!(state.window, visible);
            assert_eq!(state.active(), visible.is_some());
            assert!(state.error.is_some());
            assert_eq!(
                state.phase,
                if visible.is_some() {
                    Phase::Open
                } else {
                    Phase::Timeout
                }
            );
            assert!(!state.accept(reply(old_id, None, None)));
            assert_eq!(state.window, visible);
            state.recover_after_timeout(None, Some("proveedor no disponible".into()));
            assert_eq!(state.phase, Phase::Unavailable);
            state.recover_after_timeout(visible, None);
            assert!(state.error.is_none());
            assert_eq!(
                state.phase,
                if visible.is_some() {
                    Phase::Open
                } else {
                    Phase::Closed
                }
            );
            state.invalidate();
            assert_eq!(state.phase, Phase::Closed);
            assert_eq!(state.expired, None);
            assert!(!state.accept(reply(old_id, Some(7), None)));
        }
    }

    #[test]
    fn coalesces_intent_and_rejects_old_generations_over_300_rounds() {
        let mut state = Controller::default();
        for _ in 0..300 {
            state.id += 1;
            state.intent = true;
            state.in_flight = true;
            state.phase = Phase::Opening;
            state.click((10, 10), 0);
            assert!(!state.intent);
            assert!(state.accept(reply(state.id, Some(7), None)));
            assert!(state.active());
            state.phase = Phase::Closing;
            assert!(!state.accept(reply(state.id, None, None)));
            assert_eq!(state.phase, Phase::Closed);
            state.phase = Phase::Closing;
            state.in_flight = true;
            state.click((10, 10), 0);
            assert!(state.accept(reply(state.id, None, None)));
            assert!(state.intent);
            let old = state.id;
            state.invalidate();
            assert!(!state.accept(reply(old, Some(8), None)));
            assert!(!state.active());
        }
    }
    #[test]
    fn failed_close_preserves_visible_state() {
        let mut state = Controller {
            id: 1,
            ..Default::default()
        };
        assert!(!state.accept(reply(1, Some(5), Some("fallo"))));
        assert_eq!(state.phase, Phase::Open);
        assert!(state.active());
        assert!(!state.accept(reply(1, None, Some("ausente"))));
        assert_eq!(state.phase, Phase::Unavailable);
    }

    #[test]
    fn reply_from_previous_monitor_cannot_override_new_intent() {
        for id in 1..=300 {
            let mut state = Controller {
                id,
                submitted_monitor: 1,
                phase: Phase::Opening,
                in_flight: true,
                intent: true,
                ..Default::default()
            };
            assert!(state.accept_on_monitor(reply(id, Some(7), Some("fallo anterior")), 2, || None));
            assert_eq!(state.window, None);
            assert!(state.intent);
            assert!(!state.in_flight);
            assert!(state.error.is_none());
            assert!(
                !state.accept_on_monitor(reply(id - 1, Some(7), None), 2, || {
                    panic!("una respuesta obsoleta no debe consultar ventanas")
                })
            );
        }
    }
}
