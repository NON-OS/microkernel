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

//! The receive rule vmxnet3_rx holds the driver to, worked out from a
//! snapshot of the completion ring as the driver documents it.

use vmxnet3_proofs::constants::ring::*;
use vmxnet3_proofs::constants::{MAX_ETHERNET_FRAME, MIN_ETHERNET_FRAME};
use vmxnet3_proofs::protocol::BATCH_MAX_FRAMES;
use vmxnet3_proofs::queue::{desc::Comp, RxRing};

/// What the documented rule takes from `snap`: the frames, as (slot, len),
/// and the state after, as (comp_next, comp_gen, fill, gen).
pub fn rule(rx: &RxRing, snap: &[Comp]) -> (Vec<(u16, usize)>, [u32; 4]) {
    let ring = RX_RING as u16;
    let (mut next, mut cgen, mut fl, mut gen) = (rx.comp_next, rx.comp_gen, rx.fill, rx.gen);
    let mut frames = Vec::new();
    for _ in 0..RX_COMP {
        let c = snap[next as usize];
        if frames.len() >= BATCH_MAX_FRAMES || c.d3 >> COMP_GEN_SHIFT != cgen {
            break;
        }
        next = (next + 1) % RX_COMP as u16;
        cgen ^= u32::from(next == 0);
        let want = (fl + 1) % ring;
        if (c.d0 >> RCD_RQID_SHIFT) & RCD_RQID_MASK != 0 || c.d0 & COMP_IDX_MASK != want as u32 {
            continue;
        }
        let len = (c.d2 & LEN_MASK) as usize;
        let whole = c.d0 & RCD_SOP != 0 && c.d0 & RCD_EOP != 0 && c.d2 & RCD_ERR == 0;
        if whole && (MIN_ETHERNET_FRAME..=MAX_ETHERNET_FRAME).contains(&len) {
            frames.push((want, len));
        }
        fl = (fl + 1) % ring;
        gen ^= u32::from(fl == 0);
    }
    (frames, [next as u32, cgen, fl as u32, gen])
}
