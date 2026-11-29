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

//! One small stack per CPU for reporting a kernel stack overflow from, when
//! the stack that ran out cannot take the frame (asm/vectors.S,
//! __aarch64_stack_overflow, which indexes these by the per-CPU block's CPU
//! number and repeats the size and count as OVERFLOW_STACK_SHIFT and
//! OVERFLOW_STACKS).

use crate::arch::aarch64::boot::stack::MAX_CPUS;

const OVERFLOW_STACK_SIZE: usize = 1 << 13;

const _: () = assert!(MAX_CPUS == 256);

#[repr(C, align(16))]
struct OverflowStacks([[u8; OVERFLOW_STACK_SIZE]; MAX_CPUS]);

/// Written only by a CPU that is stopping, each on its own slot.
#[no_mangle]
static mut AARCH64_OVERFLOW_STACKS: OverflowStacks =
    OverflowStacks([[0; OVERFLOW_STACK_SIZE]; MAX_CPUS]);
