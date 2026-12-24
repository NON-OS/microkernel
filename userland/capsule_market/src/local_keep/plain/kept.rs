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

//! What a read of the kept keys and a write of them come to. A keys file
//! vfs could not read is not one that is absent: taking it for none, the
//! next save wrote only this boot's keys over those kept. And a write that
//! did not reach the disk holds its change this boot only, which the person
//! is told rather than answered as kept.

extern crate alloc;

use alloc::vec::Vec;

use super::{decode_keys, KeysRefused};

/// What vfs answers for a file that is not there.
const ABSENT: &str = "not found";

/// The kept keys as read.
#[derive(Debug, PartialEq, Eq)]
pub enum KeysRead {
    /// The keys kept, none when no file was kept.
    Keys(Vec<[u8; 32]>),
    /// A file is there but is not a whole keys file: none are taken.
    Refused(KeysRefused),
    /// vfs did not read it: ask again, and write nothing over it.
    Unread,
}

/// The keys `read` gives, as vfs answered the read of the keys file.
pub fn keys_read(read: Result<Vec<u8>, &str>) -> KeysRead {
    match read {
        Ok(raw) => match decode_keys(&raw) {
            Ok(keys) => KeysRead::Keys(keys),
            Err(why) => KeysRead::Refused(why),
        },
        Err(ABSENT) => KeysRead::Keys(Vec::new()),
        Err(_) => KeysRead::Unread,
    }
}

/// Whether the kept files may be read: only once vfs says it loaded its
/// store. A vfs that did not answer has said nothing.
pub fn may_restore(settled: Result<bool, i32>) -> bool {
    settled == Ok(true)
}

/// The status a trust or untrust answers: 0 once kept on the disk, else
/// `not_kept`, the change holding this boot only.
pub fn kept_status(kept: bool, not_kept: i32) -> i32 {
    if kept {
        0
    } else {
        not_kept
    }
}
