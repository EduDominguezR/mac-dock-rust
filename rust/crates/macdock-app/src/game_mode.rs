use macdock_core::game_mode::{Detector, Mode, Options, Process, ShellState, Status};
use macdock_native::win32;
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Effects {
    pub active: bool,
    pub static_glass: bool,
    pub pause_updates: bool,
    pub hide_fullscreen: bool,
    pub remove_hooks: bool,
    pub borderless: bool,
}

thread_local! {
    static EFFECTS: Cell<Effects> = const { Cell::new(Effects {
        active: false, static_glass: false, pause_updates: false,
        hide_fullscreen: false, remove_hooks: false, borderless: false,
    }) };
}

pub fn effects() -> Effects {
    EFFECTS.get()
}

#[derive(Default)]
pub struct Runtime {
    detector: Detector,
    reduced: Option<win32::OwnGameScheduling>,
    #[cfg(feature = "test-harness")]
    pub forced_shell: Option<ShellState>,
}

fn process(pid: u32) -> Option<Process> {
    win32::live_process_start(pid).map(|started| Process { pid, started })
}

impl Runtime {
    pub fn update(&mut self, options: &Options, system: bool) -> bool {
        let mut borderless = false;
        let status = if options.mode != Mode::Off && system {
            let shell = match win32::sh_query_user_notification_state() {
                Some(2) => ShellState::Busy,
                Some(3) => ShellState::Exclusive,
                Some(4) => ShellState::Presentation,
                _ => ShellState::Ordinary,
            };
            let alive = self
                .detector
                .tracked
                .is_some_and(|old| process(old.pid) == Some(old));
            let foreground_window = win32::foreground_window();
            borderless = win32::is_borderless_full_monitor(foreground_window);
            let pid = win32::window_process_id(foreground_window);
            let mut candidate = if pid != 0 && pid != std::process::id() {
                process(pid).zip(win32::process_path(pid))
            } else {
                None
            };
            let basename = |path: &str| {
                path.rsplit(['\\', '/'])
                    .next()
                    .unwrap_or_default()
                    .to_owned()
            };
            if !alive && !options.games.is_empty() && shell == ShellState::Ordinary {
                let manual = |name: &str| {
                    let name = name.to_lowercase();
                    options.games.iter().any(|x| x.to_lowercase() == name)
                        && !options.ignore.iter().any(|x| x.to_lowercase() == name)
                };
                if !candidate
                    .as_ref()
                    .is_some_and(|(_, path)| manual(&basename(path)))
                {
                    let listed = win32::process_list().into_iter().find_map(|(id, name)| {
                        if !manual(&name) || id == std::process::id() {
                            return None;
                        }
                        let identity = process(id)?;
                        let image = win32::process_path(id)?;
                        manual(&basename(&image)).then_some((identity, image))
                    });
                    candidate = listed.or(candidate);
                }
            }
            let foreground = candidate.as_ref().map(|(id, path)| (*id, basename(path)));
            self.detector.evaluate(
                options,
                foreground.as_ref().map(|(id, name)| (*id, name.as_str())),
                shell,
                alive,
            )
        } else {
            self.detector = Detector::default();
            Status {
                active: options.mode == Mode::Always,
                exclusive: false,
            }
        };
        #[cfg(feature = "test-harness")]
        let status = if let Some(shell) = self.forced_shell {
            self.detector.evaluate(options, None, shell, false)
        } else {
            status
        };
        let lowered = system && status.active && options.lower_priority;
        if lowered {
            self.reduced
                .get_or_insert_with(win32::OwnGameScheduling::lower);
        } else {
            self.reduced = None;
        }
        let next = Effects {
            active: status.active,
            static_glass: status.active && options.static_glass,
            pause_updates: status.active && options.pause_updates,
            hide_fullscreen: status.exclusive && options.hide_fullscreen,
            remove_hooks: status.active && options.remove_hooks,
            borderless: status.active && borderless,
        };
        EFFECTS.replace(next) != next
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        EFFECTS.set(Effects::default());
    }
}
