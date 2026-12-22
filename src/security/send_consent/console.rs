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

//! The trusted path for the consent of a send: the code is written by the kernel
//! to the console alone (`end_unkept`, never into the tail MkLogTail hands
//! back), as dev_roots/consent.rs writes those of an enrolment. A capsule can ask,
//! but cannot learn the code, so only somebody looking at the machine can
//! answer it.

use spin::Mutex;

use super::rule::{Consent, Digest, Pid};
use crate::security::consent_throttle::{Refused, Throttle};

/// Six digits: short to retype, a millionth a guess, one guess an ask.
const MODULUS: u32 = 1_000_000;

/// The ask, its approval and the throttle on asks, under one lock so a
/// redeem outcome and the wait it sets cannot be separated. This
/// throttle is the send consent; dev_grants keeps another.
static STATE: Mutex<(Consent, Throttle)> = Mutex::new((Consent::new(), Throttle::new()));

/// Why no code was armed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AskRefused {
    /// The generator would not answer; no fixed code stands in for one.
    NoEntropy,
    /// A recent wrong code: asks wait until the throttle allows one.
    Wait,
    /// This boot asks without an approval are spent.
    Spent,
}

/// Arm a code for `digest`, asked by `pid`, and show it, with the first eight
/// bytes of the digest so the person can match it to what the asking program
/// shows.
pub fn ask(digest: Digest, pid: Pid) -> Result<(), AskRefused> {
    let code =
        crate::crypto::rng::random_u32_secure().map_err(|_| AskRefused::NoEntropy)? % MODULUS;
    {
        let mut state = STATE.lock();
        state.1.admit(crate::time::timestamp_millis()).map_err(|r| match r {
            Refused::Wait { .. } => AskRefused::Wait,
            Refused::Spent => AskRefused::Spent,
        })?;
        state.0.arm(digest, code, pid);
    }
    crate::sys::serial::println(b"");
    crate::sys::serial::println(b"  == A HARDWARE RECEIPT ASKS TO LEAVE THIS MACHINE ==");
    let mut head = [0u8; 8];
    head.copy_from_slice(&digest[..8]);
    crate::sys::serial::Line::new().str(b"  Receipt ").hex_lower(u64::from_be_bytes(head)).end();
    let mut l = crate::sys::serial::Line::new();
    l.str(b"  Confirmation code: ").dec(u64::from(code)).end_unkept();
    crate::sys::serial::println(
        b"  Type it into the program that asked to send it, once. Ignore it if you did not ask.",
    );
    crate::sys::serial::println(b"");
    Ok(())
}

/// One try by `pid` at its open ask; true when it approved `digest`. A wrong
/// try at an open ask makes the next ask wait (security/consent_throttle.rs);
/// a try by a process that did not ask changes nothing.
pub fn redeem(digest: Digest, answer: u32, pid: Pid) -> bool {
    let mut state = STATE.lock();
    if !state.0.is_open_for(pid) {
        return false;
    }
    let ok = state.0.redeem(digest, answer, pid);
    if ok {
        state.1.approved();
    } else {
        state.1.failed(crate::time::timestamp_millis());
    }
    ok
}

/// The check of the send path, once, for the digest approved and sent by
/// the process it was approved for.
pub fn take(digest: Digest, sender: Pid) -> bool {
    STATE.lock().0.take(digest, sender)
}
