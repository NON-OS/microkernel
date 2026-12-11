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


//! The store tests' pid and their whole-file put and get.

use alloc::vec::Vec;

use crate::vfs_store::Store;

pub(super) const PID: u32 = 1;

// Create or overwrite a file with `data` through the real open/write/close path.
pub(super) fn put(store: &mut Store, path: &str, data: &[u8]) {
    let fd = store.open(path, PID, true, false, true, false, true).expect("open create");
    store.write(fd, PID, data).expect("write");
    store.close(fd, PID).expect("close");
}

// Read the whole content of a file back.
pub(super) fn get(store: &mut Store, path: &str) -> Vec<u8> {
    let fd = store.open(path, PID, false, false, false, false, true).expect("open read");
    let data = store.read(fd, PID, 1 << 20).expect("read");
    store.close(fd, PID).expect("close");
    data
}
