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
//! `nonos dev build NAME` as a job: the run the plan names of the build, in an
//! `offline` box, its input the archive of the plan and then the end of input,
//! its stdout held whole for the last step of the plan, its stderr on the screen
//! (command/builtin/dev/build.rs).

use alloc::boxed::Box;

use super::capture::Capture;
use super::classify::Verdict;
use super::stdin_queue::StdinQueue;
use super::tty;
use super::work::JobWork;
use crate::command::builtin::{dev, tool};
use crate::command::dispatch::hears_end_of_input;
use crate::term::state::State;

const LINUX: &[u8] = b"linux";

/// The job `nonos dev build ...` becomes, or Handled with the reason said.
pub(super) fn job(state: &mut State, args: &[&[u8]]) -> Verdict {
    let Some(plan) = dev::build_plan(state, args) else {
        state.last_status = 1;
        return Verdict::Handled;
    };
    let mut stdin = StdinQueue::new(hears_end_of_input(LINUX));
    if plan.archive.len() > StdinQueue::FILE_MAX {
        state
            .scrollback
            .push_error(b"nonos dev build: the sources pass what a run's input takes (1 MiB)");
        state.last_status = 1;
        return Verdict::Handled;
    }
    let words: [&[u8]; 6] = [LINUX, b"--box", b"offline", b"sh", b"-c", plan.script.as_bytes()];
    let Some((pid, boxed)) = tool::prepare(state, &words, tty::streams(true, true)) else {
        state.last_status = 1;
        return Verdict::Handled;
    };
    let _ = stdin.whole(&plan.archive);
    let capture = Some(Box::new(Capture::then(state.owner_pid, plan.after).split_by(LINUX)));
    Verdict::Job(JobWork::ExternalStage { pid, stdin, capture, boxed: boxed.map(Box::new) })
}
