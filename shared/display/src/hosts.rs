use crate::{Panel, Scene, scene::Command};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Home,
    Menu,
    Shortcut,
}

#[derive(Clone, Copy)]
pub struct Page {
    pub bytes: [u8; 79],
    pub more: bool,
}

const MAGIC: u8 = 0xd7;
const BELOW: u8 = 1;
const ABOVE: u8 = 2;

fn lines(mut name: &str, portrait: bool, numbered: bool) -> impl Iterator<Item = &str> {
    core::iter::from_fn(move || {
        name = name.trim_start();
        if name.is_empty() {
            return None;
        }
        if !numbered {
            return Some(core::mem::take(&mut name));
        }
        let end = name.floor_char_boundary(name.len().min(if portrait { 7 } else { 14 }));
        #[cfg(feature = "lvgl-mip")]
        let end = if !portrait {
            let mut end = end;
            while end > 1 && crate::lvgl::host_width(&name.as_bytes()[..end]) > 110 {
                end = name.floor_char_boundary(end - 1);
            }
            end
        } else {
            end
        };
        let mut end = end;
        if end < name.len() && name.as_bytes()[end] != b' ' {
            if let Some(space) = name[..end].rfind(' ') {
                end = space;
            }
        }
        let line = &name[..end];
        name = &name[end..];
        Some(line)
    })
}

impl Page {
    pub fn build(view: View, panel: Panel, cursor: u8, part: u8, names: [&str; 5]) -> Self {
        let portrait = panel == Panel::Oled;
        let stride = if portrait { 8 } else { 15 };
        let limit = if !portrait {
            5
        } else if view == View::Menu {
            8
        } else {
            9
        };
        let selected = usize::from(cursor.min(6));
        let label = |slot: usize| match slot {
            0 => {
                if portrait {
                    "Dock"
                } else {
                    "Prospector"
                }
            }
            6 => "USB",
            i => {
                if names[i - 1].is_empty() {
                    "Pair"
                } else {
                    names[i - 1]
                }
            }
        };
        let wrapped = |slot| lines(label(slot), portrait, matches!(slot, 1..=5));
        let mut first = selected;
        let mut last = selected;
        let mut used = wrapped(selected).count();
        let skip = (part as usize * limit).min(used.saturating_sub(1) / limit * limit);
        let more = used > skip + limit;
        if view != View::Home && used <= limit {
            while first > usize::from(view == View::Shortcut) {
                let count = wrapped(first - 1).count();
                if used + count > limit {
                    break;
                }
                first -= 1;
                used += count;
            }
            while last < 6 {
                let count = wrapped(last + 1).count();
                if used + count > limit {
                    break;
                }
                last += 1;
                used += count;
            }
        }
        let mut bytes = [b' '; 79];
        let mut edges = 0;
        if more || (view != View::Home && last < 6) {
            edges |= BELOW;
        }
        if skip > 0 || (view != View::Home && first > usize::from(view == View::Shortcut)) {
            edges |= ABOVE;
        }
        bytes[..4].copy_from_slice(&[MAGIC, cursor, 0, edges]);
        for slot in first..=last {
            for (i, line) in wrapped(slot).skip(skip).take(limit).enumerate() {
                let start = 4 + usize::from(bytes[2]) * stride;
                bytes[start] = if i == 0 { b'0' } else { b'A' } + slot as u8;
                bytes[start + 1..start + 1 + line.len()].copy_from_slice(line.as_bytes());
                bytes[2] += 1;
            }
        }
        Self { bytes, more }
    }
}

fn text(scene: &mut Scene, x: u16, y: u16, color: u8, label: &[u8]) -> Option<()> {
    let [xl, xh] = x.to_le_bytes();
    scene.append(&[3, xl, xh, y as u8, 0, color, 0, label.len() as u8])?;
    scene.append(label)
}

