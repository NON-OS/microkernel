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

//! The decoder: every key a terminal sends comes out as the key it is,
//! however the bytes are cut; nothing it holds grows past its bound; a byte
//! that means nothing is dropped, never typed.

use nonos_shell::edit::decode::{Decoder, ESC_WAIT_MS, MAX_CSI, MAX_PASTE};
use nonos_shell::edit::key::Key;

fn keys(bytes: &[u8]) -> Vec<Key> {
    let mut d = Decoder::default();
    let mut out = Vec::new();
    d.feed(bytes, 0, &mut out);
    d.tick(ESC_WAIT_MS, &mut out);
    out
}

#[test]
fn text_and_controls() {
    assert_eq!(keys(b"a Z~"), [Key::Char('a'), Key::Char(' '), Key::Char('Z'), Key::Char('~')]);
    assert_eq!(
        keys(b"\r\n\t\x7f\x08"),
        [Key::Enter, Key::Enter, Key::Tab, Key::Backspace, Key::Backspace]
    );
    assert_eq!(keys(b"\x01\x03\x1a"), [Key::Ctrl(b'a'), Key::Ctrl(b'c'), Key::Ctrl(b'z')]);
    assert_eq!(
        keys(b"\x00\x1c\x1d\x1e\x1f"),
        [Key::Ctrl(b'@'), Key::Ctrl(b'\\'), Key::Ctrl(b']'), Key::Ctrl(b'^'), Key::Ctrl(b'_')]
    );
}

#[test]
fn utf8_characters_whole() {
    assert_eq!(
        keys("Øé漢😀".as_bytes()),
        [Key::Char('Ø'), Key::Char('é'), Key::Char('漢'), Key::Char('😀')]
    );
}

#[test]
fn bytes_that_are_not_utf8_are_dropped() {
    // A stray continuation, an invalid lead, an overlong form, a surrogate,
    // a lead cut short by an ASCII byte.
    assert_eq!(
        keys(b"\x80a\xffb\xc0\xafc\xed\xa0\x80d\xc3e"),
        [Key::Char('a'), Key::Char('b'), Key::Char('c'), Key::Char('d'), Key::Char('e')]
    );
}

#[test]
fn arrows_and_editing_keys_in_every_form() {
    assert_eq!(keys(b"\x1b[A\x1b[B\x1b[C\x1b[D"), [Key::Up, Key::Down, Key::Right, Key::Left]);
    assert_eq!(keys(b"\x1bOA\x1bOB\x1bOC\x1bOD"), [Key::Up, Key::Down, Key::Right, Key::Left]);
    assert_eq!(keys(b"\x1b[H\x1b[F\x1bOH\x1bOF"), [Key::Home, Key::End, Key::Home, Key::End]);
    assert_eq!(keys(b"\x1b[1~\x1b[7~\x1b[4~\x1b[8~"), [Key::Home, Key::Home, Key::End, Key::End]);
    assert_eq!(
        keys(b"\x1b[2~\x1b[3~\x1b[5~\x1b[6~"),
        [Key::Insert, Key::Delete, Key::PageUp, Key::PageDown]
    );
    assert_eq!(keys(b"\x1b[Z"), [Key::BackTab]);
}

#[test]
fn ctrl_and_alt_arrows_move_by_word() {
    assert_eq!(
        keys(b"\x1b[1;5C\x1b[1;5D\x1b[1;3C\x1b[1;3D"),
        [Key::WordRight, Key::WordLeft, Key::WordRight, Key::WordLeft]
    );
    // Shift alone is not a word move.
    assert_eq!(keys(b"\x1b[1;2C"), [Key::Right]);
}

#[test]
fn function_keys() {
    let f: Vec<Key> = (1..=12).map(Key::F).collect();
    assert_eq!(
        keys(b"\x1bOP\x1bOQ\x1bOR\x1bOS\x1b[15~\x1b[17~\x1b[18~\x1b[19~\x1b[20~\x1b[21~\x1b[23~\x1b[24~"),
        f
    );
}

