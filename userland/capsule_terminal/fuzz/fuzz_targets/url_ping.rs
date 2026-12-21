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

//! The terminal's URL splitter and ping reader under any bytes, mounted by
//! path: a URL keeps its host, port and path apart and never trades TLS for
//! a port, and an echo request reads back with a checksum that holds.

#![no_main]

extern crate alloc;

use libfuzzer_sys::fuzz_target;

#[path = "../../src/command/builtin/ping/icmp.rs"]
mod icmp;
#[path = "../../src/command/builtin/nox/http/url.rs"]
mod url;

fn split(raw: &[u8]) {
    let Some(u) = url::parse_url(raw) else { return };
    assert!(!u.host.is_empty() && u.host.len() <= 253);
    assert!(!u.host.contains('/') && !u.host.contains(':'));
    assert!(u.path.starts_with('/') && u.port != 0);
    assert_eq!(u.secure, !raw.starts_with(b"http://"));
    let rest = raw.strip_prefix(b"https://").or(raw.strip_prefix(b"http://")).unwrap_or(raw);
    let hostport = &rest[..rest.iter().position(|&b| b == b'/').unwrap_or(rest.len())];
    if !hostport.contains(&b':') {
        assert_eq!(u.port, if u.secure { 443 } else { 80 });
    }
    assert!(rest.ends_with(u.path.as_bytes()) || u.path == "/");
}

fn sum(data: &[u8]) -> u32 {
    let mut s: u32 =
        data.chunks(2).map(|c| u32::from(c[0]) << 8 | u32::from(*c.get(1).unwrap_or(&0))).sum();
    while s >> 16 != 0 {
        s = (s & 0xffff) + (s >> 16);
    }
    s
}

fn echo(id: u16, seq: u16, room: usize, payload: &[u8]) {
    let mut out = vec![0u8; room];
    let Some(n) = icmp::build_echo(id, seq, payload, &mut out) else {
        return assert!(room < 8 + payload.len());
    };
    assert_eq!(n, 8 + payload.len());
    assert_eq!(icmp::parse_reply(&out[..n]), Some((icmp::ECHO_REQUEST, id, seq)));
    assert_eq!(&out[8..n], payload);
    assert_eq!(sum(&out[..n]), 0xffff);
}

fuzz_target!(|data: &[u8]| {
    let Some((h, b)) = data.split_first_chunk::<7>() else { return };
    match h[0] % 3 {
        0 => split(b),
        1 => assert_eq!(icmp::parse_reply(b).is_some(), b.len() >= 8),
        _ => {
            let room = usize::from(u16::from_le_bytes([h[5], h[6]])) % 2048;
            echo(u16::from_le_bytes([h[1], h[2]]), u16::from_le_bytes([h[3], h[4]]), room, b);
        }
    }
});
