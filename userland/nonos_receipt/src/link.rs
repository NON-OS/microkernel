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
//! The seven links, by kind number.

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Link {
    Tests = 1,
    Source = 2,
    Build = 3,
    Proofs = 4,
    Admission = 5,
    Results = 6,
    Quote = 7,
}

pub const LINKS: [Link; 7] = [
    Link::Tests,
    Link::Source,
    Link::Build,
    Link::Proofs,
    Link::Admission,
    Link::Results,
    Link::Quote,
];

impl Link {
    /// The kind number a link head carries.
    pub fn kind(self) -> u16 {
        self as u16
    }

    /// The name of the link, as the spec and every report write it.
    pub fn name(self) -> &'static str {
        match self {
            Link::Tests => "tests",
            Link::Source => "source",
            Link::Build => "build",
            Link::Proofs => "proofs",
            Link::Admission => "admission",
            Link::Results => "results",
            Link::Quote => "quote",
        }
    }

    /// The link the 1-based position `i` holds.
    pub fn at(i: usize) -> Option<Link> {
        LINKS.get(i.checked_sub(1)?).copied()
    }
}
