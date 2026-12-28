#![no_std]

#[cfg(any(
    feature = "lvgl-mip",
    feature = "lvgl-tft",
    feature = "paintbrush-oled"
))]
pub mod hosts;
#[cfg(any(feature = "lvgl-tft", feature = "lvgl-mip"))]
pub mod lvgl;
#[cfg(feature = "paintbrush-oled")]
#[path = "../../../paintbrush/display/oled.rs"]
pub mod paintbrush_oled;
pub mod scene;
#[cfg(feature = "lvgl-tft")]
pub mod st7789;
#[path = "../../../toucan/display/mip.rs"]
pub mod toucan_display;

pub use scene::Scene;
