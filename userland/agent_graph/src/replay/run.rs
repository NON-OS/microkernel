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

//! Where one task stands.

use alloc::vec::Vec;

use crate::graph::Allowance;
use crate::state::State;

/// The last `tested` event of the attempt under way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tested {
    pub tree: [u8; 32],
    /// No binding sealed test failed: the change may be reviewed and merged.
    pub green: bool,
    /// Some test failed, a tester included: the change may be rewound as red.
    pub red: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub state: State,
    /// The attempt under way, or the last one; 0 before the first.
    pub attempt: u16,
    /// Spent so far: `nox`, `tokens`, `attempts`, and `wall` in milliseconds.
    pub used: Allowance,
    /// The green tree the attempt under way started from.
    pub base: Option<[u8; 32]>,
    pub tested: Option<Tested>,
    /// The reviewer diff and whether they approved it.
    pub reviewed: Option<([u8; 32], bool)>,
    /// Attempts the loop guard has seen repeat an earlier failure.
    pub repeats: u8,
    /// The hashes of the verified examples this task gave.
    pub examples: Vec<[u8; 32]>,
}

impl Default for Run {
    fn default() -> Run {
        Run::new()
    }
}

impl Run {
    /// Every task starts `pending`; its `ready` event says when it may start.
    pub fn new() -> Run {
        Run {
            state: State::Pending,
            attempt: 0,
            used: Allowance::default(),
            base: None,
            tested: None,
            reviewed: None,
            repeats: 0,
            examples: Vec::new(),
        }
    }

    /// Moves to `to` if section 4 allows it.
    pub fn go(&mut self, to: State) -> Result<(), &'static str> {
        match self.state.may_move(to) {
            true => {
                self.state = to;
                Ok(())
            }
            false => Err("the task cannot make that move from where it stands"),
        }
    }
}
