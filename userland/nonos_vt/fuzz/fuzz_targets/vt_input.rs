// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The input encoder under any key, mouse event, paste and mode: a paste
//! never carries an escape inside its brackets, and every report reads back.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_vt::input::{encode_focus, encode_key, encode_mouse, encode_paste};
use nonos_vt::input::{Button, Key, Mods, MouseEvent, MouseKind};
use nonos_vt::{Modes, MouseMode};

fn modes(b: u8, mouse: u8) -> Modes {
    let mode =
        [MouseMode::Off, MouseMode::Press, MouseMode::Click, MouseMode::Drag, MouseMode::Motion];
    Modes {
        cursor_keys: b & 1 != 0,
        newline: b & 2 != 0,
        mouse: mode[mouse as usize % 5],
        mouse_sgr: b & 4 != 0,
        focus: b & 8 != 0,
        bracketed_paste: b & 16 != 0,
        ..Modes::default()
    }
}

fn mods(b: u8) -> Mods {
    Mods { shift: b & 1 != 0, alt: b & 2 != 0, ctrl: b & 4 != 0 }
}

fn key(k: u8, c: u32) -> Key {
    use Key::*;
    let fixed = [Enter, Tab, Backspace, Escape, Up, Down, Left, Right, Home, End, PageUp, PageDown];
    match k % 16 {
        0 => Char(char::from_u32(c).unwrap_or('a')),
        13 => Insert,
        14 => Delete,
        15 => F(c as u8),
        n => fixed[n as usize - 1],
    }
}

fn check_key(k: Key, m: Mods, md: &Modes) {
    let mut out = Vec::new();
    let sent = encode_key(k, m, md, &mut out);
    assert_eq!(sent, !matches!(k, Key::F(0) | Key::F(13..)));
    assert_eq!(sent, !out.is_empty());
    assert!(core::str::from_utf8(&out).is_ok());
    if let (Key::Char(c), false, false) = (k, m.alt, m.ctrl) {
        assert_eq!(out, c.to_string().as_bytes());
    }
}

fn check_mouse(ev: &MouseEvent, md: &Modes) {
    let mut out = Vec::new();
    if !encode_mouse(ev, md, &mut out) {
        assert!(out.is_empty());
        return;
    }
    assert_ne!(md.mouse, MouseMode::Off);
    if !md.mouse_sgr {
        assert_eq!(out.len(), 6);
        assert_eq!(&out[..3], b"\x1b[M");
        assert_eq!((out[4] - 32) as usize, ev.col + 1);
        assert_eq!((out[5] - 32) as usize, ev.row + 1);
        return;
    }
    let s = core::str::from_utf8(&out).unwrap();
    let body = s.strip_prefix("\x1b[<").unwrap();
    let end = if ev.kind == MouseKind::Release { 'm' } else { 'M' };
    let body = body.strip_suffix(end).unwrap();
    let f: Vec<usize> = body.split(';').map(|p| p.parse().unwrap()).collect();
    assert_eq!(f[1..], [ev.col + 1, ev.row + 1]);
}

fn check_paste(text: &str, md: &Modes) {
    let mut out = Vec::new();
    encode_paste(text, md, &mut out);
    let mut inner = &out[..];
    if md.bracketed_paste {
        inner = inner.strip_prefix(b"\x1b[200~").unwrap();
        inner = inner.strip_suffix(b"\x1b[201~").unwrap();
    }
    let s = core::str::from_utf8(inner).unwrap();
    assert!(s.chars().all(|c| !c.is_control() || c == '\r' || c == '\t'));
}

fuzz_target!(|data: &[u8]| {
    let Some((h, rest)) = data.split_first_chunk::<8>() else { return };
    let md = modes(h[0], h[1]);
    let m = mods(h[2]);
    let c = u32::from_le_bytes([h[4], h[5], h[6], h[7] & 0x1F]);
    check_key(key(h[3], c), m, &md);
    use Button::*;
    let buttons = [Left, Middle, Right, WheelUp, WheelDown, Button::None];
    let kinds = [MouseKind::Press, MouseKind::Release, MouseKind::Motion];
    let ev = MouseEvent {
        kind: kinds[h[4] as usize % 3],
        button: buttons[h[5] as usize % 6],
        col: u16::from_le_bytes([h[6], h[7]]) as usize,
        row: u16::from_le_bytes([h[7], h[6]]) as usize,
        mods: m,
    };
    check_mouse(&ev, &md);
    let mut out = Vec::new();
    assert_eq!(encode_focus(h[1] & 1 != 0, &md, &mut out), md.focus);
    check_paste(&String::from_utf8_lossy(rest), &md);
});
