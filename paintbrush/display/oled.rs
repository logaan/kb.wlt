use crate::{Scene, scene::Command};
use core::convert::Infallible;
use embedded_graphics::{
    geometry::{AngleUnit, OriginDimensions},
    mono_font::{
        MonoTextStyle,
        ascii::{FONT_4X6, FONT_5X8, FONT_6X10},
    },
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{Arc, Circle, Line, PrimitiveStyle, Rectangle, RoundedRectangle},
    text::{Baseline, Text},
};

pub const FRAME_BYTES: usize = 512;

struct Frame<'a>(&'a mut [u8; FRAME_BYTES]);

impl OriginDimensions for Frame<'_> {
    fn size(&self) -> Size {
        Size::new(32, 128)
    }
}

impl DrawTarget for Frame<'_> {
    type Color = BinaryColor;
    type Error = Infallible;

    fn draw_iter<I: IntoIterator<Item = Pixel<Self::Color>>>(
        &mut self,
        pixels: I,
    ) -> Result<(), Self::Error> {
        for Pixel(Point { x, y }, color) in pixels {
            if (0..32).contains(&x) && (0..128).contains(&y) {
                let byte = &mut self.0[(x as usize / 8) * 128 + 127 - y as usize];
                let bit = 1 << (x % 8);
                if color.is_on() {
                    *byte |= bit;
                } else {
                    *byte &= !bit;
                }
            }
        }
        Ok(())
    }
}

fn point(x: u16, y: u16) -> Point {
    Point::new(x.into(), y.into())
}

fn color(index: u8) -> BinaryColor {
    BinaryColor::from(!matches!(index, 0 | 7))
}
pub fn encode_scene(scene: &Scene, output: &mut [u8; FRAME_BYTES]) {
    output.fill(0);
    let mut frame = Frame(output);
    for command in scene.commands() {
        match command {
            Command::Text {
                x,
                y,
                color: index,
                size,
                value,
            } => {
                let font = match size {
                    1 => &FONT_5X8,
                    2 => &FONT_6X10,
                    _ => &FONT_4X6,
                };
                Text::with_baseline(
                    value,
                    point(x, y),
                    MonoTextStyle::new(font, color(index)),
                    Baseline::Top,
                )
                .draw(&mut frame)
                .unwrap();
            }
            Command::Rect {
                x,
                y,
                width,
                height,
                color: index,
                radius,
                outline,
            } => {
                let rect = Rectangle::new(point(x, y), Size::new(width.into(), height.into()));
                let visible = rect.intersection(&frame.bounding_box());
                if radius == 0 && !outline {
                    visible
                        .into_styled(PrimitiveStyle::with_fill(color(index)))
                        .draw(&mut frame)
                        .unwrap();
                } else {
                    let round = RoundedRectangle::with_equal_corners(
                        rect,
                        Size::new(radius.into(), radius.into()),
                    );
                    let inner = round.offset(-1);
                    for p in visible.points() {
                        if round.contains(p) && (!outline || !inner.contains(p)) {
                            Pixel(p, color(index)).draw(&mut frame).unwrap();
                        }
                    }
                }
            }
            Command::Line {
                start,
                end,
                color: index,
                width,
            } => {
                Line::new(point(start.0, start.1), point(end.0, end.1))
                    .into_styled(PrimitiveStyle::with_stroke(color(index), width.into()))
                    .draw(&mut frame)
                    .unwrap();
            }
            Command::Arc {
                center,
                radius,
                start,
                sweep,
                color: index,
                width,
            } => {
                let diameter = u32::from(radius) * 2 + 1 - u32::from(width);
                Arc::with_center(
                    point(center.0, center.1),
                    diameter,
                    f32::from(start).deg(),
                    f32::from(sweep).deg(),
                )
                .into_styled(PrimitiveStyle::with_stroke(color(index), width.into()))
                .draw(&mut frame)
                .unwrap();
            }
            Command::DotGrid {
                x,
                y,
                width,
                height,
                columns,
                rows,
                mask,
                color: index,
                underline,
                extra_gap,
            } => {
                let h = u32::from(height.saturating_sub(if underline { 4 } else { 0 }));
                let w = u32::from(width);
                let cols = u32::from(columns);
                let rows = u32::from(rows);
                let size = (w / cols).min(h / rows);
                if size == 0 {
                    continue;
                }
                let diameter = size
                    .saturating_sub(u32::from(size > 3) + u32::from(extra_gap))
                    .max(1);
                for i in 0..cols * rows {
                    let center = point(x, y)
                        + Point::new(
                            (((2 * (i % cols) + 1) * w) / (2 * cols)) as i32,
                            (((2 * (i / cols) + 1) * h) / (2 * rows)) as i32,
                        );
                    let active = mask & (1 << i) != 0;
                    let diameter = if !active && diameter <= 3 {
                        1
                    } else {
                        diameter
                    };
                    let dot = Circle::with_center(center, diameter);
                    let inner = dot.offset(-1);
                    for p in dot
                        .bounding_box()
                        .intersection(&frame.bounding_box())
                        .points()
                    {
                        if dot.contains(p) && (active || diameter == 1 || !inner.contains(p)) {
                            Pixel(p, color(index)).draw(&mut frame).unwrap();
                        }
                    }
                }
                if underline {
                    Rectangle::new(
                        point(x, y.saturating_add(height.saturating_sub(2))),
                        Size::new(w, 2),
                    )
                    .intersection(&frame.bounding_box())
                    .into_styled(PrimitiveStyle::with_fill(color(index)))
                    .draw(&mut frame)
                    .unwrap();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scene_pixels_follow_header_down_page_order_and_background_erases() {
        let scene = Scene::from_bytes(&[
            1, 0, 0, 0, 0, 32, 0, 128, 0, 1, 0, 1, 1, 0, 2, 0, 255, 255, 255, 255, 0, 0,
        ])
        .unwrap();
        let mut frame = [0; FRAME_BYTES];
        encode_scene(&scene, &mut frame);
        assert_eq!(frame[0], 1);
        assert_eq!(frame[125], 1);
        assert_eq!(frame[126], 255);
        assert_eq!(frame[511], 255);
        assert_eq!(frame[510], 255);
        assert_eq!(frame[509], 0);
        encode_scene(&Scene::EMPTY, &mut frame);
        assert_eq!(frame, [0; FRAME_BYTES]);
    }

    #[test]
    fn text_grid_outline_line_and_arc_draw_inside_their_bands() {
        let commands: &[&[u8]] = &[
            &[
                3, 0, 0, 0, 0, 1, 0, 8, b'M', b'e', b'n', b'u', b' ', b'1', b'/', b'2',
            ],
            &[4, 0, 0, 0, 0, 16, 0, 16, 0, 1, 0x81, 0x42],
            &[2, 4, 0, 2, 0, 16, 0, 10, 0, 8, 3],
            &[5, 0, 0, 0, 0, 12, 0, 14, 0, 1, 2],
            &[6, 8, 0, 8, 0, 7, 0, 0, 0, 1, 2, 90],
        ];
        let mut frame = [0; FRAME_BYTES];
        for bytes in commands {
            encode_scene(&Scene::from_bytes(bytes).unwrap(), &mut frame);
            assert!(frame.iter().any(|&byte| byte != 0));
            assert!(
                frame
                    .chunks_exact(128)
                    .all(|page| page[..112].iter().all(|&byte| byte == 0))
            );
        }
    }
}
