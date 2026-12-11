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

//! The ledger on the wire, a page at a time: a reply holds the number of
//! destinations held, the number dropped for room, the number on this page
//! and then that many records of RECORD bytes, little-endian.
//!
//! A record: by u8, protocol kind u8, protocol number u16, address 4 bytes,
//! port u16, 2 bytes zero, first sent ms u64, last sent ms u64, frames u32,
//! bytes u64.

use crate::flow::{By, Dest, Proto};
use crate::ledger::{Entry, Ledger};

pub const RECORD: usize = 40;
/// Records on one page: with the 12 byte head, well inside one reply.
pub const PAGE: usize = 32;
pub const HEAD: usize = 12;

/// Writes the page of `ledger` that starts at entry `start` into `out`,
/// returning the bytes written; `out` holds at least HEAD + PAGE * RECORD.
pub fn page(ledger: &Ledger, start: usize, out: &mut [u8]) -> usize {
    let total = ledger.entries().count();
    let mut n = 0;
    for e in ledger.entries().skip(start).take(PAGE) {
        record(e, &mut out[HEAD + n * RECORD..HEAD + (n + 1) * RECORD]);
        n += 1;
    }
    out[0..4].copy_from_slice(&(total as u32).to_le_bytes());
    out[4..8].copy_from_slice(&ledger.dropped.to_le_bytes());
    out[8..12].copy_from_slice(&(n as u32).to_le_bytes());
    HEAD + n * RECORD
}

fn record(e: &Entry, r: &mut [u8]) {
    let (kind, number) = proto_code(e.dest.proto);
    r[0] = e.by as u8;
    r[1] = kind;
    r[2..4].copy_from_slice(&number.to_le_bytes());
    r[4..8].copy_from_slice(&e.dest.addr);
    r[8..10].copy_from_slice(&e.dest.port.to_le_bytes());
    r[10..12].fill(0);
    r[12..20].copy_from_slice(&e.first_ms.to_le_bytes());
    r[20..28].copy_from_slice(&e.last_ms.to_le_bytes());
    r[28..32].copy_from_slice(&e.frames.to_le_bytes());
    r[32..40].copy_from_slice(&e.bytes.to_le_bytes());
}

fn proto_code(p: Proto) -> (u8, u16) {
    match p {
        Proto::Arp => (0, 0),
        Proto::Tcp => (1, 6),
        Proto::Udp => (2, 17),
        Proto::Icmp => (3, 1),
        Proto::Ip(n) => (4, u16::from(n)),
        Proto::Ether(t) => (5, t),
    }
}

/// The head of a page: the destinations held, the number dropped for room and
/// the records on this page, or None when it is shorter than HEAD.
pub fn read_head(p: &[u8]) -> Option<(u32, u32, usize)> {
    let u32_at = |i: usize| p.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    Some((u32_at(0)?, u32_at(4)?, u32_at(8)? as usize))
}

/// One record read back, or None when it is short or names no known
/// sender or protocol kind.
pub fn read_record(r: &[u8]) -> Option<Entry> {
    let r = r.get(..RECORD)?;
    let u64_at = |i: usize| {
        let mut b = [0u8; 8];
        b.copy_from_slice(&r[i..i + 8]);
        u64::from_le_bytes(b)
    };
    let by = match r[0] {
        0 => By::Ip,
        1 => By::Dhcp,
        2 => By::L2,
        3 => By::Core,
        _ => return None,
    };
    let number = u16::from_le_bytes([r[2], r[3]]);
    let proto = match r[1] {
        0 => Proto::Arp,
        1 => Proto::Tcp,
        2 => Proto::Udp,
        3 => Proto::Icmp,
        4 => Proto::Ip(u8::try_from(number).ok()?),
        5 => Proto::Ether(number),
        _ => return None,
    };
    let dest =
        Dest { proto, addr: [r[4], r[5], r[6], r[7]], port: u16::from_le_bytes([r[8], r[9]]) };
    let frames = u32::from_le_bytes([r[28], r[29], r[30], r[31]]);
    Some(Entry { by, dest, first_ms: u64_at(12), last_ms: u64_at(20), frames, bytes: u64_at(32) })
}
