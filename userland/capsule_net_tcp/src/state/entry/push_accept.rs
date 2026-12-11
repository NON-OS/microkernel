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

//! `Entry::push_accept`: queues a connection for ACCEPT, at most RX_DEPTH of them.

use super::types::{Entry, RX_DEPTH};

impl Entry {
    pub fn push_accept(&mut self, handle: u32) -> bool {
        if self.accept.len() >= RX_DEPTH {
            return false;
        }
        self.accept.push_back(handle);
        true
    }
}
