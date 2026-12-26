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

//! The ClientHello every caller but Tor's link sends: the one curl 8.5.0
//! with OpenSSL 3.0.13 (Ubuntu 24.04) sends when asked for HTTP/1.1
//! (`curl --http1.1`), byte for byte in its cipher suites, extensions and
//! their order, groups, signature schemes and padding, so that a server or
//! an exit reading its JA3 or JA4 sees that client among many. Two things
//! differ in content only, which neither fingerprint reads: the key share
//! carries a P-256 share beside the X25519 one, so a server that takes
//! P-256 alone needs no second round trip; and no other suite than the
//! three TLS 1.3 ones it can key is ever taken (`server_keys.rs`).

use alloc::vec::Vec;

use super::constants::{HS_CLIENT_HELLO, LEGACY_HANDSHAKE_VERSION};

/// curl's 31 suites, in its order: the three of TLS 1.3, its TLS 1.2 ones,
/// and the renegotiation SCSV.
pub const SUITES: [u16; 31] = [
    0x1302, 0x1303, 0x1301, 0xc02c, 0xc030, 0x009f, 0xcca9, 0xcca8, 0xccaa, 0xc02b, 0xc02f, 0x009e,
    0xc024, 0xc028, 0x006b, 0xc023, 0xc027, 0x0067, 0xc00a, 0xc014, 0x0039, 0xc009, 0xc013, 0x0033,
    0x009d, 0x009c, 0x003d, 0x003c, 0x0035, 0x002f, 0x00ff,
];

/// X25519, secp256r1, X448, secp521r1, secp384r1 and the five FFDHE groups.
const GROUPS: [u16; 10] =
    [0x001d, 0x0017, 0x001e, 0x0019, 0x0018, 0x0100, 0x0101, 0x0102, 0x0103, 0x0104];

/// OpenSSL 3.0's default signature schemes, in its order.
const SCHEMES: [u16; 20] = [
    0x0403, 0x0503, 0x0603, 0x0807, 0x0808, 0x0809, 0x080a, 0x080b, 0x0804, 0x0805, 0x0806, 0x0401,
    0x0501, 0x0601, 0x0303, 0x0301, 0x0302, 0x0402, 0x0502, 0x0602,
];

/// OpenSSL pads a ClientHello between 256 and 511 bytes long to 512.
const PAD_FROM: usize = 0xff;
const PAD_TO: usize = 0x200;

pub fn client_hello_common(
    host: &[u8],
    random: &[u8; 32],
    session: &[u8; 32],
    public: &[u8; 32],
    p256: &[u8; 65],
) -> Vec<u8> {
    let mut body = Vec::with_capacity(PAD_TO);
    super::push::u16(&mut body, LEGACY_HANDSHAKE_VERSION);
    body.extend_from_slice(random);
    body.push(session.len() as u8);
    body.extend_from_slice(session);
    super::push::u16(&mut body, (SUITES.len() * 2) as u16);
    SUITES.iter().for_each(|s| super::push::u16(&mut body, *s));
    body.push(1);
    body.push(0);
    let mut ext = Vec::with_capacity(PAD_TO);
    // curl names no server for an address, only for a host name.
    if !is_address(host) {
        super::ext_sni::ext_sni(&mut ext, host);
    }
    super::push::ext(&mut ext, 11, b"\x03\x00\x01\x02");
    let mut groups = Vec::with_capacity(2 + GROUPS.len() * 2);
    super::push::u16(&mut groups, (GROUPS.len() * 2) as u16);
    GROUPS.iter().for_each(|g| super::push::u16(&mut groups, *g));
    super::push::ext(&mut ext, 10, &groups);
    super::push::ext(&mut ext, 16, b"\x00\x09\x08http/1.1");
    super::push::ext(&mut ext, 22, &[]);
    super::push::ext(&mut ext, 23, &[]);
    super::push::ext(&mut ext, 49, &[]);
    let mut schemes = Vec::with_capacity(2 + SCHEMES.len() * 2);
    super::push::u16(&mut schemes, (SCHEMES.len() * 2) as u16);
    SCHEMES.iter().for_each(|s| super::push::u16(&mut schemes, *s));
    super::push::ext(&mut ext, 13, &schemes);
    super::push::ext(&mut ext, 43, &[4, 3, 4, 3, 3]);
    super::push::ext(&mut ext, 45, &[1, 1]);
    super::ext_keyshare::ext_keyshare(&mut ext, public, p256);
    // The message so far: its header, the body and the extensions' length.
    let written = 4 + body.len() + 2 + ext.len();
    if written > PAD_FROM && written < PAD_TO {
        let pad = PAD_TO - written;
        let pad = pad.saturating_sub(4);
        super::push::ext(&mut ext, 21, &alloc::vec![0u8; pad]);
    }
    super::push::u16(&mut body, ext.len() as u16);
    body.extend_from_slice(&ext);
    let mut out = Vec::with_capacity(body.len() + 4);
    out.push(HS_CLIENT_HELLO);
    super::push::u24(&mut out, body.len());
    out.extend_from_slice(&body);
    out
}

/// A dotted IPv4 address or an IPv6 one, which curl sends no server name for.
fn is_address(host: &[u8]) -> bool {
    let v4 = host.split(|b| *b == b'.').count() == 4
        && host
            .split(|b| *b == b'.')
            .all(|p| !p.is_empty() && p.len() <= 3 && p.iter().all(u8::is_ascii_digit));
    v4 || host.contains(&b':')
}
