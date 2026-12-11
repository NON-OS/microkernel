// NONOS Operating System (AGPL-3.0-or-later)
//! The palette key gate: closed, only the opener is taken; open, every
//! key-down is held, and only a key that types text reaches the query.

use nonos_app_skeleton::{
    InputEvent, InputKind, KEY_BACKSPACE, KEY_DOWN, KEY_ENTER, KEY_ESC, KEY_LEFT, KEY_UP, MOD_ALT,
    MOD_ALTGR, MOD_CTRL, MOD_META, MOD_SHIFT,
};

use super::keys::{decide, Key};
use crate::state::Palette;

fn key(kind: InputKind, flags: u16, code: u32) -> InputEvent {
    let (x, y, delta_x, delta_y, timestamp_ns) = (0, 0, 0, 0, 0);
    InputEvent { kind, flags, code, x, y, delta_x, delta_y, timestamp_ns }
}

fn down(flags: u16, ch: char) -> InputEvent {
    key(InputKind::KeyDown, flags, ch as u32)
}

#[test]
fn closed_takes_only_the_opener() {
    assert_eq!(decide(false, &down(MOD_CTRL, 'k')), Key::Open);
    assert_eq!(decide(false, &down(MOD_CTRL, 'K')), Key::Open);
    assert_eq!(decide(false, &down(MOD_META, 'k')), Key::Open);
    assert_eq!(decide(false, &down(MOD_CTRL | MOD_SHIFT, 'K')), Key::Pass);
    assert_eq!(decide(false, &down(0, 'k')), Key::Pass);
    assert_eq!(decide(false, &down(MOD_CTRL, ' ')), Key::Pass);
    assert_eq!(decide(false, &key(InputKind::KeyUp, MOD_CTRL, 'k' as u32)), Key::Pass);
}

#[test]
fn open_routes_the_editing_keys() {
    let k = |code| decide(true, &key(InputKind::KeyDown, 0, code));
    assert_eq!(k(KEY_ESC), Key::Close);
    assert_eq!(k(KEY_ENTER), Key::Pick);
    assert_eq!(k(KEY_UP), Key::Up);
    assert_eq!(k(KEY_DOWN), Key::Down);
    assert_eq!(k(KEY_BACKSPACE), Key::Erase);
    assert_eq!(k(KEY_LEFT), Key::Swallow);
    assert_eq!(decide(true, &down(MOD_CTRL, 'k')), Key::Close);
    assert_eq!(decide(true, &key(InputKind::KeyUp, 0, 'a' as u32)), Key::Pass);
}

#[test]
fn open_types_only_text() {
    assert_eq!(decide(true, &down(0, 'a')), Key::Type(b'a'));
    assert_eq!(decide(true, &down(MOD_SHIFT, 'A')), Key::Type(b'A'));
    assert_eq!(decide(true, &down(0, ' ')), Key::Type(b' '));
    assert_eq!(decide(true, &down(MOD_ALTGR, '@')), Key::Type(b'@'));
    assert_eq!(decide(true, &down(MOD_CTRL, ' ')), Key::Swallow);
    assert_eq!(decide(true, &down(MOD_CTRL, 'a')), Key::Swallow);
    assert_eq!(decide(true, &down(MOD_CTRL | MOD_SHIFT, 'K')), Key::Swallow);
    assert_eq!(decide(true, &down(MOD_ALT, 'x')), Key::Swallow);
    assert_eq!(decide(true, &down(MOD_META, 'v')), Key::Swallow);
    assert_eq!(decide(true, &down(0, '\u{e9}')), Key::Swallow);
    assert_eq!(decide(true, &down(0, '\u{7f}')), Key::Swallow);
}

#[test]
fn chords_leave_the_query_as_typed() {
    let keys = [
        down(MOD_CTRL, 'k'),
        down(0, 'g'),
        down(MOD_CTRL, ' '),
        down(MOD_ALT, 'x'),
        down(0, 'i'),
        down(MOD_CTRL, 'a'),
        down(0, 't'),
    ];
    let mut p = Palette::new();
    for event in keys {
        match decide(p.open, &event) {
            Key::Open => p.show(),
            Key::Type(byte) => assert!(p.push(byte)),
            Key::Swallow => {}
            other => panic!("unexpected {other:?}"),
        }
    }
    assert!(p.open);
    assert_eq!(p.needle(), b"git");
}
