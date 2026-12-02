use embassy_nrf::{
    Peri,
    interrupt::{InterruptExt, Priority},
    peripherals::{P0_17, P0_20, TWISPI0},
    twim::{Config, Frequency, InterruptHandler, Twim},
};
use embassy_time::{Duration, Timer, with_timeout};
use kb_core::host_target::Target;

embassy_nrf::bind_interrupts!(struct DisplayIrq {
    TWISPI0 => InterruptHandler<TWISPI0>;
});

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Status {
    pub mode: &'static str,
    pub target: Target,
    pub connected: bool,
    pub keys: u8,
    pub control_screen: u8,
}

const ADDRESS: u8 = 0x3c;
const INIT: &[u8] = &[
    0x00, 0xae, 0xd5, 0x80, 0xa8, 0x1f, 0xd3, 0x00, 0x40, 0x8d, 0x14, 0x20, 0x00, 0xa1, 0xc8, 0xda,
    0x02, 0x81, 0x8f, 0xd9, 0xf1, 0xdb, 0x40, 0xa4, 0xa6, 0x2e, 0xaf,
];

fn pixel(frame: &mut [u8; 512], x: usize, y: usize) {
    frame[x / 8 * 128 + 127 - y] |= 1 << (x % 8);
}

fn glyph(letter: u8) -> [u8; 5] {
    match letter {
        b'1' => [2, 6, 2, 2, 7],
        b'2' => [7, 1, 7, 4, 7],
        b'3' => [7, 1, 7, 1, 7],
        b'4' => [5, 5, 7, 1, 1],
        b'5' => [7, 4, 7, 1, 7],
        b'6' => [7, 4, 7, 5, 7],
        b'8' => [7, 5, 7, 5, 7],
        b'-' => [0, 0, 7, 0, 0],
        b'C' => [7, 4, 4, 4, 7],
        b'E' => [7, 4, 6, 4, 7],
        b'H' => [5, 5, 7, 5, 5],
        b'M' => [5, 7, 7, 5, 5],
        b'F' => [7, 4, 6, 4, 4],
        b'A' => [2, 5, 7, 5, 5],
        b'B' => [6, 5, 6, 5, 6],
        b'D' => [6, 5, 5, 5, 6],
        b'I' => [7, 2, 2, 2, 7],
        b'K' => [5, 5, 6, 5, 5],
        b'L' => [4, 4, 4, 4, 7],
        b'N' => [5, 7, 7, 7, 5],
        b'O' => [2, 5, 5, 5, 2],
        b'R' => [6, 5, 6, 5, 5],
        b'S' => [7, 4, 7, 1, 7],
        b'T' => [7, 2, 2, 2, 2],
        b'U' => [5, 5, 5, 5, 7],
        b'W' => [5, 5, 7, 7, 5],
        _ => [0; 5],
    }
}

fn label(frame: &mut [u8; 512], y: usize, text: &str) {
    let count = text.len().min(4);
    let start = (32 - count * 8 + 2) / 2;
    for (column, letter) in text.bytes().take(count).enumerate() {
        for (row, bits) in glyph(letter.to_ascii_uppercase()).into_iter().enumerate() {
            for bit in 0..3 {
                if bits & (4 >> bit) != 0 {
                    for dx in 0..2 {
                        for dy in 0..2 {
                            pixel(frame, start + column * 8 + bit * 2 + dx, y + row * 2 + dy);
                        }
                    }
                }
            }
        }
    }
}

fn render(status: Status) -> [u8; 512] {
    let mut frame = [0; 512];
    let menu: &[&str] = match status.control_screen {
        1 if status.target == Target::Prospector => {
            &["MODE", "1", "SOLO", "2", "DUO", "3", "TRIO", "8", "BACK"]
        }
        1 => &[
            "MODE", "1", "SOLO", "2", "DUO", "3", "TRIO", "4", "HOST", "8", "BACK",
        ],
        2 if status.target != Target::Prospector => &["HOST", "1-5", "BT", "6", "USB", "8", "BACK"],
        _ => &[],
    };
    if !menu.is_empty() {
        for (index, text) in menu.iter().enumerate() {
            label(&mut frame, index * 11 + 2, text);
        }
        return frame;
    }
    label(&mut frame, 5, status.mode);
    label(
        &mut frame,
        27,
        match status.target {
            Target::Usb => "USB",
            Target::Bluetooth1 => "BT1",
            Target::Bluetooth2 => "BT2",
            Target::Bluetooth3 => "BT3",
            Target::Bluetooth4 => "BT4",
            Target::Bluetooth5 => "BT5",
            Target::Prospector if status.mode == "DUO" => "LEFT",
            Target::Prospector => "LINK",
            Target::Unknown => "",
        },
    );
    label(&mut frame, 44, if status.connected { "OK" } else { "WAIT" });
    for index in 0..8 {
        let held = status.keys & (1 << index) != 0;
        let x = 2 + index % 4 * 8;
        let y = 78 + index / 4 * 12;
        for dx in 0..5 {
            for dy in 0..8 {
                if held || dx == 0 || dx == 4 || dy == 0 || dy == 7 {
                    pixel(&mut frame, x + dx, y + dy);
                }
            }
        }
    }
    frame
}

pub(crate) async fn run(
    mut peripheral: Peri<'_, TWISPI0>,
    mut sda: Peri<'_, P0_17>,
    mut scl: Peri<'_, P0_20>,
    status: impl Fn() -> Status,
) {
    embassy_nrf::interrupt::TWISPI0.set_priority(Priority::P3);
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
            let mut previous = None;
            loop {
                let next = status();
                if previous != Some(next) {
                    let present = async {
                        bus.write(ADDRESS, &[0, 0x21, 0, 127, 0x22, 0, 3]).await?;
                        for chunk in render(next).chunks_exact(128) {
                            let mut packet = [0x40; 129];
                            packet[1..].copy_from_slice(chunk);
                            bus.write(ADDRESS, &packet).await?;
                        }
                        Ok::<_, embassy_nrf::twim::Error>(())
                    };
                    if !matches!(with_timeout(timeout, present).await, Ok(Ok(()))) {
                        break;
                    }
                    previous = Some(next);
                }
                Timer::after_millis(50).await;
            }
        }
        drop(bus);
        Timer::after_secs(1).await;
    }
}
