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

use core::cell::UnsafeCell;

use super::types::KernelStack;

pub const MAX_CPUS: usize = 256;

const _: () = assert!(MAX_CPUS == crate::arch::aarch64::mmu::CPU_SLOTS);

struct StackBank<T, const N: usize> {
    slots: UnsafeCell<[T; N]>,
}

unsafe impl<T, const N: usize> Sync for StackBank<T, N> {}

impl<T, const N: usize> StackBank<T, N> {
    const fn new(slots: [T; N]) -> Self {
        Self { slots: UnsafeCell::new(slots) }
    }

    fn get(&self, index: usize) -> Option<&T> {
        if index >= N {
            None
        } else {
            unsafe { Some(&(*self.slots.get())[index]) }
        }
    }
}

static KERNEL_STACKS: StackBank<KernelStack, MAX_CPUS> =
    StackBank::new([const { KernelStack::new() }; MAX_CPUS]);

pub(super) fn kernel_top(cpu_id: usize) -> Option<u64> {
    KERNEL_STACKS.get(cpu_id).map(KernelStack::top)
}

/// Where CPU `cpu_id`'s slot of the bank is, by the address it is reached at
/// now: the stack window maps the stack onto it.
pub fn bank_base(cpu_id: usize) -> Option<u64> {
    KERNEL_STACKS.get(cpu_id).map(KernelStack::base)
}
