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

//! Removing NØNOS from the chosen disk, asked for with X on the disks
//! screen. The disk's own table is read first and the confirm screen shows
//! whether it allows a removal; nothing is written until the word is typed.
//! The removal is a few small writes and a flush (`nonos_disk::remove`), so
//! it runs at once rather than in ticks, and its screen is Done or Failed.

use alloc::string::{String, ToString};

use nonos_blk_client::DeviceSink;
use nonos_disk::{removal, remove, RemoveError, SECTOR_SIZE};
use nonos_libc::mk_time_millis;
use nonos_libc::slice::bytes::debug_line;

use crate::install::state::{Choice, Outcome, Screen, State};

/// Read whether the chosen disk can have NØNOS removed. Reads only.
pub fn prepare_removal(state: &mut State) {
    (state.prepared, state.keep, state.choice) = (None, None, Choice::Remove);
    let device = state.selected_disk().and_then(|d| d.device);
    state.removal = Some(match device {
        Some(device) => removal(&mut DeviceSink { device }).map(|_| ()).map_err(|e| e.to_string()),
        None => Err(String::from("this disk has no working driver")),
    });
}

/// Remove NØNOS from the chosen disk, and say which screen follows.
pub fn remove_now(state: &mut State) -> Result<Screen, String> {
    if !matches!(state.removal.take(), Some(Ok(()))) {
        return Err(String::from("this disk was not checked for a removal"));
    }
    let device = state.selected_disk().and_then(|d| d.device);
    let device = device.ok_or_else(|| String::from("this disk has no working driver"))?;
    let started = mk_time_millis();
    let removed = remove(&mut DeviceSink { device });
    let ms = mk_time_millis().saturating_sub(started).max(0) as u64;
    let line = match &removed {
        Ok(r) => {
            alloc::format!("[INSTALL] removed: cleared {} sectors in {ms} ms\n", r.sectors_cleared)
        }
        Err(e) => alloc::format!("[INSTALL] removal failed after {ms} ms: {e}\n"),
    };
    let _ = debug_line(line.as_bytes());
    let (outcome, next) = match removed {
        Ok(r) => (ended(r.sectors_cleared * SECTOR_SIZE as u64, ms), Screen::Done),
        Err(e) => (stopped(e, ms), Screen::Failed),
    };
    state.outcome = Some(outcome);
    Ok(next)
}

/// A removal that ended on `e`. A write that was refused was sent: the disk
/// may have taken a part of it, or one before it.
pub fn stopped(e: RemoveError, ms: u64) -> Outcome {
    let sent = match e {
        RemoveError::Unread | RemoveError::NotNonos => false,
        RemoveError::Sink(_) => true,
    };
    Outcome { error: Some(e.to_string()), sent, ..ended(0, ms) }
}

/// A removal that cleared `bytes` in `ms`.
fn ended(bytes: u64, ms: u64) -> Outcome {
    Outcome {
        disk_guid: [b'-'; 36],
        partition_guid: [b'-'; 36],
        bytes_written: bytes,
        bytes_verified: 0,
        store_files: 0,
        seconds: ms / 1000,
        error: None,
        request: None,
        status: None,
        toolchains: None,
        stopped_by: None,
        sent: true,
        old_system: false,
    }
}
