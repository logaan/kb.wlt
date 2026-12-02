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

fn solo_keys(layout: Layout, keys: u8) -> u16 {
    match layout {
        Layout::Left => map_keys(keys, &[64, 4, 2, 1, 8, 16, 32, 256]),
        Layout::Right => map_keys(keys, &[8, 16, 32, 128, 256, 4, 2, 1]),
    }
}

#[derive(Default)]
pub enum SoloSpace {
    #[default]
    Idle,
    Waiting(u32),
    Space,
    ExtraDot,
}

impl SoloSpace {
    pub fn sample(&mut self, layout: Layout, raw: u8, now: u32) -> u16 {
        const SPACE: u16 = 256;
        let keys = solo_keys(layout, raw);
        if keys & SPACE == 0 {
            let tap = matches!(*self, Self::Waiting(_));
            *self = Self::Idle;
            return keys | if tap { SPACE } else { 0 };
        }
        match *self {
            Self::Idle if keys == SPACE => *self = Self::Waiting(now),
            Self::Idle => *self = Self::Space,
            Self::Waiting(start) if now.wrapping_sub(start) >= 400 => *self = Self::ExtraDot,
            Self::Waiting(_) if keys != SPACE => *self = Self::Space,
            _ => {}
        }
        match self {
            Self::Waiting(_) => 0,
            Self::ExtraDot => {
                (keys & !SPACE)
                    | match layout {
                        Layout::Left => 128,
                        Layout::Right => 64,
                    }
            }
            _ => keys,
        }
    }
}

#[derive(Default)]
pub struct Controls {
    pressed: u8,
    matched: bool,
    screen: u8,
    guard: bool,
}

impl Controls {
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
                (Mode::Solo, Layout::Left) => 0xe0,
                (Mode::Solo, Layout::Right) => 0x70,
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
                    self.guard = true;
                    return true;
                }
                (2, 0..=5) => profile.target = Target::from_byte(index + 1).unwrap(),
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
        for keys in [224, 225, 224, 0] {
            controls.sample(keys, &mut profile, Layout::Left);
        }
        assert_eq!(controls.screen(), 0);
        for keys in [224, 0, 8, 0, 16] {
            controls.sample(keys, &mut profile, Layout::Left);
        }
        assert_eq!(profile.target, Target::Bluetooth5);
        let mut bytes = [0; Profile::LEN];
        assert!(profile.write(&Settings::default(), &mut bytes));
        assert_eq!(Profile::read(&bytes).0, profile);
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
    fn solo_space_taps_chords_and_reaches_the_eighth_key() {
        for (layout, thumb, missing, first) in
            [(Layout::Left, 128, 128, 64), (Layout::Right, 16, 64, 8)]
        {
            let mut space = SoloSpace::default();
            assert_eq!(space.sample(layout, thumb, 0), 0);
            assert_eq!(space.sample(layout, 0, 200), 256);
            assert_eq!(space.sample(layout, 0, 201), 0);
            assert_eq!(space.sample(layout, thumb, 300), 0);
            assert_eq!(space.sample(layout, thumb | 1, 301), 256 | first);
            assert_eq!(space.sample(layout, thumb, 900), 256);
            assert_eq!(space.sample(layout, 0, 901), 0);
            assert_eq!(space.sample(layout, thumb, 1000), 0);
            assert_eq!(space.sample(layout, thumb, 1400), missing);
            assert_eq!(space.sample(layout, thumb | 1, 1500), missing | first);
            assert_eq!(space.sample(layout, 0, 1510), 0);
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
        assert_eq!(solo_keys(Layout::Left, 255), 0x17f);
        assert_eq!(solo_keys(Layout::Right, 255), 0x1bf);
    }
}
