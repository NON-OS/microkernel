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

//! What a page given a protection may do: the one rule from the read,
//! write and execute bits to the bits of a page, for MkMmap and MkMprotect
//! alike, kept apart from consts.rs so the extracted constants stay as they
//! are.

use super::consts::{PROT_EXEC, PROT_READ, PROT_WRITE};

/// What a page given the protection `prot` may do. Only the read, write and
/// execute bits count; MkMmap masks MAP_GUARDED off before asking.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct PageBits {
    /// The program may touch the page at all. False for PROT_NONE: the frame
    /// stays mapped, present to the kernel alone, so a read or write from the
    /// program faults instead of finding the bytes.
    pub(super) user: bool,
    pub(super) write: bool,
    pub(super) exec: bool,
}

/// The one rule from a protection to the bits of a page, for MkMmap and
/// MkMprotect alike. Write or execute imply read, as on x86_64, where a
/// page the program may write or run is one it may read.
pub(super) const fn page_bits(prot: u32) -> PageBits {
    PageBits {
        user: prot & (PROT_READ | PROT_WRITE | PROT_EXEC) != 0,
        write: prot & PROT_WRITE != 0,
        exec: prot & PROT_EXEC != 0,
    }
}
