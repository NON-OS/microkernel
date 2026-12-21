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

//! `dechunk`: the chunked transfer coding of RFC 9112 section 7.1 taken off
//! a body, or nothing for a frame that does not read.

use alloc::vec::Vec;

/// Strip chunked framing: repeated `<hex-size>CRLF <bytes> CRLF`, ended by a
/// zero-size chunk. A `;`-delimited chunk extension is skipped. Returns None on
/// a malformed frame rather than guessing a boundary.
pub(super) fn dechunk(payload: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut at = 0usize;
    loop {
        let mut size = 0usize;
        let start = at;
        while at < payload.len() && payload[at] != b'\r' && payload[at] != b'\n' {
            let c = payload[at];
            let d = match c {
                b'0'..=b'9' => c - b'0',
                b'a'..=b'f' => c - b'a' + 10,
                b'A'..=b'F' => c - b'A' + 10,
                b';' => break,
                _ => return None,
            };
            size = size.checked_mul(16)?.checked_add(d as usize)?;
            at += 1;
        }
        if at == start && size == 0 && payload.get(at) != Some(&b'\r') {
            return None;
        }
        while at < payload.len() && payload[at] != b'\n' {
            at += 1;
        }
        if at < payload.len() {
            at += 1;
        }
        if size == 0 {
            return Some(out);
        }
        // `at <= payload.len()` is invariant here, so the subtraction cannot
        // underflow. Comparing this way avoids the `at + size` overflow a
        // hostile response could force with a 16-nibble size line.
        if size > payload.len() - at {
            return None;
        }
        out.extend_from_slice(&payload[at..at + size]);
        at += size;
        if payload.get(at..at + 2) == Some(b"\r\n") {
            at += 2;
        }
    }
}
