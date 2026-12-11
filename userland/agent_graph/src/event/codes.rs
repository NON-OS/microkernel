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

//! The small codes event bodies carry.

use crate::graph::Unit;

/// What a box refused an attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Write = 1,
    Network = 2,
    Exec = 3,
    Other = 4,
}

/// Why an attempt was rewound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Red = 1,
    Rejected = 2,
    Outside = 3,
    Stuck = 4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Approve = 1,
    Reject = 2,
}

/// What ran out when a task ended `exhausted`: a unit of its limit, or the
/// the patience of loop guard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spent {
    Unit(Unit),
    Loop,
}

impl Spent {
    pub fn code(self) -> u8 {
        match self {
            Spent::Unit(u) => u.code(),
            Spent::Loop => 5,
        }
    }
}
