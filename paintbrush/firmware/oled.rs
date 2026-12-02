use embassy_nrf::{
    Peri,
    interrupt::{InterruptExt, Priority},
    peripherals::{P0_17, P0_20, TWISPI0},
    twim::{Config, Frequency, InterruptHandler, Twim},
};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use embassy_time::{Duration, Timer, with_timeout};
use kb_display::{
    Scene,
    paintbrush_oled::{FRAME_BYTES, encode_scene},
};

embassy_nrf::bind_interrupts!(struct DisplayIrq {
    TWISPI0 => InterruptHandler<TWISPI0>;
});

static SCENES: Signal<CriticalSectionRawMutex, Scene> = Signal::new();

pub(crate) fn present(scene: Scene) {
    SCENES.signal(scene);
}

const ADDRESS: u8 = 0x3c;
const INIT: &[u8] = &[
    0x00, 0xae, 0xd5, 0x80, 0xa8, 0x1f, 0xd3, 0x00, 0x40, 0x8d, 0x14, 0x20, 0x00, 0xa1, 0xc8, 0xda,
    0x02, 0x81, 0x8f, 0xd9, 0xf1, 0xdb, 0x40, 0xa4, 0xa6, 0x2e, 0xaf,
];

pub(crate) async fn run(
    mut peripheral: Peri<'_, TWISPI0>,
    mut sda: Peri<'_, P0_17>,
    mut scl: Peri<'_, P0_20>,
) {
    embassy_nrf::interrupt::TWISPI0.set_priority(Priority::P3);
    let mut frame = [0; FRAME_BYTES];
    loop {
        let mut config = Config::default();
        config.scl_pullup = true;
        config.sda_pullup = true;
        config.frequency = Frequency::K400;
        let mut tx_buffer = [0; 32];
        let mut bus = Twim::new(
            peripheral.reborrow(),
            DisplayIrq,
            sda.reborrow(),
            scl.reborrow(),
            config,
            &mut tx_buffer,
        );
        let timeout = Duration::from_millis(100);
        if matches!(
            with_timeout(timeout, bus.write(ADDRESS, INIT)).await,
            Ok(Ok(()))
        ) {
            if let Some(scene) = SCENES.try_take() {
                encode_scene(&scene, &mut frame);
            }
            loop {
                let transfer = async {
                    bus.write(ADDRESS, &[0, 0x21, 0, 127, 0x22, 0, 3]).await?;
                    for chunk in frame.chunks_exact(128) {
                        let mut packet = [0x40; 129];
                        packet[1..].copy_from_slice(chunk);
                        bus.write(ADDRESS, &packet).await?;
                    }
                    Ok::<_, embassy_nrf::twim::Error>(())
                };
                if !matches!(with_timeout(timeout, transfer).await, Ok(Ok(()))) {
                    break;
                }
                let next = SCENES.wait().await;
                Timer::after_millis(33).await;
                encode_scene(&SCENES.try_take().unwrap_or(next), &mut frame);
            }
        }
        drop(bus);
        Timer::after_secs(1).await;
    }
}
