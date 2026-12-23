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

//! `MkDevGrant(op, ...)`: `nonos dev grant`. Op 0, `(elf_ptr, elf_len,
//! trailer_ptr, ceiling, unit)`, asks for the capability `unit` (one of
//! dev_grants' units) for the app those bytes are,
//! tagged here for `ceiling` by the 72-byte trailer; the kernel writes a
//! code to the console and grants nothing. Op 1, `(answer)`, grants what
//! waits when the answer is that code, and returns the grants of the app;
//! only the Terminal answers, and from any other caller op 1 is EPERM and
//! the request waits on untouched (dev_grants/answer_rule.rs). Op 2,
//! `(elf_ptr, elf_len)`, returns what the app has been granted.

use crate::security::dev_grants::{confirm, from_terminal, granted_digest, request, GrantError};
use crate::syscall::microkernel::errnos::{
    ERRNO_ACCES, ERRNO_AGAIN, ERRNO_BUSY, ERRNO_FAULT, ERRNO_INVAL, ERRNO_NOSPC, ERRNO_PERM,
};

use super::local_image::digest_in;

const REQUEST: u64 = 0;
const CONFIRM: u64 = 1;
const QUERY: u64 = 2;
/// A local tag: magic, root and keyed tag (security/local_build/trailer.rs).
const TRAILER_LEN: usize = 72;

pub fn sys_dev_grant(op: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> i64 {
    // A program this machine built, a build script or a proc macro among
    // them, neither asks nor answers: a wrong answer clears the request a
    // person waits on and starts the throttle (ADR 0006, the proc macro page).
    if crate::process::current_is_local_build() {
        return ERRNO_PERM;
    }
    match op {
        REQUEST => ask(a1, a2, a3, a4, a5),
        // Read before the answer is, so another caller's answer neither
        // spends the request nor starts the throttle.
        CONFIRM if !from_terminal(crate::services::registry::caller_owns) => ERRNO_PERM,
        CONFIRM => match u32::try_from(a1) {
            Ok(answer) => confirm(answer).map_or_else(errno, |bits| bits as i64),
            Err(_) => ERRNO_INVAL,
        },
        QUERY => match digest_in(a1, a2) {
            Ok(digest) => granted_digest(&digest).cast_signed(),
            Err(e) => e,
        },
        _ => ERRNO_INVAL,
    }
}

fn ask(elf_ptr: u64, elf_len: u64, trailer_ptr: u64, ceiling: u64, bit: u64) -> i64 {
    let digest = match digest_in(elf_ptr, elf_len) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let mut trailer = [0u8; TRAILER_LEN];
    if crate::usercopy::copy_from_user(trailer_ptr, &mut trailer).is_err() {
        return ERRNO_FAULT;
    }
    request(&trailer, digest, ceiling, bit).map_or_else(errno, |()| 0)
}

fn errno(e: GrantError) -> i64 {
    match e {
        GrantError::NotLocalBuild => ERRNO_PERM,
        GrantError::NotAskable => ERRNO_INVAL,
        GrantError::NoCode => ERRNO_AGAIN,
        GrantError::NotConfirmed => ERRNO_ACCES,
        GrantError::Full => ERRNO_NOSPC,
        GrantError::Busy => ERRNO_BUSY,
        GrantError::Spent => ERRNO_ACCES,
    }
}
