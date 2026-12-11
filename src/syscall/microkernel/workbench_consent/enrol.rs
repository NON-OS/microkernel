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

//! The enrol ask of the store and its collection: a release root folded by
//! the kernel from the trailer of the app at slot 0, so the caps the strip
//! shows are the caps folded there and never a field taken on trust.

use super::super::errnos::{ERRNO_AGAIN, ERRNO_FAULT, ERRNO_INVAL, ERRNO_PERM};
use super::errno::{asked, errno};
use super::publish::{app_from, read};
use super::roots::{kept, release_errno};
use crate::security::dev_roots::{check_release, fold, refused_early, restored, SEALED_LEN};
use crate::security::local_build::rules::LOCAL_CEILING;
use crate::security::workbench::ask::{self, Widening, MAX_APP};
use nonos_attest_path::LEN_V5;

/// The record at ASK_ENROL: the measurement of the app, its caps and the
/// release (both little-endian), and its v5 trailer at slot 0.
pub const ENROL_LEN: usize = 32 + 8 + 8 + LEN_V5;

fn word(raw: &[u8]) -> u64 {
    let mut w = [0u8; 8];
    w.copy_from_slice(&raw[..8]);
    u64::from_le_bytes(w)
}

/// ASK_ENROL: the release at `rec`, for the app named at `name`. EAGAIN
/// until the keyring has handed in the kept list this boot (op 14), the
/// first such refusal of the boot recorded.
/// Caps past the local ceiling are refused with EPERM before anything is
/// shown, a table holding all the release roots it may with EBUSY.
pub(super) fn ask_enrol(asker: u32, rec: u64, name: u64, name_len: u64) -> i64 {
    if !restored() {
        refused_early();
        return ERRNO_AGAIN;
    }
    let mut app = [0u8; MAX_APP];
    let n = match app_from(name, name_len, &mut app) {
        Ok(n) => n,
        Err(e) => return e,
    };
    let raw = match read::<ENROL_LEN>(rec) {
        Ok(r) => r,
        Err(e) => return e,
    };
    let mut measurement = [0u8; 32];
    measurement.copy_from_slice(&raw[..32]);
    let (caps, release) = (word(&raw[32..40]), word(&raw[40..48]));
    if caps & !LOCAL_CEILING != 0 {
        return ERRNO_PERM;
    }
    let (slot, root) = fold(&measurement, caps, &raw[48..]);
    let Some(root) = root else {
        return ERRNO_INVAL;
    };
    if let Err(e) = check_release(slot, caps, &root) {
        return release_errno(e);
    }
    asked(ask::ask(asker, Widening::Enrol { release, root, caps }, &app[..n]))
}

/// APPLY_ENROL: collect `ticket`; once enrolled, the sealed list of release
/// roots is written to `out` (SEALED_LEN bytes) and 1 returned, or 0 when
/// this machine cannot seal one and the roots last this boot.
pub(super) fn apply_enrol(asker: u32, ticket: u64, out: u64) -> i64 {
    if out == 0 || crate::usercopy::validate_user_write(out, SEALED_LEN).is_err() {
        return ERRNO_FAULT;
    }
    match ask::apply_enrol(asker, ticket) {
        Ok(_) => kept(out),
        Err(e) => errno(e),
    }
}
