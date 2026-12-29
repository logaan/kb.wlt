use kb_client_session::{
    BOOTLOADER_LEFT, BOOTLOADER_PROSPECTOR, BOOTLOADER_RIGHT, Change, Guest, Links, Model,
    Navigation, Session, Viewport,
};
use kb_component_runtime::{BrailleComponent, DisplayGuest, KeyboardComponent};
use kb_core::{
    KeyStroke,
    host_target::{Target, TargetConnection},
    pipeline::{Action, Input, Key, KeyEvent, KeyState},
    preferences::{BrailleMode, Settings},
    reference::{LEADER, SPACE},
};

const TOUCAN: &[u8] =
    include_bytes!("../../../clients/components/generated/toucan-keymap/keyboard.core.wasm");
const PAINTBRUSH: &[u8] = include_bytes!("../../../clients/components/generated/braille.core.wasm");

fn commands(mut scene: &[u8]) -> Vec<&[u8]> {
    let mut result = Vec::new();
    while let Some(opcode) = scene.first() {
        let len = match opcode {
            1 | 2 | 5 => 11,
            4 | 6 => 12,
            3 => 8 + usize::from(scene[7]),
            _ => panic!("unexpected scene command {opcode}"),
        };
        let (command, rest) = scene.split_at(len);
        result.push(command);
        scene = rest;
    }
    result
}

fn labels(scene: &[u8]) -> Vec<&str> {
    commands(scene)
        .into_iter()
        .filter(|command| command[0] == 3)
        .map(|command| std::str::from_utf8(&command[8..]).unwrap())
        .collect()
}

fn masks(scene: &[u8]) -> Vec<(u8, bool)> {
    commands(scene)
        .into_iter()
        .filter(|command| command[0] == 4)
        .map(|command| (command[9], command[10] & 0x80 != 0))
        .collect()
}

fn key(session: &mut Session, guest: &mut impl DisplayGuest, keys: u16) -> Change {
    session.update(keys, 10, guest).unwrap()
}

fn tap(session: &mut Session, guest: &mut impl DisplayGuest, cell: u16) -> Change {
    assert!(key(session, guest, cell).strokes.is_empty());
    key(session, guest, 0)
}

fn screen(session: &Session) -> (u8, u16) {
    let model = session.model(Links::default());
    let bytes = model.bytes.as_slice();
    (bytes[0], u16::from_le_bytes([bytes[1], bytes[2]]))
}

fn base_press(guest: &KeyboardComponent) {
    let input = Input::<1>::with_events(
        0,
        &[KeyEvent {
            position: 13,
            state: KeyState::Pressed,
            timestamp_ms: 0,
        }],
    )
    .unwrap();
    let result = guest.process::<42, 1, 1>(&[], &input).unwrap();
    assert_eq!(
        result.actions.as_slice(),
        &[Action::Press(Key {
            usage: 4,
            modifiers: 0,
        })],
    );
}

#[test]
fn debug_requests_only_the_selected_available_devices_on_activation() {
    let mut guest = KeyboardComponent::new(TOUCAN).unwrap();
    let mut session = Session::new(Settings::default());
    session.set_bootloader_devices(BOOTLOADER_LEFT | BOOTLOADER_RIGHT | BOOTLOADER_PROSPECTOR);
    for cell in [LEADER, SPACE | 25, SPACE | 64] {
        assert_eq!(tap(&mut session, &mut guest, cell).bootloader, 0);
    }
    assert_eq!(screen(&session), (14, 0));
    for cell in [SPACE | 64, SPACE | 8, SPACE | 8, SPACE | 64, SPACE | 8] {
        assert_eq!(tap(&mut session, &mut guest, cell).bootloader, 0);
    }
    let requested = BOOTLOADER_LEFT | BOOTLOADER_PROSPECTOR;
    let model = session.model(Links::default());
    assert_eq!(model.bytes.as_slice()[16], requested);
    let wide = guest.render(280, 240, model.bytes.as_slice(), "").unwrap();
    let labels = labels(wide.as_slice());
    assert!(
        labels
            .windows(2)
            .any(|line| line == ["Left half", "Selected"])
    );
    assert!(
        labels
            .windows(2)
            .any(|line| line == ["Right half", "Ready"])
    );
    assert!(
        labels
            .windows(2)
            .any(|line| line == ["Prospector", "Selected"])
    );
    let narrow = guest.render(144, 168, model.bytes.as_slice(), "").unwrap();
    let narrow = commands(narrow.as_slice());
    assert_eq!(
        narrow
            .iter()
            .filter(|cmd| cmd[0] == 2 && cmd[1] == 122 && cmd[5] == 16)
            .count(),
        3
    );
    assert_eq!(
        narrow
            .iter()
            .filter(|cmd| cmd[0] == 1 && cmd[1] == 126 && cmd[5] == 8)
            .count(),
        2
    );
    assert_eq!(
        tap(&mut session, &mut guest, SPACE | 64).bootloader,
        requested
    );
    session.bootloader_result(requested, BOOTLOADER_PROSPECTOR);
    session.set_bootloader_devices(BOOTLOADER_LEFT | BOOTLOADER_RIGHT);
    session.cancel_for_link_change(0);
    assert_eq!(screen(&session), (14, 3));
    let model = session.model(Links::default());
    assert_eq!(model.bytes.as_slice()[15..18], [3, BOOTLOADER_LEFT, 4]);
    assert_eq!(tap(&mut session, &mut guest, SPACE | 3).bootloader, 0);
    assert_eq!(screen(&session), (9, 0));
    assert_eq!(tap(&mut session, &mut guest, SPACE | 64).bootloader, 0);
    assert_eq!(session.model(Links::default()).bytes.as_slice()[16], 0);
}

