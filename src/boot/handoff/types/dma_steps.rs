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

//! The steps of the boot DMA pass (dma_pass.rs) after each function's own
//! action: the record's UNSTOPPED entries, the functions behind a blocked
//! one, and the owner's domain.

use super::dma::{DmaHandoff, DMA_REASON_UNSTOPPED};
use super::dma_pass::{DmaHw, DmaPassed, MAX_RMRRS, MAX_WINDOWS};
use super::dma_plan::Endpoint;
use super::dma_scanout::{domain_ranges, inside_one, scanout_mapping, ScanoutPlace};
use super::dma_verdict::DmaAccepted;

/// Every UNSTOPPED entry is kept out, whether or not the walk meets it,
/// but a chipset bridge the walk finds, which is always left.
pub(super) fn listed_unstopped<H: DmaHw>(hw: &mut H, rec: &DmaHandoff, eps: &[Endpoint]) {
    let used = &rec.masters[..usize::from(rec.count).min(rec.masters.len())];
    for m in used.iter().filter(|m| m.reason == DMA_REASON_UNSTOPPED) {
        let key = (m.segment, m.bus, m.devfn);
        if !eps.iter().any(|e| e.key() == key && e.chipset_bridge()) {
            hw.block(key);
        }
    }
}

/// The requester id of a blocked function is blocked too, since a sibling's
/// domain would carry its DMA (a VMD child's VMD); then every function
/// whose DMA carries a blocked requester id: the VMD's children. How many
/// were added.
pub(super) fn behind_blocked<H: DmaHw>(hw: &mut H, eps: &[Endpoint]) -> u16 {
    let mut added = 0;
    for ep in eps {
        let up = hw.requester(ep).filter(|&r| hw.blocked(ep.key()) && !hw.blocked(r));
        if let Some(r) = up {
            hw.block(r);
            added += 1;
        }
    }
    for ep in eps {
        let via = hw.requester(ep).is_some_and(|r| hw.blocked(r));
        if via && !hw.blocked(ep.key()) {
            let _ = hw.stop(ep);
            hw.block(ep.key());
            added += 1;
        }
    }
    added
}

/// The owner's domain: its RMRRs, and the scanout where it lies in its own
/// BAR or in reserved memory.
pub(super) fn owner_domain<H: DmaHw>(
    hw: &mut H,
    acc: &DmaAccepted,
    o: &Endpoint,
    out: &mut DmaPassed,
) {
    let mut w = [(0u64, 0u64); MAX_WINDOWS];
    let bars = hw.bars(o, &mut w).min(MAX_WINDOWS);
    let place = match acc.scanout {
        Some((b, l)) if inside_one(b, l, &w[..bars]) => ScanoutPlace::OwnBar,
        Some((b, l)) if hw.reserved(b, l) => ScanoutPlace::RamOrReserved,
        _ => ScanoutPlace::Elsewhere,
    };
    out.scanout_elsewhere = acc.scanout.is_some() && place == ScanoutPlace::Elsewhere;
    let mut rm = [(0u64, 0u64); MAX_RMRRS];
    let named = hw.rmrrs(o, &mut rm);
    out.rmrrs_cut = named > MAX_RMRRS;
    let mut ranges = [(0u64, 0u64); MAX_RMRRS + 1];
    let r = named.min(MAX_RMRRS);
    let m = domain_ranges(&rm[..r], scanout_mapping(acc.scanout, place), &mut ranges);
    for &(b, l) in &ranges[..m] {
        hw.map(o, b, l);
        out.mapped += 1;
    }
}
