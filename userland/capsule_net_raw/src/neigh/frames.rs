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

//! The frames net.raw puts on the lab card: its ARP and the packets sent.

use nonos_raw_packet::{arp, ether};

use super::BROADCAST;

/// An ARP frame: `op` from the lab card (`mac`, `addr`) to `to_mac` about
/// `to_ip`. A request goes to every host, a reply to the one that asked.
pub fn arp_frame(
    out: &mut [u8],
    op: u16,
    mac: [u8; 6],
    addr: [u8; 4],
    to_mac: [u8; 6],
    to_ip: [u8; 4],
) -> Option<usize> {
    let dst = if op == arp::REQUEST { BROADCAST } else { to_mac };
    let target_mac = if op == arp::REQUEST { [0; 6] } else { to_mac };
    let h = ether::write(out, dst, mac, ether::ARP)?;
    let a = arp::Arp { op, sender_mac: mac, sender_ip: addr, target_mac, target_ip: to_ip };
    Some(h + arp::write(out.get_mut(h..)?, &a)?)
}

/// An IPv4 packet framed for the card: from `mac` to `to_mac`.
pub fn ipv4_frame(out: &mut [u8], mac: [u8; 6], to_mac: [u8; 6], packet: &[u8]) -> Option<usize> {
    let h = ether::write(out, to_mac, mac, ether::IPV4)?;
    out.get_mut(h..h + packet.len())?.copy_from_slice(packet);
    Some(h + packet.len())
}
