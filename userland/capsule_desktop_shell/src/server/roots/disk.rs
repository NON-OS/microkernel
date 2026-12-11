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

//! The sealed list in the store, over vfs: `state::roots::Files` as the
//! running shell answers it. What a round asks on its own (the status, the
//! size, the read) waits the short budget of the shell, since the frame
//! loop is served on this thread; a write the person caused waits longer.

use nonos_app_skeleton::clients::vfs;
use nonos_libc::{mk_getpid, mk_keeping};

use crate::state::roots::place::{DIRS, PATH};
use crate::state::roots::{Files, Read, Size};
use crate::state::says::NO_REPLY;
use crate::vfs_client::ASK_MS;

pub(super) struct Disk;

impl Files for Disk {
    fn store(&mut self) -> Option<(u32, bool, bool)> {
        crate::vfs_client::store_words()
    }

    fn size(&mut self) -> Size {
        match crate::vfs_client::size(PATH) {
            Ok(None) => Size::Absent,
            Ok(Some((bytes, false))) => Size::Is(bytes),
            Err(NO_REPLY) => Size::NoAnswer,
            _ => Size::Unknown,
        }
    }

    fn read(&mut self, most: usize) -> Read {
        let most = u32::try_from(most).unwrap_or(u32::MAX);
        match vfs::read_file_within(mk_getpid(), PATH, most, ASK_MS) {
            Ok(bytes) => Read::Bytes(bytes),
            Err(vfs::TIMEOUT) => Read::NoAnswer,
            Err(_) => Read::Refused,
        }
    }

    fn keeping(&mut self) -> bool {
        mk_keeping()
    }

    fn make_dirs(&mut self) {
        for dir in DIRS {
            let _ = vfs::mkdir(mk_getpid(), dir);
        }
    }

    fn unlink(&mut self) {
        let _ = vfs::unlink(mk_getpid(), PATH);
    }

    fn write(&mut self, bytes: &[u8]) -> bool {
        vfs::write_file(mk_getpid(), PATH, bytes).is_ok()
    }

    fn persist(&mut self) -> bool {
        vfs::persist(mk_getpid(), PATH).is_ok()
    }
}
