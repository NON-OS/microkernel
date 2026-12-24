// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

extern crate self as nonos_app_skeleton;
extern crate self as nonos_libc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EventOutcome {
    Repaint,
    Close,
}

#[derive(PartialEq, Eq)]
pub enum InputKind {
    KeyDown,
}

pub struct InputEvent {
    pub kind: InputKind,
    pub code: u32,
}

const KEY_DOWN: u32 = 0x1202;

pub struct PaintBuffer;

pub fn mk_uptime_ms() -> i64 {
    1
}

mod layout {
    #[derive(Debug, PartialEq, Eq)]
    pub struct Rect;
}

#[path = "../../capsule_terminal/src/term/terminal/front.rs"]
mod front;
#[path = "../../capsule_terminal/src/term/terminal/key_timing.rs"]
mod key_timing;

#[path = "palette_damage_host/types.rs"]
mod types;

#[test]
fn typing_and_selecting_in_the_palette_damage_the_whole_frame() {
    let mut term = types::Terminal::default();
    term.palette.open = true;
    term.on_event_front(InputEvent { kind: InputKind::KeyDown, code: u32::from(b'q') });
    assert_eq!(term.palette.text, b"q");
    assert_eq!(term.take_damage_front(), None);
    assert!(term.whole_owed);

    term.whole_owed = false;
    term.on_event_front(InputEvent { kind: InputKind::KeyDown, code: KEY_DOWN });
    assert_eq!(term.palette.selected, 1);
    assert_eq!(term.take_damage_front(), None);
    assert!(term.whole_owed);
}

#[test]
fn shell_typing_still_damages_only_the_input_row() {
    let mut term = types::Terminal::default();
    term.on_event_front(InputEvent { kind: InputKind::KeyDown, code: u32::from(b'q') });
    assert_eq!(term.shell, b"q");
    assert_eq!(term.take_damage_front(), Some(layout::Rect));
    assert!(!term.whole_owed);
    let mut fb = PaintBuffer;
    term.paint_front(&mut fb);
    assert!(!term.on_tick_front());
}

/// Both keys reach the window before it paints: the row alone would leave
/// the lines the first one cleared on the screen.
#[test]
fn a_letter_typed_before_an_owed_frame_leaves_that_frame_whole() {
    let mut term = types::Terminal { whole_owed: true, ..Default::default() };
    term.on_event_front(InputEvent { kind: InputKind::KeyDown, code: u32::from(b'q') });
    assert_eq!(term.shell, b"q");
    assert_eq!(term.take_damage_front(), None);
    assert!(term.whole_owed);
    term.whole_owed = false;
    term.on_event_front(InputEvent { kind: InputKind::KeyDown, code: u32::from(b'q') });
    assert_eq!(term.take_damage_front(), Some(layout::Rect));
}
