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

//! A program `nonos dev run` started, ended after refusals, as the Terminal
//! says it: the shipping write of jobs/dev_refused_end.rs into the open
//! tab, handed the kernel log the shim keeps none of.

use crate::command::output::Output;
use crate::jobs::dev_refused::DevApp;
use crate::jobs::dev_refused_end::write_refused;
use crate::term::Terminal;

/// The app `name`, started holding `held` and whose manifest may ask for
/// `optional`, ended as `pid` with the kernel log `tail`.
pub fn ended(term: &mut Terminal, name: &str, held: u64, optional: u64, pid: u32, tail: &[u8]) {
    let app = DevApp { name: name.into(), held, optional };
    let state = &mut term.tabs[term.active];
    // The line that ran it was entered: the splash is gone (event/on_enter.rs).
    state.fresh = false;
    write_refused(&app, pid, tail, &mut Output::new(&mut state.scrollback));
    state.scrollback.jump_bottom();
}
