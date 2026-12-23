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

//! What the install writes, what an update keeps and writes, or what a
//! removal clears, one row each, read off the plan the write follows; or,
//! for a disk none of that can be done to, why not.

use alloc::format;
use alloc::vec::Vec;

use nonos_brand::screen::canvas::Canvas;
use nonos_brand::screen::facts::fact;
use nonos_brand::screen::ink::Style;
use nonos_brand::screen::lines::flow;
use nonos_brand::screen::theme::{FG, HINT, REFUSED};
use nonos_disk::{describe, describe_keep, NoTools, Row};

use super::reason::reason;
use super::section::section;
use crate::install::state::State;
use crate::install::ui::keep_text::{NOT_READY, OTHERWISE};

/// What a removal clears, in the order it clears it (`nonos_disk::remove`),
/// and what it leaves.
const REMOVAL: [(&str, &str); 6] = [
    ("boot partition", "its boot sectors, so it no longer starts NØNOS"),
    ("store", "its header"),
    ("disk plan", "the plan and the key header"),
    ("data volume", "its header ring, so nothing opens it"),
    ("partition tables", "both, the primary last"),
    ("kept", "every other sector: this is not a secure wipe"),
];
/// The row the disk above has already said, larger.
const SAID_ABOVE: &str = "erased";

/// Paints it from `y`; returns the y below it.
pub fn plan(state: &State, cv: &mut Canvas, y: u32) -> u32 {
    let l = cv.l;
    if state.on_update_row() && !state.keep_ready() {
        let y = flow(cv, (l.col_x, y + l.pad), l.col_w, NOT_READY, Style::Body, FG);
        return flow(cv, (l.col_x, y + l.pad), l.col_w, OTHERWISE, Style::Hint, HINT);
    }
    let no = |cv: &mut Canvas, head, why: &str| section(cv, y + l.pad, head, &reason(why), REFUSED);
    if state.removing() {
        return match &state.removal {
            Some(Ok(())) => {
                REMOVAL.iter().fold(y, |y, (label, value)| fact(cv, y, label, value, Style::Hint))
            }
            Some(Err(why)) => no(cv, "NØNOS cannot be removed from this disk", why),
            None => y,
        };
    }
    match &state.prepared {
        Some(Ok(p)) => {
            let plan = &p.planned.plan;
            let mut rows = match plan.keep {
                true => describe_keep(plan, &p.carried),
                false => describe(plan, &p.carried),
            };
            if let Some(why) = p.planned.without {
                no_toolchains(&mut rows, plan.keep && plan.layout.tools.is_some(), why);
            }
            let rows = rows.iter().filter(|r| r.label != SAID_ABOVE);
            rows.fold(y, |y, r| fact(cv, y, r.label, &r.value, Style::Hint))
        }
        Some(Err(why)) => no(cv, "This disk cannot take NØNOS", why),
        None => y,
    }
}

/// In the row the plan has for them, or a new one before the last: an
/// update over a tools partition clears its list.
fn no_toolchains(rows: &mut Vec<Row>, clears: bool, why: NoTools) {
    let value = match clears {
        true => format!("the old ones cleared; {why}"),
        false => format!("{why}"),
    };
    match rows.iter_mut().find(|r| r.label == "toolchains") {
        Some(row) => row.value = value,
        None => rows.insert(rows.len().saturating_sub(1), Row { label: "toolchains", value }),
    }
}
