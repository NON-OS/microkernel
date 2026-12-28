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

//! Running a tool as a job: one staged in the vfs store, or one baked in.

use crate::command::builtin::nox::install;
use crate::command::builtin::{language, market, tool};
use crate::command::dispatch::hears_end_of_input;
use crate::command::output::Output;
use crate::jobs::stdin_queue::StdinQueue;
use crate::jobs::tty;
use crate::jobs::work::JobWork;
use crate::term::state::State;

use super::Verdict;

// The CLI tools staged in the vfs store. A bare invocation of one of these runs
// it from the store instead of falling through to "unknown verb".
const STORE_TOOLS: &[&[u8]] = &[b"tokio-smoke", b"std_proof"];

/// Whether a bare name runs from the store. Read from the same list the
/// dispatcher uses, so what `type` reports is what would run.
pub fn is_store_tool(name: &[u8]) -> bool {
    STORE_TOOLS.contains(&name)
}

/// The job a tool named by `args[0]` becomes, or `Instant` for a name that
/// is no tool.
pub(super) fn tool_job(state: &mut State, args: &[&[u8]]) -> Verdict {
    match args[0] {
        // Bare-name run of a store tool staged in the vfs (`sd a b`, ...): route
        // it through the same async installer path as `install <name>`, so the
        // tool loads and streams its output without blocking the event loop.
        // The tool name is args[0], which prepare reads as the capsule stem.
        name if STORE_TOOLS.contains(&name) => match install::prepare(state, args) {
            Some(job) => Verdict::Job(JobWork::InstallDrain(job)),
            None => {
                state.last_status = 1;
                Verdict::Handled
            }
        },
        /* A baked tool, `linux` among them, runs as a foreground program for as
         * long as it runs: an install's drain gave up on it at 5 s. */
        name if tool::is_tool(name) => match tool::prepare(state, args, tty::streams(false, false))
        {
            Some((pid, boxed)) => {
                /* The Linux personality hears a lone 0x04 as end of input. */
                let stdin = StdinQueue::new(hears_end_of_input(name));
                let boxed = boxed.map(alloc::boxed::Box::new);
                Verdict::Job(JobWork::ExternalStage { pid, stdin, capture: None, boxed })
            }
            None => Verdict::Handled,
        },
        name => match language::of(name) {
            Some((listing, program)) => language_job(state, args, listing, program),
            None => Verdict::Instant,
        },
    }
}

/*
 * A word of a language (language.rs): its listing installed, the program runs
 * in the Linux personality as `linux` would run it; not installed, the
 * market's install of it starts, from the install medium first, and the line
 * as typed waits for it (event/language_wait.rs), when the install started.
 */
fn language_job(
    state: &mut State,
    args: &[&[u8]],
    listing: &'static [u8],
    program: &'static [u8],
) -> Verdict {
    use nonos_market_proto::Stage;
    let stage = || Stage::of(nonos_libc::mk_app_install_status(listing));
    if stage() != Stage::Installed {
        let mut out = Output::new(&mut state.scrollback);
        out.writeln(&language::installing(args[0], listing));
        market::run(&mut out, &[b"market", b"install", listing]);
        state.last_status = 1;
        if stage().pending() {
            let typed = state.history.count().checked_sub(1).map(|n| state.history.get(n));
            state.waiting = typed.map(|line| language::Waiting {
                word: args[0].to_vec(),
                listing: listing.to_vec(),
                line: line.to_vec(),
                due: nonos_libc::mk_time_millis() + 1000,
            });
        }
        return Verdict::Handled;
    }
    let argv = language::argv(listing, program, &args[1..]);
    match tool::prepare(state, &argv, tty::streams(false, false)) {
        Some((pid, boxed)) => {
            let stdin = StdinQueue::new(hears_end_of_input(b"linux"));
            let boxed = boxed.map(alloc::boxed::Box::new);
            state.lang_job = Some((listing, program));
            Verdict::Job(JobWork::ExternalStage { pid, stdin, capture: None, boxed })
        }
        None => Verdict::Handled,
    }
}
