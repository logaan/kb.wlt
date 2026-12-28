use crate::{
    host_target::Target,
    preferences::{ENCODED_LEN, Settings},
    split::{Layout, map_keys},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Mode {
    Solo = 1,
    Duo = 2,
    #[default]
    Trio = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Profile {
    pub mode: Mode,
    pub target: Target,
}

impl Profile {
    pub const INITIAL: Self = Self {
        mode: Mode::Trio,
        target: Target::Usb,
    };
    pub const LEN: usize = ENCODED_LEN + 2;

    pub fn read(bytes: &[u8]) -> (Self, Settings) {
        let settings = bytes
            .get(..ENCODED_LEN)
            .and_then(|blob| Settings::decode(blob).ok())
            .unwrap_or_default();
        let profile = match bytes.get(ENCODED_LEN..) {
            Some([mode @ 1..=3, target @ 1..=6]) => Self {
                mode: match mode {
                    1 => Mode::Solo,
                    2 => Mode::Duo,
                    _ => Mode::Trio,
                },
                target: Target::from_byte(*target).unwrap(),
            },
            _ => Self::INITIAL,
        };
        (profile, settings)
    }

    pub fn write(self, settings: &Settings, bytes: &mut [u8; Self::LEN]) -> bool {
        if settings.encode(&mut bytes[..ENCODED_LEN]).is_err() {
            return false;
        }
        bytes[ENCODED_LEN..].copy_from_slice(&[self.mode as u8, self.target as u8]);
        true
    }

    pub fn route(self, layout: Layout) -> Target {
        match (self.mode, layout) {
            (Mode::Solo, _) | (Mode::Duo, Layout::Left) => self.target,
            _ => Target::Prospector,
        }
    }
}

pub fn solo_keys(layout: Layout, keys: u8) -> u16 {
    match layout {
        Layout::Left => map_keys(keys, &[64, 4, 2, 1, 256, 32, 16, 8]),
        Layout::Right => map_keys(keys, &[1, 2, 4, 64, 8, 16, 32, 256]),
    }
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

    pub fn sample(&mut self, keys: u8, profile: &mut Profile, layout: Layout) -> bool {
        if self.guard {
            self.guard = keys != 0;
            return true;
        }
        if self.screen == 0 {
            let shortcut = match (profile.mode, layout) {
                (Mode::Solo, Layout::Left) => 0x70,
                (Mode::Solo, Layout::Right) => 0xe0,
                _ => 0x60,
            };
            if keys != 0 {
                self.pressed |= keys;
                self.matched |= keys == shortcut;
                return false;
            }
            let open = self.matched && self.pressed == shortcut;
            self.pressed = 0;
            self.matched = false;
            if open {
                self.screen = 1;
            }
            return open;
        } else if keys.count_ones() == 1 {
            let index = keys.trailing_zeros() as u8;
            match (self.screen, index) {
                (1, 0..=2) => {
                    profile.mode = [Mode::Solo, Mode::Duo, Mode::Trio][usize::from(index)]
                }
                (1, 3) if profile.route(layout) != Target::Prospector => {
                    self.screen = 2;
                    self.cursor = profile.target as u8;
                    self.part = 0;
                    self.more = false;
                    self.guard = true;
                    return true;
                }
                (2, 0..=5) => profile.target = Target::from_byte(index + 1).unwrap(),
                (2, 6) => {
                    if self.more {
                        self.part += 1;
                    } else {
                        self.cursor = self.cursor % 6 + 1;
                        self.part = 0;
                    }
                    self.guard = true;
                    return true;
                }
                (_, 7) => {}
                _ => return true,
            }
            self.screen = 0;
        } else {
            return true;
        }
        self.guard = true;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_and_host_selection_wait_for_release() {
        let mut controls = Controls::default();
        let mut profile = Profile::INITIAL;
        for keys in [32, 96, 64, 0, 1] {
            controls.sample(keys, &mut profile, Layout::Left);
        }
        assert_eq!(profile.mode, Mode::Solo);
        for keys in [0, 96, 0] {
            controls.sample(keys, &mut profile, Layout::Left);
        }
        assert_eq!(controls.screen(), 0);
        for keys in [112, 113, 112, 0] {
            controls.sample(keys, &mut profile, Layout::Left);
        }
        assert_eq!(controls.screen(), 0);
        for keys in [112, 0, 8, 0, 16] {
            controls.sample(keys, &mut profile, Layout::Left);
        }
        assert_eq!(profile.target, Target::Bluetooth5);
        let mut bytes = [0; Profile::LEN];
        assert!(profile.write(&Settings::default(), &mut bytes));
        assert_eq!(Profile::read(&bytes).0, profile);
    }

    #[test]
    fn key_seven_browses_without_changing_the_active_host() {
        let mut controls = Controls::default();
        let mut profile = Profile {
            mode: Mode::Solo,
            target: Target::Usb,
        };
        for keys in [112, 0, 8, 0, 64, 64, 0] {
            controls.sample(keys, &mut profile, Layout::Left);
        }
        assert_eq!(controls.cursor(), (1, 0));
        assert_eq!(profile.target, Target::Usb);
        controls.set_more(true);
        for keys in [64, 0] {
            controls.sample(keys, &mut profile, Layout::Left);
        }
        assert_eq!(controls.cursor(), (1, 1));
        controls.set_more(false);
        for keys in [64, 0, 2] {
            controls.sample(keys, &mut profile, Layout::Left);
        }
        assert_eq!(controls.cursor(), (2, 0));
        assert_eq!(profile.target, Target::Bluetooth2);
    }

    #[test]
    fn existing_preferences_survive_missing_or_invalid_routing_data() {
        let mut bytes = [0; Profile::LEN];
        let mut settings = Settings::default();
        settings.set_binding(2, &[1], b"paint").unwrap();
        settings.encode(&mut bytes).unwrap();
        for payload in [&bytes[..ENCODED_LEN], bytes.as_slice()] {
            assert_eq!(Profile::read(payload), (Profile::INITIAL, settings));
        }
    }

    #[test]
    fn solo_outer_column_maps_to_space_and_dot_seven() {
        for (layout, space, seven) in [(Layout::Left, 16, 1), (Layout::Right, 128, 8)] {
            assert_eq!(solo_keys(layout, space), 256);
            assert_eq!(solo_keys(layout, space | seven), 320);
            assert_eq!(solo_keys(layout, 0), 0);
        }
    }

    #[test]
    fn direct_output_has_one_owner_in_duo() {
        let profile = Profile {
            mode: Mode::Duo,
            target: Target::Bluetooth3,
        };
        assert_eq!(profile.route(Layout::Left), Target::Bluetooth3);
        assert_eq!(profile.route(Layout::Right), Target::Prospector);
    }

    #[test]
    fn solo_rows_mirror_each_other() {
        for (index, key) in [1, 2, 4, 64, 8, 16, 32, 256].into_iter().enumerate() {
            assert_eq!(solo_keys(Layout::Right, 1 << index), key);
            assert_eq!(solo_keys(Layout::Left, 1 << (index ^ 3)), key);
        }
    }
}
