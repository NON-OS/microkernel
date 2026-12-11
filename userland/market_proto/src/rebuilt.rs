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
//! The answer of OP_GET_REBUILT: one byte, what NoxReleaseRegistry says of
//! the package of a release. The market asks `reproduced(anchor, package
//! hash)` and the claim of that pair for each proof anchor word the signed
//! release names; a claim a jury refuted withdraws the release, otherwise
//! one true answer is enough, since a word that is no anchor of the
//! registry is never reproduced.

/// What the chain says of a release being rebuilt elsewhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rebuilt {
    /// The release names no anchor, or has no package to rebuild.
    NoAnchor = 0,
    /// The market has not read the chain yet, or could not.
    Unread = 1,
    /// Three bonded machines rebuilt it to these bytes and no challenge
    /// stood through their windows, or a jury upheld it.
    Reproduced = 2,
    /// The chain was read: no anchor it names is reproduced.
    NotReproduced = 3,
    /// A jury found the package does not rebuild from the source an anchor
    /// names: the registry withdrew it, and the market installs it no more.
    Withdrawn = 4,
}

impl Rebuilt {
    pub fn byte(self) -> u8 {
        self as u8
    }

    /// The answer read back; any other length or value is no answer.
    pub fn parse(body: &[u8]) -> Option<Rebuilt> {
        match body {
            [0] => Some(Rebuilt::NoAnchor),
            [1] => Some(Rebuilt::Unread),
            [2] => Some(Rebuilt::Reproduced),
            [3] => Some(Rebuilt::NotReproduced),
            [4] => Some(Rebuilt::Withdrawn),
            _ => None,
        }
    }
}
