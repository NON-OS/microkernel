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

//! A link for the TCP proofs: every frame sent comes back to the same
//! interface, and `cut` drops every frame, as a rebooting router does. A
//! lossy link drops a share of frames and swaps neighbours, from a fixed
//! seed, so a run is the same every time.

use std::collections::VecDeque;

use smoltcp::phy::{Device, DeviceCapabilities, Medium, RxToken, TxToken};
use smoltcp::time::Instant;

#[derive(Default)]
pub struct Link {
    queue: VecDeque<Vec<u8>>,
    pub cut: bool,
    /// Drop every TCP segment to this port: a peer that sent a SYN and
    /// never hears the SYN-ACK.
    pub drop_to_port: Option<u16>,
    /// Frames in a thousand dropped at random.
    pub loss_per_mille: u32,
    /// Frames in a thousand held back behind the next one.
    pub reorder_per_mille: u32,
    /// Every frame handed to the link, kept or not.
    pub sent: usize,
    seed: u64,
}

impl Link {
    /// A link that drops and reorders, with `seed` choosing which frames.
    pub fn lossy(loss_per_mille: u32, reorder_per_mille: u32, seed: u64) -> Link {
        Link { loss_per_mille, reorder_per_mille, seed: seed | 1, ..Link::default() }
    }

    /// The next draw, 0 to 999 (xorshift64).
    fn draw(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed % 1000) as u32
    }

    fn keep(&mut self, frame: Vec<u8>) {
        if self.loss_per_mille > 0 && self.draw() < self.loss_per_mille {
            return;
        }
        if self.reorder_per_mille > 0 && self.draw() < self.reorder_per_mille {
            if let Some(last) = self.queue.pop_back() {
                self.queue.push_back(frame);
                self.queue.push_back(last);
                return;
            }
        }
        self.queue.push_back(frame);
    }
}

fn tcp_dst_port(frame: &[u8]) -> Option<u16> {
    let ihl = usize::from(frame.first()? & 0x0F) * 4;
    if frame.get(9) != Some(&6) {
        return None;
    }
    let at = ihl.checked_add(2)?;
    Some(u16::from_be_bytes([*frame.get(at)?, *frame.get(at + 1)?]))
}

impl Device for Link {
    type RxToken<'a> = Rx;
    type TxToken<'a> = Tx<'a>;

    fn capabilities(&self) -> DeviceCapabilities {
        let mut caps = DeviceCapabilities::default();
        caps.medium = Medium::Ip;
        caps.max_transmission_unit = 1500;
        caps
    }

    fn receive(&mut self, _now: Instant) -> Option<(Rx, Tx<'_>)> {
        let frame = self.queue.pop_front()?;
        Some((Rx(frame), Tx(self)))
    }

    fn transmit(&mut self, _now: Instant) -> Option<Tx<'_>> {
        Some(Tx(self))
    }
}

pub struct Rx(Vec<u8>);

impl RxToken for Rx {
    fn consume<R, F: FnOnce(&[u8]) -> R>(self, f: F) -> R {
        f(&self.0)
    }
}

pub struct Tx<'a>(&'a mut Link);

impl TxToken for Tx<'_> {
    fn consume<R, F: FnOnce(&mut [u8]) -> R>(self, len: usize, f: F) -> R {
        let mut frame = vec![0u8; len];
        let r = f(&mut frame);
        let dropped = self.0.drop_to_port.is_some_and(|p| tcp_dst_port(&frame) == Some(p));
        self.0.sent += 1;
        if !self.0.cut && !dropped {
            self.0.keep(frame);
        }
        r
    }
}
