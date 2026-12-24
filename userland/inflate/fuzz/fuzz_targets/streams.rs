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
//! The gzip, zlib and raw deflate readers on bytes nobody vouched for, under
//! an output cap the first two bytes choose. None panics or runs on; no
//! output passes its cap and no reader claims more input than it was given;
//! the cap only decides whether a stream decodes, never what it decodes to;
//! and each gzip member lies, in order, inside the bytes, its bodies together
//! within the cap.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_inflate::{
    gunzip_partial, gunzip_within, members_within, raw_partial, zlib_partial, zlib_within,
};

fuzz_target!(|data: &[u8]| {
    let (cap, s) = match data {
        [a, b, rest @ ..] => (usize::from(u16::from_le_bytes([*a, *b])) * 16, rest),
        _ => return,
    };
    for got in [gunzip_partial(s, cap), zlib_partial(s, cap), raw_partial(s, cap)] {
        assert!(got.out.len() <= cap, "{} bytes out of a cap of {cap}", got.out.len());
        assert!(got.used <= s.len(), "used {} of {} bytes", got.used, s.len());
    }
    for read in [gunzip_within, zlib_within] {
        if let Some(out) = read(s, cap) {
            assert!(out.len() <= cap);
            assert_eq!(read(s, cap * 2 + 1).as_ref(), Some(&out), "the cap changed the output");
        }
    }
    if let Some(list) = members_within(s, cap) {
        let mut at = 0;
        let mut held = 0usize;
        for m in &list {
            assert!(
                at <= m.start && m.start < m.end && m.end <= s.len(),
                "a member outside the bytes"
            );
            at = m.end;
            held += m.body.len();
        }
        assert!(held <= cap, "members hold {held} bytes past a cap of {cap}");
    }
});
