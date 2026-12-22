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

//! `parse_key`: the key of one client for one service, from a line in Tor
//! `.auth_private` format, its secret held only in memory and wiped when
//! dropped.

use alloc::vec::Vec;

use super::super::address::parse;
use crate::crypto::wipe::wipe;

/// The key of one client for one service, from a line in Tor
/// `.auth_private` format: `<address>:descriptor:x25519:<base32 secret>`.
pub struct ClientKey {
    pub identity: [u8; 32],
    secret: [u8; 32],
}

impl ClientKey {
    pub fn secret(&self) -> &[u8; 32] {
        &self.secret
    }
}

impl Drop for ClientKey {
    fn drop(&mut self) {
        wipe(&mut self.secret);
    }
}

/// Parse one key line. The address may carry the `.onion` suffix or not.
/// `None` for any other shape, an auth or key type other than
/// descriptor/x25519, a secret that is not 32 bytes, or an all zero one.
pub fn parse_key(line: &[u8]) -> Option<ClientKey> {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    let fields: Vec<&[u8]> = line.split(|b| *b == b':').map(|f| f.trim_ascii()).collect();
    let [address, auth, kind, secret] = fields.as_slice() else { return None };
    if *auth != b"descriptor" || *kind != b"x25519" {
        return None;
    }
    let identity = if crate::onion::address::is_onion(address) {
        parse(address)?
    } else {
        let mut host = address.to_vec();
        host.extend_from_slice(crate::onion::address::SUFFIX);
        parse(&host)?
    };
    let secret = base32_key(secret)?;
    if secret.iter().all(|b| *b == 0) {
        return None;
    }
    Some(ClientKey { identity, secret })
}

/// 52 base32 characters, no padding: 260 bits, of which the last four must
/// be zero, so no two strings decode to one key.
fn base32_key(text: &[u8]) -> Option<[u8; 32]> {
    if text.len() != 52 {
        return None;
    }
    let mut out = [0u8; 32];
    let (mut acc, mut bits, mut at) = (0u32, 0u32, 0usize);
    for c in text {
        let value = match c {
            b'a'..=b'z' => c - b'a',
            b'A'..=b'Z' => c - b'A',
            b'2'..=b'7' => c - b'2' + 26,
            _ => return None,
        } as u32;
        acc = (acc << 5) | value;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out[at] = (acc >> bits) as u8;
            at += 1;
        }
    }
    if acc & ((1 << bits) - 1) != 0 {
        return None;
    }
    Some(out)
}
