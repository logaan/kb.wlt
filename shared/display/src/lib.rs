#![no_std]

#[cfg(any(feature = "lvgl-mip", feature = "lvgl-tft", feature = "oled"))]
pub mod hosts;
#[cfg(any(feature = "lvgl-tft", feature = "lvgl-mip"))]
pub mod lvgl;
pub mod mip;
#[cfg(feature = "oled")]
pub mod oled;
pub mod scene;
#[cfg(feature = "lvgl-tft")]
pub mod st7789;

pub use scene::Scene;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Mip,
    Tft,
    Oled,
}

impl Panel {
    pub const fn dimensions(self) -> (u16, u16) {
        match self {
            Self::Mip => (144, 168),
            Self::Tft => (280, 240),
            Self::Oled => (32, 128),
        }
    }
}
