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

//! Wiping words that held password-derived state.

use crate::crypto::constant_time::volatile_write;

/// Zero `words` with stores the compiler may not drop.
pub(super) fn wipe(words: &mut [u64]) {
    let mut i = 0;
    while i < words.len() {
        volatile_write(&mut words[i], 0);
        i += 1;
    }
}
