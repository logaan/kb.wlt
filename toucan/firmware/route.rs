use core::sync::atomic::{AtomicBool, Ordering};
use kb_core::{
    host_target::{TOUCAN_CONFIG_LEN, Target, decode_toucan_config, encode_toucan_config},
    preferences::Settings,
};
#[path = "../../firmware/nrf52840/src/host_route.rs"]
mod shared;
pub(super) use shared::*;

static IMPORTED: AtomicBool = AtomicBool::new(false);

pub(super) fn initialize() {
    initialize_target(config().0);
}

pub(super) fn settings() -> Settings {
    config().1
}

fn config() -> (Target, Settings) {
    crate::settings::current()
        .map(|blob| decode_toucan_config(blob.as_slice()))
        .unwrap_or_default()
}

pub(super) fn import(previous: Settings) {
    if crate::settings::current().is_none() {
        if save(&previous) {
            IMPORTED.store(true, Ordering::Relaxed);
        }
    }
}

pub(super) fn take_import() -> Option<Settings> {
    IMPORTED.swap(false, Ordering::Relaxed).then(settings)
}

pub(super) async fn switch(selected: Target, settings: &mut Settings) -> bool {
    let previous = target();
    if previous == selected {
        return !crate::settings::unsaved() || save(settings);
    }
    select_target(selected).await;
    if IMPORTED.load(Ordering::Relaxed) {
        *settings = self::settings();
    }
    settings.direct_bluetooth = selected.is_bluetooth();
    save(settings)
}

pub(super) fn save(settings: &Settings) -> bool {
    let mut bytes = [0; TOUCAN_CONFIG_LEN];
    encode_toucan_config(target(), settings, &mut bytes).is_ok()
        && crate::settings::request_save(&bytes)
}
