use embedded_graphics::{
    mono_font::{MonoTextStyle, ascii::FONT_10X20},
    pixelcolor::Rgb888,
    prelude::*,
    text::{Baseline, Text},
};
use kb_client_session::{Links, Model};
use kb_component_runtime::{BrailleComponent, DisplayGuest, KeyboardComponent};
use kb_core::{
    controls::Mode,
    host_target::{Target, TargetConnection},
    split::Layout,
};
use kb_display::{
    Panel, Scene,
    hosts::{self, Page, View},
    lvgl::{Profile, Strip},
    oled,
};
use std::{convert::Infallible, error::Error, fs, io::BufWriter, path::PathBuf};

const SAMPLES: [(u8, u16, &str); 24] = [
    (0, 0, "Home"),
    (1, 0, "Typing"),
    (2, 0, "Braille menu"),
    (3, 1, "Reference categories"),
    (4, 6, "Reference grid"),
    (5, 6, "Reference detail"),
    (6, 2, "Main menu"),
    (7, 1, "Settings"),
    (8, 2, "Bindings"),
    (9, 0, "Debug"),
    (10, 4, "Edit binding"),
    (11, 0, "Capture chord"),
    (12, 0, "Edit expansion"),
    (13, 0, "Navigation help"),
    (14, 3, "UF2 bootloader"),
    (15, 1, "Host target"),
    (16, 0, "Target selected"),
    (17, 2, "Receiver menu"),
    (18, 0, "Touch help"),
    (19, 0, "Mode shortcut"),
    (20, 0, "Host shortcut"),
    (0, 1, "Home / paired host"),
    (15, 4, "Host / address fallback"),
    (13, 12, "Host help"),
];

fn scene(guest: &mut impl DisplayGuest, panel: Panel, screen: u8, selection: u16) -> Scene {
    let links = Links {
        online: 7,
        battery: [84, 79],
        target: if screen == 16 {
            Target::Usb
        } else {
            Target::Bluetooth1
        },
        connection: TargetConnection::Connected,
    };
    let mut model = Model::home(links);
    let data = model.bytes.as_mut_slice();
    data[0] = screen;
    data[1..3].copy_from_slice(&selection.to_le_bytes());
    data[7] |= 32;
    let mut detail = "";
    match screen {
        0 if selection == 0 => data[15] = Target::Prospector as u8,
        1 => {
            data[3] = 11;
            data[5] = 11;
            detail = "f";
        }
        8 | 10 | 11 | 12 => {
            data[12] = 2;
            data[13] = 1;
            data[14] = 2;
            data[15..].copy_from_slice(&[1, 19]);
            detail = "hello";
        }
        14 => {
            data[15] = 7;
            data[16] = 3;
            model.bytes.push(0).unwrap();
        }
        19 => data[11] = 7,
        _ => {}
    }
    let mode = if screen == 0 && selection == 0 {
        Mode::Trio
    } else {
        Mode::Duo
    };
    model.set_layout(mode, Layout::Left);
    if screen == 16 {
        model.bytes.as_mut_slice()[12..14].copy_from_slice(&[mode as u8, Layout::Left as u8]);
    }
    let page = match screen {
        0 if selection != 0 => Some((View::Home, 1)),
        15 => Some((View::Menu, selection as u8)),
        20 => Some((View::Shortcut, selection as u8 + 1)),
        _ => None,
    };
    if let Some((view, cursor)) = page {
        let names = [
            "Logan's Pixel 6 Pro",
            "Mac mini",
            "Work Laptop",
            "A4D13898F6C2",
            "",
        ];
        model.set_host_page(&Page::build(view, panel, cursor, 0, names).bytes);
        detail = model.detail.as_str();
    }
    let bytes = model.bytes.as_slice();
    let (w, h) = panel.dimensions();
    let commands = guest.render(w, h, bytes, detail).unwrap();
    let scene = hosts::render(commands.as_slice(), bytes, detail, panel).unwrap();
    assert!(
        !scene.as_bytes().is_empty(),
        "empty screen {screen} on {panel:?}"
    );
    scene
}

const COL: usize = 1136;
const ROW: usize = 610;
const WIDTH: usize = COL * 3 + 48;
const HEIGHT: usize = ROW * 8 + 248;
const INK: Rgb888 = Rgb888::new(21, 38, 53);
const TEAL: Rgb888 = Rgb888::new(0, 112, 108);
const PAPER: Rgb888 = Rgb888::new(234, 239, 240);
const ACCENT: Rgb888 = Rgb888::new(116, 233, 208);

struct Sheet(Vec<u8>);

impl Sheet {
    fn block(&mut self, x: usize, y: usize, w: usize, h: usize, color: Rgb888) {
        for row in y..y + h {
            let start = 3 * (row * WIDTH + x);
            for pixel in self.0[start..start + w * 3].chunks_exact_mut(3) {
                pixel.copy_from_slice(&[color.r(), color.g(), color.b()]);
            }
        }
    }

    fn label(&mut self, x: usize, y: usize, scale: usize, color: Rgb888, value: &str) {
        let style = MonoTextStyle::new(&FONT_10X20, color);
        Text::with_baseline(value, Point::zero(), style, Baseline::Top)
            .draw(&mut Lettering {
                sheet: self,
                x,
                y,
                scale,
            })
            .unwrap();
    }

