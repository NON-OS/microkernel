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

//! Ctrl+Z, `fg` and `bg`: a job paused where it is, and set going again in
//! front of the prompt or behind it.
//!
//! A program the Terminal started is stopped and continued by the kernel
//! (`MkJob`, docs/kernel/job-control-stop.md), every thread of it. `ping`
//! and `seq` run a slice a tick here, so pausing one is not stepping it. A
//! job that holds a connection, an install or the kernel strip cannot wait
//! paused without the other side giving up, and a pipeline is several
//! programs at once: Ctrl+Z says so and leaves it running.

use nonos_libc::{mk_job, mk_time_millis, JOB_CONTINUE, JOB_STOP};

use super::job_said;
use super::{JobState, JobWork};
use crate::term::state::State;

/// `$?` after Ctrl+Z: 128 and SIGTSTP, as a shell says it.
const PAUSED: i32 = 148;
const EAGAIN: i64 = -11;

/// How a job pauses: its program stopped by the kernel, its slices not
/// stepped, or not at all and why.
enum How {
    Program(u32),
    Slices,
    Not(&'static str),
}

fn how(work: &JobWork) -> How {
    match work {
        JobWork::ExternalStage { pid, .. } => How::Program(*pid),
        JobWork::Ping(_) | JobWork::Seq(_) => How::Slices,
        JobWork::Http(_) | JobWork::GitClone(_) => How::Not("it holds a connection open"),
        JobWork::Pkg(_) | JobWork::InstallDrain(_) => How::Not("an install can't wait halfway"),
        JobWork::Publish(_) => How::Not("it is waiting on you at the kernel strip"),
        JobWork::PipelineStages(_) => How::Not("it is a pipeline of several programs"),
        JobWork::Noop => How::Not("it is ending"),
    }
}

/// Stop or continue the program `pid`. A stop that ran out of time leaves it
/// flagged, and asking once more finishes it (job-control-stop-call.md).
fn ask(pid: u32, op: u64) -> bool {
    match mk_job(u64::from(pid), op) {
        0 => true,
        EAGAIN => mk_job(u64::from(pid), op) == 0,
        _ => false,
    }
}

/// Ctrl+Z: pause the foreground job and give the prompt back, or say why it
/// cannot pause. Nothing in front, nothing happens.
pub fn suspend(state: &mut State) {
    let Some(id) = state.jobs.foreground() else { return };
    let Some(job) = state.jobs.get(id) else { return };
    let cmd = job.cmdline.clone();
    let why = match how(&job.work) {
        How::Not(why) => Some(why),
        How::Program(pid) if !ask(pid, JOB_STOP) => Some("it did not stop"),
        _ => None,
    };
    if let Some(why) = why {
        state.scrollback.push_line(&job_said::not_paused(&cmd, why));
        return;
    }
    if let Some(job) = state.jobs.get_mut(id) {
        job.state = JobState::Paused;
        job.background = true;
    }
    // The prompt comes back as when a job in front ends (reap.rs).
    let elapsed = (mk_time_millis() - state.fg_started_ms).clamp(0, u32::MAX as i64) as u32;
    state.close_block(true, elapsed);
    state.evict_blocks();
    state.fg_running = false;
    state.scrollback.vt.modes.raw_input = false;
    state.scrollback.vt.modes.no_echo = false;
    state.last_status = PAUSED;
    state.scrollback.push_line(&job_said::paused(id, &cmd));
}

/// Set a paused job going again. False when its program would not go on;
/// a job that is not paused is left as it is.
pub fn resume(state: &mut State, id: u32) -> bool {
    let Some(job) = state.jobs.get_mut(id) else { return false };
    if job.state != JobState::Paused {
        return true;
    }
    if let JobWork::ExternalStage { pid, .. } = job.work {
        if !ask(pid, JOB_CONTINUE) {
            return false;
        }
    }
    job.state = JobState::Running;
    true
}

/// The job `fg` or `bg` acts on when given none: the last one paused, else
/// the last one running behind the prompt.
pub fn latest(state: &State) -> Option<u32> {
    let last = |s: JobState| {
        state.jobs.iter().filter(|j| j.background && j.state == s).map(|j| j.id).max()
    };
    last(JobState::Paused).or_else(|| last(JobState::Running))
}
