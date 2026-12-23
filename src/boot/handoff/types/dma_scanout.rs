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

//! Whether the boot framebuffer's scanout is mapped into its owner's domain,
//! and the ranges that domain maps with the RMRRs the DMAR names for it.
//! Pure, and proven on the host (kernel_proofs::dma_handoff).

/// Where a scanout range lies, as the memory map and the owner's BARs say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScanoutPlace {
    /// Inside one of the owner's own BARs: device memory, never mapped.
    OwnBar,
    /// Wholly inside RAM or memory firmware reserved.
    RamOrReserved,
    /// Anywhere else, or across a boundary.
    Elsewhere,
}

/// The range to map for the scanout in its owner's domain: only when it
/// lies in RAM or reserved memory.
pub const fn scanout_mapping(
    scanout: Option<(u64, u64)>,
    place: ScanoutPlace,
) -> Option<(u64, u64)> {
    match (scanout, place) {
        (Some(range), ScanoutPlace::RamOrReserved) => Some(range),
        _ => None,
    }
}

/// Whether `[base, base + len)` lies wholly inside one of `spans`.
pub fn inside_one(base: u64, len: u64, spans: &[(u64, u64)]) -> bool {
    let Some(end) = base.checked_add(len) else { return false };
    len != 0 && spans.iter().any(|&(b, l)| b <= base && b.checked_add(l).is_some_and(|e| end <= e))
}

/// The ranges the owner's domain maps: its RMRRs as the DMAR names them,
/// then the scanout where `scanout_mapping` gives one and no RMRR holds it.
pub fn domain_ranges(
    rmrrs: &[(u64, u64)],
    scanout: Option<(u64, u64)>,
    out: &mut [(u64, u64)],
) -> usize {
    let mut n = 0;
    for &r in rmrrs.iter().filter(|r| r.1 != 0) {
        if n < out.len() {
            out[n] = r;
            n += 1;
        }
    }
    if let Some((b, l)) = scanout {
        if !inside_one(b, l, rmrrs) && n < out.len() {
            out[n] = (b, l);
            n += 1;
        }
    }
    n
}
