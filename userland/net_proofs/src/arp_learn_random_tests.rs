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

//! The neighbour cache and the ARP answers over random inbound packets,
//! through the real L2 handler: only unicast neighbours are learned, and
//! only requests for the address of this host are answered.

use crate::arp::packet::{ArpPacket, OPER_REQUEST, PACKET_LEN};
use crate::arp::{on_inbound, Cache};
use crate::arp_learn_tests::{packet, US};

fn xorshift(state: &mut u32) -> u32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state
}

/// Over random packets, mostly well formed, the cache only ever holds
/// unicast neighbours, and only requests for the address of the host are answered.
#[test]
fn random_packets_leave_only_real_neighbours_in_the_cache() {
    let mut s = 0xA4B0_0001u32;
    let mut c = Cache::new();
    let mut seen: alloc::vec::Vec<[u8; 4]> = alloc::vec::Vec::new();
    for _ in 0..100_000 {
        let mut mac = [0u8; 6];
        mac.iter_mut().for_each(|b| *b = xorshift(&mut s) as u8);
        let ip = match xorshift(&mut s) % 4 {
            0 => (xorshift(&mut s)).to_be_bytes(),
            1 => US.ipv4,
            _ => [10, 0, 2, (xorshift(&mut s) % 8) as u8],
        };
        let target = if xorshift(&mut s).is_multiple_of(2) {
            US.ipv4
        } else {
            xorshift(&mut s).to_be_bytes()
        };
        let oper = (xorshift(&mut s) % 4) as u16;
        if xorshift(&mut s).is_multiple_of(3) {
            c.note_pending(ip);
        }
        let mut p = packet(oper, mac, ip, target);
        if xorshift(&mut s).is_multiple_of(8) {
            let at = xorshift(&mut s) as usize % PACKET_LEN;
            p[at] = xorshift(&mut s) as u8;
        }
        let answered = on_inbound(&US, &mut c, &p).is_some();
        if answered {
            let parsed = ArpPacket::parse(&p).expect("only a whole packet is answered");
            assert!(parsed.oper == OPER_REQUEST && parsed.target_ip == US.ipv4);
        }
        seen.push(ip);
    }
    for ip in seen {
        if let Some(mac) = c.lookup(&ip) {
            assert!(ip[0] != 0 && ip[0] != 127 && ip[0] < 224 && ip != US.ipv4, "{ip:?}");
            assert!(mac[0] & 1 == 0 && mac != [0; 6], "{mac:?}");
        }
    }
}
