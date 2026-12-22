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

//! The yes of the person, on the console, before something leaves the machine:
//! ask with its digest, and the kernel shows a code only on the console;
//! redeem with the code the person typed. The approval is the kernel to
//! take at the send, those of never the caller. Needs AttestRead.

use crate::syscall::{
    call_raw, N_MK_SEND_CONSENT_ASK, N_MK_SEND_CONSENT_REDEEM, N_MK_SEND_CONSENT_TAKE,
};

/// 0 once the code is on the console; -11 (EAGAIN) when the kernel
/// generator will not answer; -16 (EBUSY) while the wait after a wrong code
/// runs (1 s, doubling to an hour); -13 (EACCES) once this boot asks
/// without an approval are spent.
pub fn mk_send_consent_ask(digest: &[u8; 32]) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_SEND_CONSENT_ASK, [digest.as_ptr() as u64, 0, 0, 0, 0, 0]) }
}

/// 0 when `code` matches the open ask for `digest`; -1 (EPERM) otherwise,
/// and the ask is closed either way.
pub fn mk_send_consent_redeem(digest: &[u8; 32], code: u32) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe {
        call_raw(N_MK_SEND_CONSENT_REDEEM, [digest.as_ptr() as u64, u64::from(code), 0, 0, 0, 0])
    }
}

/// The call of the send path, from the capsule carrying `digest` bytes off the
/// machine that `sender` handed it: 0 once, for the digest the person
/// approved on the ask of `sender`; -1 (EPERM) otherwise. Needs Network.
pub fn mk_send_consent_take(digest: &[u8; 32], sender: u32) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe {
        call_raw(N_MK_SEND_CONSENT_TAKE, [digest.as_ptr() as u64, u64::from(sender), 0, 0, 0, 0])
    }
}
