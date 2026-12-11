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

//! The documented reading of the receive queue that iwlwifi_rx holds the
//! drain to (Linux v6.12 pcie/rx.c, `iwl_pcie_rx_handle` and
//! `iwl_pcie_rx_handle_rb`): walk the used ring from the read index to the
//! closed one, at most a pass of entries; an id outside 1..=RX_BUFS is
//! counted and skipped; a buffer flagged fragmented, and the one after it,
//! is a piece of a frame and dropped; otherwise its first RB_SIZE bytes are
//! read for packets, and every buffer taken is wiped.

use iwlwifi_proofs::gen3::csr::CsrLayout;
use iwlwifi_proofs::gen3::plan::{RB_SIZE, RB_STTS, RX_BUFS, RX_RING, RX_USED};
use iwlwifi_proofs::mem::Mem;

use super::packet_model::packets;

/// Buffers taken per drain (`PASS` in dev/kinds.rs).
const PASS: usize = 32;

/// A packet as the handler saw it.
#[derive(Debug, PartialEq, Eq)]
pub struct Seen(pub u8, pub u8, pub u16, pub Vec<u8>);

impl Seen {
    pub fn of(cmd: u8, group: u8, seq: u16, payload: &[u8]) -> Self {
        Self(cmd, group, seq, payload.to_vec())
    }
}

pub struct Drained {
    pub packets: Vec<Seen>,
    pub done: bool,
}

pub struct Model {
    pub csr: CsrLayout,
    /// The closed index the harness last moved to.
    pub closed: usize,
    read: usize,
    next_is_fragment: bool,
    pub bad: u32,
}

pub fn word(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

impl Model {
    pub fn new(csr: CsrLayout) -> Self {
        Self { csr, closed: 0, read: 0, next_is_fragment: false, bad: 0 }
    }

    /// What the drain owes: `rbs` is the buffers as the firmware left them,
    /// and is left with each buffer taken wiped.
    pub fn drain(&mut self, ctrl: &Mem, rbs: &mut [u8], stop_after: usize) -> Drained {
        let ctrl = ctrl.bytes.borrow();
        let closed = (word(&ctrl, RB_STTS).unwrap_or(0) & 0x0FFF) as usize & (RX_RING - 1);
        let mut out = Drained { packets: Vec::new(), done: false };
        for _ in 0..PASS {
            if closed == self.read {
                break;
            }
            let at = self.read;
            self.read = (at + 1) & (RX_RING - 1);
            let (vid, flags) = match self.csr {
                CsrLayout::V1 => (
                    word(&ctrl, RX_USED + at * 32 + 4).unwrap_or(0) as u16,
                    ctrl[RX_USED + at * 32 + 6],
                ),
                CsrLayout::V2 => {
                    (word(&ctrl, RX_USED + at * 4).unwrap_or(0) as u16, ctrl[RX_USED + at * 4 + 2])
                }
                CsrLayout::Gen2 => {
                    ((word(&ctrl, RX_USED + at * 4).unwrap_or(0) & 0x0FFF) as u16, 0)
                }
            };
            if !(1..=RX_BUFS as u16).contains(&vid) {
                self.bad += 1;
                continue;
            }
            let fragment = flags & 1 != 0 || self.next_is_fragment;
            self.next_is_fragment = flags & 1 != 0;
            let slot =
                &mut rbs[usize::from(vid - 1) * self.csr.rb_stride()..][..self.csr.rb_stride()];
            let buf = slot[..RB_SIZE].to_vec();
            slot.fill(0);
            if fragment {
                continue;
            }
            for p in packets(self.csr, &buf) {
                out.packets.push(p);
                if out.packets.len() == stop_after {
                    out.done = true;
                    return out;
                }
            }
        }
        out
    }
}
