use crate::ble_bonds;
use kb_client_session::{Model, Session};
use kb_display::hosts::{Page, View};

#[derive(Default)]
pub(crate) struct HostLabels {
    cached: Option<((View, u8, u8, u32), Page)>,
}

impl HostLabels {
    pub fn apply(
        &mut self,
        model: &mut Model,
        app: &mut Session,
        shortcut: Option<(u8, u8)>,
    ) -> bool {
        let bytes = model.bytes.as_slice();
        if bytes.len() != 17 {
            return false;
        }
        let (view, cursor, part) = if let Some((cursor, part)) = shortcut {
            (View::Shortcut, cursor, part)
        } else {
            match bytes {
                [15, selected @ 0..=6, ..] => (View::Menu, *selected, app.host_part()),
                [0, .., slot @ 1..=5, _] => (View::Home, *slot, 0),
                _ => return false,
            }
        };
        let key = (view, cursor, part, ble_bonds::revision());
        if self.cached.as_ref().is_none_or(|(prev, _)| *prev != key) {
            let page = ble_bonds::with_labels(|names| {
                Page::build(view, !cfg!(feature = "toucan-display"), cursor, part, names)
            });
            self.cached = Some((key, page));
        }
        let page = &self.cached.as_ref().unwrap().1;
        if view == View::Menu {
            app.set_host_more(page.more);
        }
        model.set_host_page(&page.bytes);
        page.more
    }
}
