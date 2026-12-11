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

//! `KernelStack`: the 32 KiB of one CPU page-aligned stack, the size of a stack
//! window slot.

pub const KERNEL_STACK_SIZE: usize = 32768;

// Each bank slot is one stack in the window, which maps it page by page.
const _: () = assert!(KERNEL_STACK_SIZE as u64 == crate::arch::aarch64::mmu::STACK_SIZE);
const _: () = assert!(core::mem::size_of::<KernelStack>() == KERNEL_STACK_SIZE);

#[repr(C, align(4096))]
pub struct KernelStack {
    data: [u8; KERNEL_STACK_SIZE],
}

impl Default for KernelStack {
    fn default() -> Self {
        Self::new()
    }
}

impl KernelStack {
    pub const fn new() -> Self {
        Self { data: [0; KERNEL_STACK_SIZE] }
    }

    pub fn base(&self) -> u64 {
        self.data.as_ptr() as u64
    }

    pub fn top(&self) -> u64 {
        self.base() + KERNEL_STACK_SIZE as u64
    }
}
