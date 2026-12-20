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

//! `tls_entry`: the host name and TLS port a gateway record names inside its
//! `entry` object, or none.
//!
//! Not a resolver and not a certificate check: the name is only what the
//! certificate of the gateway must carry when the link is opened, and no
//! query is ever made for it. It is kept only when it is a name a
//! certificate can carry (RFC 1123 labels, no address literal), short enough
//! to keep whole, and comes with a port in range. Anything else leaves the
//! gateway with no TLS entry, so it is not dialled over TLS, rather than
//! dialled on a guess.

use super::node_admit::port;
use crate::json::{find_key, read_string, read_u64};
use crate::topology::{TlsEntry, TLS_HOST_MAX};

/// The TLS entry of one gateway record.
pub fn tls_entry(obj: &[u8]) -> Option<TlsEntry> {
    let entry = object_at(obj, find_key(obj, "entry")?)?;
    let host = read_string(entry, find_key(entry, "hostname")?)?;
    let port = port(read_u64(entry, find_key(entry, "wss_port")?)?)?;
    let bytes = host.as_bytes();
    if !dns_name(bytes) {
        return None;
    }
    let mut out = TlsEntry { host: [0; TLS_HOST_MAX], len: bytes.len() as u8, port };
    out.host[..bytes.len()].copy_from_slice(bytes);
    Some(out)
}

/// The object that opens at `at`, after any space, braces included, so a key
/// of a later object is never read as one of this one. None for `null` or
/// anything else that is not an object.
fn object_at(text: &[u8], mut at: usize) -> Option<&[u8]> {
    while at < text.len() && text[at].is_ascii_whitespace() {
        at += 1;
    }
    if text.get(at) != Some(&b'{') {
        return None;
    }
    let (mut depth, mut in_string, mut escaped) = (0usize, false, false);
    for (i, &b) in text[at..].iter().enumerate() {
        if in_string {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_string = false;
            }
            continue;
        }
        match b {
            b'"' => in_string = true,
            b'{' | b'[' => depth += 1,
            b'}' | b']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&text[at..=at + i]);
                }
            }
            _ => {}
        }
    }
    None
}

/// A name of at least two RFC 1123 labels whose last label holds a letter,
/// which an address literal never does.
pub fn dns_name(name: &[u8]) -> bool {
    if name.is_empty() || name.len() > TLS_HOST_MAX {
        return false;
    }
    let mut labels = 0;
    let mut last_has_letter = false;
    for label in name.split(|&b| b == b'.') {
        let edge_ok = label.first() != Some(&b'-') && label.last() != Some(&b'-');
        let chars_ok = label.iter().all(|b| b.is_ascii_alphanumeric() || *b == b'-');
        if label.is_empty() || label.len() > 63 || !edge_ok || !chars_ok {
            return false;
        }
        labels += 1;
        last_has_letter = label.iter().any(u8::is_ascii_alphabetic);
    }
    labels >= 2 && last_has_letter
}
