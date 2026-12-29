use kb_component_runtime::{DisplayGuest, Error};
use kb_display::{Panel, Scene};

pub(crate) fn render(
    guest: &mut impl DisplayGuest,
    panel: Panel,
    model: &[u8],
    detail: &str,
) -> Result<Scene, Error> {
    let (width, height) = panel.dimensions();
    let bytes = guest.render(width, height, model, detail)?;
    kb_display::hosts::render(bytes.as_slice(), model, detail, panel).ok_or(Error::InvalidReturn)
}
