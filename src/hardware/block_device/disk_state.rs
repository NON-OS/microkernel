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

//! What the boot disk rule has come to, for the desktop to show
//! (disk_record.rs). It reports and never decides: the data volume reads
//! the kept disk as before (zerostate keeping()), and nothing here waits
//! on a clock.

use core::sync::atomic::{AtomicU8, Ordering};

use super::boot_loop::Outcome;
use super::boot_walk_rule::Why;
use super::disk_record::{last_of, latched, state_of, DiskOff, DiskState};
use super::kept::verdict;

/// The end of the last walk, until a disk is kept (disk_record.rs).
static LAST: AtomicU8 = AtomicU8::new(last_of(DiskState::Waiting));

/// From the walk (boot_loop.rs). A boot disk found waits on its keep: one
/// whose head could not be read stays waiting. Another NONOS disk waits on
/// settle.rs, which may keep it. A caller refusal says nothing of any disk.
pub(super) fn note(o: &Outcome) {
    let s = match o {
        Outcome::Match(_) | Outcome::Pending(_) => DiskState::Waiting,
        Outcome::NoBootDisk(Some(_)) => DiskState::Waiting,
        Outcome::NoBootDisk(None) => DiskState::NoBoot,
        Outcome::Off(Why::DriverEnded) => DiskState::Off(DiskOff::DriverEnded),
        Outcome::Off(Why::NoPlaces) => DiskState::Off(DiskOff::NoPlaces),
        Outcome::Off(Why::Departed) => DiskState::Off(DiskOff::Departed),
        Outcome::Caller(_) => return,
    };
    set(s);
}

/// From settle.rs: the other NONOS disk is not kept now.
pub(super) fn left() {
    set(DiskState::NoBoot);
}

fn set(s: DiskState) {
    let next = last_of(s);
    let _ = LAST.fetch_update(Ordering::AcqRel, Ordering::Acquire, |p| Some(latched(p, next)));
}

/// Where the boot disk rule stands now.
pub fn disk_state() -> DiskState {
    state_of(verdict(), LAST.load(Ordering::Acquire))
}
