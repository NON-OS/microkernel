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

//! The DMA pass at boot: every endpoint the walk found is given its action
//! (dma_plan.rs), the framebuffer owner is found from its BARs or stolen
//! memory, and the owner's domain gets its RMRRs and the scanout where that
//! lies in RAM or reserved memory (dma_scanout.rs). All hardware is behind
//! `DmaHw`, so a host test runs the whole pass over recorded machines
//! (kernel_proofs::dma_handoff).

use super::dma::DmaHandoff;
use super::dma_plan::{action, DmaAction, Endpoint};
use super::dma_scanout::{domain_ranges, inside_one, scanout_mapping, ScanoutPlace};
use super::dma_verdict::DmaAccepted;

/// The most memory windows a function is asked for: its BARs and stolen
/// memory, or its RMRRs.
pub const MAX_WINDOWS: usize = 8;

/// What the pass reads and does, by function.
pub trait DmaHw {
    /// The functions of every segment, bridges included, at most `out.len()`.
    fn endpoints(&self, out: &mut [Endpoint]) -> usize;
    /// Its memory BARs, base and length each.
    fn bars(&self, ep: &Endpoint, out: &mut [(u64, u64)]) -> usize;
    /// The stolen memory an integrated display scans out of, if any.
    fn stolen(&self, ep: &Endpoint) -> Option<(u64, u64)>;
    /// The RMRRs the DMAR names for it.
    fn rmrrs(&self, ep: &Endpoint, out: &mut [(u64, u64)]) -> usize;
    /// Whether `[base, base + len)` lies wholly in RAM or reserved memory.
    fn ram_or_reserved(&self, base: u64, len: u64) -> bool;
    fn stop(&mut self, ep: &Endpoint);
    fn block(&mut self, ep: &Endpoint);
    fn map(&mut self, ep: &Endpoint, base: u64, len: u64);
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
}

/// The one function whose window holds the framebuffer whole; None when
/// none does or more than one does.
pub fn owner_of<H: DmaHw>(hw: &H, eps: &[Endpoint], fb: (u64, u64)) -> Option<Endpoint> {
    let mut found = None;
    for ep in eps {
        let mut w = [(0u64, 0u64); MAX_WINDOWS];
        let mut n = hw.bars(ep, &mut w[..MAX_WINDOWS - 1]).min(MAX_WINDOWS - 1);
        if let Some(stolen) = hw.stolen(ep) {
            w[n] = stolen;
            n += 1;
        }
        if inside_one(fb.0, fb.1, &w[..n]) {
            if found.is_some() {
                return None;
            }
            found = Some(*ep);
        }
    }
    found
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
    let mut out = DmaPassed { owner_found: owner.is_some(), ..Default::default() };
    let key = owner.map(|o| (o.segment, o.bus, o.devfn));
    for ep in eps {
        match action(acc, rec, ep, key) {
            DmaAction::Leave => out.left += 1,
            DmaAction::Stop => {
                hw.stop(ep);
                out.stopped += 1;
            }
            DmaAction::Block => {
                hw.block(ep);
                out.blocked += 1;
            }
        }
    }
    let Some(o) = owner else { return out };
    let mut w = [(0u64, 0u64); MAX_WINDOWS];
    let bars = hw.bars(&o, &mut w).min(MAX_WINDOWS);
    let place = match acc.scanout {
        Some((b, l)) if inside_one(b, l, &w[..bars]) => ScanoutPlace::OwnBar,
        Some((b, l)) if hw.ram_or_reserved(b, l) => ScanoutPlace::RamOrReserved,
        _ => ScanoutPlace::Elsewhere,
    };
    let mut rm = [(0u64, 0u64); MAX_WINDOWS];
    let r = hw.rmrrs(&o, &mut rm).min(MAX_WINDOWS);
    let mut ranges = [(0u64, 0u64); MAX_WINDOWS + 1];
    let m = domain_ranges(&rm[..r], scanout_mapping(acc.scanout, place), &mut ranges);
    for &(b, l) in &ranges[..m] {
        hw.map(&o, b, l);
        out.mapped += 1;
    }
    out
}
