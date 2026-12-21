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

//! The session protocol against a script of frames: text lands on the
//! screen, a device attributes query is answered, and a frame that breaks
//! the protocol ends the session instead of being guessed at.

use std::io::Cursor;

use terminal_vttest::{serve, MAX};

fn run(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    serve(&mut Cursor::new(input.to_vec()), &mut out, 80, 24).unwrap();
    out
}

#[test]
fn text_is_on_the_screen() {
    let out = run(b"D 5\nhelloS\n");
    let text = String::from_utf8(out).unwrap();
    assert!(text.starts_with("R 0\nT "), "{text}");
    assert!(text.contains("\nhello"), "{text}");
}

#[test]
fn device_attributes_are_answered() {
    let out = run(b"D 3\n\x1b[c");
    let text = String::from_utf8_lossy(&out);
    let (head, reply) = text.split_once('\n').unwrap();
    assert_eq!(head, format!("R {}", reply.len()));
    assert!(reply.starts_with("\x1b[?"), "{reply:?}");
}

#[test]
fn a_broken_frame_ends_the_session() {
    assert!(run(b"X\nS\n").is_empty());
    assert!(run(format!("D {}\n", MAX + 1).as_bytes()).is_empty());
    assert!(run(b"D 10\nshort").is_empty());
}
