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

//! `build`: the one request this client sends (RFC 10049
//! section 5.1): VER, SRV, NONC, TYPE and ZZZZ in tag order, padded to 1024
//! bytes. A server sends no response larger than its request (section 9.7),
//! so the padding is what leaves room for an answer with a long path.

extern crate alloc;

use alloc::vec::Vec;
use nonos_hash::sha512;

use crate::packet::frame;
use crate::tag::{NONC, SRV, TYPE, VER, ZZZZ};

/// Version 1, the only one RFC 10049 defines (section 5). Draft numbers are
/// not offered: their signature contexts differ, and the version is only
/// known once the signatures it decides have been checked.
pub const VERSIONS: [u32; 1] = [1];
pub const REQUEST_LEN: usize = 1024;

/// H(0xff || key), which names the long-term key the answer must verify
/// with, so a server holding several signs with that one (section 5.1.4).
pub fn srv(server: &[u8; 32]) -> [u8; 32] {
    let mut input = [0u8; 33];
    input[0] = 0xff;
    input[1..].copy_from_slice(server);
    let mut out = [0u8; 32];
    out.copy_from_slice(&sha512(&input)[..32]);
    out
}

/// The framed request packet, ready to write to the stream.
pub fn build(nonce: &[u8; 32], server: &[u8; 32]) -> Vec<u8> {
    let tags = [VER, SRV, NONC, TYPE, ZZZZ];
    let header = 8 * tags.len();
    // VER, then SRV and NONC of 32 bytes each, then TYPE of 4; ZZZZ fills the rest.
    let ver = 4 * VERSIONS.len() as u32;
    let offsets = [ver, ver + 32, ver + 64, ver + 68];
    let pad = REQUEST_LEN - header - offsets[3] as usize;
    let mut m = Vec::with_capacity(REQUEST_LEN);
    m.extend_from_slice(&(tags.len() as u32).to_le_bytes());
    offsets.iter().for_each(|o| m.extend_from_slice(&o.to_le_bytes()));
    tags.iter().for_each(|t| m.extend_from_slice(&t.to_le_bytes()));
    VERSIONS.iter().for_each(|v| m.extend_from_slice(&v.to_le_bytes()));
    m.extend_from_slice(&srv(server));
    m.extend_from_slice(nonce);
    m.extend_from_slice(&0u32.to_le_bytes());
    m.resize(m.len() + pad, 0);
    frame(&m)
}
