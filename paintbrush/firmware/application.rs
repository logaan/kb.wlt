use crate::{paintbrush_host::route, settings, usb_hid::Output};
use core::{
    cell::Cell,
    sync::atomic::{AtomicU8, Ordering},
};
use embassy_sync::blocking_mutex::{Mutex, raw::CriticalSectionRawMutex};
use embassy_time::{Instant, Timer};
use kb_client_session::{BOOTLOADER_LEFT, BOOTLOADER_RIGHT, Links, Model, Session};
use kb_component_runtime::BrailleComponent;
use kb_core::{
    host_target::{Target, TargetConnection},
    paintbrush::{Mode, Profile, solo_keys},
    preferences::Settings,
    split::Layout,
    transport::InputGate,
};
use kb_display::Panel;

static PROFILE: Mutex<CriticalSectionRawMutex, Cell<Profile>> =
    Mutex::new(Cell::new(Profile::INITIAL));
static FORWARD: AtomicU8 = AtomicU8::new(0);

pub(crate) fn profile() -> Profile {
    PROFILE.lock(Cell::get)
}

pub(crate) fn forward_keys() -> u8 {
    FORWARD.load(Ordering::Relaxed)
}

fn saved() -> (Profile, Settings) {
    settings::current().map_or_else(|| Profile::read(&[]), |blob| Profile::read(blob.as_slice()))
}

pub(crate) fn initialize() {
    let (profile, _) = saved();
    PROFILE.lock(|cell| cell.set(profile));
    let layout = if cfg!(feature = "paintbrush-left") {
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

async fn select_profile(selected: Profile, layout: Layout, app: &mut Session) {
    let target = selected.route(layout);
    route::select_target(target).await;
    PROFILE.lock(|cell| cell.set(selected));
    app.set_host_target(target);
    if !save(selected, &app.settings) {
        app.busy();
    }
}

fn display_links(profile: Profile, layout: Layout, peer: bool) -> Links {
    let target = profile.route(layout);
    let relay = target == Target::Prospector;
    let connected = if relay {
        crate::split::relay_connected()
    } else {
        route::connection().ready()
    };
    let local = usize::from(layout == Layout::Right);
    let mut battery = [255; 2];
    battery[local] = crate::battery::level();
    if profile.mode == Mode::Duo && layout == Layout::Left && peer {
        battery[1] = crate::split::peer_battery();
    }
    Links {
        online: (1 << local)
            | (u8::from(peer) << (1 - local))
            | (u8::from(connected) << 2)
            | (u8::from(target.is_bluetooth()) << 4),
        battery,
        target,
        connection: if connected {
            TargetConnection::Connected
        } else if target == Target::Usb || !settings::bluetooth_enabled() {
            TargetConnection::Offline
        } else {
            TargetConnection::Connecting
        },
    }
}

pub(crate) async fn run(
    layout: Layout,
    raw_keys: impl Fn() -> u8,
    peer: impl Fn() -> (u16, bool, u32),
) {
    let mut app = Session::new(saved().1);
    let mut ui = crate::local_ui::LocalUi::new(Panel::Oled, &mut app);
    let local = if layout == Layout::Left {
        BOOTLOADER_LEFT
    } else {
        BOOTLOADER_RIGHT
    };
    app.set_bootloader_devices(local);
    app.set_host_target(profile().route(layout));
    let mut last_view = None;
    let mut published = None;
    let mut client = BrailleComponent::new_embedded().ok();
    let mut gate = InputGate::new();
    let mut previous_peer = None;
    let mut configuring = false;
    let mut block_forward = false;
    loop {
        Timer::after_millis(2).await;
        let now = Instant::now().as_millis() as u32;
        let raw = raw_keys();
        let old = profile();
        let mut selected = old;
        let (consumed, choice) = ui.controls.sample(raw, old.shortcuts(layout));
        if let Some(choice) = choice {
            selected.apply(choice);
        }
        block_forward &= raw != 0;
        let outgoing = if block_forward || consumed || selected.route(layout) != Target::Prospector
        {
            0
        } else {
            raw
        };
        if FORWARD.swap(outgoing, Ordering::Relaxed) != outgoing {
            crate::split::keys_changed();
        }
        if selected != old {
            select_profile(selected, layout, &mut app).await;
        }
        let (remote, connected, epoch) = peer();
        let remote_state = (connected, epoch);
        let peer_changed = previous_peer.replace(remote_state) != Some(remote_state);
        let held = match (selected.mode, layout) {
            (Mode::Solo, _) => solo_keys(layout, raw),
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
            selected.route(layout) != Target::Prospector && !consumed,
            u64::from(held),
            interrupted,
        );
        if input.cancel {
            app.cancel_for_link_change(held);
            if interrupted {
                gate.acknowledge_generation(route::invalidate_pending_reports());
            }
        }
        let Some(guest) = client.as_mut() else {
            continue;
        };
        if input.keys.is_some() {
            let Ok(change) = app.update(held, now, guest) else {
                client.take();
                route::invalidate_pending_reports();
                continue;
            };
            if change.reset {
                gate.acknowledge_generation(route::invalidate_pending_reports());
            }
            if let Some(target) = change.target {
                if target == Target::Prospector {
                    selected.mode = Mode::Trio;
                    block_forward = raw != 0;
                } else {
                    selected.target = target;
                }
                if selected != old {
                    select_profile(selected, layout, &mut app).await;
                }
            }
            if change.bootloader == local {
                route::invalidate_pending_reports();
                crate::bootloader::enter_uf2().await;
            }
            crate::settings::apply_change(&mut app, &change, |settings| save(selected, settings));
            for stroke in change.strokes.as_slice() {
                if !route::send(link.generation(), Output::Stroke(*stroke)).await {
                    break;
                }
            }
        }
        let links = display_links(selected, layout, connected);
        let model = if links.target == Target::Prospector {
            crate::split::remote_model().unwrap_or_else(|| Model::home(links))
        } else {
            app.display(links, now)
        };
        let model = ui.project(
            &mut app,
            model,
            links,
            selected.mode,
            layout,
            selected.shortcuts(layout),
        );
        if selected.mode == Mode::Duo && layout == Layout::Left {
            if published != Some(model) {
                crate::split::publish_model(model);
                published = Some(model);
            }
        } else {
            published = None;
        }
        if last_view != Some(model) {
            if let Ok(scene) = crate::ui::render(
                guest,
                Panel::Oled,
                model.bytes.as_slice(),
                model.detail.as_str(),
            ) {
                crate::oled::present(scene);
                last_view = Some(model);
            }
        }
    }
}
