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

//! Where the dial stands, and what losing a link decided.

use super::LinkHealth;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// No link; dialling when the wait allows.
    Dialling,
    /// Bound since `since` ms, proven or not, with the gateway errors since
    /// it last carried something back.
    Linked { since: i64, proven: bool, refusals: u32 },
    /// Refusing to dial until `until`.
    Unavailable { until: i64 },
}

/// What `lost` decided, for the line the capsule prints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lost {
    /// A link that had worked: dial again at once.
    Worked,
    /// A link that never proved itself, `failures` in a row.
    Unproven { failures: u32 },
    /// One too many: unavailable until the cooldown ends.
    Unavailable { until: i64 },
}

impl Default for LinkHealth {
    fn default() -> Self {
        Self::new()
    }
}
