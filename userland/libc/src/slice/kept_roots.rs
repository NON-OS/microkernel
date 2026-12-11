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

//! The kept list of release roots, as the keyring hands it to the kernel
//! at start (`MkWorkbenchConsent` RESTORE_ROOTS, 14) and reads it back
//! after a change (READ_SEALED, 15). The list is sealed by the kernel under
//! a key only it derives; nothing here reads, checks or makes one, only
//! carries the bytes. The kernel answers only the process owning
//! `keyring`, and EPERMs everyone else.

use super::super::syscall::{call_raw, N_MK_WORKBENCH_CONSENT};

const RESTORE_ROOTS: u64 = 14;
const READ_SEALED: u64 = 15;

/// The sealed list: a head of 17 bytes, twelve entries of 81, and a seal
/// of 32 (the kernel SEALED_LEN, src/security/dev_roots/sealed.rs).
pub const KEPT_ROOTS_LEN: usize = 17 + 12 * 81 + 32;

/// What READ_SEALED writes: the list, then its generation little-endian.
pub const KEPT_READ_LEN: usize = KEPT_ROOTS_LEN + 8;

/// Hand the kernel the bytes kept on the disk, as they were read, or None
/// when there is no file. Once a boot: until this call the store may not
/// ask to enrol a release root. Ok holds how many roots were restored; Err
/// the negative errno: EACCES for bytes that are not a list that checks
/// (none of it is loaded), EALREADY after the first call of the boot.
pub fn mk_restore_release_roots(kept: Option<&[u8]>) -> Result<u64, i64> {
    let (ptr, len) = kept.map_or((0, 0), |k| (k.as_ptr() as u64, k.len() as u64));
    // SAFETY: `ptr` is 0 or the borrowed bytes, live and `len` long for
    // the call.
    match unsafe { call_raw(N_MK_WORKBENCH_CONSENT, [RESTORE_ROOTS, ptr, len, 0, 0, 0]) } {
        rc if rc < 0 => Err(rc),
        n => Ok(n as u64),
    }
}

/// The list sealed since generation `written`: Ok(None) when there is no
/// newer one and nothing was copied; Ok(Some(generation)) with the list in
/// `out[..KEPT_ROOTS_LEN]` and its generation after it.
pub fn mk_read_kept_roots(written: u64, out: &mut [u8; KEPT_READ_LEN]) -> Result<Option<u64>, i64> {
    let ptr = out.as_mut_ptr() as u64;
    // SAFETY: `ptr` is the borrowed buffer, live, writable and KEPT_READ_LEN
    // bytes long for the call.
    match unsafe { call_raw(N_MK_WORKBENCH_CONSENT, [READ_SEALED, written, ptr, 0, 0, 0]) } {
        0 => Ok(None),
        1 => Ok(Some(generation_of(out))),
        rc => Err(rc),
    }
}

/// The generation READ_SEALED wrote after the list.
pub fn generation_of(read: &[u8; KEPT_READ_LEN]) -> u64 {
    let mut g = [0u8; 8];
    g.copy_from_slice(&read[KEPT_ROOTS_LEN..]);
    u64::from_le_bytes(g)
}
