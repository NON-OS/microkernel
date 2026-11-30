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

//! ARP heard on the lab card, read for what it asks of net.raw.

use nonos_raw_packet::{arp, ether};

use super::BROADCAST;

/// What an ARP frame heard on the lab card asks of net.raw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    /// Not ARP, or not for the lab.
    Nothing,
    /// A sender's address to remember, and whether it asked for the lab
    /// card's, so it is answered.
    Learn { ip: [u8; 4], mac: [u8; 6], asked: bool },
}

/// Read `frame` as ARP on the lab segment, whose card is at `addr`.
pub fn hear(frame: &[u8], addr: [u8; 4]) -> Heard {
    let Ok(f) = ether::parse(frame) else { return Heard::Nothing };
    if f.ethertype != ether::ARP {
        return Heard::Nothing;
    }
    let Ok(a) = arp::parse(&frame[f.payload_at..]) else { return Heard::Nothing };
    if a.sender_ip == [0; 4] || a.sender_ip == addr || a.sender_mac == BROADCAST {
        return Heard::Nothing;
    }
    let asked = a.op == arp::REQUEST && a.target_ip == addr;
    let to_us = a.op == arp::REPLY && a.target_ip == addr;
    if asked || to_us {
        Heard::Learn { ip: a.sender_ip, mac: a.sender_mac, asked }
    } else {
        Heard::Nothing
    }
}
