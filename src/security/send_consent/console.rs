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

use super::rule::{Consent, Digest};

/// Six digits: short to retype, a millionth a guess, one guess an ask.
const MODULUS: u32 = 1_000_000;

static CONSENT: Mutex<Consent> = Mutex::new(Consent::new());

/// The generator would not answer; no fixed code stands in for one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoEntropy;

/// Arm a code for `digest` and show it, with the first eight bytes of the digest
/// so the person can match it to what the asking program shows.
pub fn ask(digest: Digest) -> Result<(), NoEntropy> {
    let code = crate::crypto::rng::random_u32_secure().map_err(|_| NoEntropy)? % MODULUS;
    CONSENT.lock().arm(digest, code);
    crate::sys::serial::println(b"");
    crate::sys::serial::println(b"  == A HARDWARE RECEIPT ASKS TO LEAVE THIS MACHINE ==");
    let mut head = [0u8; 8];
    head.copy_from_slice(&digest[..8]);
    crate::sys::serial::Line::new().str(b"  Receipt ").hex_lower(u64::from_be_bytes(head)).end();
    let mut l = crate::sys::serial::Line::new();
    l.str(b"  Confirmation code: ").dec(u64::from(code)).end_unkept();
    crate::sys::serial::println(b"  Type it into the program that asked to send it, once. Ignore it if you did not ask.");
    crate::sys::serial::println(b"");
    Ok(())
}

/// One try at the open ask; true when it approved `digest`.
pub fn redeem(digest: Digest, answer: u32) -> bool {
    CONSENT.lock().redeem(digest, answer)
}

/// The check of the send path, once, for the digest approved.
pub fn take(digest: Digest) -> bool {
    CONSENT.lock().take(digest)
}
