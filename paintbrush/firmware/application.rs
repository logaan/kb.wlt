use crate::{paintbrush_host::route, settings, usb_hid::Output};
use core::{
    cell::Cell,
    sync::atomic::{AtomicU8, Ordering},
};
use embassy_sync::blocking_mutex::{Mutex, raw::CriticalSectionRawMutex};
use embassy_time::{Instant, Timer};
use kb_client_session::Session;
use kb_component_runtime::BrailleComponent;
use kb_core::{
    host_target::Target,
    menu::BluetoothAction,
    paintbrush::{Controls, Mode, Profile, SoloSpace},
    preferences::Settings,
    split::Layout,
    transport::InputGate,
};

static PROFILE: Mutex<CriticalSectionRawMutex, Cell<Profile>> =
    Mutex::new(Cell::new(Profile::INITIAL));
static FORWARD: AtomicU8 = AtomicU8::new(0);
static SCREEN: AtomicU8 = AtomicU8::new(0);

pub(crate) fn profile() -> Profile {
    PROFILE.lock(Cell::get)
}

pub(crate) fn forward_keys() -> u8 {
    FORWARD.load(Ordering::Relaxed)
}

pub(crate) fn control_screen() -> u8 {
    SCREEN.load(Ordering::Relaxed)
}

fn saved() -> (Profile, Settings) {
    settings::current().map_or_else(|| Profile::read(&[]), |blob| Profile::read(blob.as_slice()))
}

pub(crate) fn initialize() {
    let (profile, _) = saved();
    PROFILE.lock(|cell| cell.set(profile));
    let layout = if cfg!(feature = "satellite-left") {
        Layout::Left
    } else {
        Layout::Right
    };
    route::initialize_target(profile.route(layout));
}

fn save(profile: Profile, settings: &Settings) -> bool {
    let mut bytes = [0; Profile::LEN];
    profile.write(settings, &mut bytes) && crate::settings::request_save(&bytes)
}

pub(crate) async fn run(
    layout: Layout,
    raw_keys: impl Fn() -> u8,
    peer: impl Fn() -> (u16, bool, u32),
) {
    let mut space = SoloSpace::default();
    let mut controls = Controls::default();
    let mut app = Session::new(saved().1);
    app.set_viewport(32, 128);
    let mut client = BrailleComponent::new_embedded().ok();
    let mut gate = InputGate::new();
    let mut previous_peer = None;
    let mut configuring = false;
    loop {
        Timer::after_millis(2).await;
        let now = Instant::now().as_millis() as u32;
        let raw = raw_keys();
        let old = profile();
        let mut selected = old;
        let consumed = controls.sample(raw, now, &mut selected, layout);
        SCREEN.store(controls.screen(), Ordering::Relaxed);
        let outgoing = if consumed || selected.route(layout) != Target::Prospector {
            0
        } else {
            raw
        };
        if FORWARD.swap(outgoing, Ordering::Relaxed) != outgoing {
            crate::split::keys_changed();
        }
        if selected != old {
            route::select_target(selected.route(layout)).await;
            PROFILE.lock(|cell| cell.set(selected));
            if !save(selected, &app.settings) {
                app.busy();
            }
        }
        let (remote, connected, epoch) = peer();
        let remote_state = (connected, epoch);
        let peer_changed = previous_peer.replace(remote_state) != Some(remote_state);
        let held = match (selected.mode, layout) {
            (Mode::Solo, _) => u16::from(raw),
            (Mode::Duo, Layout::Left) => layout.map(raw) | if connected { remote } else { 0 },
            _ => 0,
        };
        let interrupted = old != selected
            || configuring != consumed
            || (selected.mode == Mode::Duo && peer_changed);
        configuring = consumed;
        let link = route::connection();
        let input = gate.observe(
            link.generation(),
            link.ready() && selected.route(layout) != Target::Prospector && !consumed,
            u64::from(held),
            interrupted,
        );
        if input.cancel {
            space = SoloSpace::default();
            app.cancel(held);
            if interrupted {
                gate.acknowledge_generation(route::invalidate_pending_reports());
            }
        }
        let (Some(_), Some(guest)) = (input.keys, client.as_mut()) else {
            continue;
        };
        let keys = if selected.mode == Mode::Solo {
            space.sample(layout, raw, now)
        } else {
            held
        };
        let Ok(change) = app.update(keys, now, guest) else {
            client.take();
            route::invalidate_pending_reports();
            continue;
        };
        if change.reset {
            gate.acknowledge_generation(route::invalidate_pending_reports());
        }
        if change.save && !save(selected, &app.settings) {
            app.busy();
        }
        if let Some(action) = change.bluetooth {
            let action = match action {
                BluetoothAction::Reconnect => settings::BluetoothControl::Reconnect,
                BluetoothAction::ClearBonds => settings::BluetoothControl::ClearBonds,
            };
            if !settings::request_bluetooth(action) {
                app.busy();
            }
        }
        for stroke in change.strokes.as_slice() {
            if !route::send(link.generation(), Output::Stroke(*stroke)).await {
                break;
            }
        }
    }
}
