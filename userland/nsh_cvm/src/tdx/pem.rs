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

//! Certificates in PEM (RFC 7468, 5.1, the strict form): each a
//! `-----BEGIN CERTIFICATE-----` line, base64 lines, and an
//! `-----END CERTIFICATE-----` line, with nothing between them.

use alloc::vec::Vec;

const BEGIN: &[u8] = b"-----BEGIN CERTIFICATE-----";
const END: &[u8] = b"-----END CERTIFICATE-----";
/// The most certificates a chain may hold.
pub const MAX_CERTS: usize = 4;

fn sextet(c: u8) -> Option<u32> {
    Some(match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => return None,
    } as u32)
}

/// Base64 with padding, line breaks skipped; None for any other byte.
fn base64(text: &[u8]) -> Option<Vec<u8>> {
    let chars: Vec<u8> = text.iter().copied().filter(|c| !matches!(c, b'\n' | b'\r')).collect();
    if !chars.len().is_multiple_of(4) {
        return None;
    }
    let mut out = Vec::with_capacity(chars.len() / 4 * 3);
    for (i, q) in chars.chunks(4).enumerate() {
        let last = i + 1 == chars.len() / 4;
        let pad = q.iter().rev().take_while(|&&c| c == b'=').count();
        if pad > 2 || (pad > 0 && !last) {
            return None;
        }
        let mut v = 0u32;
        for &c in &q[..4 - pad] {
            v = (v << 6) | sextet(c)?;
        }
        v <<= 6 * pad as u32;
        out.extend_from_slice(&v.to_be_bytes()[1..4 - pad]);
    }
    Some(out)
}

/// The DER of every certificate in `pem`, in order.
pub fn certificates(mut pem: &[u8]) -> Option<Vec<Vec<u8>>> {
    let mut out = Vec::new();
    while !pem.iter().all(|c| matches!(c, b'\n' | b'\r')) {
        let start = pem.iter().position(|c| !matches!(c, b'\n' | b'\r'))?;
        let rest = pem[start..].strip_prefix(BEGIN)?;
        let end = rest.windows(END.len()).position(|w| w == END)?;
        if out.len() == MAX_CERTS {
            return None;
        }
        out.push(base64(&rest[..end])?);
        pem = &rest[end + END.len()..];
    }
    Some(out)
}
