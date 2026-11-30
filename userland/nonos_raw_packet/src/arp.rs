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
//! Raw packets for net.raw, read strictly: every reader returns `Bad` on
//! ARP for IPv4 over Ethernet (RFC 826): the only kind net.raw speaks, to
//! find a lab host's hardware address and to answer for its own.

use crate::Bad;

pub const LEN: usize = 28;
pub const REQUEST: u16 = 1;
pub const REPLY: u16 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arp {
    pub op: u16,
    pub sender_mac: [u8; 6],
    pub sender_ip: [u8; 4],
    pub target_mac: [u8; 6],
    pub target_ip: [u8; 4],
}

/// Read an ARP packet for IPv4 over Ethernet: hardware type 1, protocol
/// 0x0800, lengths 6 and 4, a request or a reply.
pub fn parse(p: &[u8]) -> Result<Arp, Bad> {
    let b = p.get(..LEN).ok_or(Bad::Short)?;
    if b[0..2] != [0, 1] || b[2..4] != [0x08, 0x00] || b[4] != 6 || b[5] != 4 {
        return Err(Bad::Field);
    }
    let op = u16::from_be_bytes([b[6], b[7]]);
    if op != REQUEST && op != REPLY {
        return Err(Bad::Field);
    }
    let mut a =
        Arp { op, sender_mac: [0; 6], sender_ip: [0; 4], target_mac: [0; 6], target_ip: [0; 4] };
    a.sender_mac.copy_from_slice(&b[8..14]);
    a.sender_ip.copy_from_slice(&b[14..18]);
    a.target_mac.copy_from_slice(&b[18..24]);
    a.target_ip.copy_from_slice(&b[24..28]);
    Ok(a)
}

/// Write `a` as 28 bytes into `out`: its length, or None when short.
pub fn write(out: &mut [u8], a: &Arp) -> Option<usize> {
    let b = out.get_mut(..LEN)?;
    b[0..2].copy_from_slice(&[0, 1]);
    b[2..4].copy_from_slice(&[0x08, 0x00]);
    b[4] = 6;
    b[5] = 4;
    b[6..8].copy_from_slice(&a.op.to_be_bytes());
    b[8..14].copy_from_slice(&a.sender_mac);
    b[14..18].copy_from_slice(&a.sender_ip);
    b[18..24].copy_from_slice(&a.target_mac);
    b[24..28].copy_from_slice(&a.target_ip);
    Some(LEN)
}
