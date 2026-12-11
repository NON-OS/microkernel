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
//! from Settings, and restore the sealed list once a boot. Each change hands
//! back the new sealed list for its caller to keep.

use super::super::errnos::{
    ERRNO_ACCES, ERRNO_ALREADY, ERRNO_BUSY, ERRNO_EXIST, ERRNO_FAULT, ERRNO_INVAL, ERRNO_IO,
    ERRNO_NODEV, ERRNO_NOENT, ERRNO_PERM,
};
use super::publish::read;
use crate::security::dev_roots::{
    remove_release, restore_list, sealed_list, ReleaseError, ReleaseRefusal, SEALED_LEN,
};

pub(super) fn release_errno(e: ReleaseError) -> i64 {
    match e {
        ReleaseError::Rule(ReleaseRefusal::BeyondCeiling) => ERRNO_PERM,
        ReleaseError::Rule(ReleaseRefusal::Full) => ERRNO_BUSY,
        ReleaseError::Rule(ReleaseRefusal::Taken) => ERRNO_EXIST,
        ReleaseError::Rule(ReleaseRefusal::NotAppSlot | ReleaseRefusal::EmptyRoot) => ERRNO_INVAL,
        ReleaseError::RegistryIncomplete => ERRNO_IO,
        ReleaseError::NoKey => ERRNO_NODEV,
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
/// code is asked: the person is in Settings, its one caller.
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

/// RESTORE_ROOTS: the sealed list at `list` enrolled again, all or none;
/// how many. EACCES, recorded, for a list that fails its check.
pub(super) fn restore_roots(list: u64) -> i64 {
    match read::<SEALED_LEN>(list) {
        Ok(l) => restore_list(&l).map_or_else(release_errno, |n| n as i64),
        Err(e) => e,
    }
}
