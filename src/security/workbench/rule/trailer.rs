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

//! Telling a workbench tag from every other trailer, before anything parses
//! it. A production verifier calls this first and refuses a workbench tag
//! outright, so no path through its parser can accept one.

/// Leads every workbench tag. Distinct from the local-build magic
/// (`NLOCALK1`) and from every path trailer's version byte.
pub const MAGIC: [u8; 8] = *b"NWBENCH1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrailerKind {
    Workbench,
    Other,
}

pub fn trailer_kind(trailer: &[u8]) -> TrailerKind {
    if trailer.len() < 8 {
        return TrailerKind::Other;
    }
    if trailer[0] == MAGIC[0]
        && trailer[1] == MAGIC[1]
        && trailer[2] == MAGIC[2]
        && trailer[3] == MAGIC[3]
        && trailer[4] == MAGIC[4]
        && trailer[5] == MAGIC[5]
        && trailer[6] == MAGIC[6]
        && trailer[7] == MAGIC[7]
    {
        TrailerKind::Workbench
    } else {
        TrailerKind::Other
    }
}
