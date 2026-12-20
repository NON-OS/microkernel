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

//! Any bytes as a frame the DHCP client reads off net.l2 before it has an
//! address: Ethernet, IPv4 and UDP stripped to the BOOTP body. None panics,
//! and a body handed out lies inside the frame, behind all three headers.
//! The first byte picks which headers are written well formed (the
//! ethertype, the IPv4 version, length and checksum, the UDP ports and
//! length), so mutations reach each check behind the one before it.

#![no_main]

use libfuzzer_sys::fuzz_target;
use net_proofs::frame::dhcp_payload;

const ETH: usize = 14;
const IP: usize = 20;
const UDP: usize = 8;

fn fold(b: &[u8]) -> u16 {
    let mut s = 0u32;
    for c in b.chunks(2) {
        s += u32::from(u16::from_be_bytes([c[0], *c.get(1).unwrap_or(&0)]));
    }
    while s > 0xFFFF {
        s = (s & 0xFFFF) + (s >> 16);
    }
    !(s as u16)
}

fn shape(data: &[u8]) -> Vec<u8> {
    let Some((&mode, rest)) = data.split_first() else { return Vec::new() };
    let mut f = rest.to_vec();
    if f.len() < ETH + IP + UDP {
        return f;
    }
    let ip_len = u16::try_from(f.len() - ETH).unwrap_or(u16::MAX);
    if mode & 1 != 0 {
        f[12..14].copy_from_slice(&0x0800u16.to_be_bytes());
    }
    if mode & 2 != 0 {
        f[ETH] = 0x45;
        f[ETH + 2..ETH + 4].copy_from_slice(&ip_len.to_be_bytes());
        f[ETH + 6..ETH + 8].copy_from_slice(&[0, 0]);
        f[ETH + 9] = 17;
        f[ETH + 10..ETH + 12].copy_from_slice(&[0, 0]);
        let sum = fold(&f[ETH..ETH + IP]);
        f[ETH + 10..ETH + 12].copy_from_slice(&sum.to_be_bytes());
    }
    if mode & 4 != 0 {
        let u = ETH + IP;
        let len = ip_len.saturating_sub(IP as u16);
        f[u..u + 2].copy_from_slice(&67u16.to_be_bytes());
        f[u + 2..u + 4].copy_from_slice(&68u16.to_be_bytes());
        f[u + 4..u + 6].copy_from_slice(&len.to_be_bytes());
        f[u + 6..u + 8].copy_from_slice(&[0, 0]);
    }
    f
}

fuzz_target!(|data: &[u8]| {
    let f = shape(data);
    let Some(body) = dhcp_payload(&f) else { return };
    let (lo, at) = (f.as_ptr() as usize, body.as_ptr() as usize);
    // An IPv4 header carries options past 20 bytes, so the body starts at
    // the least offset and ends inside the frame.
    assert!(at >= lo + ETH + IP + UDP && at + body.len() <= lo + f.len());
});
