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

//! The sixteen kinds of event.

use alloc::vec::Vec;

use super::codes::{Spent, Verdict, What, Why};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Sealed {
        root: [u8; 32],
    },
    Approved {
        root: [u8; 32],
        key: [u8; 32],
    },
    Ready,
    Attempt {
        base: [u8; 32],
        box_hash: [u8; 32],
    },
    Refused {
        what: What,
        path: Vec<u8>,
    },
    Tested {
        tree: [u8; 32],
        sealed_passed: u16,
        sealed_failed: u16,
        added_passed: u16,
        added_failed: u16,
    },
    Reviewed {
        diff: [u8; 32],
        verdict: Verdict,
    },
    Merged {
        tree: [u8; 32],
    },
    Rewound {
        tree: [u8; 32],
        why: Why,
    },
    Repeat {
        diff: [u8; 32],
    },
    Exhausted {
        spent: Spent,
    },
    Blocked {
        dep: u16,
    },
    Spend {
        amount: u64,
        recipient: [u8; 32],
        granted: bool,
    },
    Used {
        tokens: u64,
        wall_ms: u64,
    },
    Example {
        hash: [u8; 32],
    },
    Shipped {
        tree: [u8; 32],
        package: [u8; 32],
    },
}

impl Event {
    pub fn kind(&self) -> u8 {
        match self {
            Event::Sealed { .. } => 1,
            Event::Approved { .. } => 2,
            Event::Ready => 3,
            Event::Attempt { .. } => 4,
            Event::Refused { .. } => 5,
            Event::Tested { .. } => 6,
            Event::Reviewed { .. } => 7,
            Event::Merged { .. } => 8,
            Event::Rewound { .. } => 9,
            Event::Repeat { .. } => 10,
            Event::Exhausted { .. } => 11,
            Event::Blocked { .. } => 12,
            Event::Spend { .. } => 13,
            Event::Used { .. } => 14,
            Event::Example { .. } => 15,
            Event::Shipped { .. } => 16,
        }
    }

    /// Whether the event is about one task rather than the whole project.
    pub fn is_task(&self) -> bool {
        !matches!(self, Event::Sealed { .. } | Event::Approved { .. } | Event::Shipped { .. })
    }
}
