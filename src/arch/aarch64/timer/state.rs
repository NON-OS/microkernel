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

//! The latched counter frequency, and the device tree `clock-frequency` kept
//! for a CNTFRQ_EL0 that reads 0.

use core::sync::atomic::{AtomicU64, Ordering};

static TIMER_FREQ: AtomicU64 = AtomicU64::new(0);

/// The timer node `clock-frequency`, kept at device tree parse time for
/// a CNTFRQ_EL0 that firmware left at 0.
static TREE_FREQ: AtomicU64 = AtomicU64::new(0);

pub(super) fn set_frequency(hz: u64) {
    TIMER_FREQ.store(hz, Ordering::Release);
}

pub(super) fn frequency() -> u64 {
    TIMER_FREQ.load(Ordering::Acquire)
}

pub fn describe_tree_frequency(hz: Option<u32>) {
    TREE_FREQ.store(hz.map_or(0, u64::from), Ordering::Release);
}

pub(super) fn tree_frequency() -> u64 {
    TREE_FREQ.load(Ordering::Acquire)
}
