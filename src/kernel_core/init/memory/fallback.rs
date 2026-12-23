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

//! Which span the allocator is given, read from the firmware usable
//! regions alone. There is no guessed span: a fixed one would hand out
//! frames the map gives to the loader stack and page tables, to ACPI, or
//! to no RAM at all, and a machine whose map is empty does not boot.

extern crate alloc;
use alloc::vec::Vec;

/// Below this the real-mode and legacy BIOS areas lie: never managed.
pub(crate) const LOW: u64 = 0x100000;

/// The usable regions clipped to `[LOW, max)`, the empty ones dropped.
pub(crate) fn clipped(usable: &[(u64, u64)], max: u64) -> Vec<(u64, u64)> {
    usable.iter().map(|&(s, e)| (s.max(LOW), e.min(max))).filter(|&(s, e)| e > s).collect()
}

/// From the lowest usable frame to the highest; None when none is usable.
pub(crate) fn whole_span(usable: &[(u64, u64)]) -> Option<(u64, u64)> {
    let lo = usable.iter().map(|r| r.0).min()?;
    let hi = usable.iter().map(|r| r.1).max()?;
    Some((lo, hi))
}

/// The largest single usable region, tried when the whole span bitmap
/// cannot be had; the earliest of equal ones. None when none is usable.
pub(crate) fn largest(usable: &[(u64, u64)]) -> Option<(u64, u64)> {
    let mut best: Option<(u64, u64)> = None;
    for &(s, e) in usable {
        if best.is_none_or(|(bs, be)| e - s > be - bs) {
            best = Some((s, e));
        }
    }
    best
}

/// `span` cut to at most `most` bytes from its start.
pub(crate) fn within((start, end): (u64, u64), most: u64) -> (u64, u64) {
    (start, end.min(start.saturating_add(most)))
}

/// The bytes of the usable regions `raw` at or above LOW that lie outside
/// `span`: RAM the map offers that the allocator does not manage.
pub(crate) fn left_out(raw: &[(u64, u64)], (start, end): (u64, u64)) -> u64 {
    let outside = |(s, e): (u64, u64)| {
        let s = s.max(LOW);
        let inside = e.min(end).saturating_sub(s.max(start));
        e.saturating_sub(s).saturating_sub(inside)
    };
    raw.iter().map(|&r| outside(r)).sum()
}
