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

//! Starting the write from the prepared plan: the one made when the disk
//! was chosen and shown on the confirm screen, so what is written is what
//! the person read. Nothing touches the disk before this. A removal starts
//! here too, and runs to its end at once (`removal.rs`).

use alloc::string::{String, ToString};

use nonos_blk_client::forget_refusal;
use nonos_disk::{Install, Layout, ToolsError, WriteError};
use nonos_libc::mk_time_millis;

use super::removal::remove_now;
use super::work::Job;
use crate::install::state::{Screen, State};

/// Start what the confirm screen offered, and say which screen follows.
pub fn start(state: &mut State) -> Result<Screen, String> {
    // How the job before this one ended says nothing about this one.
    (state.outcome, state.notice) = (None, None);
    forget_refusal();
    if state.removing() {
        return remove_now(state);
    }
    let prepared = match state.prepared.take() {
        Some(Ok(p)) => p,
        Some(Err(why)) => return Err(why),
        None => return Err(String::from("no plan was made for this disk")),
    };
    let now = mk_time_millis().max(0) as u64;
    let install = Install::new(prepared.planned, prepared.target).map_err(|e| describe(e, None))?;
    state.job = Some(Job::writing(install, now));
    Ok(Screen::Writing)
}

/// `e` in the writer's words, and for a sector that read back wrong, what
/// that sector holds.
pub fn describe(e: WriteError, layout: Option<&Layout>) -> String {
    let bad = match e {
        WriteError::Mismatch { lba } | WriteError::Tools(ToolsError::Mismatch { lba }) => Some(lba),
        _ => None,
    };
    match (bad, layout) {
        (Some(lba), Some(l)) => alloc::format!("{e}, in {}", l.what_is_at(lba)),
        _ => e.to_string(),
    }
}
