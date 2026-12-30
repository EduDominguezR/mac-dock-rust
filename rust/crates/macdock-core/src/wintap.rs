//! `WinTapState` (`Dock.cs`): distingue un toque de la tecla Windows
//! (sola, <500 ms) de un atajo con Windows.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WinTapResult {
    None,
    Tap,
    Shortcut,
}

#[derive(Default, Clone, Debug)]
pub struct WinTapState {
    held: i32,
    pending: bool,
    started: u32,
}

impl WinTapState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pending(&self) -> bool {
        self.pending
    }

    pub fn input(&mut self, vk: i32, down: bool, time: u32, eligible: bool) -> WinTapResult {
        let win: i32 = if vk == 0x5B {
            1
        } else if vk == 0x5C {
            2
        } else {
            0
        };
        if win == 0 {
            if !self.pending {
                return WinTapResult::None;
            }
            self.pending = false;
            return WinTapResult::Shortcut;
        }
        if down {
            if self.held & win != 0 {
                return WinTapResult::None;
            }
            let chord = self.held != 0;
            let cancelled = chord && self.pending;
            self.held |= win;
            self.pending = !chord && eligible;
            self.started = time;
            return if cancelled {
                WinTapResult::Shortcut
            } else {
                WinTapResult::None
            };
        }
        if self.held & win == 0 {
            return WinTapResult::None;
        }
        self.held &= !win;
        let tap = self.pending && eligible && time.wrapping_sub(self.started) <= 500;
        self.pending = false;
        if tap {
            WinTapResult::Tap
        } else {
            WinTapResult::None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tap_shortcut_and_chord() {
        let mut s = WinTapState::new();
        assert_eq!(s.input(0x5B, true, 100, true), WinTapResult::None);
        assert!(s.pending());
        assert_eq!(s.input(0x5B, false, 300, true), WinTapResult::Tap);

        let mut s = WinTapState::new();
        s.input(0x5B, true, 100, true);
        assert_eq!(s.input(0x41, true, 150, true), WinTapResult::Shortcut);
        assert!(!s.pending());

        let mut s = WinTapState::new();
        s.input(0x5B, true, 100, true);
        assert_eq!(s.input(0x5C, true, 120, true), WinTapResult::Shortcut);

        let mut s = WinTapState::new();
        s.input(0x5B, true, 100, true);
        assert_eq!(s.input(0x5B, false, 900, true), WinTapResult::None);
    }
}
