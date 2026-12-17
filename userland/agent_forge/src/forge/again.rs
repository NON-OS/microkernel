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

//! A failure the coder was already told of. A small model handed the same
//! error twice tends to make the same change a third time; saying that the
//! last change did not reach the cause of the error is all the forge can add
//! without reading the code for it.

mod retold;
mod same;
mod spaced;

use super::absent::{absent, items, keyed, slept};
use super::applied::Applied;
use super::closed::closed;
use super::handler::fresh;
use super::nested::{elsewhere, nested};
use super::port::{answered, owned, served, unended, unread, unreturned, unset};
use super::posix::bashisms;
use super::printed::printed;
use super::raiser::raiser;
use super::rebound::{caught, quoted, rebound, recaught, unbound};
use super::shadow::{once, shadows, twice};
use super::stderr::options;
use super::unimported::unimported;
use super::unraised::{boolean, other};
use crate::agents::{written, TESTS_FAILED};
use crate::tree::Change;
pub use retold::{retold, RETOLD};
pub use same::{again, still, SAME, STILL};

/// What the next attempt is told of a red one: what it wrote, the files it
/// wrote outside its folders that were refused, the files that do not
/// parse (`unparsed`), the report, and what the forge can add to it. A
/// repeated error names the line that raised it (`raiser`) only when no
/// note read from the report names a cause: a coder told both kept
/// changing the line that raised and not the cause the note named
/// (benchmark project 42-todo-api, attempts four and five of a run).
pub fn red(
    change: &[Change],
    applied: &Applied,
    unparsed: &str,
    report: &str,
    told: Option<&str>,
) -> String {
    let (hidden, bash, kept) = (shadows(change), bashisms(change), rebound(change));
    let doubled = twice(change) + &once(change);
    let (shut, zero, deep) = (closed(change), unread(change, report), nested(change, report));
    let (lone, gone, anew) = (unimported(change, report), absent(change, report), fresh(change));
    let (said, joined) = (printed(change, report), elsewhere(change, report));
    let (keys, extra, owned) = (keyed(change, report), items(report), owned(change));
    let (hung, held) = (unended(change, report), unreturned(change, report));
    let lacks = unset(change, report) + &other(report) + &unbound(change, report);
    let lacks = lacks + &quoted(change, report);
    let placed = options(change, report) + &answered(change, report) + &slept(change, report);
    let (paged, raised) = (served(change, report), boolean(change, report));
    let got = caught(change) + &recaught(change) + &raised;
    let read = [&zero, &deep, &lone, &gone, &joined, &keys, &extra, &said, &hung, &held, &lacks];
    let traced = [&placed, &paged, &raised].into_iter().chain(read).any(|n| !n.is_empty());
    let (refused, missed) = (applied.outside(), applied.told());
    let notes = format!(
        "{hidden}{doubled}{shut}{zero}{deep}{lone}{gone}{joined}{keys}{extra}{anew}{owned}{kept}{got}{said}{hung}{held}{lacks}{placed}{paged}{bash}"
    );
    let again = match again(told, report) {
        "" => String::new(),
        same if traced => same.to_string(),
        same => raiser(change, report).unwrap_or_else(|| same.to_string()),
    };
    let stuck = retold(told, &notes);
    let said = format!(
        "{}{refused}{missed}{unparsed}{TESTS_FAILED}{report}{again}{notes}{stuck}",
        written(change)
    );
    let held = still(told, &said);
    said + &held
}