pub fn render(bytes: &[u8], model: &[u8], detail: &str, panel: Panel) -> Option<Scene> {
    let width = panel.dimensions().0;
    let shortcut = model.first() == Some(&20);
    if model.len() != 48
        || model[17] != MAGIC
        || detail.len() != 48
        || !matches!(model[0], 0 | 15 | 20)
    {
        return Scene::from_bytes(bytes);
    }
    let mut page = [0; 79];
    page[..31].copy_from_slice(&model[17..]);
    page[31..].copy_from_slice(detail.as_bytes());
    let portrait = width == 32;
    let home = !shortcut && model[0] == 0;
    let rows = usize::from(page[2]);
    let stride = if portrait { 8 } else { 15 };
    if rows == 0 || rows * stride > 75 || !page[4..].iter().all(|b| matches!(b, 32..=126)) {
        return None;
    }
    if home && page[3] != 0 {
        return Scene::from_bytes(bytes);
    }
    let (start, step, bottom) = match (width, home) {
        (32, true) => (16, 8, 128),
        (32, false) => (
            16,
            if shortcut { 10 } else { 9 },
            if shortcut { 114 } else { 94 },
        ),
        (144, true) => (1, 21, 143),
        (144, false) => (27, 23, 143),
        (_, true) => (4, 30, 240),
        (_, false) => (42, 32, 206),
    };
    let mut scene = Scene::EMPTY;
    let mut rest = bytes;
    let mut status = None;
    while !rest.is_empty() {
        let (command, next) = Command::read(rest)?;
        let y = u16::from_le_bytes([rest[3], rest[4]]);
        let keep = if !home {
            y < start || y >= bottom
        } else {
            if let Command::Text { value, .. } = command {
                if matches!(
                    value,
                    "Connected" | "Connecting" | "Offline" | "Seeking" | "Online"
                ) && status.is_none()
                {
                    status = Some(value);
                }
            }
            match width {
                32 => {
                    y < 15
                        || y >= if rows == 1 {
                            44
                        } else if rows <= 4 {
                            64
                        } else if rows <= 7 {
                            86
                        } else {
                            128
                        }
                }
                144 => {
                    y >= if rows == 1 {
                        50
                    } else if rows <= 3 {
                        87
                    } else {
                        143
                    }
                }
                _ => y >= if rows <= 3 { 154 } else { 240 },
            }
        };
        if keep {
            scene.append(&rest[..rest.len() - next.len()])?;
        }
        rest = next;
    }
    if !home {
        for (flag, x) in [(ABOVE, if portrait { 22 } else { 6 }), (BELOW, width - 6)] {
            if page[3] & flag == 0 {
                continue;
            }
            let mid = match width {
                32 => 5,
                144 => 12,
                _ => 20,
            };
            let (base, tip) = if flag == ABOVE {
                (mid + 1, mid - 1)
            } else {
                (mid - 1, mid + 1)
            };
            let [xl, xh] = x.to_le_bytes();
            for side in [x - 2, x + 2] {
                let [sl, sh] = side.to_le_bytes();
                scene.append(&[
                    5,
                    sl,
                    sh,
                    base,
                    0,
                    xl,
                    xh,
                    tip,
                    0,
                    if portrait { 1 } else { 9 },
                    if portrait { 1 } else { 2 },
                ])?;
            }
        }
    }
    let mut index = 0;
    while index < rows {
        let offset = 4 + index * stride;
        let slot = page[offset].checked_sub(b'0')?;
        if slot > 6 {
            return None;
        }
        let mut end = index + 1;
        while end < rows && page[4 + end * stride] == b'A' + slot {
            end += 1;
        }
        let y = start + step * index as u16;
        let active = !home && slot == page[1];
        if active {
            let [wl, wh] = width.to_le_bytes();
            scene.append(&[
                if portrait { 1 } else { 2 },
                0,
                0,
                y as u8,
                0,
                wl,
                wh,
                (step * (end - index) as u16 - 1) as u8,
                0,
                1,
                if portrait { 0 } else { 2 },
            ])?;
        }
        let color = if active && portrait { 0 } else { 1 };
        let x = if portrait { 0 } else { 6 };
        let inset = if portrait {
            5
        } else if width == 144 {
            21
        } else {
            30
        };
        let numbered = matches!(slot, 1..=5) || shortcut;
        if numbered {
            text(&mut scene, x, y + 1, color, &[b'0' + slot])?;
        }
        for row in index..end {
            let pos = 4 + row * stride;
            let line = core::str::from_utf8(&page[pos + 1..pos + stride])
                .ok()?
                .trim_end();
            text(
                &mut scene,
                x + if numbered { inset } else { 0 },
                start + row as u16 * step + 1,
                color,
                line.as_bytes(),
            )?;
        }
        index = end;
    }
    if shortcut && portrait {
        text(&mut scene, 1, 108, 1, b"7 Next")?;
    }
    if home {
        if let Some(status) = status {
            text(
                &mut scene,
                if portrait { 0 } else { 6 },
                start + rows as u16 * step + 2,
                1,
                status.as_bytes(),
            )?;
        }
    }
    Some(scene)
}

