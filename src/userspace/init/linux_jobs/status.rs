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

//! Where each asked-for install stands, for the store to show. Keyed by
//! listing; the running stage resolves to the installer's exit code once
//! that process has ended.

use alloc::collections::BTreeMap;
use alloc::string::String;

use spin::Mutex;

use crate::process::core::{ProcessState, PROCESS_TABLE};

use super::evict::victim;
use super::installed::Installed;
pub(crate) use super::stage::Stage;

/// Bounds the table. When it is full, the finished install recorded
/// longest ago gives way (`evict`); one still moving never does.
const CAP: usize = 32;

#[derive(Clone, Copy)]
struct Kept {
    stage: Stage,
    /// When it was last set, in the order of sets: the age eviction reads.
    at: u64,
}

struct Table {
    kept: BTreeMap<String, Kept>,
    next: u64,
    /// Listings installed whose stage gave way (installed.rs).
    installed: Installed,
}

static STAGES: Mutex<Table> =
    Mutex::new(Table { kept: BTreeMap::new(), next: 0, installed: Installed::new() });

/// Record `stage` for `listing`. False only when the table is full of
/// installs still moving and `listing` is not among them, so nothing could
/// make room; the caller refuses the request as busy rather than run an
/// install nobody could see.
pub(crate) fn set(listing: &str, stage: Stage) -> bool {
    let mut t = STAGES.lock();
    if !room(&mut t, listing) {
        return false;
    }
    let at = t.next;
    t.next = t.next.wrapping_add(1);
    t.kept.insert(String::from(listing), Kept { stage, at });
    t.installed.forget(listing);
    true
}

/// Whether `listing` can be recorded, making room for it if a finished
/// install can give way.
pub(crate) fn room_for(listing: &str) -> bool {
    room(&mut STAGES.lock(), listing)
}

fn room(t: &mut Table, listing: &str) -> bool {
    if t.kept.len() < CAP || t.kept.contains_key(listing) {
        return true;
    }
    let entries = t.kept.iter().map(|(k, v)| (k, v.stage.finished(), v.at));
    let Some(oldest) = victim(entries).cloned() else { return false };
    if let Some(Kept { stage: Stage::Installed, .. }) = t.kept.remove(&oldest) {
        t.installed.remember(&oldest);
    }
    true
}

/// Whether an install or an uninstall is still moving. The personality runs
/// one installer at a time (its endpoint, `app.linux.install`, has one
/// owner), so the next has to wait for it, not be refused.
pub(crate) fn one_moving() -> bool {
    let moving: alloc::vec::Vec<String> = STAGES
        .lock()
        .kept
        .iter()
        .filter(|(_, k)| matches!(k.stage, Stage::Running(_) | Stage::Removing(_)))
        .map(|(name, _)| name.clone())
        .collect();
    // `get` reads an ended installer's result in, so one that has just
    // finished stops counting here on the same pass.
    moving.iter().any(|name| matches!(get(name), Some(Stage::Running(_) | Stage::Removing(_))))
}

/// The stage, with a finished installer's result read in and kept.
pub(crate) fn get(listing: &str) -> Option<Stage> {
    let mut t = STAGES.lock();
    // Installed and since given way: still installed, never "not asked".
    let Some(&kept) = t.kept.get(listing) else {
        return t.installed.holds(listing).then_some(Stage::Installed);
    };
    let Some(pid) = kept.stage.pid() else { return Some(kept.stage) };
    // A table's own removal marks it Terminated(0) whatever it exited with,
    // so the code is the one teardown stored on the control block.
    let ended = match PROCESS_TABLE.find_by_pid(pid) {
        Some(pcb) => match *pcb.state.lock() {
            ProcessState::Zombie(_) | ProcessState::Terminated(_) => {
                Some(pcb.exit_code.load(core::sync::atomic::Ordering::Acquire))
            }
            _ => None,
        },
        None => Some(crate::process::exit::peek_exit_status(pid).unwrap_or(-1)),
    };
    let now = ended.map_or(kept.stage, |code| kept.stage.ended(code));
    // Its age stays when it was asked for, not when it was read.
    t.kept.insert(String::from(listing), Kept { stage: now, at: kept.at });
    Some(now)
}

/// `pid` ended with `code`: the install or removal it ran is finished now,
/// not when someone next asks, by which time its status may have left the
/// reap log. Teardown calls it, so the table is only tried; when held, the
/// next read finds the ended process as before.
pub(crate) fn ended(pid: u32, code: i32) {
    let Some(mut t) = STAGES.try_lock() else { return };
    for k in t.kept.values_mut().filter(|k| k.stage.pid() == Some(pid)) {
        k.stage = k.stage.ended(code);
    }
}
