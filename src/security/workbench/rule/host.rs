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

//! A host name as the workbench's credential grants hold it.
//!
//! The person grants a workbench a forge credential for one host, and the
//! keyring later asks whether a member may have the token for a host. Both
//! go through this one normalisation, so `Example.COM` and `example.com`
//! are the same grant and nothing else is. Its labels follow the keyring's
//! own host rule (nonos_gitcred `field::host`): non-empty, at most 63 bytes,
//! no `-` at either end. So the hosts a person can be granted and the hosts
//! the keyring will ask about are one set, and no grant is ever made for a
//! spelling no keyring entry can hold.

/// The longest DNS name.
pub const MAX_HOST: usize = 253;

/// The longest DNS label.
pub const MAX_LABEL: usize = 63;

/// `raw` lowercased into `out`, and its length; None when it is empty,
/// longer than a DNS name, holds a byte outside ASCII letters, digits, `-`
/// and `.`, or has a label that is empty (a leading, trailing or doubled
/// `.`), longer than 63 bytes, or starts or ends with `-`. So no two
/// spellings of one host differ, and no host can smuggle a separator, a port
/// or a path into a grant.
// `?` on an Option lowers to an opaque axiom in the extraction, so the
// refusal is spelled out as a match.
#[allow(clippy::question_mark)]
pub fn normal_host(raw: &[u8], out: &mut [u8; MAX_HOST]) -> Option<usize> {
    if raw.is_empty() || raw.len() > MAX_HOST {
        return None;
    }
    let mut i = 0;
    let mut label = 0;
    let mut prev = b'.';
    while i < raw.len() {
        let c = match host_byte(raw[i]) {
            Some(c) => c,
            None => return None,
        };
        if c == b'.' {
            if label == 0 || prev == b'-' {
                return None;
            }
            label = 0;
        } else {
            if label == 0 && c == b'-' {
                return None;
            }
            label += 1;
            if label > MAX_LABEL {
                return None;
            }
        }
        out[i] = c;
        prev = c;
        i += 1;
    }
    if label == 0 || prev == b'-' {
        return None;
    }
    Some(raw.len())
}

/// One byte of a host, lowercased, or None outside the allowed set. Written
/// as a match on byte ranges rather than core's `is_ascii_*`, so the
/// extraction sees the comparisons themselves.
pub fn host_byte(b: u8) -> Option<u8> {
    match b {
        b'A'..=b'Z' => Some(b + 32),
        b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' => Some(b),
        _ => None,
    }
}
