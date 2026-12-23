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

//! The checks as lines, as they settle: the heading when they start, each
//! check with its measured time when it passes or refuses, and the verdict
//! with the time to it. Filled from the ledger, which holds only what the
//! checks found.

use super::model::Ledger;
use super::view::{check, release, with};
use crate::display::term::lines::{any, page, Lines};
use crate::display::tui::model::Check;
use crate::display::tui::text;

/// The heading, once the checks start.
pub(super) fn heading() {
    if any() {
        page();
        text::verify_heading(&mut Lines, &release());
    }
}

/// Line `i` of `l` as it settled, `at_ms` since the loader clock started.
pub(super) fn settled(l: &Ledger, i: usize, at_ms: Option<u32>) {
    if any() && i < l.lines.len() {
        text::check(&mut Lines, &Check { at_ms, ..check(l, i) });
    }
}

/// The verdict: how many checks passed and the time to it.
pub(super) fn verdict(l: &Ledger) {
    if any() {
        with(l, |v| text::summary(&mut Lines, v));
    }
}
