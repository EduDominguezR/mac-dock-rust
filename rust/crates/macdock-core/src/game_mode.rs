#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    Off,
    #[default]
    Auto,
    Always,
}

impl Mode {
    pub fn from_index(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::Off),
            1 => Some(Self::Auto),
            2 => Some(Self::Always),
            _ => None,
        }
    }

    pub fn index(self) -> i32 {
        match self {
            Self::Off => 0,
            Self::Auto => 1,
            Self::Always => 2,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    pub mode: Mode,
    pub static_glass: bool,
    pub pause_updates: bool,
    pub hide_fullscreen: bool,
    pub remove_hooks: bool,
    pub lower_priority: bool,
    pub games: Vec<String>,
    pub ignore: Vec<String>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            mode: Mode::Auto,
            static_glass: true,
            pause_updates: true,
            hide_fullscreen: true,
            remove_hooks: true,
            lower_priority: true,
            games: Vec::new(),
            ignore: Vec::new(),
        }
    }
}

pub fn executable_names(text: &str) -> Vec<String> {
    let mut names = Vec::<String>::new();
    for name in text.split(';').map(str::trim) {
        if name.len() <= 260
            && !name.contains(['\\', '/', ':', '=', '\r', '\n', '\0'])
            && name.to_lowercase().ends_with(".exe")
            && name.len() > 4
            && !names
                .iter()
                .any(|old| old.to_lowercase() == name.to_lowercase())
        {
            names.push(name.to_owned());
            if names.len() == 128 {
                break;
            }
        }
    }
    names
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShellState {
    #[default]
    Ordinary,
    Busy,
    Exclusive,
    Presentation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Process {
    pub pid: u32,
    pub started: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Status {
    pub active: bool,
    pub exclusive: bool,
}

#[derive(Default)]
pub struct Detector {
    pub tracked: Option<Process>,
    status: Status,
    absent: u8,
}

impl Detector {
    pub fn evaluate(
        &mut self,
        options: &Options,
        foreground: Option<(Process, &str)>,
        shell: ShellState,
        tracked_alive: bool,
    ) -> Status {
        let had_game = self.tracked.is_some();
        if !tracked_alive {
            self.tracked = None;
        }
        let includes = |list: &[String], exe: &str| {
            list.iter()
                .any(|item| item.to_lowercase() == exe.to_lowercase())
        };
        let ignored = foreground.is_some_and(|(_, exe)| includes(&options.ignore, exe));
        let exclusive = !ignored && shell == ShellState::Exclusive;
        let signalled = !ignored
            && (matches!(shell, ShellState::Busy | ShellState::Exclusive)
                || foreground.is_some_and(|(_, exe)| includes(&options.games, exe)));
        if options.mode == Mode::Off {
            *self = Self::default();
            return self.status;
        }
        if signalled {
            if let Some((process, _)) = foreground {
                self.tracked = Some(process);
            }
        } else if ignored && foreground.is_some_and(|(p, _)| self.tracked == Some(p)) {
            self.tracked = None;
        }
        self.absent = if signalled || self.tracked.is_some() || options.mode == Mode::Always {
            0
        } else if had_game {
            2
        } else {
            self.absent.saturating_add(1)
        };
        self.status = Status {
            active: self.absent == 0 || (self.status.active && self.absent < 2),
            exclusive,
        };
        self.status
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presentation_alone_does_not_start_game_mode() {
        let mut d = Detector::default();
        let opts = Options::default();
        assert!(
            !d.evaluate(&opts, None, ShellState::Presentation, false)
                .active
        );
        assert!(
            d.evaluate(&opts, None, ShellState::Exclusive, false)
                .exclusive
        );
        assert!(d.evaluate(&opts, None, ShellState::Ordinary, false).active);
        assert!(!d.evaluate(&opts, None, ShellState::Ordinary, false).active);
    }

    #[test]
    fn manual_game_survives_alt_tab_until_the_process_exits() {
        let mut d = Detector::default();
        let opts = Options {
            games: executable_names("Arena.EXE;arena.exe;C:\\wrong.exe;not-an-exe"),
            ignore: executable_names("video.exe"),
            ..Options::default()
        };
        let game = Process {
            pid: 20,
            started: 1,
        };
        let video = Process {
            pid: 21,
            started: 2,
        };
        assert_eq!(opts.games, ["Arena.EXE"]);
        assert!(
            !d.evaluate(&opts, Some((video, "VIDEO.exe")), ShellState::Busy, false)
                .active
        );
        assert!(
            d.evaluate(
                &opts,
                Some((game, "arena.exe")),
                ShellState::Ordinary,
                false
            )
            .active
        );
        assert!(
            d.evaluate(
                &opts,
                Some((video, "video.exe")),
                ShellState::Ordinary,
                true
            )
            .active
        );
        assert!(
            !d.evaluate(
                &opts,
                Some((video, "video.exe")),
                ShellState::Ordinary,
                false
            )
            .active
        );
    }
}
