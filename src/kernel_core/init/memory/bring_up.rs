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

//! The order the boot brings the frame allocator up in, over steps it is
//! given, so a host test runs the decisions the kernel makes: which span,
//! which fallback, and when the boot refuses.

use super::fallback::{clipped, largest, whole_span, within};

/// Why the boot does not go on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The map of the firmware names no usable memory above 1 MiB.
    NoUsableMemory,
    /// Neither the whole span nor the largest region could be managed.
    AllocatorRefused,
    /// The live page tables could not be read whole.
    TablesUnreadable,
}

/// The steps: `manage` starts the allocator over a span (the map holes
/// reserved in the same hold), `reserve_boot` keeps the frames the kernel
/// stands on and says whether it could find them all, `say` writes a line.
pub(crate) struct Steps<'a> {
    pub manage: &'a mut dyn FnMut((u64, u64)) -> bool,
    pub reserve_boot: &'a mut dyn FnMut() -> bool,
    pub say: &'a mut dyn FnMut(&'static [u8]),
}

/// The span managed, from the usable regions of the map `raw` clipped to
/// `[LOW, reach)` and nothing else, no longer than `most` from its start,
/// or why the boot stops.
pub(crate) fn bring_up(
    raw: &[(u64, u64)],
    reach: u64,
    most: u64,
    s: Steps<'_>,
) -> Result<(u64, u64), Refusal> {
    let usable = clipped(raw, reach);
    let span = whole_span(&usable).map(|r| within(r, most)).ok_or(Refusal::NoUsableMemory)?;
    let managed = if (s.manage)(span) {
        span
    } else {
        (s.say)(b"[MEM] the whole span refused; managing the largest region");
        match largest(&usable).map(|r| within(r, most)) {
            Some(r) if (s.manage)(r) => r,
            _ => return Err(Refusal::AllocatorRefused),
        }
    };
    if !(s.reserve_boot)() {
        return Err(Refusal::TablesUnreadable);
    }
    Ok(managed)
}
