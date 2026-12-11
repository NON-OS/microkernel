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

//! `StackBank` and the static per-hart kernel and IRQ stacks, up to
//! `MAX_HARTS`, handing out base and top addresses without references.

use core::cell::UnsafeCell;

use super::types::{IrqStack, KernelStack};

pub(super) const MAX_HARTS: usize = 64;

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

static KERNEL_STACKS: StackBank<KernelStack, MAX_HARTS> =
    StackBank::new([const { KernelStack::new() }; MAX_HARTS]);
static IRQ_STACKS: StackBank<IrqStack, MAX_HARTS> =
    StackBank::new([const { IrqStack::new() }; MAX_HARTS]);

pub(super) fn kernel_top(hart_id: usize) -> Option<u64> {
    KERNEL_STACKS.span(hart_id).map(|(_, top)| top)
}

pub(super) fn kernel_base(hart_id: usize) -> Option<u64> {
    KERNEL_STACKS.span(hart_id).map(|(base, _)| base)
}

pub(super) fn irq_top(hart_id: usize) -> Option<u64> {
    IRQ_STACKS.span(hart_id).map(|(_, top)| top)
}
