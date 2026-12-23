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

//! What the install erases and writes, or what an update keeps and writes,
//! one row each, read off the plan the write follows; or, for a disk that
//! cannot take NONOS, why not. A removal shows its own card instead.

use alloc::vec::Vec;
use nonos_app_skeleton::PaintBuffer;

use nonos_disk::{describe, describe_keep, NoTools, Row};

use crate::install::state::State;
use crate::install::ui::metrics::Metrics;
use crate::install::ui::theme;
use crate::install::ui::widgets::{card, kv};
use crate::install::ui::wrap::{paragraph, Ink};

/// Lines the card for a disk that cannot take NONOS holds.
const REFUSED_LINES: u32 = 3;

/// Paints the card at `y` and returns how many lines it holds, so the
/// screen places what follows it (confirm_stack); none when nothing is
/// prepared yet.
pub fn written(state: &State, fb: &mut PaintBuffer, m: &Metrics, x: u32, y: u32, w: u32) -> u32 {
    if state.removing() {
        return super::confirm_removal::removal_card(state, fb, m, x, y, w);
    }
    match &state.prepared {
        Some(Ok(p)) => {
            let plan = &p.planned.plan;
            let (mut rows, caption) = if plan.keep {
                (describe_keep(plan, &p.carried), "what is kept and written")
            } else {
                (describe(plan, &p.carried), "what is erased and written")
            };
            if let Some(why) = p.planned.without {
                toolchains_row(&mut rows, plan.keep && plan.layout.tools.is_some(), why);
            }
            let lines = rows.len() as u32;
            let mut r = card(fb, m, x, y, w, m.card_h(lines), caption);
            for row in &rows {
                r = kv(fb, m, x + m.inset, r, w - 2 * m.inset, row.label, &row.value, false);
            }
            lines
        }
        Some(Err(why)) => {
            let h = m.card_h(REFUSED_LINES);
            let inner = card(fb, m, x, y, w, h, "this disk cannot take NONOS");
            paragraph(fb, x + m.inset, inner, w - 2 * m.inset, why, Ink::body(m, theme::DANGER));
            REFUSED_LINES
        }
        None => 0,
    }
}

// In the row the plan has for them, or a new one before the last: an
// update over a tools partition clears its list.
fn toolchains_row(rows: &mut Vec<Row>, clears: bool, why: NoTools) {
    let value = match clears {
        true => alloc::format!("the old ones cleared; {why}"),
        false => alloc::format!("{why}"),
    };
    match rows.iter_mut().find(|r| r.label == "toolchains") {
        Some(row) => row.value = value,
        None => rows.insert(rows.len().saturating_sub(1), Row { label: "toolchains", value }),
    }
}