#[test]
fn debug_ignores_unavailable_devices_and_empty_requests() {
    let mut guest = BrailleComponent::new(PAINTBRUSH).unwrap();
    let mut session = Session::new(Settings::default());
    session.set_bootloader_devices(BOOTLOADER_PROSPECTOR);
    for cell in [LEADER, SPACE | 25, SPACE | 64, SPACE | 64] {
        assert_eq!(tap(&mut session, &mut guest, cell).bootloader, 0);
    }
    assert_eq!(
        session.model(Links::default()).bytes.as_slice()[15..18],
        [4, 0, 2]
    );
    for cell in [SPACE | 8, SPACE | 8, SPACE | 8, SPACE | 64] {
        assert_eq!(tap(&mut session, &mut guest, cell).bootloader, 0);
    }
    assert_eq!(session.model(Links::default()).bytes.as_slice()[17], 1);
    tap(&mut session, &mut guest, SPACE | 1);
    tap(&mut session, &mut guest, SPACE | 64);
    tap(&mut session, &mut guest, SPACE | 8);
    assert_eq!(
        tap(&mut session, &mut guest, SPACE | 64).bootloader,
        BOOTLOADER_PROSPECTOR
    );
}

#[test]
fn both_production_clients_render_host_status_independently_of_batteries() {
    let mut toucan = KeyboardComponent::new(TOUCAN).unwrap();
    let mut paintbrush = BrailleComponent::new(PAINTBRUSH).unwrap();
    for guest in [&mut toucan as &mut dyn DisplayGuest, &mut paintbrush] {
        for (width, height) in [(144, 168), (280, 240)] {
            let links = Links {
                online: 0b001,
                battery: [85, 10],
                target: Target::Prospector,
                connection: TargetConnection::Connected,
            };
            let model = Model::home(links);
            let scene = guest
                .render(width, height, model.bytes.as_slice(), "")
                .unwrap();
            assert_eq!(
                labels(scene.as_slice()),
                if width == 144 {
                    &["Prospector", "Connected", "85%", "Offline", "Space+q or"][..]
                } else {
                    &["Prospector", "Connected", "85%", "Offline"][..]
                }
            );
            if width == 144 {
                assert_eq!(masks(scene.as_slice()), [(31, true)]);
            }
            let scene = commands(scene.as_slice());
            assert!(
                scene
                    .iter()
                    .any(|command| command[0] == 2 && command[9] == 5)
            );
            assert!(
                scene
                    .iter()
                    .any(|command| command[0] == 2 && command[9] == 6)
            );
            for (selection, name) in ["Prospector", "BT 1", "BT 2", "BT 3", "BT 4", "BT 5", "USB"]
                .into_iter()
                .enumerate()
            {
                for (connection, status) in [
                    (TargetConnection::Offline, "Offline"),
                    (TargetConnection::Connecting, "Connecting"),
                    (TargetConnection::Connected, "Connected"),
                ] {
                    let model = Model::home(Links {
                        target: Target::from_byte(selection as u8).unwrap(),
                        connection,
                        ..links
                    });
                    let scene = guest
                        .render(width, height, model.bytes.as_slice(), "")
                        .unwrap();
                    let mut expected = vec![name, status, "85%", "Offline"];
                    if width == 144 {
                        expected.push("Space+q or");
                    }
                    assert_eq!(labels(scene.as_slice()), expected);
                }
            }
        }
        let unavailable = Model::home(Links::default());
        let scene = guest
            .render(280, 240, unavailable.bytes.as_slice(), "")
            .unwrap();
        assert_eq!(
            labels(scene.as_slice()),
            ["Awaiting target", "Offline", "Offline"]
        );
    }
}

#[test]
fn toucan_previews_and_emits_braille_in_its_normal_keyboard_instance() {
    let mut guest = KeyboardComponent::new(TOUCAN).unwrap();
    let mut session = Session::new(Settings::default());
    base_press(&guest);
    let idle = session.model(Links::default());
    let idle = guest
        .render(280, 240, idle.bytes.as_slice(), idle.detail.as_str())
        .unwrap();
    assert_eq!(masks(idle.as_slice()), [(0, false)]);
    assert!(labels(idle.as_slice()).is_empty());

    assert!(key(&mut session, &mut guest, 19).strokes.is_empty());
    let held = session.model(Links::default());
    let held = guest
        .render(280, 240, held.bytes.as_slice(), held.detail.as_str())
        .unwrap();
    assert_eq!(masks(held.as_slice()), [(13, false)]);
    assert_eq!(labels(held.as_slice()), ["h"]);
    assert_eq!(
        key(&mut session, &mut guest, 0).strokes.as_slice(),
        &[KeyStroke::from_ascii(b'h').unwrap()],
    );
    let settled = session.model(Links::default());
    assert!(settled.detail.as_str().is_empty());
    base_press(&guest);
}

#[test]
fn held_space_navigation_help_and_editing_use_real_chords() {
    let mut guest = KeyboardComponent::new(TOUCAN).unwrap();
    let mut session = Session::new(Settings::default());
    for (keys, expected) in [
        (LEADER, (1, 0)),
        (SPACE, (2, 0)),
        (SPACE | 32, (2, 0)),
        (SPACE, (2, 1)),
        (SPACE | 17, (2, 1)),
        (SPACE, (7, 0)),
        (0, (7, 0)),
    ] {
        assert!(key(&mut session, &mut guest, keys).strokes.is_empty());
        assert_eq!(screen(&session), expected);
    }
    assert!(tap(&mut session, &mut guest, 19).strokes.is_empty());
    assert_eq!(screen(&session), (13, 0));
    tap(&mut session, &mut guest, SPACE | 3);
    assert_eq!(screen(&session), (7, 0));
    assert!(tap(&mut session, &mut guest, SPACE | 17).save);
    assert_eq!(session.settings.mode, BrailleMode::Ueb1);

    tap(&mut session, &mut guest, SPACE | 3);
    assert_eq!(screen(&session), (6, 1));
    tap(&mut session, &mut guest, 3);
    assert_eq!(screen(&session), (8, 0));
    tap(&mut session, &mut guest, SPACE | 17);
    assert_eq!(screen(&session), (10, 0));
    tap(&mut session, &mut guest, SPACE | 17);
    assert_eq!(screen(&session).0, 11);
    tap(&mut session, &mut guest, SPACE | 19);
    assert_eq!(screen(&session), (13, 0));
    tap(&mut session, &mut guest, SPACE | 3);
    assert_eq!(screen(&session).0, 11);
    tap(&mut session, &mut guest, 19);
    assert_eq!(screen(&session).0, 12);
    tap(&mut session, &mut guest, 45);
    assert!(tap(&mut session, &mut guest, SPACE | 17).save);
    assert_eq!(screen(&session), (8, 0));
    assert_eq!(session.settings.bindings[0].trigger(), &[19]);
    assert_eq!(session.settings.bindings[0].text(), b"x");
}

