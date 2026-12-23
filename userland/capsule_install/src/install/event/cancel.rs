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

//! Stopping a write from the keyboard.

use alloc::string::String;

use nonos_app_skeleton::EventOutcome;

use crate::install::job::finish::before_system;
use crate::install::job::Phase;
use crate::install::state::{Outcome, Screen, State};

/// Whether a stop now leaves the disk with no table: until the first byte
/// of the new table, since the old tables were wiped first. An update may
/// be stopped until its last write, the boot sector. The read-back cannot
/// be stopped; there is nothing to save by it.
pub fn stoppable(state: &State) -> bool {
    state
        .job
        .as_ref()
        .is_some_and(|j| matches!(j.phase, Phase::Writing) && j.install.session().stoppable())
}

/// Stop the write, leaving a disk that firmware reads as unpartitioned, or
/// after an update one whose data is as it was and whose boot partition is
/// no volume, or is as it was too while only toolchains were written.
pub fn cancel(state: &mut State) -> EventOutcome {
    let job = state.job.take();
    let written = job.as_ref().map_or(0, |j| j.install.written_bytes());
    let sent = job.as_ref().is_some_and(|j| j.install.sent_any());
    let last = job.as_ref().and_then(|j| j.install.last_attempt());
    let old_system = state.updating() && before_system(last);
    state.outcome = Some(Outcome {
        disk_guid: [b'-'; 36],
        partition_guid: [b'-'; 36],
        bytes_written: written,
        bytes_verified: 0,
        store_files: 0,
        seconds: 0,
        error: Some(String::from(if state.updating() {
            "stopped by you before the update was complete"
        } else {
            "stopped by you before the table was written"
        })),
        request: None,
        status: None,
        toolchains: None,
        stopped_by: None,
        sent,
        old_system,
    });
    state.screen = Screen::Failed;
    EventOutcome::Repaint
}