#[test]
fn alt_keys_and_a_lone_escape() {
    assert_eq!(
        keys(b"\x1bb\x1b.\x1b\x7f\x1b\r"),
        [Key::Alt('b'), Key::Alt('.'), Key::AltBackspace, Key::AltEnter]
    );
    let mut d = Decoder::default();
    let mut out = Vec::new();
    d.feed(b"\x1b", 0, &mut out);
    assert!(out.is_empty() && d.pending(), "held: it may start a sequence");
    d.tick(ESC_WAIT_MS - 1, &mut out);
    assert!(out.is_empty(), "not before the wait");
    d.tick(ESC_WAIT_MS, &mut out);
    assert_eq!(out, [Key::Escape]);
    assert!(!d.pending());
    assert_eq!(keys(b"\x1b\x1b"), [Key::Escape, Key::Escape]);
}

#[test]
fn an_unfinished_sequence_is_dropped_after_the_wait_and_never_typed() {
    let mut d = Decoder::default();
    let mut out = Vec::new();
    d.feed(b"\x1b[1;5", 0, &mut out);
    d.tick(ESC_WAIT_MS, &mut out);
    d.feed(b"x", ESC_WAIT_MS, &mut out);
    assert_eq!(out, [Key::Char('x')]);
}

#[test]
fn a_sequence_cut_anywhere_is_the_same_keys() {
    let input: &[u8] = b"a\x1b[1;5C\xc3\xa9\x1bOP\x1b[200~p\x1b[2q\x1b[201~\x1b[3~\x1bb\r";
    let whole = keys(input);
    for cut in 0..=input.len() {
        let mut d = Decoder::default();
        let mut out = Vec::new();
        d.feed(&input[..cut], 0, &mut out);
        d.feed(&input[cut..], 1, &mut out);
        d.tick(1 + ESC_WAIT_MS, &mut out);
        assert_eq!(out, whole, "cut at {cut}");
    }
}

#[test]
fn bracketed_paste_is_one_key_holding_the_text_as_it_is() {
    assert_eq!(
        keys(b"\x1b[200~ls -l\r\nrm x\x03\x1b[201~z"),
        [Key::Paste { text: b"ls -l\r\nrm x\x03".to_vec(), cut: false }, Key::Char('z')]
    );
    // A partial end mark inside the paste is text.
    assert_eq!(
        keys(b"\x1b[200~a\x1b[20b\x1b[201~"),
        [Key::Paste { text: b"a\x1b[20b".to_vec(), cut: false }]
    );
    assert_eq!(
        keys(b"\x1b[200~\x1b\x1b[201~"),
        [Key::Paste { text: b"\x1b".to_vec(), cut: false }]
    );
    assert_eq!(keys(b"\x1b[200~\x1b[201~"), [Key::Paste { text: Vec::new(), cut: false }]);
}

#[test]
fn a_paste_past_the_bound_keeps_the_bound_and_says_so() {
    let mut input = b"\x1b[200~".to_vec();
    input.extend(std::iter::repeat_n(b'x', MAX_PASTE + 5000));
    input.extend_from_slice(b"\x1b[201~y");
    let got = keys(&input);
    assert_eq!(got.len(), 2);
    match &got[0] {
        Key::Paste { text, cut } => {
            assert_eq!(text.len(), MAX_PASTE);
            assert!(cut);
        }
        k => panic!("{k:?}"),
    }
    assert_eq!(got[1], Key::Char('y'));
}

#[test]
fn an_overlong_sequence_is_swallowed_to_its_end() {
    let mut input = b"\x1b[".to_vec();
    input.extend(std::iter::repeat_n(b'1', MAX_CSI * 100));
    input.extend_from_slice(b"Aq");
    assert_eq!(keys(&input), [Key::Unknown, Key::Char('q')]);
}

#[test]
fn sequences_with_no_use_are_swallowed() {
    assert_eq!(keys(b"\x1b[?1;2c\x1b[I\x1b[O\x1b[99~\x1bOx"), vec![Key::Unknown; 5]);
    // A control inside a sequence ends it and is read as itself.
    assert_eq!(keys(b"\x1b[1\x03"), [Key::Ctrl(b'c')]);
}

#[test]
fn cursor_reports() {
    assert_eq!(keys(b"\x1b[12;2R"), [Key::CursorReport { row: 12, col: 2 }]);
    assert_eq!(keys(b"\x1b[99999999;3R"), [Key::CursorReport { row: 9999, col: 3 }]);
    assert_eq!(keys(b"\x1b[5R"), [Key::Unknown]);
}
