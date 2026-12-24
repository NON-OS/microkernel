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

//! Asking one disk for the boot disk: what identify saw, said on the log,
//! and what it comes to (boot_row_rule.rs).

use super::backend::Backend;
use super::boot_row_rule::{row_of, Asked, RowClass};
use super::found::Found;
use super::gpt::{Booted, Extent, Places};
use super::identify::identify;
use super::said::say;
use super::seen::Seen;
use super::seen_line::line;

/// Where a NONOS disk keeps its store and plan, and its tools partition.
pub(super) type At = (Places, Option<Extent>);

/// Asks `b` and says what it showed. `serving` tells whether its driver is
/// still the instance that was asked; it is read only for a refused size.
pub(super) fn row(b: Backend, boot: Option<&Booted>, serving: impl Fn() -> bool) -> RowClass<At> {
    let (found, seen) = identify(b, boot);
    say(b, &line(b, &seen));
    let a = asked(found, seen);
    let serving = matches!(a, Asked::NoSize(_)) && serving();
    row_of(a, boot.is_some(), serving)
}

fn asked(found: Found, seen: Seen) -> Asked<At> {
    match (found, seen) {
        (Found::Layout { places, tools, boot }, _) => {
            Asked::Layout { names_b: boot, at: (places, tools) }
        }
        (_, Seen::At { got, plan, boot, .. }) => match got.err().or(plan.and_then(Result::err)) {
            Some(e) => Asked::SectorFailed { names_b: boot, e },
            None => Asked::Whole { names_b: boot },
        },
        (_, Seen::TooSmall(_) | Seen::NotFiveTwelve(_) | Seen::Crossed(_)) => Asked::NotFit,
        (_, Seen::NoSize(e)) => Asked::NoSize(e),
        (_, Seen::NoTable(_, e)) => Asked::NoTable(e),
    }
}
