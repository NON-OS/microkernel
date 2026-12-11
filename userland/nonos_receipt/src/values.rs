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
//! The closed values a body carries as one byte. A byte outside its set is
//! refused by the reader, never read as a neighbour.

/// Who wrote link the tests of 1.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin {
    TaskGraph = 0,
    Person = 1,
}

/// Who built link 3 ELF.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Author {
    Person = 0,
    Agent = 1,
    VendorCi = 2,
}

/// The outcome of one sealed test.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    Fail = 0,
    Pass = 1,
    NotRun = 2,
}

impl Origin {
    pub fn of(b: u8) -> Option<Origin> {
        match b {
            0 => Some(Origin::TaskGraph),
            1 => Some(Origin::Person),
            _ => None,
        }
    }
}

impl Author {
    pub fn of(b: u8) -> Option<Author> {
        match b {
            0 => Some(Author::Person),
            1 => Some(Author::Agent),
            2 => Some(Author::VendorCi),
            _ => None,
        }
    }
}

impl Verdict {
    pub fn of(b: u8) -> Option<Verdict> {
        match b {
            0 => Some(Verdict::Fail),
            1 => Some(Verdict::Pass),
            2 => Some(Verdict::NotRun),
            _ => None,
        }
    }
}
