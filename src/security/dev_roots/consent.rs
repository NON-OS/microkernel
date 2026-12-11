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

//! Developer-root enrolment consent: `arm_challenge` draws a six-digit code
//! from the entropy source and prints it to the console only, skipping the
//! log tail, so approval needs someone at the machine.

use super::error::EnrolError;
use super::misses::{counted, open};
use super::pending::PENDING;

/// Six digits, so it is short enough to read off a screen and retype without
/// error, and long enough that one guess is worth a millionth.
const CHALLENGE_MODULUS: u32 = 1_000_000;

/// Begin an enrolment and show the user a code only the trusted path can
/// display.
///
/// This is the whole consent mechanism, and it rests on one property: the
/// challenge is written by the kernel straight to the console, which no
/// capsule can read. A capsule may ask to enrol a root, but it cannot learn
/// the number needed to complete it, so the confirmation can only come from
/// somebody looking at the machine.
///
/// The console is not all the serial path writes to: the standard and
/// desktop images keep every console byte in a tail that MkLogTail hands to
/// any AttestRead holder (sys/serial/tail.rs). So the line of the code goes out
/// by `end_unkept`, which reaches the console and skips the tail; the lines
/// around it carry nothing secret and are kept as any other.
///
/// Weaker designs put the decision in a window drawn by userspace. That only
/// moves the trust into whichever process draws the window, and a compromised
/// shell then approves silently on the behalf of the user.
/// `EntropyUnavailable` when the entropy source will not answer. A fallback
/// constant would be a code the caller can guess, and the caller is the one
/// asking to be approved. `Closed` once this boot has taken MAX_MISSES wrong
/// codes (misses.rs): nothing is armed or shown.
pub(super) fn arm_challenge(root: [u8; 32]) -> Result<u32, EnrolError> {
    let mut pending = PENDING.lock();
    if !open(pending.misses) {
        return Err(EnrolError::Closed);
    }
    let challenge = crate::crypto::rng::random_u32_secure()
        .map_err(|_| EnrolError::EntropyUnavailable)?
        % CHALLENGE_MODULUS;
    pending.arm(root, challenge);
    drop(pending);

    crate::sys::serial::println(b"");
    crate::sys::serial::println(b"  == DEVELOPER ROOT ENROLMENT REQUESTED ==");
    crate::sys::serial::println(b"  Software built on this machine wants permission to run here.");
    crate::sys::serial::println(b"  Anything proved under this root will be allowed to start.");
    let mut l = crate::sys::serial::Line::new();
    l.str(b"  Confirmation code: ").dec(challenge as u64).end_unkept();
    crate::sys::serial::println(b"  Type this code to approve. Ignore it if you did not ask.");
    crate::sys::serial::println(b"");
    Ok(challenge)
}

/// Complete an enrolment if `answer` matches the displayed code.
pub(super) fn redeem(answer: u32) -> Option<[u8; 32]> {
    let mut pending = PENDING.lock();
    let armed = pending.live;
    let root = pending.redeem(answer);
    // An answer to an armed code is right exactly when a root comes back;
    // a wrong one counts toward closing enrolment (misses.rs).
    if armed {
        pending.misses = counted(pending.misses, root.is_some());
    }
    root
}
