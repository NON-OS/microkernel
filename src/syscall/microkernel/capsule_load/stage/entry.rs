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

//! An entry of the stage books (ADR 0004, teardown page, the entry). It
//! names the calling thread only while `Live`, and never a tgid: its charge
//! goes to the account it holds a clone of, and comes back when its run is
//! freed. `Live` to `Dying` is made by `orphan` or the stale check alone,
//! `Dying` or `Live` to `Freed` by the owner of the last unit alone, once.

use alloc::sync::Arc;

use super::super::stage_bounds::{Class, Pages};
use super::account::StageAccount;
use super::books_run::Records;
use super::work::Slot;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum State {
    /// Its thread is in the call: the thread alone works on it.
    Live,
    /// Its thread is gone: the drain, or a call of its account, zeroes it.
    Dying,
    /// Its run is being freed by the one that made it so; nobody else
    /// reads or writes the run again.
    Freed,
}

/// Who owns the next unit of work of an entry.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Worker {
    /// The drain of dying runs on this CPU.
    Cpu(u32),
    /// The thread of this pid, in its own call.
    Call(u32),
}

/// What a quarantine line names of the run: the child started from it and
/// the measurement of its image, both 0 until the call knows them.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) struct Imprint {
    pub(crate) child: u32,
    pub(crate) measurement: [u8; 32],
}

/// The records and promise an entry gives up, dropped with the lock let go.
pub(crate) type GivenUp<P> = (Records, Option<P>);

pub(crate) struct Entry<P> {
    pub(crate) serial: u64,
    pub(crate) pid: u32,
    pub(crate) account: Arc<StageAccount>,
    pub(crate) class: Class,
    pub(crate) records: Records,
    pub(crate) record_bytes: usize,
    /// Frames of the image, read once at the take.
    pub(crate) pages: Pages,
    /// The frames promised to the run, from the take until the claim.
    pub(crate) promise: Option<P>,
    /// Frames charged to the class and the account.
    pub(crate) charged: Option<Pages>,
    /// The first byte of the run once it is claimed; `charged` frames long.
    pub(crate) run: Option<u64>,
    /// Frames of the run zeroed, from its start.
    pub(crate) zeroed: usize,
    pub(crate) state: State,
    pub(crate) owner: Option<Worker>,
    pub(crate) imprint: Imprint,
}

/// What a call holds of its entry, from the take to `finish`, which takes it
/// by value. The serial tells the entry apart from a later one in its slot.
pub(crate) struct Ticket {
    pub(super) slot: Slot,
    pub(super) serial: u64,
    pub(super) pid: u32,
}

/// The free of an entry made `Freed`, by the one that made it so.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Release {
    pub(crate) slot: Slot,
    pub(crate) serial: u64,
    /// The run to free, if one was claimed: its first byte and its frames.
    pub(crate) run: Option<(u64, Pages)>,
}

impl<P> Entry<P> {
    pub(crate) fn live(
        serial: u64,
        pid: u32,
        account: Arc<StageAccount>,
        call: (Class, Pages),
    ) -> Self {
        let (class, pages) = call;
        Entry {
            serial,
            pid,
            account,
            class,
            records: Records::default(),
            pages,
            promise: None,
            record_bytes: 0,
            charged: None,
            run: None,
            zeroed: 0,
            state: State::Live,
            owner: None,
            imprint: Imprint::default(),
        }
    }
}