    fn panel(&mut self, x: usize, y: usize, panel: Panel, scene: &Scene) {
        let (w, h) = panel.dimensions();
        let (w, h) = (w as usize, h as usize);
        let scale = if panel == Panel::Oled { 4 } else { 2 };
        let left = x - w * scale / 2;
        let top = y - h * scale / 2;
        if panel == Panel::Oled {
            let mut frame = [0; oled::FRAME_BYTES];
            oled::encode_scene(scene, &mut frame);
            for j in 0..h {
                for i in 0..w {
                    let on = frame[i / 8 * h + h - 1 - j] & (1 << (i % 8)) != 0;
                    self.block(
                        left + i * scale,
                        top + j * scale,
                        scale,
                        scale,
                        if on { Rgb888::WHITE } else { Rgb888::BLACK },
                    );
                }
            }
            return;
        }
        let profile = if panel == Panel::Mip {
            Profile::Mip
        } else {
            Profile::Tft
        };
        let mut strip = Strip::<{ 280 * 4 }>::EMPTY;
        for row in (0..h).step_by(4) {
            for (index, &p) in strip
                .render(profile, scene, row..row + 4)
                .unwrap()
                .iter()
                .enumerate()
            {
                let (i, j) = (index % w, row + index / w);
                if panel == Panel::Tft {
                    let dx = 30usize.saturating_sub(i.min(w - 1 - i));
                    let dy = 30usize.saturating_sub(j.min(h - 1 - j));
                    if dx * dx + dy * dy > 900 {
                        continue;
                    }
                }
                let rgb = Rgb888::new(
                    ((p >> 11) * 255 / 31) as u8,
                    (((p >> 5) & 63) * 255 / 63) as u8,
                    ((p & 31) * 255 / 31) as u8,
                );
                self.block(left + i * scale, top + j * scale, scale, scale, rgb);
            }
        }
    }
}

struct Lettering<'a> {
    sheet: &'a mut Sheet,
    x: usize,
    y: usize,
    scale: usize,
}

impl OriginDimensions for Lettering<'_> {
    fn size(&self) -> Size {
        Size::new(WIDTH as u32, HEIGHT as u32)
    }
}

impl DrawTarget for Lettering<'_> {
    type Color = Rgb888;
    type Error = Infallible;
    fn draw_iter<I: IntoIterator<Item = Pixel<Rgb888>>>(
        &mut self,
        pixels: I,
    ) -> Result<(), Infallible> {
        for Pixel(p, c) in pixels {
            self.sheet.block(
                self.x + p.x as usize * self.scale,
                self.y + p.y as usize * self.scale,
                self.scale,
                self.scale,
                c,
            );
        }
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let output = PathBuf::from(std::env::args_os().nth(1).expect("output PNG path"));
    let mut mip = KeyboardComponent::new(include_bytes!(
        "../../clients/components/generated/toucan-left/keyboard.core.wasm"
    ))
    .unwrap();
    let mut tft = KeyboardComponent::new(include_bytes!(
        "../../clients/components/generated/toucan-prospector/keyboard.core.wasm"
    ))
    .unwrap();
    let mut oled = BrailleComponent::new(include_bytes!(
        "../../clients/components/generated/paintbrush-half/braille.core.wasm"
    ))
    .unwrap();
    let mut receiver = BrailleComponent::new(include_bytes!(
        "../../clients/components/generated/paintbrush-prospector/braille.core.wasm"
    ))
    .unwrap();
    assert!((0..=20).all(|screen| SAMPLES.iter().any(|&(id, _, _)| id == screen)));
    let mut sheet = Sheet(vec![0; WIDTH * HEIGHT * 3]);
    sheet.block(0, 0, WIDTH, HEIGHT, PAPER);
    sheet.block(0, 0, WIDTH, 128, INK);
    sheet.label(52, 26, 4, ACCENT, "kb.wlt");
    sheet.label(360, 26, 4, Rgb888::WHITE, "Display proof sheet");
    sheet.label(
        WIDTH - 1050,
        45,
        2,
        ACCENT,
        "21 screens   /   24 states   /   3 display types",
    );
    for (i, &(id, selection, name)) in SAMPLES.iter().enumerate() {
        let x = 24 + COL * (i / 8);
        let y = 220 + ROW * (i % 8);
        if i % 8 == 0 {
            for (offset, title, spec) in [
                (114, "OLED", "32x128  4x"),
                (370, "MIP", "144x168  2x"),
                (818, "TFT", "280x240  2x"),
            ] {
                sheet.label(x + offset - title.len() * 10, 136, 2, TEAL, title);
                sheet.label(x + offset - spec.len() * 10, 174, 2, INK, spec);
            }
        }
        sheet.block(x + 12, y, COL - 24, 64, INK);
        sheet.label(x + 36, y + 12, 2, ACCENT, &format!("{id:02}"));
        sheet.label(x + 116, y + 12, 2, Rgb888::WHITE, name);
        let cy = y + 332;
        sheet.panel(
            x + 114,
            cy,
            Panel::Oled,
            &scene(&mut oled, Panel::Oled, id, selection),
        );
        sheet.panel(
            x + 370,
            cy,
            Panel::Mip,
            &scene(&mut mip, Panel::Mip, id, selection),
        );
        let color = scene(&mut tft, Panel::Tft, id, selection);
        assert!(
            color == scene(&mut receiver, Panel::Tft, id, selection),
            "receiver render mismatch on {name}"
        );
        sheet.panel(x + 818, cy, Panel::Tft, &color);
    }
    fs::create_dir_all(output.parent().unwrap())?;
    let mut png = png::Encoder::new(
        BufWriter::new(fs::File::create(&output)?),
        WIDTH as u32,
        HEIGHT as u32,
    );
    png.set_color(png::ColorType::Rgb);
    png.set_depth(png::BitDepth::Eight);
    let mut writer = png.write_header()?;
    writer.write_image_data(&sheet.0)?;
    writer.finish()?;
    println!("{}", output.display());
    Ok(())
}
