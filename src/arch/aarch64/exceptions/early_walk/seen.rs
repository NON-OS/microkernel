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

//! The last fault each CPU went back from. Only its own CPU reads or writes
//! one, in the exception, so plain loads and stores are enough.

use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

use super::rule::Last;
use crate::smp::MAX_CPUS;

pub(super) struct Slot([AtomicU64; 4]);

static SEEN: [Slot; MAX_CPUS] = [const { Slot([const { AtomicU64::new(0) }; 4]) }; MAX_CPUS];

pub(super) fn of(cpu: usize) -> Option<&'static Slot> {
    SEEN.get(cpu)
}

impl Slot {
    pub(super) fn read(&self) -> Last {
        let [far, elr, since_us, times] = self.0.each_ref().map(|word| word.load(Relaxed));
        Last { far, elr, since_us, times }
    }

    pub(super) fn write(&self, last: Last) {
        for (word, value) in self.0.iter().zip([last.far, last.elr, last.since_us, last.times]) {
            word.store(value, Relaxed);
        }
    }
}
