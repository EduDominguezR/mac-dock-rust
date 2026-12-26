use macdock_native::tray_worker::{Reply, Request, Worker};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Closed,
    Opening,
    Open,
    Closing,
    Unavailable,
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
    deadline: Option<Instant>,
    in_flight: bool,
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
            deadline: None,
            in_flight: false,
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
        if self.worker.as_ref().unwrap().request(request) {
            self.in_flight = true;
            self.observing = desired.is_none();
            self.clicked_during_observation = false;
            self.deadline = Some(Instant::now() + Duration::from_secs(5));
            if let Some(open) = desired {
                self.phase = if open { Phase::Opening } else { Phase::Closing };
            }
        } else {
            self.error = Some("Trabajador de bandeja ocupado".into());
            self.intent = self.window.is_some();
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
            if self.accept(reply) {
                self.submit(Some(self.intent), notify);
            }
        }
        if self.deadline.is_some_and(|d| Instant::now() >= d) {
            self.deadline = None;
            self.error = Some("UI Automation no respondió dentro del plazo".into());
            self.phase = if self.window.is_some() {
                Phase::Open
            } else {
                Phase::Unavailable
            };
            // Keep the worker occupied until it returns; a timeout must never spawn another Invoke.
        }
        if self.observe_pending && !self.in_flight {
            self.observe_pending = false;
            self.submit(None, notify);
        }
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
        self.intent = false;
        self.in_flight = false;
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
}
