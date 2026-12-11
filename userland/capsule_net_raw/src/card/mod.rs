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

//! The driver of the lab card, driver.virtio_net1, over its NNET wire: send a
//! frame, take one it heard, read its hardware address. The kernel lets
//! net.raw alone reach that driver (held_cards.rs), and no other card.

extern crate alloc;

mod wire;

use alloc::vec::Vec;

use nonos_libc::slice::service::service_lookup_into;

const NAME: &[u8] = b"driver.virtio_net1";
const HDR: usize = 20;
const OP_MAC_ADDRESS: u16 = 3;
const OP_TX_PACKET: u16 = 4;
const OP_RX_PACKET: u16 = 5;
const MAX_FRAME: usize = 1514;

pub struct Card {
    port: u64,
    rid: u32,
    /// The frame number asked for next; it moves only on a frame taken, so
    /// a reply that came too late is asked for again (the driver keeps it).
    seq: u32,
    pub mac: [u8; 6],
}

impl Card {
    /// The driver of the lab card, when it is running and says its address.
    pub fn find() -> Option<Card> {
        let (mut port, mut pid) = (0u32, 0u32);
        if service_lookup_into(NAME.as_ref(), Some(&mut port), Some(&mut pid)) < 0 || port == 0 {
            return None;
        }
        let mut card = Card { port: u64::from(port), rid: 0, seq: 1, mac: [0; 6] };
        let reply = card.call(OP_MAC_ADDRESS, &[], HDR + 4 + 6)?;
        card.mac = reply.get(..6)?.try_into().ok()?;
        Some(card)
    }

    /// Send `frame`; whether the driver took it.
    pub fn send(&mut self, frame: &[u8]) -> bool {
        frame.len() <= MAX_FRAME && self.call(OP_TX_PACKET, frame, HDR + 4).is_some()
    }

    /// The next frame the card heard, if one is waiting.
    pub fn take(&mut self) -> Option<Vec<u8>> {
        let body = self.call(OP_RX_PACKET, &self.seq.to_le_bytes(), HDR + 8 + MAX_FRAME)?;
        let len = u32::from_le_bytes(body.get(..4)?.try_into().ok()?) as usize;
        let frame = body.get(4..4 + len)?.to_vec();
        self.seq = self.seq.wrapping_add(1).max(1);
        Some(frame)
    }
}
