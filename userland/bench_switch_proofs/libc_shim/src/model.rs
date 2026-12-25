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

//! What a test turns and reads: every make, signal or wait refused with an
//! errno as the kernel answers it, every signal dropped, and how many
//! notifications are still in the table.

use std::collections::HashMap;
use std::sync::atomic::Ordering;

use super::{DROP_SIGNALS, REFUSE_NEW, REFUSE_SIGNAL, REFUSE_WAIT, SLOTS};

/// Every make refused with `errno` (0: none refused).
pub fn refuse_new(errno: i64) {
    REFUSE_NEW.store(errno, Ordering::Release);
}

/// Every signal refused with `errno` (0: none refused).
pub fn refuse_signal(errno: i64) {
    REFUSE_SIGNAL.store(errno, Ordering::Release);
}

/// Every wait refused with `errno` (0: none refused).
pub fn refuse_wait(errno: i64) {
    REFUSE_WAIT.store(errno, Ordering::Release);
}

pub fn drop_signals(on: bool) {
    DROP_SIGNALS.store(on, Ordering::Release);
}

/// The notifications still in the table.
pub fn live() -> usize {
    SLOTS.lock().unwrap().as_ref().map_or(0, HashMap::len)
}
