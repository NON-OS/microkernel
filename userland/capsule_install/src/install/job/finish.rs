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

//! Closing a job: the outcome the done or failed screen shows, built from
//! the receipt when there is one and from the counters when there is not.

use alloc::string::String;

use nonos_disk::{Attempt, Layout, Toolchains};

use nonos_libc::slice::bytes::debug_line;

use super::work::{Job, Phase};
use crate::install::state::{Outcome, Screen, State};

pub fn finish(state: &mut State, error: Option<String>, now: u64) {
    let Some(job) = state.job.take() else { return };
    say(&job, error.as_deref(), now);
    /* The count of the install, the copy included, not the screen copy of
     * it: the screen is a tick behind, and was zero for a write that
     * failed on its first. */
    let written = job.install.written_bytes();
    let (disk_guid, partition_guid, bytes_written, store_files) = match &job.receipt {
        Some(r) => (r.disk_guid.text(), r.esp_guid().text(), r.bytes_written, r.store_files),
        None => ([b'-'; 36], [b'-'; 36], written, 0),
    };
    let layout = &job.install.session().plan().layout;
    let request = match (&job.phase, error.is_some()) {
        (Phase::Writing, true) => job.install.last_attempt().map(|a| attempt_text(a, layout)),
        _ => None,
    };
    let toolchains = match job.install.toolchains() {
        Toolchains::Copied => String::from("copied and read back"),
        Toolchains::Without(why) => alloc::format!("{why}"),
        Toolchains::Cleared(why) => alloc::format!("the old ones cleared; {why}"),
        Toolchains::Lost => String::from("not settled; run the update again"),
        Toolchains::Pending => String::from("not copied"),
    };
    state.screen = match error {
        Some(_) => Screen::Failed,
        /* An update keeps the TPM of the machine as the first install left it. */
        None if !state.updating() && crate::install::tpm_owner::offered() => Screen::Owner,
        None => Screen::Done,
    };
    state.outcome = Some(Outcome {
        disk_guid,
        partition_guid,
        bytes_written,
        bytes_verified: job.done,
        store_files,
        seconds: job.write_seconds,
        error,
        request,
        status: job.status,
        toolchains: Some(toolchains),
        stopped_by: job.install.stopped(),
        sent: job.install.sent_any(),
        old_system: state.updating() && before_system(job.install.last_attempt()),
    });
}

/// Whether a job last on this request has written nothing but toolchains: an
/// update settles those before it touches the system.
pub fn before_system(last: Option<Attempt>) -> bool {
    match last {
        None | Some(Attempt::Tools) => true,
        Some(
            Attempt::Write { .. }
            | Attempt::FlushUpdateInvalidation
            | Attempt::FlushUpdatePayload
            | Attempt::Flush,
        ) => false,
    }
}

/// "write of 64 sectors at LBA 160256, in the ESP data area".
fn attempt_text(a: Attempt, layout: &Layout) -> String {
    match a {
        Attempt::Write { lba, sectors } => {
            alloc::format!("write of {sectors} sectors at LBA {lba}, in {}", layout.what_is_at(lba))
        }
        Attempt::FlushUpdateInvalidation => String::from("the flush after clearing boot records"),
        Attempt::FlushUpdatePayload => String::from("the flush before publishing the boot volume"),
        Attempt::Flush => String::from("the final flush"),
        Attempt::Tools => String::from("the copy of the toolchains"),
    }
}

/// One serial line per job, the figure tools/nonos-records reads: the write
/// and read-back times from the clock of the job, and the bytes each moved.
fn say(job: &Job, error: Option<&str>, now: u64) {
    let total = now.saturating_sub(job.started_ms);
    let line = match error {
        None => alloc::format!(
            "[INSTALL] done: wrote {} B in {} ms, verified {} B in {} ms\n",
            job.receipt.as_ref().map_or(0, |r| r.bytes_written),
            job.write_ms,
            job.done,
            total.saturating_sub(job.write_ms)
        ),
        Some(why) => alloc::format!("[INSTALL] failed after {total} ms: {why}\n"),
    };
    let _ = debug_line(line.as_bytes());
}
