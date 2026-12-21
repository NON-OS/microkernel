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

//! Asking for a grant and confirming it. The request is checked and a code
//! is written to the console with `end_unkept`, which reaches the console and
//! skips the log tail any AttestRead holder may read (dev_roots/consent.rs),
//! so only a person at the machine learns it. The confirmation is that code
//! typed back. A code that is not the one shown is refused, and said so.

use super::grant_rule::{after_grant, may_ask};
use super::pending::{arm, redeem, Asked, Held};
use super::table::{granted_digest, keep};
use crate::security::local_build;

/// Six digits: short to read and retype, one guess in a million.
const CODE_MODULUS: u32 = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GrantError {
    /// The trailer is not this machine tag on these bytes and this ceiling.
    NotLocalBuild,
    /// Not one capability, or not one the app may ask for.
    NotAskable,
    /// The entropy source would not answer, so no code can be drawn.
    NoCode,
    /// No request waits, or the answer is not the code the console showed.
    NotConfirmed,
    /// The table holds as many apps as it may.
    Full,
    /// Another request waits for the person, or a wrong code was typed
    /// and the wait it set has not ended (consent_throttle.rs).
    Busy,
    /// The requests of this boot not confirmed are spent; a restart clears it.
    Spent,
}

/// Ask that the app whose ELF hashes to `digest`, tagged by this machine for
/// `ceiling` with `trailer`, be granted `bit`. Grants nothing.
pub fn request(trailer: &[u8], digest: [u8; 32], ceiling: u64, bit: u64) -> Result<(), GrantError> {
    let root = local_build::root().ok_or(GrantError::NotLocalBuild)?;
    local_build::tag_admits(trailer, &digest, ceiling, &root).ok_or(GrantError::NotLocalBuild)?;
    if !may_ask(ceiling, bit) {
        return Err(GrantError::NotAskable);
    }
    let code =
        crate::crypto::rng::random_u32_secure().map_err(|_| GrantError::NoCode)? % CODE_MODULUS;
    arm(Asked { digest, ceiling, bit }, code, crate::time::timestamp_millis()).map_err(
        |h| match h {
            Held::Busy | Held::Wait => GrantError::Busy,
            Held::Spent => GrantError::Spent,
        },
    )?;
    let app = u64::from_be_bytes([
        digest[0], digest[1], digest[2], digest[3], digest[4], digest[5], digest[6], digest[7],
    ]);
    crate::sys::serial::println(b"");
    crate::sys::serial::println(b"  == A CAPABILITY IS ASKED FOR AN APP BUILT HERE ==");
    // The app and the bit are on the line of the code, so the person reads
    // what the code grants where they read the code.
    let mut c = crate::sys::serial::Line::new();
    c.str(b"  App ").hex(app).str(b", capability bit ").hex(bit);
    c.str(b": confirmation code ").dec(u64::from(code)).end_unkept();
    crate::sys::serial::println(b"  Type this code to grant it. Ignore it if you did not ask.");
    Ok(())
}

/// Grant what waits, when `answer` is the code the console showed: the bits
/// the app now holds beyond what it requires.
pub fn confirm(answer: u32) -> Result<u64, GrantError> {
    let Some(asked) = redeem(answer, crate::time::timestamp_millis()) else {
        crate::sys::serial::println(b"[DEV-GRANT] refused: not the code the console showed");
        return Err(GrantError::NotConfirmed);
    };
    let bits = after_grant(asked.ceiling, granted_digest(&asked.digest), asked.bit);
    if !keep(asked.digest, bits) {
        return Err(GrantError::Full);
    }
    crate::sys::serial::println(b"[DEV-GRANT] granted at the console");
    Ok(bits)
}
