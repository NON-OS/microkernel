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

//! `ps`: every process in the kernel process table, by its name, what it
//! is doing in plain words and the memory it holds (ps_rows.rs), laid out
//! for the width of the Terminal.

use alloc::vec::Vec;

use super::proc_table::table;
use super::ps_rows::{lines, Proc};
use crate::command::output::Output;

/// `cols`: the width of the Terminal, or None when the output goes to a
/// pipe or a file, which takes the table whole.
pub fn run(out: &mut Output<'_>, cols: Option<usize>) {
    let procs = table();
    if procs.is_empty() {
        out.writeln(b"ps: the kernel did not hand over its process table");
        return;
    }
    let listed: Vec<Proc<'_>> = procs
        .iter()
        .filter(|p| p.pid != 0)
        .map(|p| Proc {
            pid: p.pid,
            name: p.name_str().as_bytes(),
            state: p.state,
            mem_kb: p.mem_kb,
        })
        .collect();
    for line in lines(&listed, cols.unwrap_or(usize::MAX)) {
        out.writeln(&line);
    }
}
