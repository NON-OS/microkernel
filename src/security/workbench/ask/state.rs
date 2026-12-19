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

//! The one ask that stands, and the flags kept beside its lock.

use core::sync::atomic::{AtomicBool, AtomicU16};
use spin::Mutex;

use super::keys::KEYBOARDS;
use super::widening::Widening;
use crate::security::workbench::rule::answer::Entry;

/// How long a code stands unanswered.
pub const STANDS_MS: u64 = 60_000;

#[derive(Clone, Copy)]
pub(super) enum Verdict {
    Asking,
    /// Approved; to be applied before this.
    Approved {
        until_ms: u64,
    },
    Declined,
}

pub(super) struct Pending {
    pub(super) ticket: u64,
    pub(super) asker: u32,
    pub(super) what: Widening,
    /// The generation of the workbench when asked; 0 for `Create`.
    pub(super) generation: u64,
    /// The name the strip shows: the host for `Cred`, the app for `Publish`
    /// and `Enrol`.
    pub(super) host: [u8; 253],
    pub(super) host_len: usize,
    pub(super) code: u32,
    pub(super) entry: Entry,
    pub(super) verdict: Verdict,
    pub(super) until_ms: u64,
}

pub(super) struct Asks {
    pub(super) pending: Option<Pending>,
    pub(super) next_ticket: u64,
    pub(super) misses: u32,
    pub(super) not_before_ms: u64,
    /// The processes of the keyboard drivers when the last code was shown:
    /// theirs are the only keys that answer it, or that a held mark is kept
    /// for.
    pub(super) keyboards: [u32; KEYBOARDS.len()],
    /// The strip has been shown since the compositor last drew its rows.
    pub(super) restore: bool,
    /// The band was handed to the driver holding the screen and not yet
    /// taken back (band.rs).
    pub(super) handed: bool,
}

pub(super) static ASKS: Mutex<Asks> = Mutex::new(Asks {
    pending: None,
    next_ticket: 1,
    misses: 0,
    not_before_ms: 0,
    keyboards: [0; KEYBOARDS.len()],
    restore: false,
    handed: false,
});

/// A code is shown. Kept beside the lock so every key event is not made to
/// take it.
pub(super) static ASKING: AtomicBool = AtomicBool::new(false);
/// Answer keys pressed into the kernel and not yet let go (rule::answer).
pub(super) static HELD: AtomicU16 = AtomicU16::new(0);

pub(super) fn now_ms() -> u64 {
    crate::sys::clock::since_boot_ms()
}
