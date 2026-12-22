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

//! The two kernel calls, their answers read as what vfs does next. Only
//! the vfs the kernel spawned and marked may make them (adr/0024, marks).

use nonos_libc::toolchain::{mk_toolchain_list, mk_toolchain_read, TOOLCHAIN_ENTRY_LEN};

const EPERM: i64 = -1;
const ENOENT: i64 = -2;
const EAGAIN: i64 = -11;
const EBADMSG: i64 = -74;

/// Reads of one range while the kernel answers EAGAIN: an installer holds
/// the claim on the hashes of the bundle, and vfs serves every client from
/// one thread, so it never waits on the claim for long.
const TRIES: usize = 3;

/// Why a call gave no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fault {
    /// Past the last bundle.
    Past,
    /// vfs holds no mark: no toolchain is served this boot.
    Denied,
    /// A chunk failed its hash, or the root its record: the kernel refuses
    /// the bundle for the boot.
    Refused,
    /// The hashes are being read by another caller: ask again later.
    Busy,
    /// A failed disk read, or an answer no kernel gives: ask again later.
    Io,
}

/// The answer of MkToolchainList for `index`.
pub(super) fn list(index: usize) -> Result<[u8; TOOLCHAIN_ENTRY_LEN], Fault> {
    let index = u64::try_from(index).map_err(|_| Fault::Io)?;
    let mut out = [0u8; TOOLCHAIN_ENTRY_LEN];
    match mk_toolchain_list(index, &mut out) {
        0 => Ok(out),
        ENOENT => Err(Fault::Past),
        EPERM => Err(Fault::Denied),
        _ => Err(Fault::Io),
    }
}

/// `buf` filled from `offset` of the body of bundle `index`, at most 1 MiB,
/// each byte checked by the kernel against its chunk hash. A short answer
/// is no answer.
pub(super) fn read(index: usize, offset: u64, buf: &mut [u8]) -> Result<(), Fault> {
    if buf.is_empty() {
        return Ok(());
    }
    let index = u64::try_from(index).map_err(|_| Fault::Io)?;
    let want = i64::try_from(buf.len()).map_err(|_| Fault::Io)?;
    for _ in 0..TRIES {
        match mk_toolchain_read(index, offset, buf) {
            n if n == want => return Ok(()),
            EAGAIN => {}
            EBADMSG => return Err(Fault::Refused),
            _ => return Err(Fault::Io),
        }
    }
    Err(Fault::Busy)
}
