use crate::settings::{self, BluetoothControl};
use kb_client_session::{Change, Session};
use kb_component_runtime::{DisplayGuest, Error};
use kb_core::{menu::BluetoothAction, preferences::Settings};
use kb_display::{Panel, Scene};

pub(crate) fn render(
    guest: &mut impl DisplayGuest,
    panel: Panel,
    model: &[u8],
    detail: &str,
) -> Result<Scene, Error> {
    let (width, height) = panel.dimensions();
    let bytes = guest.render(width, height, model, detail)?;
    kb_display::hosts::render(bytes.as_slice(), model, detail, panel).ok_or(Error::InvalidReturn)
}

pub(crate) fn apply_settings(
    app: &mut Session,
    change: &Change,
    save: impl FnOnce(&Settings) -> bool,
) {
    if change.save && !save(&app.settings) {
        app.busy();
    }
    if let Some(action) = change.bluetooth {
        let control = match action {
            BluetoothAction::Reconnect => BluetoothControl::Reconnect,
            BluetoothAction::ClearBonds => BluetoothControl::ClearBonds,
        };
        if !settings::request_bluetooth(control) {
            app.busy();
        }
    }
}
