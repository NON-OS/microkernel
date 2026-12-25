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

//! `jobs`: each job with what it is doing, running, paused or done.

use crate::command::output::Output;
use crate::jobs::{job_said, JobState, JobTable};

pub fn run(out: &mut Output<'_>, jobs: &JobTable, _argv: &[&[u8]]) {
    let mut any = false;
    for job in jobs.iter() {
        let state = match job.state {
            JobState::Running if job.background => "Running behind",
            JobState::Running => "Running in front",
            JobState::Paused => "Paused",
            JobState::Done => "Done",
        };
        out.writeln(&job_said::row(job.id, state, &job.cmdline));
        any = true;
    }
    if !any {
        out.writeln(
            b"No jobs. A command ending in & runs behind the prompt; Ctrl+Z pauses one in front.",
        );
    }
}
