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

//! `MkSendConsentAsk(digest_ptr)` and `MkSendConsentRedeem(digest_ptr,
//! code)`: the yes of the person, on the console, before a receipt leaves the
//! machine (security::send_consent). The ask arms a code the kernel shows
//! only on the console; the redeem is one try at it for that digest. The
//! approval it makes is taken by the send path, not by the caller:
//! `MkSendConsentTake(digest_ptr, sender)`, from the capsule that carries the
//! bytes off the machine, once, for the digest it computed of them and the
//! pid that handed them to it. The approval is the asking process's: a
//! redeem by another is refused, and so is a take for another sender. Ask and
//! redeem need AttestRead, as the quote of the receipt; take needs Network, as
//! only a capsule that can send has a use for it. ERRNO_INVAL for a null digest,
//! ERRNO_FAULT for one the caller cannot be read from, ERRNO_AGAIN when the
//! generator will not answer, ERRNO_PERM for a wrong code or no ask open.
//! An ask after a wrong code waits, and a boot asks without an approval
//! are capped (security/consent_throttle.rs): ERRNO_BUSY while the
//! wait runs, ERRNO_ACCES once the cap is spent.

use super::errnos::{ERRNO_ACCES, ERRNO_AGAIN, ERRNO_BUSY, ERRNO_FAULT, ERRNO_INVAL, ERRNO_PERM};
use crate::security::send_consent::{ask, redeem, take, AskRefused, Digest};

fn digest(ptr: u64) -> Result<Digest, i64> {
    if ptr == 0 {
        return Err(ERRNO_INVAL);
    }
    let mut d = [0u8; 32];
    crate::usercopy::copy_from_user(ptr, &mut d).map_err(|_| ERRNO_FAULT)?;
    Ok(d)
}

/// The process asking or redeeming; 0, which no process is, for none.
fn caller() -> u32 {
    crate::process::current_pid().unwrap_or(0)
}

pub fn sys_send_consent_ask(digest_ptr: u64) -> i64 {
    match digest(digest_ptr) {
        Ok(d) => match ask(d, caller()) {
            Ok(()) => 0,
            Err(AskRefused::NoEntropy) => ERRNO_AGAIN,
            Err(AskRefused::Wait) => ERRNO_BUSY,
            Err(AskRefused::Spent) => ERRNO_ACCES,
        },
        Err(e) => e,
    }
}

pub fn sys_send_consent_redeem(digest_ptr: u64, code: u64) -> i64 {
    let Ok(answer) = u32::try_from(code) else {
        return ERRNO_INVAL;
    };
    match digest(digest_ptr) {
        Ok(d) if redeem(d, answer, caller()) => 0,
        Ok(_) => ERRNO_PERM,
        Err(e) => e,
    }
}

pub fn sys_send_consent_take(digest_ptr: u64, sender: u64) -> i64 {
    let Ok(sender) = u32::try_from(sender) else {
        return ERRNO_INVAL;
    };
    match digest(digest_ptr) {
        Ok(_) if sender == 0 => ERRNO_PERM,
        Ok(d) if take(d, sender) => 0,
        Ok(_) => ERRNO_PERM,
        Err(e) => e,
    }
}
