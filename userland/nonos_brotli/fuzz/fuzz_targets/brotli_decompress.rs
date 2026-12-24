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
//! The Brotli decoder on streams nobody vouched for, under an output cap the
//! first two bytes choose. Nothing panics or runs on; a stream decoded is
//! never longer than its cap; and the cap only decides whether a stream
//! decodes, never what it decodes to: one that decodes under a cap decodes
//! to the same bytes under a larger one.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_brotli::decompress;

fuzz_target!(|data: &[u8]| {
    let (cap, stream) = match data {
        [a, b, rest @ ..] => (usize::from(u16::from_le_bytes([*a, *b])) * 16, rest),
        _ => return,
    };
    if let Ok(out) = decompress(stream, cap) {
        assert!(out.len() <= cap, "{} bytes out of a cap of {cap}", out.len());
        let more = decompress(stream, cap * 2 + 1).expect("a larger cap refused it");
        assert_eq!(out, more, "the cap changed what the stream decodes to");
    }
});
