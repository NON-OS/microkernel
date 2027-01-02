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

//! `Roll`: where each CPU of the roster stands in bring-up. A CPU checks in
//! once or is left out once, whichever comes first, so one that answers past
//! its time never runs as a CPU the rest of the kernel has given up on. Pure,
//! so the host proofs hold it.

use core::sync::atomic::{AtomicU8, Ordering};

const EXPECTED: u8 = 0;
const JOINING: u8 = 1;
const UP: u8 = 2;
const LEFT_OUT: u8 = 3;

pub struct Roll<const N: usize>([AtomicU8; N]);

impl<const N: usize> Default for Roll<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Roll<N> {
    pub const fn new() -> Self {
        Self([const { AtomicU8::new(EXPECTED) }; N])
    }

    /// On the CPU at `index`: run `announce` and count as up. False, with
    /// nothing run, when it was left out before it got here; false too when it
    /// took so long over `announce` that it was given up.
    #[must_use]
    pub fn check_in(&self, index: usize, announce: impl FnOnce()) -> bool {
        let Some(place) = self.0.get(index) else { return false };
        if place.compare_exchange(EXPECTED, JOINING, Ordering::AcqRel, Ordering::Acquire).is_err() {
            return false;
        }
        announce();
        place.compare_exchange(JOINING, UP, Ordering::AcqRel, Ordering::Acquire).is_ok()
    }

    /// Go on without the CPU at `index`. False when it is checking in, is up,
    /// or was left out already.
    pub fn leave_out(&self, index: usize) -> bool {
        self.0.get(index).is_some_and(|place| {
            place.compare_exchange(EXPECTED, LEFT_OUT, Ordering::AcqRel, Ordering::Acquire).is_ok()
        })
    }

    /// Go on without a CPU that stopped while it was checking in. False when it
    /// is not checking in.
    pub fn give_up(&self, index: usize) -> bool {
        self.0.get(index).is_some_and(|place| {
            place.compare_exchange(JOINING, LEFT_OUT, Ordering::AcqRel, Ordering::Acquire).is_ok()
        })
    }

    /// Whether the CPU at `index` is up or left out: nothing to wait for.
    pub fn is_settled(&self, index: usize) -> bool {
        self.0.get(index).is_none_or(|p| matches!(p.load(Ordering::Acquire), UP | LEFT_OUT))
    }

    pub fn is_left_out(&self, index: usize) -> bool {
        self.0.get(index).is_some_and(|place| place.load(Ordering::Acquire) == LEFT_OUT)
    }

    /// How many CPUs have checked in.
    pub fn up(&self) -> u32 {
        self.0.iter().map(|place| u32::from(place.load(Ordering::Acquire) == UP)).sum()
    }
}
