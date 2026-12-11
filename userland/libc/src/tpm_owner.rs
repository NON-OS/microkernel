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

//! The TPM owner and lockout authorisations (`MkTpmOwner`, interim, until
//! the TPM service exists). STATE reports them; SEAL, which only the kernel
//! own disk installers on a live boot may call, sets both to values nobody
//! keeps, once, after the person said yes.

use crate::syscall::{call_raw, N_MK_TPM_OWNER};

/// The consent flag SEAL requires: pass it only from the answer to the
/// installer question. Any other value is refused with EINVAL.
pub const TPM_OWNER_CONSENT: u64 = 0x4E4F_4E4F_5345_414C;

/// STATE bits: the owner authorisation is set.
pub const TPM_OWNER_AUTH_SET: u64 = 1 << 0;
/// STATE bits: the lockout authorisation is set.
pub const TPM_LOCKOUT_AUTH_SET: u64 = 1 << 1;
/// STATE bits: the rollback floor pair exists and is that of the loader.
pub const TPM_FLOOR_PAIR_OURS: u64 = 1 << 2;

/// The STATE word, or a negative errno.
pub fn mk_tpm_owner_state() -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_TPM_OWNER, [0, 0, 0, 0, 0, 0]) }
}

/// SEAL with `consent`. The result is 0 or a negative errno; the second
/// value holds the steps SEAL did, which matter when it stopped part way.
pub fn mk_tpm_owner_seal(consent: u64) -> (i64, u64) {
    let mut done = 0u64;
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    let r = unsafe { call_raw(N_MK_TPM_OWNER, [1, consent, &mut done as *mut u64 as u64, 0, 0, 0]) };
    (r, done)
}
