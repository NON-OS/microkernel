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

//! `nonos dev SUBCOMMAND ...`: which subcommand, or the usage when there is
//! none this knows.

use super::ask::ask;
use super::confirm::confirm;
use super::grant::grant;
use super::import::import;
use super::new::new;
use super::prove::prove;
use crate::command::output::Output;
use crate::term::state::State;

const USAGE: &[u8] = b"usage: nonos dev new NAME LANGUAGE   (rust, c, go or python)\n       nonos dev build NAME   (compile it here, then tag it)\n       nonos dev run NAME [ARGS...]   (start what it built)\n       nonos dev ask NAME PHRASE   (ask for it at the console, not from the start)
       nonos dev grant NAME PHRASE   (one the manifest may ask for)\n       nonos dev confirm CODE   (the code the console shows)\n       nonos dev prove NAME   (what its build proves, and what not)\n       nonos dev publish NAME [DESCRIPTION]   (list it in the Agora)\n       nonos dev import NAME   (list one published on another machine)";

/// Run `nonos ...` as typed; false when it did not do what was asked.
pub fn run(state: &mut State, args: &[&[u8]]) -> bool {
    match args.get(1..3) {
        Some([b"dev", b"new"]) => new(state, &args[3..]),
        Some([b"dev", b"ask"]) => ask(state, &args[3..]),
        Some([b"dev", b"grant"]) => grant(state, &args[3..]),
        Some([b"dev", b"confirm"]) => confirm(state, &args[3..]),
        Some([b"dev", b"import"]) => import(state, &args[3..]),
        Some([b"dev", b"prove"]) => prove(state, &args[3..]),
        /* A build, a run and a publish are jobs (jobs/classify_builtin.rs);
         * here only when the line is more than the command, as in a pipe. */
        Some([b"dev", b"build" | b"run" | b"publish"]) => {
            Output::new(&mut state.scrollback)
                .writeln(b"nonos dev: build, run and publish each take a line of their own");
            false
        }
        _ => {
            Output::new(&mut state.scrollback).writeln(USAGE);
            false
        }
    }
}
