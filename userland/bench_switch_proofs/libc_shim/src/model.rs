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

//! What a test turns and reads: the next object made fails, every signal
//! is dropped, and how many notifications are still in the table.

use std::collections::HashMap;
use std::sync::atomic::Ordering;

use super::{DROP_SIGNALS, FAIL_NEW, SLOTS};

pub fn fail_new(on: bool) {
    FAIL_NEW.store(on, Ordering::Release);
}

pub fn drop_signals(on: bool) {
    DROP_SIGNALS.store(on, Ordering::Release);
}

/// The notifications still in the table.
pub fn live() -> usize {
    SLOTS.lock().unwrap().as_ref().map_or(0, HashMap::len)
}
