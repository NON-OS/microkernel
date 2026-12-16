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

//! Which ranges the boot keeps for what the kernel stands on, worked out
//! from the numbers of the handoff alone so a host test runs it: the stack and
//! the handoff by virtual address, the memory map, the command line and
//! the modules array by physical address.

extern crate alloc;
use alloc::vec::Vec;

const PAGE: u64 = 0x1000;
/// The stack of the loader is 16 pages (nonos-bootloader handoff/prepare/alloc.rs)
/// and the stack pointer lies inside it: this much either side covers it.
pub(crate) const STACK_REACH: u64 = 16 * PAGE;
/// The longest command line read for its end; one longer is kept this far.
pub(crate) const CMDLINE_MAX: u64 = 16 * PAGE;

/// What the handoff says, as numbers: each `(address, bytes)`.
pub(crate) struct Stood {
    pub sp: u64,
    pub handoff: (u64, u64),
    pub mmap: (u64, u64),
    pub cmdline: (u64, u64),
    pub modules: (u64, u64),
}

/// `[at, end)` grown to whole pages.
fn pages(at: u64, end: u64) -> (u64, u64) {
    (at & !(PAGE - 1), end.saturating_add(PAGE - 1) & !(PAGE - 1))
}

/// `[start, end)` address ranges.
type Spans = Vec<(u64, u64)>;

/// `(virtual, physical)` ranges, each `[start, end)` whole pages; a part the
/// handoff gives no address or no length for is left out.
pub(crate) fn ranges(s: &Stood) -> (Spans, Spans) {
    let sp = s.sp & !(PAGE - 1);
    let span =
        |(at, len): (u64, u64)| (at != 0 && len != 0).then(|| pages(at, at.saturating_add(len)));
    let mut virt =
        Vec::from([pages(sp.saturating_sub(STACK_REACH), sp.saturating_add(STACK_REACH))]);
    virt.extend(span(s.handoff));
    let phys = [s.mmap, s.cmdline, s.modules].into_iter().filter_map(span).collect();
    (virt, phys)
}

/// The bytes of the command line with its NUL, read through `byte` from `at`;
/// CMDLINE_MAX when no NUL comes by then or a byte cannot be read.
pub(crate) fn cmdline_len(at: u64, byte: &dyn Fn(u64) -> Option<u8>) -> u64 {
    for i in 0..CMDLINE_MAX {
        match byte(at + i) {
            Some(0) => return i + 1,
            Some(_) => {}
            None => return CMDLINE_MAX,
        }
    }
    CMDLINE_MAX
}
