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

//! The DMA pass at boot: every function the walk found is given its action
//! (dma_plan.rs), the framebuffer owner is found from its BARs or stolen
//! memory, and the owner's domain gets its RMRRs and the scanout where that
//! lies in reserved memory (dma_scanout.rs); dma_steps.rs holds its steps. All hardware is behind
//! `DmaHw`, so a host test runs the whole pass over recorded machines
//! (kernel_proofs::dma_handoff).

use super::dma::DmaHandoff;
use super::dma_owner::owner_of;
use super::dma_plan::{action, scanout_mismatch, DmaAction, Endpoint};
use super::dma_steps::{behind_blocked, listed_unstopped, owner_domain};
use super::dma_verdict::DmaAccepted;

/// The most memory windows a function is asked for: its BARs and stolen
/// memory.
pub const MAX_WINDOWS: usize = 8;
/// The most RMRRs kept for the owner, as many as the DMAR parse keeps for one.
pub const MAX_RMRRS: usize = 16;

/// What the pass reads and does, by function.
pub trait DmaHw {
    /// Up to `out.len()` of the functions the walk found, VMD children too.
    fn endpoints(&self, out: &mut [Endpoint]) -> usize;
    /// Its memory BARs, base and length each.
    fn bars(&self, ep: &Endpoint, out: &mut [(u64, u64)]) -> usize;
    /// The stolen memory an integrated display scans out of, if any.
    fn stolen(&self, ep: &Endpoint) -> Option<(u64, u64)>;
    /// The RMRRs the DMAR names for it, at most `out.len()` written; the
    /// answer is how many it names.
    fn rmrrs(&self, ep: &Endpoint, out: &mut [(u64, u64)]) -> usize;
    /// Whether `[base, base + len)` lies wholly in reserved or NVS memory.
    fn reserved(&self, base: u64, len: u64) -> bool;
    /// The function whose requester id `ep`'s DMA carries, when that is not
    /// its own: a VMD child's VMD.
    fn requester(&self, ep: &Endpoint) -> Option<(u16, u8, u8)>;
    /// Clear Bus Master; whether it then reads back clear.
    fn stop(&mut self, ep: &Endpoint) -> bool;
    /// Keep `key` out of every domain and name it.
    fn block(&mut self, key: (u16, u8, u8));
    /// Whether `key` is kept out of every domain.
    fn blocked(&self, key: (u16, u8, u8)) -> bool;
    /// Every function off `owner`'s device is kept out, later ones included.
    fn block_all_but(&mut self, owner: Option<(u16, u8, u8)>);
    /// Record the framebuffer owner.
    fn own(&mut self, ep: &Endpoint);
    /// Keep `[base, base + len)` for the owner's domain; whether it was kept.
    fn map(&mut self, ep: &Endpoint, base: u64, len: u64) -> bool;
}

/// What the pass did, for the boot log.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DmaPassed {
    pub left: u16,
    pub stopped: u16,
    pub blocked: u16,
    pub mapped: u16,
    /// The framebuffer owner was found, exactly one function.
    pub owner_found: bool,
    /// SCANOUT entries naming neither a display nor the owner.
    pub scanout_mismatch: u16,
    /// A scanout the owner's domain could not take.
    pub scanout_elsewhere: bool,
    /// The owner has more RMRRs than are kept.
    pub rmrrs_cut: bool,
}

/// The pass, over every function `hw` lists (at most `room.len()`).
pub fn run<H: DmaHw>(
    hw: &mut H,
    acc: &DmaAccepted,
    rec: &DmaHandoff,
    fb: Option<(u64, u64)>,
    room: &mut [Endpoint],
) -> DmaPassed {
    let n = hw.endpoints(room).min(room.len());
    let eps = &room[..n];
    let owner = fb.and_then(|f| owner_of(hw, eps, f));
    let key = owner.map(|o| o.key());
    let mut out = DmaPassed { owner_found: owner.is_some(), ..Default::default() };
    if let Some(o) = owner {
        hw.own(&o);
    }
    if acc.entries_trusted {
        listed_unstopped(hw, rec, eps);
    } else {
        hw.block_all_but(key);
    }
    for ep in eps {
        out.scanout_mismatch += u16::from(acc.entries_trusted && scanout_mismatch(rec, ep, key));
        match action(acc, rec, ep, key) {
            DmaAction::Leave => out.left += 1,
            DmaAction::Stop if hw.stop(ep) => out.stopped += 1,
            // One that will not read back stopped is blocked instead.
            DmaAction::Stop => {
                hw.block(ep.key());
                out.blocked += 1;
            }
            DmaAction::Block => {
                let _ = hw.stop(ep);
                hw.block(ep.key());
                out.blocked += 1;
            }
        }
    }
    out.blocked += behind_blocked(hw, eps);
    let Some(o) = owner else { return out };
    owner_domain(hw, acc, &o, &mut out);
    out
}
