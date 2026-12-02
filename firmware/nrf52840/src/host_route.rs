use crate::usb_hid::Output;
use core::{
    cell::Cell,
    sync::atomic::{AtomicU8, Ordering},
};
use embassy_sync::{
    blocking_mutex::{Mutex, raw::CriticalSectionRawMutex},
    channel::Channel,
    signal::Signal,
};
#[cfg(feature = "toucan-display")]
use embassy_time::Timer;
use embassy_time::{Duration, with_timeout};
use kb_core::{host_target::Target, transport::SessionGate};

#[cfg(feature = "toucan-display")]
use kb_core::host_target::TargetConnection;

type Reports = Channel<CriticalSectionRawMutex, (u32, Output), 64>;

pub(crate) static PROSPECTOR_REPORTS: Reports = Channel::new();
pub(crate) static BLUETOOTH_REPORTS: Reports = Channel::new();
pub(crate) static USB_REPORTS: Reports = Channel::new();
static TARGET: AtomicU8 = AtomicU8::new(Target::Prospector as u8);
static SESSION: Mutex<CriticalSectionRawMutex, Cell<SessionGate>> =
    Mutex::new(Cell::new(SessionGate::new()));
static SESSION_CHANGED: Signal<CriticalSectionRawMutex, ()> = Signal::new();
static RELEASED: Signal<CriticalSectionRawMutex, u32> = Signal::new();
static RESET_PROSPECTOR: Signal<CriticalSectionRawMutex, ()> = Signal::new();

pub(crate) fn target() -> Target {
    Target::from_byte(TARGET.load(Ordering::Relaxed)).unwrap()
}

fn reports(target: Target) -> &'static Reports {
    match target {
        Target::Prospector => &PROSPECTOR_REPORTS,
        Target::Usb => &USB_REPORTS,
        _ => &BLUETOOTH_REPORTS,
    }
}

pub(crate) fn initialize_target(target: Target) {
    TARGET.store(target as u8, Ordering::Relaxed);
}

pub(crate) async fn select_target(selected: Target) {
    let previous = target();
    if connection().ready() {
        let generation = invalidate();
        RELEASED.reset();
        let _ = reports(previous).try_send((generation, Output::Release(generation)));
        let released = with_timeout(Duration::from_millis(200), async {
            while RELEASED.wait().await != generation {}
        })
        .await;
        if released.is_err() && previous == Target::Prospector {
            RESET_PROSPECTOR.signal(());
        }
    }
    set_ready(false);
    TARGET.store(selected as u8, Ordering::Relaxed);
}

#[cfg(feature = "toucan-display")]
pub(crate) async fn changed(previous: Target) {
    while target() == previous {
        Timer::after_millis(10).await;
    }
}

fn set_ready(ready: bool) {
    let gate = connection();
    if gate.ready() != ready {
        reports(target()).clear();
        SESSION.lock(|state| state.set(gate.set_ready(ready)));
        SESSION_CHANGED.signal(());
    }
}

pub(crate) fn set_transport_ready(transport: Target, ready: bool) {
    if target() == transport
        && (!ready || transport == Target::Usb || crate::settings::bluetooth_enabled())
    {
        set_ready(ready);
    }
}

pub(crate) fn connection() -> SessionGate {
    SESSION.lock(Cell::get)
}

#[cfg(feature = "toucan-display")]
pub(crate) fn status(docked: bool) -> TargetConnection {
    let selected = target();
    if connection().ready() {
        TargetConnection::Connected
    } else if selected == Target::Usb
        || !crate::settings::bluetooth_enabled()
        || (selected == Target::Prospector && docked)
    {
        TargetConnection::Offline
    } else {
        TargetConnection::Connecting
    }
}

pub(crate) async fn session_ended(generation: u32) {
    while connection().accepts(generation) {
        SESSION_CHANGED.wait().await;
    }
}

fn invalidate() -> u32 {
    reports(target()).clear();
    let next = SESSION.lock(|state| {
        let next = state.get().invalidate();
        state.set(next);
        next
    });
    SESSION_CHANGED.signal(());
    next.generation()
}

pub(crate) fn invalidate_pending_reports() -> u32 {
    let generation = invalidate();
    if connection().ready() {
        let _ = reports(target()).try_send((
            generation,
            Output::Stroke(kb_core::KeyStroke::default().held()),
        ));
    }
    generation
}

#[cfg(feature = "toucan-display")]
pub(crate) async fn reset_prospector() {
    RESET_PROSPECTOR.wait().await;
}

pub(crate) fn released(generation: u32) {
    RELEASED.signal(generation);
}

pub(crate) async fn send(generation: u32, output: Output) -> bool {
    if !connection().accepts(generation) {
        return false;
    }
    if with_timeout(
        Duration::from_millis(250),
        reports(target()).send((generation, output)),
    )
    .await
    .is_err()
    {
        if connection().accepts(generation) {
            invalidate_pending_reports();
        }
        return false;
    }
    true
}
