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

//! The bank of `MAX_CPUS` kernel stacks in the image, handed out only as
//! addresses so no reference into a stack in use is ever formed.

use core::cell::UnsafeCell;

use super::types::KernelStack;

pub const MAX_CPUS: usize = 256;

const _: () = assert!(MAX_CPUS == crate::arch::aarch64::mmu::CPU_SLOTS);

struct StackBank<T, const N: usize> {
    slots: UnsafeCell<[T; N]>,
}

// SAFETY: the bank is only ever asked for addresses (base, top); no
// reference into a slot is formed, so CPUs running on their stacks share
// nothing the type system sees.
unsafe impl<T, const N: usize> Sync for StackBank<T, N> {}

impl<T, const N: usize> StackBank<T, N> {
    const fn new(slots: [T; N]) -> Self {
        Self { slots: UnsafeCell::new(slots) }
    }

    /// Where slot `index` starts and ends, without forming a reference to
    /// it: a slot is a stack some CPU may be running on.
    fn span(&self, index: usize) -> Option<(u64, u64)> {
        if index >= N {
            return None;
        }
        let base = self.slots.get().cast::<T>().wrapping_add(index) as u64;
        Some((base, base + core::mem::size_of::<T>() as u64))
    }
}

static KERNEL_STACKS: StackBank<KernelStack, MAX_CPUS> =
    StackBank::new([const { KernelStack::new() }; MAX_CPUS]);

pub(super) fn kernel_top(cpu_id: usize) -> Option<u64> {
    KERNEL_STACKS.span(cpu_id).map(|(_, top)| top)
}

/// Where CPU `cpu_id` slot of the bank is, by the address it is reached at
/// now: the stack window maps the stack onto it.
pub fn bank_base(cpu_id: usize) -> Option<u64> {
    KERNEL_STACKS.span(cpu_id).map(|(base, _)| base)
}
