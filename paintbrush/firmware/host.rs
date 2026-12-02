#[path = "../../firmware/nrf52840/src/ble_hid.rs"]
pub(crate) mod ble_hid;
#[path = "../../firmware/nrf52840/src/host_route.rs"]
pub(crate) mod route;
#[path = "../../firmware/nrf52840/src/host_usb.rs"]
mod usb;

pub(crate) use ble_hid::advertise;
pub(crate) use usb::run_usb;
