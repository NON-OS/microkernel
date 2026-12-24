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
//! Any bytes as a face's data, fed straight to the GPOS kerning readers
//! the browser reaches only once a face installs: the 'kern' lookups found
//! must stay within their bounds, and the kerning of any pair of glyphs is
//! read without a panic or a read past the bytes.

#![no_main]

use capsule_browser_proofs::gpos::{kern_lookups, kern_units, MAX_LOOKUPS, MAX_SUBTABLES};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let lookups = kern_lookups(data);
    assert!(lookups.len() <= MAX_LOOKUPS);
    assert!(lookups.iter().map(Vec::len).sum::<usize>() <= MAX_SUBTABLES);
    // The pairs come from the bytes too, so any glyph ids are tried.
    for pair in data.chunks_exact(4).take(64) {
        let a = u16::from_be_bytes([pair[0], pair[1]]);
        let b = u16::from_be_bytes([pair[2], pair[3]]);
        let _ = kern_units(data, &lookups, a, b);
    }
    for (a, b) in [(0, 0), (1, 2), (36, 57), (u16::MAX, u16::MAX)] {
        let _ = kern_units(data, &lookups, a, b);
    }
});
