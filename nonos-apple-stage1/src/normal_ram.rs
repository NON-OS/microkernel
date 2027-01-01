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

//! Which RAM the stage maps Normal, and where in it the arena and the kernel
//! may go. Pure, so the host tests hold it (userland/apple_stage1_proofs).

use crate::boot_args::BootArgs;
use crate::machine::Machine;
use crate::mmu::GIB;

/// RAM as the two that describe it have it, each (base, size).
#[derive(Clone, Copy, Debug)]
pub struct Ram {
    /// All of DRAM, from the device tree.
    pub dram: (u64, u64),
    /// What iBoot gives its payload, from the boot arguments.
    pub given: (u64, u64),
}

impl Ram {
    pub fn of(m: &Machine, args: &BootArgs) -> Self {
        Self { dram: (m.dram_base, m.dram_size), given: (args.phys_base, args.mem_size) }
    }

    /// The Normal part `(start, end)` of the map: from the base of DRAM to
    /// the last whole gigabyte below the end of what is given, one at the
    /// least. None when a bound overflows.
    pub fn normal(&self) -> Option<(u64, u64)> {
        let (base, size) = self.dram;
        let given_end = self.given.0.checked_add(self.given.1)?;
        let end = (given_end & !(GIB - 1)).min(base.checked_add(size)?);
        Some((base, end.max(base.checked_add(GIB)?)))
    }

    /// The RAM `(start, end)` the arena and the kernel may go in: what is
    /// given of the Normal part. Past it the map is Device, which takes
    /// neither an unaligned access nor an exclusive one.
    pub fn placeable(&self) -> Option<(u64, u64)> {
        let (start, end) = self.normal()?;
        Some((start.max(self.given.0), end.min(self.given.0.checked_add(self.given.1)?)))
    }
}
