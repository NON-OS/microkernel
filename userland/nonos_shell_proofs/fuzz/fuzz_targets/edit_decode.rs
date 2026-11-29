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

#![no_main]

//! The decoder over any bytes: it never panics, every key it gives is the
//! same however the bytes are cut, and a paste never holds past its bound.

use libfuzzer_sys::fuzz_target;
use nonos_shell::edit::decode::{Decoder, ESC_WAIT_MS, MAX_PASTE};
use nonos_shell::edit::key::Key;

fn run(parts: &[&[u8]]) -> Vec<Key> {
    let mut d = Decoder::default();
    let mut out = Vec::new();
    for (i, p) in parts.iter().enumerate() {
        d.feed(p, i as u64, &mut out);
    }
    d.tick(parts.len() as u64 + ESC_WAIT_MS, &mut out);
    out
}

fuzz_target!(|data: &[u8]| {
    let Some((&cut, bytes)) = data.split_first() else { return };
    let whole = run(&[bytes]);
    let at = usize::from(cut) * bytes.len() / 256;
    let (a, b) = bytes.split_at(at);
    assert_eq!(run(&[a, b]), whole, "cut at {at}");
    for k in &whole {
        if let Key::Paste { text, .. } = k {
            assert!(text.len() <= MAX_PASTE);
        }
        if let Key::Char(c) = k {
            assert!(c.len_utf8() <= 4);
        }
    }
});
