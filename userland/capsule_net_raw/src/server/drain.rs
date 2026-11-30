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

//! Between two requests: what the lab card heard.

use nonos_raw_packet::arp;

use super::{Served, DRAIN};
use crate::neigh::{arp_frame, hear, Heard};

/// Read what the card heard: ARP for the lab is learned and answered, and
/// every frame goes to the ring while anyone captures.
pub(super) fn drain(s: &mut Served, now: u64) {
    let (Some(lab), Some(card)) = (s.lab, s.card.as_mut()) else { return };
    for _ in 0..DRAIN {
        let Some(frame) = card.take() else { return };
        if let Heard::Learn { ip, mac, asked } = hear(&frame, lab.addr) {
            s.neighbours.learn(ip, mac, now);
            let mut out = [0u8; 64];
            if let Some(n) = asked
                .then(|| arp_frame(&mut out, arp::REPLY, card.mac, lab.addr, mac, ip))
                .flatten()
            {
                let _ = card.send(&out[..n]);
            }
        }
        if s.clients.capturing().next().is_some() {
            s.ring.push(&frame);
        }
    }
}
