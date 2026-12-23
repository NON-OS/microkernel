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

//! `MkToolchainRead(bundle, offset, len, buf)`: `len` bytes of the body of
//! the bundle at index `bundle`, from `offset`, for a caller that may read
//! the bundles. Every byte answered passed the check of its chunk against
//! the hashes the baked root holds, read from the kept disk alone.

use alloc::vec::Vec;
use core::ops::Range;
use core::sync::atomic::AtomicBool;

use nonos_toolchain_bundle::Placed;

use super::list::listed;
use super::marks::reader;
use super::read_rule::{chunks, piece, range, CHUNK};
use super::say::say;
use super::serve::{chunk, hashes, shelf};
use super::told::answered;
use crate::syscall::microkernel::errnos::{
    ERRNO_AGAIN, ERRNO_FAULT, ERRNO_INVAL, ERRNO_IO, ERRNO_NOENT, ERRNO_NOMEM, ERRNO_PERM,
};
use crate::usercopy::{copy_to_user, validate_user_write};

const _: () = assert!(CHUNK == nonos_toolchain_bundle::CHUNK);

/// The first read this boot that answered, the first EIO and the first
/// EAGAIN: said once each, so a bundle listed but never served names its
/// errno, and a busy shelf does not spend the EIO line.
static TOLD_SERVED: AtomicBool = AtomicBool::new(false);
static TOLD_FAILED: AtomicBool = AtomicBool::new(false);
static TOLD_BUSY: AtomicBool = AtomicBool::new(false);

/// `len` with the bytes at `buf`; EPERM to a caller that may not read;
/// EIO while no list is read or a read of the disk fails, which may be
/// tried again; EBADMSG for a bundle refused for the boot; EAGAIN while
/// another caller reads the hashes of the bundle; ENOENT past the last
/// bundle; EINVAL for no bytes, more than 1 MiB, or a range that leaves
/// the body; EFAULT for a buffer not wholly writable. The buffer is
/// checked before anything is read, but a caller that unmaps it during
/// the call gets EFAULT with the buffer perhaps partly written.
pub fn sys_toolchain_read(index: u64, offset: u64, len: u64, buf: u64) -> i64 {
    let Some(pid) = crate::process::current_pid() else {
        return ERRNO_PERM;
    };
    if !reader(crate::hardware::broker::holder_of(pid)) {
        return ERRNO_PERM;
    }
    let Ok(bundles) = listed() else {
        return ERRNO_IO;
    };
    let found = usize::try_from(index).ok().and_then(|i| Some((i, bundles.get(i)?)));
    let Some((i, placed)) = found else {
        return ERRNO_NOENT;
    };
    let want = range(placed.record.body_len, offset, len);
    let (Some(want), Ok(n), Ok(done)) = (want, usize::try_from(len), i64::try_from(len)) else {
        return ERRNO_INVAL;
    };
    if validate_user_write(buf, n).is_err() {
        return ERRNO_FAULT;
    }
    let name = placed.record.name.as_str();
    match answer((bundles.len(), pid), (i, placed), &want, n) {
        Ok(bytes) if copy_to_user(buf, &bytes).is_ok() => {
            say(&TOLD_SERVED, &answered(name, None));
            done
        }
        Ok(_) => ERRNO_FAULT,
        Err(e) => {
            match e {
                ERRNO_IO => say(&TOLD_FAILED, &answered(name, Some(e))),
                ERRNO_AGAIN => say(&TOLD_BUSY, &answered(name, Some(e))),
                // EBADMSG has its line in serve.rs; the rest are caller errors.
                _ => {}
            }
            e
        }
    }
}

/// The checked bytes of `want`, chunk by chunk, shootdowns served between.
fn answer(
    (bundles, caller): (usize, u32),
    at: (usize, &Placed),
    want: &Range<u64>,
    n: usize,
) -> Result<Vec<u8>, i64> {
    let shelf = shelf(bundles);
    let hashes = hashes(shelf, at, caller)?;
    let mut out = Vec::new();
    out.try_reserve_exact(n).map_err(|_| ERRNO_NOMEM)?;
    out.resize(n, 0);
    for c in chunks(want) {
        crate::smp::serve_shootdowns();
        let p = piece(want, c).ok_or(ERRNO_IO)?;
        chunk(shelf, at, &hashes, &p, &mut out)?;
    }
    Ok(out)
}
