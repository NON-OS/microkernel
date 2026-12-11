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

//! `Cache::new`: an empty cache with no outstanding requests.

use super::cache_type::Cache;
use super::constants::{ENTRY_CAP, PENDING_CAP};

impl Cache {
    pub const fn new() -> Self {
        Self {
            entries: [None; ENTRY_CAP],
            len: 0,
            next_seq: 0,
            pending: [None; PENDING_CAP],
            pending_head: 0,
        }
    }
}