#[test]
fn reference_fills_responsive_pairs_and_preserves_navigation() {
    let mut guest = BrailleComponent::new(PAINTBRUSH).unwrap();
    for (width, height) in [(144, 168), (280, 240)] {
        let page = guest.render(width, height, &[4, 0, 1], "").unwrap();
        let labels = labels(page.as_slice());
        assert_eq!(labels[0], "Capitals");
        let visible = if width == 280 { 16 } else { 12 };
        let letters = [
            "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P",
        ];
        assert_eq!(labels[1..=visible], letters[..visible]);
        assert_eq!(labels[visible + 1], "(H)elp (");
        assert_eq!(masks(page.as_slice()).last(), Some(&(13, false)));

        let nav_reference = guest.render(width, height, &[4, 0, 4], "").unwrap();
        assert_eq!(masks(nav_reference.as_slice())[0], (1, true));
    }
    let transition = |value: u32| (value as u8, (value >> 8) as u16, (value >> 24) as u8);
    for (cell, expected) in [
        (SPACE | 1, (4, 256, 0)),
        (SPACE | 8, (4, 257, 0)),
        (SPACE | 32, (4, 260, 0)),
        (SPACE | 56, (4, 281, 0)),
        (SPACE | 57, (4, 272, 0)),
        (SPACE | 17, (5, 256, 0)),
        (SPACE | 3, (3, 1, 0)),
        (53, (4, 281, 0)),
        (19, (13, 0, 4)),
        (29, (4, 512, 0)),
    ] {
        assert_eq!(
            transition(
                guest
                    .navigate(
                        4,
                        256,
                        cell,
                        Viewport {
                            width: 280,
                            height: 240,
                            host_switch: false
                        }
                    )
                    .unwrap()
            ),
            expected,
        );
    }
}

#[test]
fn page_moves_track_the_viewport_and_help_explains_navigation() {
    let mut guest = KeyboardComponent::new(TOUCAN).unwrap();
    let mut session = Session::new(Settings::default());
    session.set_viewport(144, 168);
    tap(&mut session, &mut guest, LEADER);
    tap(&mut session, &mut guest, 3);
    assert_eq!(screen(&session), (8, 0));
    tap(&mut session, &mut guest, SPACE | 57);
    assert_eq!(screen(&session), (8, 2));
    session.set_viewport(280, 240);
    tap(&mut session, &mut guest, SPACE | 57);
    assert_eq!(screen(&session), (8, 5));
    tap(&mut session, &mut guest, 19);
    for page in [
        ["Back", "Enter", "Left", "Right"].as_slice(),
        &["Up", "Down", "Home", "End"],
        &["Page Up", "Page Down"],
    ] {
        let help = session.model(Links::default());
        for (width, height) in [(280, 240), (144, 168)] {
            let display = guest
                .render(width, height, help.bytes.as_slice(), "")
                .unwrap();
            let labels = labels(display.as_slice());
            assert_eq!(&labels[1..=page.len()], page);
            if page[0] == "Back" {
                assert_eq!(
                    &masks(display.as_slice())[..2],
                    &[(0b0101, true), (0b1001, true)]
                );
            }
            assert!(!labels.iter().any(|label| label.ends_with("= Space")));
        }
        tap(&mut session, &mut guest, 29);
    }
}

#[test]
fn momentary_release_emits_final_chord_and_buffer_previews_pending_output() {
    let mut guest = KeyboardComponent::new(TOUCAN).unwrap();
    let mut session = Session::new(Settings::default());
    key(&mut session, &mut guest, 19);
    let released = session.finish_momentary(Some(0), 10, &mut guest).unwrap();
    assert_eq!(
        released.strokes.as_slice(),
        &[KeyStroke::from_ascii(b'h').unwrap()]
    );
    assert!(session.model(Links::default()).detail.as_str().is_empty());
    key(&mut session, &mut guest, 19);
    let cancelled = session.finish_momentary(None, 10, &mut guest).unwrap();
    assert!(cancelled.strokes.is_empty());

    session.settings.set_binding(0, &[1, 3], b"about").unwrap();
    assert!(tap(&mut session, &mut guest, 1).strokes.is_empty());
    let buffered = session.model(Links::default());
    assert_eq!(buffered.bytes.as_slice()[10], 1);
    assert_eq!(buffered.detail.as_str(), "a");
    let expansion = tap(&mut session, &mut guest, 3);
    let expected: Vec<_> = b"about"
        .iter()
        .map(|byte| KeyStroke::from_ascii(*byte).unwrap())
        .collect();
    assert_eq!(expansion.strokes.as_slice(), expected);
}

#[test]
fn alphabet_cells_and_help_parentheses_have_separate_visual_slots() {
    let mut guest = KeyboardComponent::new(TOUCAN).unwrap();
    for (width, height, selected, m_width, prefix_width) in
        [(280, 240, 0, 30, 103), (144, 168, 12, 21, 73)]
    {
        let model = [4, selected, 0];
        let scene = guest.render(width, height, &model, "").unwrap();
        let atoms = commands(scene.as_slice());
        let find = |label: &str| {
            atoms
                .iter()
                .position(|command| command[0] == 3 && &command[8..] == label.as_bytes())
                .unwrap()
        };
        let x = |command: &[u8]| u16::from_le_bytes([command[1], command[2]]);
        let m = find("m");
        assert_eq!(atoms[m + 1][0], 4);
        assert!(x(atoms[m + 1]) >= x(atoms[m]) + m_width + 2);

        let help = find("(H)elp (");
        let dots = atoms[help + 1];
        let closing = atoms[help + 2];
        assert_eq!(dots[0], 4);
        assert_eq!(&closing[8..], b")");
        assert!(x(dots) >= x(atoms[help]) + prefix_width + 4);
        assert!(x(closing) >= x(dots) + u16::from_le_bytes([dots[5], dots[6]]) + 4);
    }
}

