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

//! The catalog finds the AVI main header only where the head holds it.

use super::avih::body;

#[test]
fn a_tag_at_the_very_end_of_the_head_gives_no_header() {
    // The tag is the last four bytes: its size word and body lie past the
    // head, which once sliced eight bytes on from the tag and past the end.
    assert_eq!(body(b"xxxxxxavih"), None);
    assert_eq!(body(b"avih"), None);
    assert_eq!(body(b"avih\x38\x00\x00"), None);
}

#[test]
fn a_tag_with_its_size_word_and_nothing_more_gives_an_empty_body() {
    assert_eq!(body(b"avih\x38\x00\x00\x00"), Some(&b""[..]));
}

#[test]
fn the_body_starts_after_the_first_tag_and_its_size() {
    let head = b"RIFF....AVI LIST....hdrlavih\x38\x00\x00\x00BODYavihlater";
    assert_eq!(body(head).map(|b| &b[..4]), Some(&b"BODY"[..]));
}

#[test]
fn a_head_with_no_tag_gives_no_header() {
    assert_eq!(body(b""), None);
    assert_eq!(body(b"RIFF....AVI LIST"), None);
}

#[test]
fn every_short_head_around_a_tag_is_answered_without_a_panic() {
    for len in 0..32 {
        for at in 0..=len {
            let mut head = vec![0u8; len];
            for (i, b) in b"avih".iter().enumerate() {
                if let Some(slot) = head.get_mut(at + i) {
                    *slot = *b;
                }
            }
            if let Some(b) = body(&head) {
                assert!(b.len() + 8 <= head.len());
            }
        }
    }
}
