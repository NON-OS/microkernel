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

//! What the store shows of the sealed list at start, and so what the shell
//! may hand the keyring. Only a file the store said is not there counts as
//! no file: the kernel opens enrolment on that word with nothing restored,
//! so a list that is merely unseen must never pass for none. A file that
//! is there is taken as soon as the early records are in; "not there" is
//! believed only once the whole store settled, and only from a store that
//! loaded whole or a machine where no disk service answered at all.

use alloc::vec::Vec;

use super::files::{Files, Read, Size};

/// The store code of a store that loaded whole (capsule_vfs blk/status.rs).
pub const WHOLE: u32 = 0;
/// The store code of a machine where no disk service answered the first
/// ask. Nothing is on a disk that is not there; one that binds later is
/// caught before the first write (seen.rs). Every other code is a disk
/// that was there and a store that did not load whole: a transport or
/// device failure, a table that does not decode, an entry left out as
/// damaged. A list may be on such a disk unseen.
pub const NO_DISK: u32 = 1;

/// Why a list is held back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// The store did not load whole, so a list may be on the disk unseen.
    Disk,
    /// The file holds nothing.
    Empty,
    /// The file is longer than a hand-over carries.
    Oversized,
    /// The file could not be read whole.
    Unreadable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// The store has not settled what the question needs; ask again.
    NotYet,
    /// vfs gave no answer in time; ask again.
    NoAnswer,
    /// No file: the empty state.
    Absent,
    /// The file, byte for byte.
    File(Vec<u8>),
    Refused(Why),
}

/// Look for the sealed list. `max` is the most a hand-over carries
/// (`nonos_lock::roots_wire::ROOTS_MAX`), the only length the shell knows.
pub fn find(files: &mut impl Files, max: usize) -> Found {
    let Some((code, settled, early)) = files.store() else {
        return Found::NoAnswer;
    };
    if !early {
        return Found::NotYet;
    }
    match files.size() {
        Size::NoAnswer => Found::NoAnswer,
        Size::Unknown => Found::Refused(Why::Unreadable),
        Size::Is(0) => Found::Refused(Why::Empty),
        Size::Is(n) if n > max as u64 => Found::Refused(Why::Oversized),
        Size::Is(n) => match files.read(n as usize + 1) {
            Read::Bytes(bytes) if bytes.len() as u64 == n => Found::File(bytes),
            Read::NoAnswer => Found::NoAnswer,
            _ => Found::Refused(Why::Unreadable),
        },
        // A code is final, and every record walked, only once the whole
        // store settled.
        Size::Absent if !settled => Found::NotYet,
        Size::Absent if code == WHOLE || code == NO_DISK => Found::Absent,
        Size::Absent => Found::Refused(Why::Disk),
    }
}
