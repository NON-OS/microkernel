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

//! The four roles and the four units of an allowance, in the order of the ABI:
//! the canonical bytes and the event codes both follow it.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Planner,
    Coder,
    Tester,
    Reviewer,
}

impl Role {
    pub const ALL: [Role; 4] = [Role::Planner, Role::Coder, Role::Tester, Role::Reviewer];

    pub fn word(self) -> &'static [u8] {
        match self {
            Role::Planner => b"planner",
            Role::Coder => b"coder",
            Role::Tester => b"tester",
            Role::Reviewer => b"reviewer",
        }
    }

    pub fn from_word(word: &[u8]) -> Option<Role> {
        Role::ALL.into_iter().find(|r| r.word() == word)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Nox,
    Tokens,
    Wall,
    Attempts,
}

impl Unit {
    pub const ALL: [Unit; 4] = [Unit::Nox, Unit::Tokens, Unit::Wall, Unit::Attempts];

    pub fn word(self) -> &'static [u8] {
        match self {
            Unit::Nox => b"nox",
            Unit::Tokens => b"tokens",
            Unit::Wall => b"wall",
            Unit::Attempts => b"attempts",
        }
    }

    pub fn from_word(word: &[u8]) -> Option<Unit> {
        Unit::ALL.into_iter().find(|u| u.word() == word)
    }

    /// The code of the `exhausted` event for this unit (5 is the loop guard).
    pub fn code(self) -> u8 {
        self as u8 + 1
    }

    pub fn from_code(code: u8) -> Option<Unit> {
        Unit::ALL.into_iter().find(|u| u.code() == code)
    }
}

/// An amount in each unit: `wall` in seconds, `nox` in the smallest unit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Allowance(pub [u64; 4]);

impl Allowance {
    pub fn get(&self, unit: Unit) -> u64 {
        self.0[unit as usize]
    }

    pub fn set(&mut self, unit: Unit, amount: u64) {
        self.0[unit as usize] = amount;
    }

    /// The first unit in which `self` is over `cap`.
    pub fn over(&self, cap: &Allowance) -> Option<Unit> {
        Unit::ALL.into_iter().find(|u| self.get(*u) > cap.get(*u))
    }
}