#[test]
fn toucan_selects_every_target_by_chord_with_the_relay_offline() {
    let mut guest = KeyboardComponent::new(TOUCAN).unwrap();
    for (width, height) in [(144, 168), (280, 240)] {
        for (selection, target) in
            (0..7).filter_map(|index| Target::from_byte(index).map(|target| (index, target)))
        {
            let mut session = Session::new(Settings::default());
            session.enable_host_switch();
            session.set_viewport(width, height);
            let links = Links {
                online: 1,
                target: Target::Prospector,
                connection: TargetConnection::Connecting,
                ..Links::default()
            };
            tap(&mut session, &mut guest, LEADER);
            let model = session.model(links);
            let scene = guest
                .render(width, height, model.bytes.as_slice(), "")
                .unwrap();
            assert!(labels(scene.as_slice()).contains(&"(T)arget"));
            tap(&mut session, &mut guest, 30);
            assert_eq!(screen(&session), (15, 0));
            for _ in 0..selection {
                tap(&mut session, &mut guest, SPACE | 8);
            }
            session.cancel_for_link_change(0);
            assert_eq!(screen(&session), (15, u16::from(selection)));
            key(&mut session, &mut guest, SPACE | 64);
            let change = key(&mut session, &mut guest, SPACE);
            assert_eq!(change.target, Some(target));
            session.cancel_for_link_change(SPACE);
            assert!(key(&mut session, &mut guest, SPACE).strokes.is_empty());
            assert!(key(&mut session, &mut guest, 0).strokes.is_empty());
            assert_eq!(screen(&session), (0, 0));
            assert_eq!(
                tap(&mut session, &mut guest, 1).strokes.as_slice(),
                &[KeyStroke::from_ascii(b'a').unwrap()]
            );
        }
    }
    let mut paintbrush = Session::new(Settings::default());
    tap(&mut paintbrush, &mut guest, LEADER);
    assert!(tap(&mut paintbrush, &mut guest, 30).target.is_none());
    assert_eq!(screen(&paintbrush), (2, 0));
}

#[test]
fn browse_overflow_before_moving_to_the_next_bluetooth_host() {
    let mut guest = KeyboardComponent::new(TOUCAN).unwrap();
    let mut session = Session::new(Settings::default());
    session.enable_host_switch();
    session.set_host_target(Target::Bluetooth1);
    tap(&mut session, &mut guest, LEADER);
    tap(&mut session, &mut guest, 30);
    session.set_host_more(true);
    session
        .navigate_action(Navigation::Down, &mut guest)
        .unwrap();
    assert_eq!(screen(&session), (15, 1));
    assert_eq!(session.host_part(), 1);
    session.set_host_more(false);
    session.navigate_action(Navigation::Up, &mut guest).unwrap();
    assert_eq!(screen(&session), (15, 1));
    assert_eq!(session.host_part(), 0);
    session.set_host_more(true);
    tap(&mut session, &mut guest, 29);
    session.set_host_more(false);
    tap(&mut session, &mut guest, 29);
    assert_eq!(screen(&session), (15, 2));
    assert_eq!(session.host_part(), 0);
}

#[test]
fn toucan_settings_keeps_the_host_picker_visible_after_radio_actions() {
    use kb_core::menu::BluetoothAction;
    let mut guest = KeyboardComponent::new(TOUCAN).unwrap();
    let mut session = Session::new(Settings::default());
    session.enable_host_switch();
    session.set_host_target(Target::Bluetooth2);
    session.set_viewport(144, 168);
    tap(&mut session, &mut guest, LEADER);
    tap(&mut session, &mut guest, 9);
    for (action, notice) in [
        (BluetoothAction::Reconnect, "Retry queued"),
        (BluetoothAction::ClearBonds, "Clear queued"),
    ] {
        tap(&mut session, &mut guest, SPACE | 8);
        assert_eq!(
            tap(&mut session, &mut guest, SPACE | 64).bluetooth,
            Some(action)
        );
        let model = session.model(Links::default());
        let scene = guest.render(144, 168, model.bytes.as_slice(), "").unwrap();
        let text = labels(scene.as_slice());
        assert!(text.contains(&"(T)arget") && text.contains(&notice));
    }
    tap(&mut session, &mut guest, SPACE | 8);
    assert_eq!(tap(&mut session, &mut guest, SPACE | 64).bluetooth, None);
    assert_eq!(screen(&session), (15, 2));
    assert_eq!(session.model(Links::default()).bytes.as_slice()[11], 0);
    tap(&mut session, &mut guest, SPACE | 3);
    assert_eq!(screen(&session), (7, 3));
    tap(&mut session, &mut guest, 30);
    assert_eq!(screen(&session), (15, 2));
}

#[test]
fn toucan_help_teaches_the_on_keyboard_host_picker() {
    let mut guest = KeyboardComponent::new(TOUCAN).unwrap();
    let mut session = Session::new(Settings::default());
    session.enable_host_switch();
    tap(&mut session, &mut guest, LEADER);
    tap(&mut session, &mut guest, 19);
    for _ in 0..3 {
        tap(&mut session, &mut guest, 29);
    }
    assert_eq!(screen(&session), (13, 12));
    let model = session.model(Links::default());
    let scene = guest
        .render(280, 240, model.bytes.as_slice(), model.detail.as_str())
        .unwrap();
    let labels = labels(scene.as_slice());
    assert_eq!(
        labels[..5],
        [
            "Host Target",
            "Braille menu",
            "T for Target",
            "Up / Down",
            "Return picks"
        ],
    );
}

