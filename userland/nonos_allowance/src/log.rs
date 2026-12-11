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

//! Every spend the keyring refused, newest last, the oldest dropped once
//! the log is full. Each has a number that only grows, so a reader that
//! kept the last number it saw knows what it missed.

use alloc::collections::VecDeque;

use crate::table::Refusal;

/// The most refusals kept.
pub const KEPT: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused {
    pub number: u32,
    pub agent: [u8; 32],
    pub recipient: [u8; 20],
    pub amount: u128,
    pub why: Refusal,
}

#[derive(Default)]
pub struct Log {
    kept: VecDeque<Refused>,
    next: u32,
}

impl Log {
    pub fn record(&mut self, agent: [u8; 32], recipient: [u8; 20], amount: u128, why: Refusal) {
        if self.kept.len() == KEPT {
            self.kept.pop_front();
        }
        self.kept.push_back(Refused { number: self.next, agent, recipient, amount, why });
        self.next = self.next.wrapping_add(1);
    }

    pub fn iter(&self) -> impl Iterator<Item = &Refused> {
        self.kept.iter()
    }
}
