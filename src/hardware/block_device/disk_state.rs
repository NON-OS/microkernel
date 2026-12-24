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
//! (syscall/microkernel/install_source_records.rs). It reports and never
//! decides: the data volume reads the kept disk as before (zerostate
//! keeping()), and nothing here waits on a clock.

use core::sync::atomic::{AtomicU8, Ordering};

use super::boot_loop::Outcome;
use super::boot_walk_rule::Why;
use super::kept::verdict;
use super::verdict::Verdict;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiskState {
    /// A disk that may hold it cannot say yet, or nothing has asked.
    Waiting,
    /// Kept, and not failed for the boot.
    Kept,
    /// Never this boot.
    Off(DiskOff),
    /// Every driver answered, and no disk carries NONOS that may be kept.
    NoBoot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiskOff {
    /// The boot disk carries another store than the loader read.
    Differs,
    /// A driver it may lie behind ended and is never started again.
    DriverEnded,
    /// The boot disk holds neither the store nor the plan.
    NoPlaces,
    /// A controller it may have been on has left.
    Departed,
}

const WAITING: u8 = 0;
const NO_BOOT: u8 = 1;
const ENDED: u8 = 2;
const NO_PLACES: u8 = 3;
const DEPARTED: u8 = 4;

/// The end of the last walk, until a disk is kept.
static LAST: AtomicU8 = AtomicU8::new(WAITING);

/// From the walk (boot_loop.rs). A boot disk found waits on its keep: one
/// whose head could not be read stays waiting. A caller refusal says
/// nothing of any disk.
pub(super) fn note(o: &Outcome) {
    let last = match o {
        Outcome::Match(_) | Outcome::Pending(_) => WAITING,
        Outcome::Off(Why::DriverEnded) => ENDED,
        Outcome::Off(Why::NoPlaces) => NO_PLACES,
        Outcome::Off(Why::Departed) => DEPARTED,
        Outcome::NoBootDisk(_) => NO_BOOT,
        Outcome::Caller(_) => return,
    };
    LAST.store(last, Ordering::Release);
}

/// Where the boot disk rule stands now.
pub fn disk_state() -> DiskState {
    match verdict() {
        Some(Verdict::Failed) => DiskState::Off(DiskOff::Differs),
        Some(Verdict::Agrees | Verdict::Foreign | Verdict::Unchecked) => DiskState::Kept,
        None => match LAST.load(Ordering::Acquire) {
            NO_BOOT => DiskState::NoBoot,
            ENDED => DiskState::Off(DiskOff::DriverEnded),
            NO_PLACES => DiskState::Off(DiskOff::NoPlaces),
            DEPARTED => DiskState::Off(DiskOff::Departed),
            _ => DiskState::Waiting,
        },
    }
}
