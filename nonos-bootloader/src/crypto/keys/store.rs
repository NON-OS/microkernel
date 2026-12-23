// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

use super::types::MAX_KEYS;

/// The keys this loader was built with. No call adds or drops one at run
/// time: a key that must no longer be taken goes with the next loader.
pub struct KeyStore {
    pub keys: [[u8; 32]; MAX_KEYS],
    pub count: usize,
}

impl KeyStore {
    pub const fn new() -> Self {
        Self { keys: [[0u8; 32]; MAX_KEYS], count: 0 }
    }
}
