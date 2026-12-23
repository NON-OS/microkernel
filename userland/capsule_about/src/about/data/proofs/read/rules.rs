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

//! The four rules on who holds authority, tested against the live table.

use alloc::vec::Vec;

use super::super::judge::facts::Live;
use crate::about::data::verify::{live as checks, Verdict};

pub(super) fn live() -> Option<Vec<Live>> {
    let one = |c: &crate::about::data::verify::Check| Live {
        claim: c.claim,
        broken: c.broken,
        holds: match c.verdict {
            Verdict::Holds => Some(true),
            Verdict::Broken => Some(false),
            Verdict::Unknown => None,
        },
        found: c.found,
    };
    Some(checks()?.iter().map(one).collect())
}