#[test]
fn semantic_navigation_opens_the_menu_without_consuming_the_first_gesture() {
    let mut guest = KeyboardComponent::new(TOUCAN).unwrap();
    for action in [
        Navigation::Up,
        Navigation::Down,
        Navigation::Left,
        Navigation::Right,
        Navigation::Enter,
        Navigation::Escape,
    ] {
        let mut session = Session::new(Settings::default());
        let change = session.navigate_action(action, &mut guest).unwrap();
        assert_eq!(screen(&session), (2, 0));
        assert!(session.menu_open());
        assert!(change.reset && change.bootloader == 0 && change.target.is_none());
        tap(&mut session, &mut guest, 23);
        assert_eq!(screen(&session), (3, 0));
        session
            .navigate_action(Navigation::Enter, &mut guest)
            .unwrap();
        assert_eq!(screen(&session), (4, 0));
    }
}

#[test]
fn a_standalone_prospector_can_enter_only_its_own_bootloader_by_touch() {
    let mut guest = KeyboardComponent::new(TOUCAN).unwrap();
    let mut session = Session::new(Settings::default());
    session.enable_standalone_receiver_menu();
    session.set_bootloader_devices(BOOTLOADER_PROSPECTOR);
    session
        .navigate_action(Navigation::Enter, &mut guest)
        .unwrap();
    let scene = guest
        .render(
            280,
            240,
            session.model(Links::default()).bytes.as_slice(),
            "",
        )
        .unwrap();
    assert_eq!(
        labels(scene.as_slice()),
        ["Prospector", "Reference", "Debug", "Touch Help"]
    );
    for action in [
        Navigation::Down,
        Navigation::Right,
        Navigation::Left,
        Navigation::Enter,
        Navigation::Enter,
    ] {
        assert_eq!(
            session
                .navigate_action(action, &mut guest)
                .unwrap()
                .bootloader,
            0
        );
    }
    assert_eq!(screen(&session), (14, 0));
    for action in [Navigation::Enter, Navigation::Down, Navigation::Enter] {
        assert_eq!(
            session
                .navigate_action(action, &mut guest)
                .unwrap()
                .bootloader,
            0
        );
        let model = session.model(Links::default());
        assert_eq!(model.bytes.as_slice()[16], 0);
    }
    session
        .navigate_action(Navigation::Down, &mut guest)
        .unwrap();
    session
        .navigate_action(Navigation::Enter, &mut guest)
        .unwrap();
    session
        .navigate_action(Navigation::Down, &mut guest)
        .unwrap();
    assert_eq!(
        session
            .navigate_action(Navigation::Enter, &mut guest)
            .unwrap()
            .bootloader,
        BOOTLOADER_PROSPECTOR
    );
    session
        .navigate_action(Navigation::Escape, &mut guest)
        .unwrap();
    assert_eq!(screen(&session), (9, 0));
}

#[test]
fn live_preview_and_release_use_the_same_recent_held_chord() {
    use kb_core::chord::RELEASE_GRACE_MS;

    let mut guest = KeyboardComponent::new(TOUCAN).unwrap();
    for mode in [BrailleMode::Computer8, BrailleMode::Ueb1] {
        let mut session = Session::new(Settings {
            mode,
            ..Settings::default()
        });
        for (keys, time, prospective) in [
            (3, 0, "b"),
            (1, 10, "b"),
            (1, 10 + RELEASE_GRACE_MS - 1, "b"),
            (1, 10 + RELEASE_GRACE_MS, "a"),
        ] {
            assert!(
                session
                    .update(keys, time, &mut guest)
                    .unwrap()
                    .strokes
                    .is_empty()
            );
            let model = session.model(Links::default());
            assert_eq!(model.detail.as_str(), prospective);
            let scene = guest
                .render(144, 168, model.bytes.as_slice(), model.detail.as_str())
                .unwrap();
            assert_eq!(
                masks(scene.as_slice())[0],
                (if keys == 3 { 5 } else { 1 }, false)
            );
            assert_eq!(labels(scene.as_slice()), [prospective]);
        }
        let emitted = session
            .update(0, 11 + RELEASE_GRACE_MS, &mut guest)
            .unwrap();
        assert_eq!(
            emitted.strokes.as_slice(),
            &[KeyStroke::from_ascii(b'a').unwrap()]
        );
        assert!(
            session
                .update(0, 12 + RELEASE_GRACE_MS, &mut guest)
                .unwrap()
                .strokes
                .is_empty()
        );
        assert!(session.model(Links::default()).detail.as_str().is_empty());
    }
}

#[test]
fn quick_staggered_releases_stay_together_but_cancel_drops_the_remaining_chord() {
    use kb_core::chord::RELEASE_GRACE_MS;

    let mut guest = KeyboardComponent::new(TOUCAN).unwrap();
    let mut session = Session::new(Settings::default());
    for (elapsed, expected) in [(RELEASE_GRACE_MS - 1, b'b'), (RELEASE_GRACE_MS, b'a')] {
        session.update(3, 0, &mut guest).unwrap();
        session.update(1, 5, &mut guest).unwrap();
        let emitted = session.update(0, 5 + elapsed, &mut guest).unwrap();
        assert_eq!(
            emitted.strokes.as_slice(),
            &[KeyStroke::from_ascii(expected).unwrap()]
        );
    }

    session.update(3, 100, &mut guest).unwrap();
    session.update(1, 110, &mut guest).unwrap();
    session.cancel(1);
    assert!(
        session
            .update(0, 120, &mut guest)
            .unwrap()
            .strokes
            .is_empty()
    );
    assert_eq!(
        tap(&mut session, &mut guest, 1).strokes.as_slice(),
        &[KeyStroke::from_ascii(b'a').unwrap()]
    );
}

