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

//! The read of MkPeerCopy: the memory of one guest, one span of it mapped.

use std::cell::RefCell;

const EFAULT: i64 = 14;

/// (pid, address of the span, its bytes).
type Image = (u32, u64, Vec<u8>);

thread_local! {
    static IMAGE: RefCell<Image> = const { RefCell::new((0, 0, Vec::new())) };
}

/// Map `bytes` at `at` in process `pid`, in place of what was mapped.
pub fn set_image(pid: u32, at: u64, bytes: Vec<u8>) {
    IMAGE.with(|i| *i.borrow_mut() = (pid, at, bytes));
}

/// Copy `dst.len()` bytes from `guest_addr` in `pid`: the whole of them,
/// or EFAULT as the kernel refuses a copy that leaves what is mapped.
pub fn mk_peer_read(pid: u32, guest_addr: u64, dst: &mut [u8]) -> i64 {
    IMAGE.with(|i| {
        let (owner, at, bytes) = &*i.borrow();
        let from = guest_addr.checked_sub(*at).and_then(|f| usize::try_from(f).ok());
        let span = from.and_then(|f| bytes.get(f..f.checked_add(dst.len())?));
        match span {
            Some(src) if *owner == pid => {
                dst.copy_from_slice(src);
                dst.len() as i64
            }
            _ => -EFAULT,
        }
    })
}