#[cfg(all(test, feature = "lvgl-mip", feature = "oled"))]
mod tests {
    use super::*;

    fn panel(width: u16) -> Panel {
        match width {
            32 => Panel::Oled,
            144 => Panel::Mip,
            280 => Panel::Tft,
            _ => unreachable!(),
        }
    }

    fn scene(page: Page, width: u16, shortcut: bool) -> Scene {
        let mut model = [0; 48];
        model[0] = if shortcut { 20 } else { 15 };
        model[17..].copy_from_slice(&page.bytes[..31]);
        let detail = core::str::from_utf8(&page.bytes[31..]).unwrap();
        let view = render(&[], &model, detail, panel(width)).unwrap();
        assert_eq!(Scene::from_bytes(view.as_bytes()), Some(view));
        view
    }

    #[test]
    fn wrapping_keeps_the_complete_selection_inside_the_viewport() {
        let names = [
            "Logan's Pixel 6 Pro",
            "Mac mini",
            "A4D13898F6C2",
            "Work Laptop",
            "Studio",
        ];
        for (width, view, top, bottom) in [
            (144, View::Menu, 27, 143),
            (144, View::Shortcut, 27, 143),
            (280, View::Menu, 42, 206),
            (280, View::Shortcut, 42, 206),
            (32, View::Shortcut, 16, 106),
            (32, View::Menu, 16, 94),
        ] {
            for cursor in 1..=5 {
                let page = Page::build(view, panel(width), cursor, 0, names);
                assert!(!page.more);
                let display = scene(page, width, view == View::Shortcut);
                let (y, end) = display
                    .commands()
                    .find_map(|cmd| match cmd {
                        Command::Rect { y, height, .. } => Some((y, y + height)),
                        _ => None,
                    })
                    .unwrap();
                assert!(y >= top && end <= bottom);
                let mut part = names[cursor as usize - 1];
                for cmd in display.commands() {
                    if let Command::Text {
                        x, y: row, value, ..
                    } = cmd
                    {
                        if row > y && row < end && x >= if width == 32 { 5 } else { 27 } {
                            part = part.trim_start().strip_prefix(value).unwrap();
                        }
                    }
                }
                assert_eq!(part, "");
            }
        }
    }

    #[test]
    fn pages_preserve_every_character_of_a_maximum_length_name() {
        let data = [b'W'; 248];
        let name = core::str::from_utf8(&data).unwrap();
        for width in [32, 144, 280] {
            let mut count = 0;
            for part in 0..20 {
                let page = Page::build(View::Menu, panel(width), 2, part, [name; 5]);
                let display = scene(page, width, false);
                count += display.as_bytes().iter().filter(|b| **b == b'W').count();
                if !page.more {
                    break;
                }
            }
            assert_eq!(count, 248);
        }
    }
}