#[test]
fn correction_matches_saved_contractions_and_held_space_menu_commands() {
    use kb_core::chord::RELEASE_GRACE_MS;

    let mut guest = KeyboardComponent::new(TOUCAN).unwrap();
    let mut session = Session::new(Settings::default());
    session.settings.set_binding(0, &[1, 3], b"about").unwrap();
    assert!(tap(&mut session, &mut guest, 1).strokes.is_empty());
    session.update(7, 20, &mut guest).unwrap();
    session.update(3, 30, &mut guest).unwrap();
    let completed = session
        .update(0, 30 + RELEASE_GRACE_MS, &mut guest)
        .unwrap();
    let expansion: Vec<_> = b"about"
        .iter()
        .map(|byte| KeyStroke::from_ascii(*byte).unwrap())
        .collect();
    assert_eq!(completed.strokes.as_slice(), expansion);

    session.update(LEADER | 64, 100, &mut guest).unwrap();
    session.update(LEADER, 110, &mut guest).unwrap();
    assert!(
        session
            .update(SPACE, 110 + RELEASE_GRACE_MS, &mut guest)
            .unwrap()
            .reset
    );
    assert_eq!(screen(&session), (2, 0));
    session.update(LEADER, 170, &mut guest).unwrap();
    assert!(
        session
            .update(SPACE, 180, &mut guest)
            .unwrap()
            .strokes
            .is_empty()
    );
    assert_eq!(screen(&session), (6, 0));
    assert!(
        session
            .update(0, 185, &mut guest)
            .unwrap()
            .strokes
            .is_empty()
    );

    session.update(19 | 4, 200, &mut guest).unwrap();
    session.update(19, 210, &mut guest).unwrap();
    session
        .update(0, 210 + RELEASE_GRACE_MS, &mut guest)
        .unwrap();
    assert_eq!(screen(&session), (13, 0));
}

#[test]
fn a_released_space_expires_before_the_rest_of_the_chord() {
    use kb_core::chord::RELEASE_GRACE_MS;

    let mut guest = KeyboardComponent::new(TOUCAN).unwrap();
    let mut session = Session::new(Settings::default());
    session.update(SPACE | 1, 0, &mut guest).unwrap();
    session.update(1, 5, &mut guest).unwrap();
    let completed = session.update(0, 5 + RELEASE_GRACE_MS, &mut guest).unwrap();
    assert_eq!(
        completed.strokes.as_slice(),
        &[KeyStroke::from_ascii(b'a').unwrap()]
    );
}

#[test]
fn live_cell_and_its_reserved_preview_slot_form_a_centered_group() {
    let mut guest = KeyboardComponent::new(TOUCAN).unwrap();
    let field = |command: &[u8], offset| u16::from_le_bytes([command[offset], command[offset + 1]]);
    for (width, height, large_font, descent, body_font, former_diameter) in
        [(280, 240, 52, 9, 30, 26), (144, 168, 35, 6, 22, 17)]
    {
        let mut model = [0; 21];
        model[0] = 1;
        model[8..10].fill(255);
        let idle = guest.render(width, height, &model, "").unwrap();
        let idle = commands(idle.as_slice());
        assert_eq!(idle.len(), 1);
        assert_eq!(idle[0][9], 0);
        assert!(field(idle[0], 3) >= 25);
        assert_eq!(field(idle[0], 1) * 2 + field(idle[0], 5), width);
        assert_eq!(idle[0][10] & 0x40, 0x40);
        assert_eq!(
            (field(idle[0], 5) / 2).min(field(idle[0], 7) / 4) - 2,
            former_diameter
        );

        model[3..5].copy_from_slice(&SPACE.wrapping_add(1).to_le_bytes());
        for buffered in [false, true] {
            model[10] = if buffered { 3 } else { 0 };
            model[15..21].copy_from_slice(&[1, 0, 1, 1, 3, 0]);
            let rendered = guest.render(width, height, &model, "a").unwrap();
            let atoms = commands(rendered.as_slice());
            let cell = atoms[0];
            assert_eq!(cell[10] & 0xc0, 0xc0);
            let blank = guest.render(width, height, &model, "").unwrap();
            let blank = commands(blank.as_slice());
            assert!(blank.iter().all(|atom| atom[0] == 4));
            assert_eq!(blank[0], cell);
            if !buffered {
                assert_eq!(field(cell, 3), field(idle[0], 3));
            }
            let text = atoms.iter().find(|atom| atom[0] == 3).unwrap();
            assert_eq!(&text[8..], b"a");
            assert_eq!(text[6], 2);
            let y = field(text, 3);
            assert_eq!(y, field(cell, 3) + field(cell, 7) + 6);
            if !buffered {
                let first_ink = field(cell, 3) + 1;
                let last_ink = y + large_font - descent - 1;
                assert!((first_ink + last_ink).abs_diff(height - 1) <= 1);
            } else {
                assert!(field(atoms[1], 3) >= y + large_font + 6);
            }

            let rendered = guest
                .render(
                    width,
                    height,
                    &model,
                    "bright bold letters fill both displays",
                )
                .unwrap();
            let atoms = commands(rendered.as_slice());
            let cell = atoms[0];
            let history = &atoms[1..if buffered { 4 } else { 1 }];
            assert!(history.iter().all(|marker| marker[10] & 0x40 == 0));
            let mut end = field(cell, 3) + field(cell, 7) + 6;
            let text: Vec<_> = atoms.iter().filter(|atom| atom[0] == 3).collect();
            assert!(text.len() >= 2);
            for line in text {
                assert_eq!(line[6], 0);
                assert!(field(line, 3) >= end);
                end = field(line, 3) + body_font;
            }
            assert!(end + 8 <= height);
            assert!(history.iter().all(|marker| field(marker, 3) >= end + 6));
        }
    }
}

#[test]
fn typing_preview_leaves_no_output_blank_and_names_real_actions() {
    let mut guest = KeyboardComponent::new(TOUCAN).unwrap();
    let mut session = Session::new(Settings::default());
    key(&mut session, &mut guest, 255);
    let unknown = session.model(Links::default());
    assert!(unknown.detail.as_str().is_empty());
    for (width, height) in [(280, 240), (144, 168)] {
        let scene = guest
            .render(
                width,
                height,
                unknown.bytes.as_slice(),
                unknown.detail.as_str(),
            )
            .unwrap();
        assert!(labels(scene.as_slice()).is_empty());
        assert_eq!(masks(scene.as_slice()), [(255, false)]);
    }
    assert!(key(&mut session, &mut guest, 0).strokes.is_empty());

    session.settings.set_binding(0, &[1, 3], b"about").unwrap();
    key(&mut session, &mut guest, 1);
    assert!(session.model(Links::default()).detail.as_str().is_empty());
    key(&mut session, &mut guest, 0);
    assert_eq!(session.model(Links::default()).detail.as_str(), "a");

    session.cancel(0);
    for (cell, label) in [(SPACE, "Space"), (128, "Return"), (LEADER, "Menu prefix")] {
        key(&mut session, &mut guest, cell);
        assert_eq!(session.model(Links::default()).detail.as_str(), label);
        session.cancel(0);
    }
}

