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

//! `fg [id]`: bring a job to the front, going on if Ctrl+Z paused it.
//! With no id, the last job paused, else the last one running behind.

use nonos_libc::mk_time_millis;

use super::pick::{pick, Picked};
use crate::command::output::Output;
use crate::jobs::{job_said, resume, JobState};
use crate::term::state::State;

// Every error return sets `state.last_status = 1` so a chained `fg 99 &&
// rm ...` sees the failure instead of the stale 0 `on_enter` primed before
// dispatch; the success path sets it back to 0 explicitly.
fn err(state: &mut State, msg: &[u8]) {
    Output::new(&mut state.scrollback).writeln(msg);
    state.last_status = 1;
}

pub fn run(state: &mut State, argv: &[&[u8]]) {
    let id = match pick(state, argv, "fg") {
        Picked::Job(id) => id,
        Picked::Said(msg) => return err(state, &msg),
    };
    let Some(job) = state.jobs.get(id) else { return };
    if job.state == JobState::Done {
        return err(state, format_done(id).as_bytes());
    }
    if !job.background {
        return err(state, b"fg: that job is already in front");
    }
    // Two jobs in front would both take the keys.
    if state.fg_running {
        return err(state, b"fg: another job is already in front");
    }
    if !resume(state, id) {
        return err(state, &job_said::would_not_go_on("fg", id));
    }
    let now = mk_time_millis();
    let Some(job) = state.jobs.get_mut(id) else { return };
    job.background = false;
    let line = job_said::in_front(id, &job.cmdline);
    Output::new(&mut state.scrollback).writeln(&line);
    state.fg_running = true;
    state.fg_started_ms = now;
    state.last_status = 0;
}

fn format_done(id: u32) -> alloc::string::String {
    alloc::format!("fg: job {id} has already ended")
}
