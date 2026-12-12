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

//! What the person does with release roots outside the strip: remove one
//! from Settings; and the kept list the keyring has the shell write to the
//! disk, read after each change and restored once a boot.

use super::super::errnos::{
    ERRNO_ACCES, ERRNO_ALREADY, ERRNO_BUSY, ERRNO_EXIST, ERRNO_FAULT, ERRNO_INVAL, ERRNO_IO,
    ERRNO_NOENT, ERRNO_PERM,
};
use super::publish::read;
use crate::security::dev_roots::release_rule::{MAX_RELEASE, MAX_ROOTS};
use crate::security::dev_roots::sealed_rule::ENTRY_LEN;
use crate::security::dev_roots::{
    latest_since, remove_release, restore_list, sealed_list, Given, Latest, ReleaseError,
    ReleaseRefusal, SEALED_LEN,
};

/// What READ_SEALED writes: the sealed list, then its generation little-endian.
pub const KEPT_LEN: usize = SEALED_LEN + 8;

pub(super) fn release_errno(e: ReleaseError) -> i64 {
    match e {
        ReleaseError::Rule(ReleaseRefusal::BeyondCeiling) => ERRNO_PERM,
        ReleaseError::Rule(ReleaseRefusal::Full) => ERRNO_BUSY,
        ReleaseError::Rule(ReleaseRefusal::Taken) => ERRNO_EXIST,
        ReleaseError::Rule(ReleaseRefusal::NotAppSlot | ReleaseRefusal::EmptyRoot) => ERRNO_INVAL,
        ReleaseError::RegistryIncomplete | ReleaseError::KeyFailed => ERRNO_IO,
        ReleaseError::Refused => ERRNO_ACCES,
        ReleaseError::Again => ERRNO_ALREADY,
    }
}

/// The sealed list written to `out`: 1, or 0 when nothing can be sealed.
pub(super) fn kept(out: u64) -> i64 {
    let Some(list) = sealed_list() else {
        return 0;
    };
    match crate::usercopy::copy_to_user(out, &list) {
        Ok(()) => 1,
        Err(_) => ERRNO_FAULT,
    }
}

/// REMOVE_ROOT: the release root at `root` removed, and recorded; then as
/// `kept` into `out`. ENOENT when no release holds it. Narrowing, so no
/// code is asked: Settings is its one caller. The next boot restores the
/// root from any list on the disk that holds it: an older copy put back, or
/// this list not yet persisted (a boot that keeps nothing, a failed write,
/// a restarted shell or keyring, power lost); adr/0005, question 6.
pub(super) fn remove_root(asker: u32, root: u64, out: u64) -> i64 {
    if out == 0 || crate::usercopy::validate_user_write(out, SEALED_LEN).is_err() {
        return ERRNO_FAULT;
    }
    let root = match read::<32>(root) {
        Ok(r) => r,
        Err(e) => return e,
    };
    match remove_release(&root, asker) {
        Some(_) => kept(out),
        None => ERRNO_NOENT,
    }
}

/// The most bytes op 14 looks at: a sealed list as long as one for every
/// root the table holds. A `len` past it is refused, nothing copied.
const KEPT_MAX: usize = SEALED_LEN + (MAX_ROOTS - MAX_RELEASE) * ENTRY_LEN;

/// RESTORE_ROOTS: the kept list at `list`, `len` bytes as the shell kept
/// them, enrolled again, all or none; `list` and `len` both 0 when there
/// is no file. How many. A `len` past KEPT_MAX is refused with nothing
/// read; any other length than a sealed list is checked as readable and
/// refused unread. Both are recorded as a list that fails its check:
/// EACCES, and the call still opens enrolment. EIO, enrolment and seals
/// shut for the boot, when the TPM fails to derive the key. EALREADY after
/// the first call of the boot.
pub(super) fn restore_roots(list: u64, len: u64) -> i64 {
    let given = match (list, len) {
        (0, 0) => Given::None,
        (_, n) if n > KEPT_MAX as u64 => Given::Misshapen,
        (_, n) if n == SEALED_LEN as u64 => match read::<SEALED_LEN>(list) {
            Ok(l) => Given::List(l),
            Err(e) => return e,
        },
        (_, n) => match crate::usercopy::validate_user_read(list, n as usize) {
            Ok(_) if list != 0 => Given::Misshapen,
            _ => return ERRNO_FAULT,
        },
    };
    restore_list(given).map_or_else(release_errno, |n| n as i64)
}

/// READ_SEALED: 0 when nothing was sealed since generation `written`, and
/// nothing is copied; otherwise the newer list and its generation
/// (KEPT_LEN bytes) written to `out`, and 1.
pub(super) fn read_sealed(written: u64, out: u64) -> i64 {
    if out == 0 || crate::usercopy::validate_user_write(out, KEPT_LEN).is_err() {
        return ERRNO_FAULT;
    }
    let Latest::Newer(list, generation) = latest_since(written) else {
        return 0;
    };
    let mut kept = [0u8; KEPT_LEN];
    kept[..SEALED_LEN].copy_from_slice(&list);
    kept[SEALED_LEN..].copy_from_slice(&generation.to_le_bytes());
    match crate::usercopy::copy_to_user(out, &kept) {
        Ok(()) => 1,
        Err(_) => ERRNO_FAULT,
    }
}
