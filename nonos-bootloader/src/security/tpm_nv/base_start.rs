// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! What each index of the pair, as it was found, lets the loader do with it:
//! use it, define it, or neither. Mounted by pair_read.rs.

use super::super::floor_seq::{ran, Submit};
use super::super::name_check::Found;
use super::super::pair::define;

/// What the base index found beside the counter means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BaseStart {
    /// The base of the loader; `written` once the policy wrote it.
    Use { written: bool },
    /// No base and a counter never written: a new pair, define the base.
    Define,
    /// No base beside a written counter: it was deleted.
    Deleted,
    /// Another definition: the floor cannot be read from it.
    Unusable,
}

/// The rule, for each base found and whether the counter was written.
pub fn base_start(counter_written: bool, base: Found) -> BaseStart {
    match base {
        Found::Ours { written } => BaseStart::Use { written },
        Found::Absent if counter_written => BaseStart::Deleted,
        Found::Absent => BaseStart::Define,
        Found::Foreign | Found::Firmware | Found::Silent => BaseStart::Unusable,
    }
}

/// The index of `public` ready for use, and whether it was written: the loader
/// definition, defined now if `seen` absent. What was seen instead for a
/// squatted index or a define the TPM refused, for instance when another
/// system holds the owner authorisation.
pub fn ready(submit: &mut impl Submit, seen: Found, public: &[u8]) -> Result<bool, Found> {
    match seen {
        Found::Ours { written } => Ok(written),
        Found::Absent if ran(submit, &define(public)) => Ok(false),
        other => Err(other),
    }
}
