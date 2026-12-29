use crate::{
    Links, Model,
    labels::{Label, release_label},
};
use kb_core::KeyStroke;

#[derive(Default)]
pub struct TypingPreview {
    released: Option<(u32, Label)>,
}

impl TypingPreview {
    pub fn released(&mut self, strokes: &[KeyStroke], now: u32) {
        if !strokes.is_empty() {
            let label = release_label(strokes, false);
            if !label.as_str().is_empty() {
                self.released = Some((now, label));
            }
        }
    }

    pub fn clear(&mut self) {
        self.released = None;
    }

    pub fn show(&mut self, mut model: Model, links: Links, now: u32) -> Model {
        let bytes = model.bytes.as_slice();
        if bytes.first() != Some(&1) {
            self.clear();
            return model;
        }
        let held = bytes.get(3..5).is_some_and(|held| held != [0, 0]);
        let buffered = bytes.get(10).is_some_and(|&count| count != 0);
        if held || buffered {
            self.clear();
            return model;
        }
        if let Some((timestamp, label)) = self.released {
            if now.wrapping_sub(timestamp) < 1000 {
                model.detail = label;
                return model;
            }
            self.clear();
        }
        Model::home(links)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;
    use kb_core::preferences::Settings;

    #[test]
    fn released_preview_expires_and_respects_active_cells_and_menus() {
        let links = Links::default();
        let typing = Session::new(Settings::default()).model(links);
        let mut preview = TypingPreview::default();
        assert_eq!(preview.show(typing, links, 0).bytes.as_slice()[0], 0);
        preview.released(&[KeyStroke::new(4, 0)], u32::MAX - 30);
        assert_eq!(preview.show(typing, links, 968).detail.as_str(), "a");
        assert_eq!(preview.show(typing, links, 969).bytes.as_slice()[0], 0);
        preview.released(&[KeyStroke::new(4, 0)], 0);
        let mut active = typing;
        active.bytes.as_mut_slice()[3] = 1;
        assert!(preview.show(active, links, 10) == active);
        active.bytes.as_mut_slice()[3] = 0;
        active.bytes.as_mut_slice()[10] = 1;
        assert!(preview.show(active, links, 100) == active);
        assert_eq!(preview.show(typing, links, 101).bytes.as_slice()[0], 0);
        preview.released(&[KeyStroke::new(5, 0)], 1000);
        let mut menu = typing;
        menu.bytes.as_mut_slice()[0] = 2;
        assert!(preview.show(menu, links, 1010) == menu);
        assert_eq!(preview.show(typing, links, 1020).bytes.as_slice()[0], 0);
    }
}
