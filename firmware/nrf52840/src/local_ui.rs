use crate::ble_bonds;
use kb_client_session::{Links, Model, Session};
use kb_core::{
    controls::{Controls, Mode, Shortcuts},
    split::Layout,
};
use kb_display::Panel;
use kb_display::hosts::{Page, View};

pub(crate) struct LocalUi {
    pub controls: Controls,
    panel: Panel,
    cached: Option<((View, u8, u8, u32), Page)>,
}

impl LocalUi {
    pub fn new(panel: Panel, app: &mut Session) -> Self {
        let (width, height) = panel.dimensions();
        app.set_viewport(width, height);
        app.enable_host_switch();
        Self {
            controls: Controls::default(),
            panel,
            cached: None,
        }
    }
    pub fn project(
        &mut self,
        app: &mut Session,
        mut model: Model,
        links: Links,
        mode: Mode,
        side: Layout,
        shortcuts: Shortcuts,
    ) -> Model {
        if self.controls.screen() != 0 {
            model = Model::shortcut(links, &self.controls, mode, side, shortcuts);
        } else {
            model.set_layout(mode, side);
        }
        if shortcuts.host {
            self.labels(&mut model, app);
        }
        model
    }

    fn labels(&mut self, model: &mut Model, app: &mut Session) {
        let bytes = model.bytes.as_slice();
        if bytes.len() != 17 {
            return;
        }
        let (view, cursor, part) = match bytes {
            [15, selected @ 0..=6, ..] => (View::Menu, *selected, app.host_part()),
            [0, .., slot @ 1..=5, _] => (View::Home, *slot, 0),
            [20, ..] => {
                let (slot, part) = self.controls.cursor();
                (View::Shortcut, slot, part)
            }
            _ => return,
        };
        let key = (view, cursor, part, ble_bonds::revision());
        if self.cached.as_ref().is_none_or(|(prev, _)| *prev != key) {
            let page =
                ble_bonds::with_labels(|names| Page::build(view, self.panel, cursor, part, names));
            self.cached = Some((key, page));
        }
        let page = &self.cached.as_ref().unwrap().1;
        if view == View::Menu {
            app.set_host_more(page.more);
        }
        if view == View::Shortcut {
            self.controls.set_more(page.more);
        }
        model.set_host_page(&page.bytes);
    }
}
