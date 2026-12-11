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

//! The memory the entry code and the secondary cores share with the stage:
//! the booting core stack, the cores' affinities, their check-ins and the
//! spin table the tree names of the kernel. Named for the assembly in entry.rs.

use crate::{CORES, STACK};

/// The stack of the booting core. Secondary cores need none: they only spin.
#[no_mangle]
pub static mut STAGE1_STACKS: [[u8; STACK]; 1] = [[0; STACK]; 1];
/// The MPIDR affinity of each core, by its place in the list of the machine.
#[no_mangle]
pub(crate) static mut STAGE1_MPIDRS: [u64; CORES] = [u64::MAX; CORES];
/// Set by each secondary as it reaches its spin slot.
#[no_mangle]
pub(crate) static mut STAGE1_CHECKIN: [u64; CORES] = [0; CORES];
/// The spin table the tree names of the kernel: core `i` waits on slot `i`.
#[no_mangle]
pub(crate) static mut STAGE1_SPIN: [u64; CORES] = [0; CORES];
