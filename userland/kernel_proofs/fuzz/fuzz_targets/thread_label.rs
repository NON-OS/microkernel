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

//! Any bytes `MkThreadName` reads as a name, through `label_of` of
//! `src/process/core/thread_label.rs` as it ships, against an independent
//! reading: a name is refused only when it is not text up to a character
//! cut at its end, or holds a control character; a label kept is text,
//! the front of the name, at most LABEL_LEN bytes, and as long as the
//! whole characters that fit.

#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/process/core/thread_label.rs"]
mod thread_label;

use thread_label::{label_of, Refused, LABEL_LEN};

/// The text of `name` up to a character its end cuts, or None.
fn text_of(name: &[u8]) -> Option<&str> {
    match core::str::from_utf8(name) {
        Ok(t) => Some(t),
        Err(e) if e.error_len().is_none() => core::str::from_utf8(&name[..e.valid_up_to()]).ok(),
        Err(_) => None,
    }
}

fuzz_target!(|name: &[u8]| {
    let got = label_of(name);
    let Some(text) = text_of(name) else {
        assert_eq!(got, Err(Refused::NotText));
        return;
    };
    if text.chars().any(char::is_control) {
        assert_eq!(got, Err(Refused::Control));
        return;
    }
    let label = got.expect("text with no control character is kept");
    let kept = label.as_bytes();
    assert!(usize::from(label.len) <= LABEL_LEN);
    assert!(name.starts_with(kept));
    let kept_text = core::str::from_utf8(kept).expect("a label is text");
    assert!(text.starts_with(kept_text));
    // As long as the whole characters that fit: the next one does not.
    if let Some(next) = text[kept.len()..].chars().next() {
        assert!(kept.len() + next.len_utf8() > LABEL_LEN);
    }
    assert!(label.bytes[kept.len()..].iter().all(|&b| b == 0));
});