const PAINTBRUSH_HALF: &[u8] =
    include_bytes!("../../../clients/components/generated/paintbrush-half/braille.core.wasm");

#[test]
fn paintbrush_portrait_and_receiver_guests_map_every_cell_identically() {
    let mut half = BrailleComponent::new(PAINTBRUSH_HALF).unwrap();
    let mut receiver = BrailleComponent::new(PAINTBRUSH).unwrap();
    for cell in 0..=511 {
        assert_eq!(
            half.map_cell(cell).unwrap(),
            receiver.map_cell(cell).unwrap(),
            "cell {cell}"
        );
    }
}

#[test]
fn portrait_scenes_fit_the_panel_and_preserve_braille_selection() {
    let mut guest = BrailleComponent::new(PAINTBRUSH_HALF).unwrap();
    for (name, screen, selection, shortcut, expected) in [
        ("home", 0, 0u16, 0, "Solo L"),
        ("typing", 1, 0, 0, "a"),
        ("menu", 7, 2, 0, "Clear"),
        ("reference", 4, 257, 0, "B"),
        ("help back", 13, 0, 0, "Back"),
        ("help enter", 13, 1, 0, "Enter"),
        ("mode", 0, 0, 1, "3 Trio"),
        ("host", 0, 0, 2, "6 USB"),
        ("uf2", 14, 3, 0, "Enter"),
    ] {
        let mut model = [0; 18];
        model[0] = screen;
        model[1..3].copy_from_slice(&selection.to_le_bytes());
        model[3] = 1;
        model[7..10].copy_from_slice(&[3, 82, 66]);
        model[15] = 7;
        if shortcut != 0 {
            model[0] = 18 + shortcut;
        }
        if matches!(model[0], 0 | 19 | 20) {
            model[11..14].copy_from_slice(&[7, 1, 1]);
            model[15..17].copy_from_slice(&[6, 3]);
        }
        let scene = guest.render(32, 128, &model, "a").unwrap();
        let bytes = scene.as_slice();
        if screen == 13 {
            assert_eq!(
                masks(bytes)[0],
                (if selection == 0 { 0b0101 } else { 0b1001 }, true)
            );
        }
        assert!(
            labels(bytes).contains(&expected),
            "{name} {:?}",
            labels(bytes)
        );
        for cmd in commands(bytes) {
            let x = usize::from(u16::from_le_bytes([cmd[1], cmd[2]]));
            let y = usize::from(u16::from_le_bytes([cmd[3], cmd[4]]));
            assert!(x < 32 && y < 128, "{name} {cmd:?}");
            if cmd[0] == 3 {
                let (w, h) = [(4, 6), (5, 8), (6, 10), (4, 6)][usize::from(cmd[6])];
                assert!(
                    x + usize::from(cmd[7]) * w <= 32 && y + h <= 128,
                    "{name} {cmd:?}"
                );
            }
        }
    }
    let view = Viewport {
        width: 32,
        height: 128,
        host_switch: true,
    };
    for cell in [SPACE | 8, SPACE | 32, SPACE | 57] {
        let next = guest.navigate(4, 256, cell, view).unwrap();
        assert_eq!((next >> 8) as u16, 257);
    }
}

fn oled_diagram(scene: &[u8], x: u8, y: u8) -> u8 {
    let mut mask = 0u8;
    let commands = commands(scene);
    assert!(
        commands
            .iter()
            .any(|c| c[..9] == [2, x, 0, y, 0, 8, 0, 6, 0])
    );
    for c in commands {
        if c[0] == 1
            && c[5..9] == [1, 0, 1, 0]
            && (x + 2..x + 6).contains(&c[1])
            && (y + 2..y + 4).contains(&c[3])
        {
            mask |= 1 << ((c[3] - y - 2) * 4 + c[1] - x - 2);
        }
    }
    mask
}

#[test]
fn portrait_menu_diagrams_match_the_physical_shortcuts() {
    use kb_core::split::Layout;
    use kb_core::{
        controls::Controls,
        paintbrush::{Mode, Profile, solo_keys},
    };

    let mut guest = BrailleComponent::new(PAINTBRUSH_HALF).unwrap();
    for mode in [Mode::Solo, Mode::Duo, Mode::Trio] {
        for layout in [Layout::Left, Layout::Right] {
            let mut model = Model::home(Links {
                target: Target::Usb,
                ..Default::default()
            });
            model.set_layout(mode, layout);
            let scene = guest.render(32, 128, model.bytes.as_slice(), "").unwrap();
            let diagram = |x, y| oled_diagram(scene.as_slice(), x, y);
            let keys = if mode == Mode::Solo {
                solo_keys(layout, diagram(12, 64))
            } else {
                Layout::Left.map(diagram(12, 64)) | Layout::Right.map(diagram(22, 64))
            };
            assert_eq!(keys, LEADER);
            let mut controls = Controls::default();
            let profile = Profile {
                mode,
                target: Target::Usb,
            };
            controls.sample(diagram(12, 74), profile.shortcuts(layout));
            controls.sample(0, profile.shortcuts(layout));
            assert_eq!(controls.screen(), 1);

            model.bytes.as_mut_slice()[0] = 6;
            model.set_layout(mode, layout);
            let scene = guest.render(32, 128, model.bytes.as_slice(), "").unwrap();
            let view = Viewport {
                width: 32,
                height: 128,
                host_switch: true,
            };
            for (row, (label, expected_cell, destination)) in [
                ("Prev", 15, (6, 0)),
                ("Next", 29, (6, 2)),
                ("Open", 273, (7, 0)),
                ("Back", 259, (1, 0)),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 97 + 8 * row as u8;
                let bytes = scene.as_slice();
                assert!(labels(bytes).contains(&label));
                let cell = if mode == Mode::Solo {
                    solo_keys(layout, oled_diagram(bytes, 24, y))
                } else {
                    Layout::Left.map(oled_diagram(bytes, 16, y))
                        | Layout::Right.map(oled_diagram(bytes, 24, y))
                };
                assert_eq!(cell, expected_cell);
                let moved = guest.navigate(6, 1, cell, view).unwrap();
                assert_eq!((moved as u8, (moved >> 8) as u16), destination);
            }
        }
    }
}

