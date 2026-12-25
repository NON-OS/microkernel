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

//! The order rows print in, and the lines for file operands, which Linux ls
//! prints ahead of every directory: by name, then as `-t` or `-S` asks, each
//! the name alone or with `-l` its long row, under no total line.

use alloc::vec::Vec;

use nonos_shell::edit::shown::shown;

use super::ls_flags::LsFlags;
use super::ls_long::{long_row, Row};

/// Sort newest first for `-t` or largest first for `-S`; the sort is stable,
/// so rows that tie keep the order they came in.
pub fn order(rows: &mut [Row], flags: &LsFlags) {
    if flags.by_time {
        rows.sort_by(|a, b| b.mtime.cmp(&a.mtime));
    } else if flags.by_size {
        rows.sort_by(|a, b| b.size.cmp(&a.size));
    }
}

/// The lines for the file operands of one `ls`, as typed, each name as a
/// line shows it.
#[must_use]
pub fn file_lines(mut rows: Vec<Row>, flags: &LsFlags) -> Vec<Vec<u8>> {
    rows.sort_by(|a, b| a.name.cmp(&b.name));
    order(&mut rows, flags);
    rows.iter()
        .map(|r| if flags.long { long_row(r, flags.human) } else { shown(&r.name) })
        .collect()
}
