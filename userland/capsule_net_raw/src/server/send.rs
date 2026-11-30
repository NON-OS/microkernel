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

//! OP_SEND: a packet the client built, admitted against the lab, within
//! its socket's rate, to a host whose hardware address is known.

use alloc::vec;

use nonos_raw_packet::admit::{admit, Lab};
use nonos_raw_packet::arp;
use nonos_raw_packet::cidr::Cidr;
use nonos_raw_wire::*;

use super::helpers::{holds, reason};
use super::{Served, RAW_NET_INJECT};
use crate::neigh::{arp_frame, ipv4_frame};

pub(super) fn send(
    s: &mut Served,
    sender: u32,
    body: &[u8],
    now: u64,
) -> (i32, alloc::vec::Vec<u8>) {
    let (Some(h), Some(packet)) = (u32_at(body, 0), body.get(4..)) else { return (E_BAD, vec![]) };
    let Some(lab) = s.lab else { return (E_NO_LAB, vec![]) };
    let Some(c) = s.clients.get(h, sender, now).filter(|c| c.inject) else {
        return (E_HANDLE, vec![]);
    };
    // The bit is asked again on every send: a revoked one stops at once.
    if !holds(sender, RAW_NET_INJECT, "SEND") {
        return (E_PERM, vec![]);
    }
    let nets: alloc::vec::Vec<Cidr> = lab.nets().collect();
    let admitted = match admit(packet, &Lab { addr: lab.addr, nets: &nets }) {
        Ok(a) => a,
        Err(r) => return (E_REFUSED, vec![reason(r)]),
    };
    if !c.bucket.take(now) {
        return (E_RATE, vec![]);
    }
    let Some(card) = s.card.as_mut() else { return (E_NO_LAB, vec![]) };
    let mut out = [0u8; 1514];
    let Some(to) = s.neighbours.lookup(admitted.dst, now) else {
        if let Some(n) = arp_frame(&mut out, arp::REQUEST, card.mac, lab.addr, [0; 6], admitted.dst)
        {
            let _ = card.send(&out[..n]);
        }
        return (E_AGAIN, vec![]);
    };
    match ipv4_frame(&mut out, card.mac, to, packet) {
        Some(n) if card.send(&out[..n]) => (E_OK, vec![]),
        _ => (E_IO, vec![]),
    }
}
