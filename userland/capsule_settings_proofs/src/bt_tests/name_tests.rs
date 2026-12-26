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
//! A device's name made safe to show: what is not text, every control
//! character and every character that reorders or hides text dropped, runs
//! of space folded, and a long name cut at a word with "…"; one with
//! nothing left is none, and the row shows the address. BONDS carries the
//! name as sent, and a length past `NAME_MAX` is no list.

use super::fixture::{answered, list, named, KB};
use crate::bluetooth::panel::name::{shown, CUT, SHOWN_MAX};
use nonos_bt_proto::ops::IDLE;
use nonos_bt_proto::{Bonds, NAME_MAX};

fn show(raw: &[u8]) -> Option<String> {
    shown(raw).map(|s| s.as_str().to_string())
}

#[test]
fn a_plain_name_is_shown_as_it_is() {
    assert_eq!(show(b"Desk keyboard").as_deref(), Some("Desk keyboard"));
    assert_eq!(show("Clavier sans fil ÉTÉ".as_bytes()).as_deref(), Some("Clavier sans fil ÉTÉ"));
}

#[test]
fn control_characters_are_dropped() {
    let raw = b"Desk\x1b[2J\x00 key\x07board\r\n\x7f";
    assert_eq!(show(raw).as_deref(), Some("Desk[2J keyboard"), "the escape goes, its text is text");
    assert_eq!(show("A\u{85}B\u{9b}C".as_bytes()).as_deref(), Some("ABC"), "C1 controls");
}

#[test]
fn characters_that_reorder_or_hide_text_are_dropped() {
    // "Keyboard" written to read as ".exe" turned round, and hidden joiners.
    let spoofed = "\u{202E}exe.draobyek\u{202C}";
    assert_eq!(show(spoofed.as_bytes()).as_deref(), Some("exe.draobyek"));
    for mark in [
        '\u{200B}', '\u{200D}', '\u{200E}', '\u{200F}', '\u{2066}', '\u{2069}', '\u{FEFF}',
        '\u{061C}',
    ] {
        let raw = format!("Mo{mark}use");
        assert_eq!(show(raw.as_bytes()).as_deref(), Some("Mouse"), "{:04x}", mark as u32);
    }
}

#[test]
fn octets_that_are_not_text_are_dropped() {
    assert_eq!(show(b"Mo\xffuse\xc3").as_deref(), Some("Mouse"));
}

#[test]
fn space_is_folded_and_trimmed() {
    assert_eq!(show(b"  Desk \t\t keyboard  ").as_deref(), Some("Desk keyboard"));
    assert_eq!(show("Desk\u{2003}keyboard".as_bytes()).as_deref(), Some("Desk keyboard"));
}

#[test]
fn a_name_with_nothing_to_show_is_none() {
    for raw in [&b""[..], b"   ", b"\x00\x01\x1b", "\u{202E}\u{200B}".as_bytes(), b"\xff\xfe"] {
        assert_eq!(show(raw), None, "{raw:?}");
    }
}

#[test]
fn a_long_name_is_cut_at_a_word_with_a_mark() {
    let long = b"Logitech Wireless Multi-Device Keyboard";
    let s = show(long).unwrap();
    assert_eq!(s, "Logitech Wireless…");
    assert!(s.chars().count() <= SHOWN_MAX);
    let one_word = b"Supercalifragilisticexpialidocious";
    let s = show(one_word).unwrap();
    assert_eq!(s.chars().count(), SHOWN_MAX, "cut inside the word, none to cut at");
    assert!(s.ends_with(CUT));
    let exactly: String = "x".repeat(SHOWN_MAX);
    assert_eq!(show(exactly.as_bytes()).as_deref(), Some(exactly.as_str()), "fits: not cut");
}

#[test]
fn bonds_carry_the_name_as_sent_and_no_longer_than_its_room() {
    let entry = named(1, KB, true, false, b"Desk\x1bkeyboard");
    let one = list(std::slice::from_ref(&entry));
    let b = Bonds::read(&one).unwrap();
    assert_eq!(b.get(0).unwrap().name.as_bytes(), b"Desk\x1bkeyboard");
    let mut too_long = entry;
    too_long[9] = NAME_MAX as u8 + 1;
    assert!(Bonds::read(&list(&[too_long])).is_none(), "a length past the room is no list");
    let mut p = answered(IDLE, 0);
    assert!(p.took_bonds(&list(&[named(1, KB, true, false, b"Desk keyboard")])));
    assert_eq!(p.bonds[0].name.as_bytes(), b"Desk keyboard");
}
