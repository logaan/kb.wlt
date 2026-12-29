use kb_client_session::{Change, Guest, Session};
use kb_core::{
    controls::{Choice, Controls, Shortcuts},
    host_target::Target,
    matrix_link::{braille_keys, shortcut_keys},
};

pub fn shortcuts(target: Target) -> Shortcuts {
    Shortcuts {
        chord: 0x60,
        modes: 4,
        target,
        host: true,
    }
}

pub fn update<G: Guest>(
    app: &mut Session,
    controls: &mut Controls,
    matrix: u64,
    now: u32,
    target: Target,
    guest: &mut G,
) -> Result<Option<Change>, G::Error> {
    let keys = braille_keys(matrix);
    let (consumed, choice) = controls.sample(shortcut_keys(matrix), shortcuts(target));
    if consumed {
        app.cancel_for_link_change(keys);
        Ok(match choice {
            Some(Choice::Target(target)) => Some(Change {
                target: Some(target),
                ..Default::default()
            }),
            _ => None,
        })
    } else {
        app.update(keys, now, guest).map(Some)
    }
}
