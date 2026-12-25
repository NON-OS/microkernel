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

//! `bg [id]`: let a job Ctrl+Z paused run on behind the prompt. With no id,
//! the last job paused.

use super::pick::{pick, Picked};
use crate::command::output::Output;
use crate::jobs::{job_said, resume, JobState};
use crate::term::state::State;

fn err(state: &mut State, msg: &[u8]) {
    Output::new(&mut state.scrollback).writeln(msg);
    state.last_status = 1;
}

pub fn run(state: &mut State, argv: &[&[u8]]) {
    let id = match pick(state, argv, "bg") {
        Picked::Job(id) => id,
        Picked::Said(msg) => return err(state, &msg),
    };
    let Some(job) = state.jobs.get(id) else { return };
    match job.state {
        JobState::Done => {
            return err(state, alloc::format!("bg: job {id} has already ended").as_bytes())
        }
        JobState::Running => return err(state, &job_said::already_behind(id)),
        JobState::Paused => {}
    }
    if !resume(state, id) {
        return err(state, &job_said::would_not_go_on("bg", id));
    }
    let line = state.jobs.get(id).map(|j| job_said::behind(id, &j.cmdline)).unwrap_or_default();
    Output::new(&mut state.scrollback).writeln(&line);
    state.last_status = 0;
}
