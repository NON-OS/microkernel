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

//! The directory fetch and the gateway dial, from a loop that is busy
//! serving, no more often than busy_gap.rs allows (NKA-2026-071). Each keeps
//! its own gate as well: a directory not due, or a gateway already bound,
//! costs a comparison.

use core::sync::atomic::{AtomicU64, Ordering};

use super::busy_gap::due;
use super::directory_clock::now_ms;

static LAST: AtomicU64 = AtomicU64::new(0);

pub fn busy_ticks() {
    let now = now_ms();
    if !due(now, LAST.load(Ordering::Relaxed)) {
        return;
    }
    LAST.store(now.max(1), Ordering::Relaxed);
    super::directory_tick::directory_tick();
    super::connect_tick::connect_tick();
}
