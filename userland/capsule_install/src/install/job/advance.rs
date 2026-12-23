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

//! Moving a job on by one budget, and what that changed for the screen.

use alloc::string::String;

use nonos_blk_client::KernelTools;
use nonos_disk::{InstallProgress, ToolsError, Verifier, WriteError};
use nonos_libc::slice::bytes::debug_line;

use super::start::describe;
use super::work::{Job, Phase};

pub enum Advanced {
    Step,
    /// The write is flushed and the read-back has begun.
    Verifying,
    /// The last sector read back as written.
    Done,
}

/// An error comes back in words, with what the bad sector holds when the
/// read-back names one.
pub fn advance(job: &mut Job, now: u64) -> Result<Advanced, String> {
    match &mut job.phase {
        Phase::Writing => write(job, now),
        Phase::Verifying(verifier) => match job.install.verify_step(verifier, Job::BUDGET) {
            Ok(true) => {
                job.done = verifier.checked;
                Ok(Advanced::Step)
            }
            Ok(false) => Ok(Advanced::Done),
            Err(e) => {
                job.status = sink_status(&e);
                Err(describe(e, job.receipt.as_ref().map(|r| &r.layout)))
            }
        },
    }
}

fn write(job: &mut Job, now: u64) -> Result<Advanced, String> {
    match job.install.step(&mut KernelTools, Job::BUDGET) {
        Ok(InstallProgress::Writing { done, total }) => Ok(counted(job, false, done, total, now)),
        Ok(InstallProgress::Copying { done, total }) => Ok(counted(job, true, done, total, now)),
        Ok(InstallProgress::ToolsDropped(why)) => {
            let line = alloc::format!("[INSTALL] toolchains left out at the copy: {why}\n");
            let _ = debug_line(line.as_bytes());
            Ok(Advanced::Step)
        }
        Ok(InstallProgress::ToolsCleared(why)) => {
            let line = alloc::format!("[INSTALL] toolchains: the old ones cleared; {why}\n");
            let _ = debug_line(line.as_bytes());
            Ok(Advanced::Step)
        }
        Ok(InstallProgress::ToolsLanded | InstallProgress::TableWritten) => Ok(Advanced::Step),
        Ok(InstallProgress::Done(receipt)) => {
            job.write_ms = now.saturating_sub(job.started_ms);
            job.write_seconds = job.write_ms / 1000;
            let verifier = Verifier::new(&receipt);
            job.total = verifier.total_bytes();
            job.done = 0;
            job.receipt = Some(receipt);
            job.phase = Phase::Verifying(verifier);
            Ok(Advanced::Verifying)
        }
        Err(e) => {
            job.status = sink_status(&e);
            Err(describe(e, Some(&job.install.session().plan().layout)))
        }
    }
}

// The copy counts on its own: the screen says which count it shows, and
// the rate restarts with each. The serial line marks the copy start, before
// an update writes the ESP, so a test can cut the power inside the copy.
fn counted(job: &mut Job, copying: bool, done: u64, total: u64, now: u64) -> Advanced {
    if job.copying != copying {
        if copying {
            let line = alloc::format!("[INSTALL] toolchains copying: {total} B\n");
            let _ = debug_line(line.as_bytes());
        }
        let from = if copying { 0 } else { done };
        (job.copying, job.count_ms, job.count_from) = (copying, now, from);
    }
    (job.done, job.total) = (done, total);
    Advanced::Step
}

fn sink_status(e: &WriteError) -> Option<i32> {
    match e {
        WriteError::Sink(s) | WriteError::Tools(ToolsError::Sink(s)) => Some(s.0),
        _ => None,
    }
}
