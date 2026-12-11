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

//! The device tree the stage hands the kernel: the machine `machine::read`
//! found, written in the bindings the finders of the kernel read, so nothing
//! Apple-specific is left for the kernel to decode but the AIC itself.
//!
//! Every core is started by the stage and parked on a spin table, so each
//! CPU node names `spin-table` and its own 64-bit release slot, and the
//! the pages of the stage (its image, the spin table, this tree) are reserved, never
//! handed to the allocator of the kernel. The timer is written as the AIC binding
//! writes it, three cells naming a FIQ: the kernel reads the number of a FIQ n as
//! its per-CPU line 16 + n, and ticks on the physical timer of EL1, FIQ 2.

pub(crate) use crate::kernel_tree_name::{reg2, Name};
pub use crate::kernel_tree_write::write;

/// What the stage decided about memory before writing the tree.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    /// The pages of the stage, spin table and tree among them.
    pub reserved: (u64, u64),
    /// Core `i` of the list of the machine waits on `spin_table + 8 * i`.
    pub spin_table: u64,
    /// Apple range bounds no kernel mapping may cross, CTRR C first (zero:
    /// none); the kernel pages each 2 MiB block one falls inside.
    pub cuts: [u64; 12],
    /// `/chosen` `rng-seed` for the kernel, all zero for none: the M5 has no
    /// RNDR, and the kernel keys its pointer authentication from this.
    pub seed: [u8; 32],
}
