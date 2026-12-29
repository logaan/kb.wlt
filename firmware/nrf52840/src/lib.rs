#![no_std]

#[cfg(all(
    feature = "toucan-dongle",
    not(all(feature = "usb", feature = "prospector-display"))
))]
compile_error!("the Toucan receiver requires USB and the Prospector display");

#[cfg(all(
    feature = "toucan",
    not(any(
        feature = "toucan-dongle",
        feature = "toucan-right",
        feature = "toucan-display"
    ))
))]
compile_error!("the left Toucan half requires its MIP display");

#[cfg(all(feature = "prospector-display", not(feature = "usb")))]
compile_error!("Prospector is a USB receiver");

#[cfg(all(
    feature = "split",
    not(feature = "toucan"),
    not(any(
        feature = "prospector-display",
        feature = "paintbrush-left",
        feature = "paintbrush-right"
    ))
))]
compile_error!("Paintbrush requires a left half, right half, or Prospector receiver role");

#[cfg(all(feature = "paintbrush-left", feature = "paintbrush-right"))]
compile_error!("a Paintbrush half has exactly one side");

use embassy_nrf::config::{Config, HfclkSource, LfclkSource};
pub fn clock_config() -> Config {
    let mut config = Config::default();
    config.hfclk_source = HfclkSource::ExternalXtal;
    config.lfclk_source = LfclkSource::ExternalXtal;
    config
}

#[cfg(feature = "ble")]
pub mod ble_bonds;
#[cfg(any(
    feature = "toucan-display",
    feature = "paintbrush-left",
    feature = "paintbrush-right"
))]
mod local_ui;

#[cfg(not(feature = "ble"))]
mod critical_section;

#[cfg(feature = "split")]
pub(crate) mod radio;

#[cfg(all(feature = "split", not(feature = "toucan")))]
#[path = "../../../paintbrush/firmware/split.rs"]
pub mod split;

#[cfg(feature = "prospector-display")]
pub mod prospector;

#[cfg(feature = "prospector-display")]
mod prospector_touch;
#[cfg(feature = "prospector-display")]
mod touch_contact;

#[cfg(feature = "split")]
mod battery;

pub mod usb_hid;

#[cfg(any(
    feature = "toucan-right",
    feature = "paintbrush-left",
    feature = "paintbrush-right",
    feature = "toucan-display",
    feature = "prospector-display"
))]
mod bootloader;

#[cfg(feature = "toucan-display")]
#[path = "../../../toucan/firmware/display.rs"]
pub mod toucan_display;

#[cfg(feature = "toucan")]
#[path = "../../../toucan/firmware/toucan.rs"]
pub mod toucan;

#[cfg(all(feature = "prospector-display", not(feature = "toucan")))]
mod braille_receiver;
#[cfg(any(
    feature = "prospector-display",
    feature = "toucan-display",
    feature = "paintbrush-left",
    feature = "paintbrush-right"
))]
pub mod settings;
#[cfg(any(
    feature = "prospector-display",
    feature = "toucan-display",
    feature = "paintbrush-left",
    feature = "paintbrush-right"
))]
mod ui;

#[cfg(any(feature = "paintbrush-left", feature = "paintbrush-right"))]
#[path = "../../../paintbrush/firmware/application.rs"]
pub(crate) mod application;
#[cfg(any(feature = "paintbrush-left", feature = "paintbrush-right"))]
#[path = "../../../paintbrush/firmware/oled.rs"]
pub(crate) mod oled;
#[cfg(any(feature = "paintbrush-left", feature = "paintbrush-right"))]
#[path = "../../../paintbrush/firmware/host.rs"]
pub(crate) mod paintbrush_host;
