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

//! The two toolchain calls of the kernel for the host (MkToolchainList and
//! MkToolchainRead, src/fs/toolchains/call.rs and read_call.rs): bundles a
//! test sets per thread, answered with the errnos of the kernel. A bundle
//! marked refused answers EBADMSG, as one whose chunk failed its hash. A
//! list fault answers once; a read fault as many times as the test says.

use std::cell::{Cell, RefCell};

pub const TOOLCHAIN_ENTRY_LEN: usize = 72;

/// EPERM and EIO, as a test names the list answers of an unmarked caller
/// and of a kernel with no disk yet.
pub const LIST_EPERM: i64 = -1;
pub const LIST_EIO: i64 = -5;
const ENOENT: i64 = -2;
const EINVAL: i64 = -22;
const EBADMSG: i64 = -74;
const MAX_READ: usize = 1 << 20;
const ANY: u64 = u64::MAX;

/// One bundle as the kernel lists it: the name field, the root, the body.
#[derive(Clone)]
pub struct Shelved {
    pub name: [u8; 32],
    pub root: [u8; 32],
    pub body: Vec<u8>,
    pub refused: bool,
}

thread_local! {
    static SHELF: RefCell<Vec<Shelved>> = const { RefCell::new(Vec::new()) };
    static LIST_FAULT: Cell<Option<i64>> = const { Cell::new(None) };
    static READ_FAULT: Cell<(u64, i64, usize)> = const { Cell::new((ANY, 0, 0)) };
    static READS: Cell<usize> = const { Cell::new(0) };
}

/// The bundles this thread lists, in index order.
pub fn set_toolchains(bundles: Vec<Shelved>) {
    SHELF.with(|s| *s.borrow_mut() = bundles);
}

/// Bundle `index` refused from now, as a chunk failing its hash does.
pub fn refuse_toolchain(index: usize) {
    SHELF.with(|s| s.borrow_mut().get_mut(index).map(|b| b.refused = true));
}

/// The next list call answers `errno`, once.
pub fn fail_next_list(errno: i64) {
    LIST_FAULT.with(|f| f.set(Some(errno)));
}

/// The next `times` read calls answer `errno`.
pub fn fail_reads(errno: i64, times: usize) {
    fail_reads_of(ANY, errno, times);
}

/// The next `times` read calls of bundle `index` answer `errno`.
pub fn fail_reads_of(index: u64, errno: i64, times: usize) {
    READ_FAULT.with(|f| f.set((index, errno, times)));
}

/// How many read calls this thread made.
pub fn toolchain_reads() -> usize {
    READS.with(Cell::get)
}

pub fn mk_toolchain_list(index: u64, out: &mut [u8; TOOLCHAIN_ENTRY_LEN]) -> i64 {
    if let Some(e) = LIST_FAULT.with(Cell::take) {
        return e;
    }
    SHELF.with(|s| match usize::try_from(index).ok().and_then(|i| s.borrow().get(i).cloned()) {
        Some(b) => {
            out[..32].copy_from_slice(&b.name);
            out[32..64].copy_from_slice(&b.root);
            out[64..].copy_from_slice(&(b.body.len() as u64).to_le_bytes());
            0
        }
        None => ENOENT,
    })
}

pub fn mk_toolchain_read(index: u64, offset: u64, buf: &mut [u8]) -> i64 {
    READS.with(|r| r.set(r.get() + 1));
    let (of, errno, left) = READ_FAULT.with(Cell::get);
    if left > 0 && (of == ANY || of == index) {
        READ_FAULT.with(|f| f.set((of, errno, left - 1)));
        return errno;
    }
    if buf.is_empty() || buf.len() > MAX_READ {
        return EINVAL;
    }
    SHELF.with(|s| {
        let shelf = s.borrow();
        let Some(b) = usize::try_from(index).ok().and_then(|i| shelf.get(i)) else {
            return ENOENT;
        };
        if b.refused {
            return EBADMSG;
        }
        let at = usize::try_from(offset).unwrap_or(usize::MAX);
        match at.checked_add(buf.len()).and_then(|end| b.body.get(at..end)) {
            Some(src) => {
                buf.copy_from_slice(src);
                buf.len() as i64
            }
            None => EINVAL,
        }
    })
}
