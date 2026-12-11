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

//! Keep the boot CPU console head without exclusive memory instructions.

use core::sync::atomic::{AtomicU8, AtomicUsize, Ordering};

pub(crate) struct EarlyHead<const N: usize> {
    bytes: [AtomicU8; N],
    held: AtomicUsize,
}

impl<const N: usize> EarlyHead<N> {
    pub(crate) const fn new() -> Self {
        Self { bytes: [const { AtomicU8::new(0) }; N], held: AtomicUsize::new(0) }
    }

    /// Append on the boot CPU while interrupts are masked.
    pub(crate) fn keep(&self, byte: u8) {
        let held = self.held.load(Ordering::Relaxed);
        if let Some(slot) = self.bytes.get(held) {
            slot.store(byte, Ordering::Relaxed);
            self.held.store(held + 1, Ordering::Relaxed);
        }
    }

    /// Transfer the head in order after the boot CPU enables translation.
    pub(crate) fn drain(&self, mut write: impl FnMut(u8)) {
        let held = self.held.load(Ordering::Relaxed);
        if held == 0 {
            return;
        }
        for slot in self.bytes.iter().take(held) {
            write(slot.load(Ordering::Relaxed));
            slot.store(0, Ordering::Relaxed);
        }
        self.held.store(0, Ordering::Relaxed);
    }
}

static HEAD: EarlyHead<{ super::HEAD }> = EarlyHead::new();

pub(super) fn keep(byte: u8) {
    HEAD.keep(byte);
}

/// Transfer early console bytes once shared kernel memory supports locks.
/// Call on the boot CPU with interrupts masked, before starting other CPUs.
pub(super) fn finish_boot(write: impl FnMut(u8)) {
    HEAD.drain(write);
}
