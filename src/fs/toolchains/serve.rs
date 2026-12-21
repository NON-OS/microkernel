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

//! The shelf of this boot (shelf.rs) under its lock, and the two steps of
//! `MkToolchainRead` that may need the disk: the chunk hashes of a bundle
//! and one chunk. The lock is never held across a read of the disk.

use alloc::sync::Arc;
use alloc::vec::Vec;

use nonos_toolchain_bundle::{Placed, HASH_LEN};
use spin::{Mutex, Once};

use super::book::Look;
use super::checked::Checked;
use super::claim::{claim, release};
use super::fetch::fetch;
use super::read_rule::Piece;
use super::shelf::{Found, Refused, Shelf};
use crate::syscall::microkernel::errnos::{ERRNO_AGAIN, ERRNO_BADMSG, ERRNO_IO};

/// The chunk hashes of a bundle, held for the boot once they matched.
pub(super) type Hashes = Arc<Vec<u8>>;

pub(super) static SHELF: Once<Mutex<Shelf<Hashes>>> = Once::new();

/// The shelf for the `bundles` of the list, which is held for the boot.
pub(super) fn shelf(bundles: usize) -> &'static Mutex<Shelf<Hashes>> {
    SHELF.call_once(|| Mutex::new(Shelf::new(bundles)))
}

/// The chunk hashes of bundle `i`: read on its first read, as many as its
/// baked body length makes, and held once they match its baked root. A
/// mismatch refuses the bundle for the boot (EBADMSG); a failed read is
/// EIO and may be tried again. One thread, \`caller\`, reads them at a
/// time: another asking meanwhile gets EAGAIN rather than a second buffer.
pub(super) fn hashes(
    shelf: &Mutex<Shelf<Hashes>>,
    (i, placed): (usize, &Placed),
    caller: u32,
) -> Result<Hashes, i64> {
    let r = &placed.record;
    let at = r.hashes_at().map_err(|_| ERRNO_IO)?;
    let len = r.chunk_count().checked_mul(HASH_LEN as u64).ok_or(ERRNO_IO)?;
    let run = at..at.checked_add(len).ok_or(ERRNO_IO)?;
    match claim(shelf, i, caller) {
        Look::Held(held) => return Ok(held),
        Look::Refused => return Err(ERRNO_BADMSG),
        Look::Reading(_) => return Err(ERRNO_AGAIN),
        Look::Unread => {}
    }
    let read = fetch(placed, &run).map_err(|e| release(shelf, i, caller, e))?;
    let matched = r.check_hashes(&read).is_ok().then(|| Arc::new(read));
    shelf.lock().settle_hashes(i, matched).map_err(|e| refused(placed, &e, "its chunk hashes"))
}

/// Piece `p` of bundle `i` into `answer`: from the cache, or read from
/// the disk, checked against `hashes` before the lock is taken, and held.
/// A failed check refuses the bundle for the boot (EBADMSG).
pub(super) fn chunk(
    shelf: &Mutex<Shelf<Hashes>>,
    (i, placed): (usize, &Placed),
    hashes: &Hashes,
    p: &Piece,
    answer: &mut [u8],
) -> Result<(), i64> {
    match shelf.lock().find(i, p.chunk) {
        Found::Hit(bytes) => return land(bytes, p, answer),
        Found::Refused => return Err(ERRNO_BADMSG),
        Found::Miss => {}
    }
    let r = &placed.record;
    let read = fetch(placed, &r.chunk_span(p.chunk).ok_or(ERRNO_IO)?)?;
    let checked = Checked::of(read, |bytes| r.check_chunk(hashes, p.chunk, bytes).is_ok());
    match shelf.lock().settle(i, p.chunk, checked) {
        Ok(bytes) => land(bytes, p, answer),
        Err(e) => Err(refused(placed, &e, "a chunk")),
    }
}

/// The bytes of `p` out of its checked chunk into the answer.
fn land(bytes: &[u8], p: &Piece, answer: &mut [u8]) -> Result<(), i64> {
    let src = bytes.get(p.from..p.to).ok_or(ERRNO_IO)?;
    let end = p.at.checked_add(src.len()).ok_or(ERRNO_IO)?;
    answer.get_mut(p.at..end).ok_or(ERRNO_IO)?.copy_from_slice(src);
    Ok(())
}

/// EBADMSG, the bundle refused for the boot, said once a bundle on the
/// serial line and the log.
fn refused(placed: &Placed, e: &Refused, what: &str) -> i64 {
    if e.first {
        let name = placed.record.name.as_str();
        let line = alloc::format!("[TOOLS] toolchain {name} refused for the boot: {what} failed");
        crate::sys::serial::println(line.as_bytes());
        crate::log::warn!("{}", line);
    }
    ERRNO_BADMSG
}
