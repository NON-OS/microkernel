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

//! Where the boot disk rule stands, and the record `MkInstallSource` serves
//! of it (syscall/microkernel/install_source_records.rs): four bytes, the
//! version, the state, why saving is off, and zero. Pure, so the proofs
//! hold it against the desktop that reads it (capsule_desktop_shell
//! state/disk_word.rs). Saving off is held for the boot once said.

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

/// The kind; libc install_source.rs names it INSTALL_SOURCE_DISK_STATE.
pub const KIND_DISK_STATE: u32 = 0x102;
const DISK_STATE_LEN: usize = 4;
const VERSION: u8 = 1;

const WAITING: u8 = 0;
const KEPT: u8 = 1;
const OFF: u8 = 2;
const NO_BOOT: u8 = 3;

/// The four bytes of `s`.
pub fn record(s: DiskState) -> [u8; DISK_STATE_LEN] {
    let (state, why) = match s {
        DiskState::Waiting => (WAITING, 0),
        DiskState::Kept => (KEPT, 0),
        DiskState::NoBoot => (NO_BOOT, 0),
        DiskState::Off(o) => (OFF, why_of(o)),
    };
    [VERSION, state, why, 0]
}

/// The why byte of saving off.
const fn why_of(o: DiskOff) -> u8 {
    match o {
        DiskOff::Differs => 1,
        DiskOff::DriverEnded => 2,
        DiskOff::NoPlaces => 3,
        DiskOff::Departed => 4,
    }
}

/// The end of the last walk, as disk_state.rs keeps it until a disk is
/// kept: none yet, or `Waiting`, `NoBoot` or `Off`.
pub(super) const fn last_of(s: DiskState) -> u8 {
    match s {
        DiskState::Waiting | DiskState::Kept => WAITING,
        DiskState::NoBoot => NO_BOOT,
        DiskState::Off(o) => OFF << 4 | why_of(o),
    }
}

/// The end kept after `prev` once a walk ended at `next`: saving off, once
/// noted, is never taken back.
pub(super) fn latched(prev: u8, next: u8) -> u8 {
    if prev >> 4 == OFF {
        prev
    } else {
        next
    }
}

/// Where the rule stands: the verdict of the kept disk, else the end of
/// the last walk.
pub(super) fn state_of(v: Option<Verdict>, last: u8) -> DiskState {
    let off = [DiskOff::DriverEnded, DiskOff::NoPlaces, DiskOff::Departed];
    match v {
        Some(Verdict::Failed) => DiskState::Off(DiskOff::Differs),
        Some(Verdict::Agrees | Verdict::Foreign | Verdict::Unchecked) => DiskState::Kept,
        None if last == NO_BOOT => DiskState::NoBoot,
        None => off
            .into_iter()
            .find(|&o| last == last_of(DiskState::Off(o)))
            .map_or(DiskState::Waiting, DiskState::Off),
    }
}
