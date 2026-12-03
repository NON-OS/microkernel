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
//! raw_admit's repair: checksums put right before the rule sees the bytes.

use nonos_raw_packet::{checksum, ipv4};

/// Put the IPv4 header checksum and the transport checksum right, so the
/// fuzzer's bytes reach the rule's real decisions instead of all failing
/// at the first checksum. The input's own checksums are tried first.
pub fn repair(p: &mut [u8]) {
    if p.len() < 20 || p[0] >> 4 != 4 {
        return;
    }
    let hl = usize::from(p[0] & 0x0F) * 4;
    let total = usize::from(u16::from_be_bytes([p[2], p[3]]));
    if hl < 20 || total < hl || total > p.len() {
        return;
    }
    p[10..12].fill(0);
    let c = checksum::of(&p[..hl]);
    p[10..12].copy_from_slice(&c.to_be_bytes());
    let (src, dst, proto) = ([p[12], p[13], p[14], p[15]], [p[16], p[17], p[18], p[19]], p[9]);
    let body = &mut p[hl..total];
    let at = match proto {
        ipv4::PROTO_TCP if body.len() >= 20 => 16,
        ipv4::PROTO_UDP if body.len() >= 8 => 6,
        ipv4::PROTO_ICMP if body.len() >= 8 => 2,
        _ => return,
    };
    body[at..at + 2].fill(0);
    let acc = match proto {
        ipv4::PROTO_ICMP => checksum::sum(0, body),
        _ => checksum::sum(checksum::pseudo(src, dst, proto, body.len() as u16), body),
    };
    body[at..at + 2].copy_from_slice(&checksum::finish(acc).to_be_bytes());
}