const MIP: &[u8] =
    include_bytes!("../../../clients/components/generated/toucan-left/keyboard.core.wasm");
const TFT_KEYBOARD: &[u8] =
    include_bytes!("../../../clients/components/generated/toucan-prospector/keyboard.core.wasm");
const TFT_BRAILLE: &[u8] =
    include_bytes!("../../../clients/components/generated/paintbrush-prospector/braille.core.wasm");

#[test]
fn production_bundles_share_navigation_and_display_model() {
    fn walk(guest: &mut impl DisplayGuest, width: u16, height: u16) -> Vec<Model> {
        let mut app = Session::new(Settings::default());
        app.enable_host_switch();
        app.set_host_target(Target::Usb);
        app.set_viewport(width, height);
        app.set_bootloader_devices(BOOTLOADER_LEFT | BOOTLOADER_RIGHT | BOOTLOADER_PROSPECTOR);
        let links = Links {
            target: Target::Usb,
            connection: TargetConnection::Connected,
            ..Default::default()
        };
        let mut models = Vec::new();
        for cell in [
            LEADER,
            29,
            15,
            19,
            SPACE | 8,
            SPACE | 8,
            SPACE | 1,
            259,
            LEADER,
            30,
            29,
            29,
            15,
            259,
            LEADER,
            3,
            29,
            15,
            259,
        ] {
            tap(&mut app, guest, cell);
            let model = app.display(links, 10);
            let scene = guest
                .render(width, height, model.bytes.as_slice(), model.detail.as_str())
                .unwrap();
            assert!(!scene.as_slice().is_empty());
            models.push(model);
        }
        models
    }
    let reference = walk(&mut KeyboardComponent::new(MIP).unwrap(), 144, 168);
    assert!(reference.iter().any(|m| m.bytes.as_slice()[0] == 15));
    for trace in [
        walk(
            &mut BrailleComponent::new(PAINTBRUSH_HALF).unwrap(),
            32,
            128,
        ),
        walk(&mut KeyboardComponent::new(TFT_KEYBOARD).unwrap(), 280, 240),
        walk(&mut BrailleComponent::new(TFT_BRAILLE).unwrap(), 280, 240),
    ] {
        for (index, (expected, actual)) in reference.iter().zip(trace).enumerate() {
            assert_eq!(
                expected.bytes.as_slice(),
                actual.bytes.as_slice(),
                "step {index}"
            );
            assert_eq!(
                expected.detail.as_str(),
                actual.detail.as_str(),
                "step {index}"
            );
        }
    }
}

#[test]
fn both_receiver_bundles_render_the_same_screen_identically() {
    let mut keyboard = KeyboardComponent::new(TFT_KEYBOARD).unwrap();
    let mut braille = BrailleComponent::new(TFT_BRAILLE).unwrap();
    for screen in 0..=20 {
        let mut model = [0; 18];
        model[0] = screen;
        model[7] = 39;
        model[8..10].copy_from_slice(&[90, 60]);
        model[11..14].copy_from_slice(&[7, 3, 1]);
        model[15..17].copy_from_slice(&[6, 3]);
        let a = keyboard.render(280, 240, &model, "a").unwrap();
        let b = braille.render(280, 240, &model, "a").unwrap();
        assert_eq!(a.as_slice(), b.as_slice(), "screen {screen}");
        assert!(!a.as_slice().is_empty(), "screen {screen}");
    }
}

#[test]
fn page_keys_follow_the_active_viewport_when_the_receiver_connects() {
    let mut left = KeyboardComponent::new(MIP).unwrap();
    let mut dock = KeyboardComponent::new(TFT_KEYBOARD).unwrap();
    for (width, height, letters) in [(144, 168, 12), (280, 240, 16), (144, 168, 12)] {
        let view = Viewport {
            width,
            height,
            host_switch: true,
        };
        let page = left.navigate(4, 0, SPACE | 57, view).unwrap();
        assert_eq!((page >> 8) as u16, letters);
        assert_eq!(page, dock.navigate(4, 0, SPACE | 57, view).unwrap());
    }
}

#[test]
fn shortcut_choices_follow_capabilities_on_every_panel() {
    use kb_core::{
        controls::{Controls, Mode, Shortcuts},
        split::Layout,
    };
    fn choices(guest: &mut impl DisplayGuest, width: u16, height: u16) {
        for (modes, host) in [(7, true), (7, false), (4, true)] {
            let mut controls = Controls::default();
            let available = Shortcuts {
                chord: 0x60,
                modes,
                target: Target::Usb,
                host,
            };
            controls.sample(available.chord, available);
            controls.sample(0, available);
            let model = Model::shortcut(
                Links::default(),
                &controls,
                Mode::Trio,
                Layout::Left,
                available,
            );
            let commands = guest
                .render(width, height, model.bytes.as_slice(), "")
                .unwrap();
            let choices = labels(commands.as_slice());
            for (key, label, enabled) in [
                (1, "1 Solo", modes & 1 != 0),
                (2, "2 Duo", modes & 2 != 0),
                (3, "3 Trio", true),
                (4, "4 Host", host),
                (8, "8 Back", true),
            ] {
                assert_eq!(
                    choices.contains(&label),
                    enabled,
                    "key {key} at {width}x{height}: {choices:?}"
                );
            }
            controls.sample(8, available);
            assert_eq!(controls.screen(), if host { 2 } else { 1 });
        }
    }
    choices(&mut KeyboardComponent::new(MIP).unwrap(), 144, 168);
    choices(&mut KeyboardComponent::new(TFT_KEYBOARD).unwrap(), 280, 240);
    choices(
        &mut BrailleComponent::new(PAINTBRUSH_HALF).unwrap(),
        32,
        128,
    );
    choices(&mut BrailleComponent::new(TFT_BRAILLE).unwrap(), 280, 240);
}
