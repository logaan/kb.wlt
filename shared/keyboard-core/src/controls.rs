use crate::host_target::Target;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Mode {
    Solo = 1,
    Duo = 2,
    #[default]
    Trio = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Mode(Mode),
    Target(Target),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shortcuts {
    pub chord: u8,
    pub modes: u8,
    pub target: Target,
    pub host: bool,
}

#[derive(Default)]
pub struct Controls {
    pressed: u8,
    matched: bool,
    screen: u8,
    guard: bool,
    cursor: u8,
    part: u8,
    more: bool,
}

impl Controls {
    pub fn cursor(&self) -> (u8, u8) {
        (self.cursor, self.part)
    }
    pub fn set_more(&mut self, more: bool) {
        self.more = more;
    }

    pub fn screen(&self) -> u8 {
        self.screen
    }

    pub fn sample(&mut self, keys: u8, shortcuts: Shortcuts) -> (bool, Option<Choice>) {
        if self.guard {
            self.guard = keys != 0;
            return (true, None);
        }
        if self.screen == 0 {
            let shortcut = shortcuts.chord;
            if keys != 0 {
                self.pressed |= keys;
                self.matched |= keys == shortcut;
                return (false, None);
            }
            let open = self.matched && self.pressed == shortcut;
            self.pressed = 0;
            self.matched = false;
            if open {
                self.screen = 1;
            }
            return (open, None);
        }
        if keys.count_ones() != 1 {
            return (true, None);
        }
        let index = keys.trailing_zeros() as u8;
        let choice = match (self.screen, index) {
            (1, 0..=2) if shortcuts.modes & keys != 0 => Some(Choice::Mode(
                [Mode::Solo, Mode::Duo, Mode::Trio][usize::from(index)],
            )),
            (1, 3) if shortcuts.host => {
                self.screen = 2;
                self.cursor = (shortcuts.target as u8).clamp(1, 6);
                self.part = 0;
                self.more = false;
                None
            }
            (2, 0..=5) => Some(Choice::Target(Target::from_byte(index + 1).unwrap())),
            (2, 6) => {
                if self.more {
                    self.part += 1;
                } else {
                    self.cursor = self.cursor % 6 + 1;
                    self.part = 0;
                }
                self.more = false;
                None
            }
            (_, 7) => None,
            _ => return (true, None),
        };
        if choice.is_some() || index == 7 {
            self.screen = 0;
        }
        self.guard = true;
        (true, choice)
    }
}
