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

//! An address and a network, read from the text the lab was built with.

use nonos_raw_packet::cidr::Cidr;

/// A dotted-quad address, four decimal parts each 0..=255, nothing else.
pub fn addr(text: &str) -> Option<[u8; 4]> {
    let mut out = [0u8; 4];
    let mut parts = text.split('.');
    for b in out.iter_mut() {
        let p = parts.next()?;
        if p.is_empty() || p.len() > 3 || !p.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        *b = p.parse().ok()?;
    }
    parts.next().is_none().then_some(out)
}

/// `addr/prefix`, the prefix 1..=32 and the address its network's own.
pub fn net(text: &str) -> Option<Cidr> {
    let (a, p) = text.split_once('/')?;
    if p.is_empty() || p.len() > 2 || !p.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let prefix: u8 = p.parse().ok()?;
    let c = Cidr::new(addr(a)?, prefix).filter(|_| prefix >= 1)?;
    (c.addr == a_masked(c)).then_some(c)
}

fn a_masked(c: Cidr) -> [u8; 4] {
    let m = if c.prefix == 0 { 0 } else { u32::MAX << (32 - u32::from(c.prefix)) };
    (u32::from_be_bytes(c.addr) & m).to_be_bytes()
}
