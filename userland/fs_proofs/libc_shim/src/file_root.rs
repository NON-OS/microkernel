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

//! `MkFileRoot`: the one tree a process may reach in the store, answered as
//! the kernel answers it (`src/syscall/microkernel/process/file_root.rs`):
//! 0 for no root, the length of the root written to the buffer, ERANGE when
//! it does not fit, or an errno. Each test thread holds its own table, and
//! a pid it does not name is a process held to no root.

use std::cell::RefCell;
use std::collections::BTreeMap;

const ERANGE: i64 = -34;

thread_local! {
    static ROOTS: RefCell<BTreeMap<u32, Result<Vec<u8>, i64>>> = const { RefCell::new(BTreeMap::new()) };
}

pub fn mk_file_root(pid: u32, buf: &mut [u8]) -> Result<Option<usize>, i64> {
    ROOTS.with(|roots| match roots.borrow().get(&pid) {
        None => Ok(None),
        Some(Err(errno)) => Err(*errno),
        // The kernel answers a root of no bytes as 0, no root.
        Some(Ok(root)) if root.is_empty() => Ok(None),
        Some(Ok(root)) => match buf.get_mut(..root.len()) {
            Some(into) => {
                into.copy_from_slice(root);
                Ok(Some(root.len()))
            }
            None => Err(ERANGE),
        },
    })
}

/// Set what `mk_file_root` answers for `pid` on this test thread: the root
/// bytes, or the errno of a refusal.
pub fn set_file_root(pid: u32, answer: Result<&[u8], i64>) {
    ROOTS.with(|roots| roots.borrow_mut().insert(pid, answer.map(<[u8]>::to_vec)));
}
