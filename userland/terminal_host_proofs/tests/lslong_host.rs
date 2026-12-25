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
// Host-side harness for the `ls -l` columns: the mtime stamp, the byte total
// the `.`/`..` rows, the line for an operand that is not there and the
// lines for a file operand.
//
// The modules are pulled in by path so this cannot pass against a copy that
// has drifted from what the capsule runs.

extern crate alloc;

#[path = "lslong_host/calendar.rs"]
mod calendar;
#[path = "lslong_host/dots.rs"]
mod dots;
#[path = "lslong_host/files.rs"]
mod files;
#[path = "lslong_host/missing.rs"]
mod missing;
#[path = "lslong_host/mounts.rs"]
mod mounts;
#[path = "lslong_host/said.rs"]
mod said;
#[path = "lslong_host/stamps.rs"]
mod stamps;
#[path = "lslong_host/support.rs"]
mod support;
#[path = "lslong_host/totals.rs"]
mod totals;

use mounts::{
    errmsg, format_u64, fs_said, ls_date, ls_dots, ls_flags, ls_long, ls_missing, ls_order,
    ls_total, term,
};
