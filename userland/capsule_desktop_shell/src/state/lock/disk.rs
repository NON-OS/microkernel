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

//! What the disk says of the lock record, `/nonos/lock/record`. "No
//! passphrase is set" is read only from a store that loaded and has no
//! record: never from an error, a timeout, a store still staging or one
//! that gave up waiting for its disk. A boot that keeps nothing, on a store
//! that settled with no disk to load (a live stick), has no record to wait
//! for: the desktop opens there, as it did, and the person is never held at
//! a lock for a disk that is not coming.
//!
//! A record that was read settles nothing by itself: it is one once the
//! keyring has taken it (`handed`), and until then the lock waits.

use nonos_lock::wire::{Answer, E_INVAL};

/// How a read of the record ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Read {
    /// A file came back; usable when it is no longer than a record is and
    /// not empty.
    Record { usable: bool },
    /// vfs says no such file.
    Absent,
    /// No answer in time, a refusal, or a read that broke off.
    Failed,
}

/// The store, as vfs reports it: its code (0 loaded, 14 loaded with a
/// damaged entry left out, any other a failure), whether staging ended
/// (loaded or given up), and whether the records the boot asks first were
/// walked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Store {
    pub code: u32,
    pub settled: bool,
    pub early: bool,
}

/// What the shell may hold of the record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Disk {
    /// Not known yet: the lock stays up and the disk is asked again.
    #[default]
    NotYet,
    /// Settled: there is no record.
    Absent,
    /// The record was read, and the keyring holds it.
    Record,
}

/// A store that loaded: its records are all there to be asked about.
fn loaded(store: Store) -> bool {
    matches!(store.code, 0 | 14) && (store.settled || store.early)
}

/// What a read of the record says, with the store as vfs reported it and
/// whether this boot keeps what is written.
pub fn says(read: Read, store: Option<Store>, keeping: bool) -> Disk {
    match read {
        Read::Record { usable: true } => Disk::Record,
        // An empty or oversized file in a store that loaded is what a write
        // cut short leaves: no passphrase could ever open it.
        Read::Absent | Read::Record { usable: false } if store.is_some_and(loaded) => Disk::Absent,
        _ => match store {
            Some(s) if !keeping && s.settled && !loaded(s) => Disk::Absent,
            _ => Disk::NotYet,
        },
    }
}

/// What handing the record to the keyring leaves, `None` for no answer. The
/// record is held only when the keyring says so. It counts as none where
/// this machine can never open it: sealed under another boot state, or not
/// a record. Any other answer, a TPM that did not respond among them, may
/// change, and the lock waits for it.
pub fn handed(answer: Option<&Answer<'_>>) -> Disk {
    match answer {
        Some(Answer::Done(_) | Answer::Held) => Disk::Record,
        Some(Answer::NoRecord | Answer::Refused(E_INVAL)) => Disk::Absent,
        _ => Disk::NotYet,
    }
}
