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

//! The MkBootFacts record: 32 bytes saying how this boot was let in. What
//! the loader's rollback record says (types/rollback_rule.rs), whether the
//! attestation registry is complete, and why the last attestation was
//! refused (attest_doc/reason.rs). Without an accepted record every
//! rollback field reads zero and the record status says why, so a reader
//! never takes a boot that reported nothing for one that reported itself
//! unprotected.
//!
//! | at | bytes | field |
//! |----|-------|-------|
//! | 0  | 2 | version, 1 |
//! | 2  | 2 | length, 32 |
//! | 4  | 1 | rollback state: 0 unprotected, 1 disk record alone, 2 TPM |
//! | 5  | 1 | scheme: 0 not reported, 1 Ed25519, 2 ML-DSA-65, 3 both |
//! | 6  | 1 | registry complete, 0 or 1 |
//! | 7  | 1 | last attestation: 0 a document made, 1 to 8 its refusal, 9 never tried |
//! | 8  | 8 | accepted rollback index |
//! | 16 | 8 | rollback floor |
//! | 24 | 1 | key class: 0 not reported, 1 release, 2 development |
//! | 25 | 1 | record status: 0 absent, 1 refused, 2 accepted |
//! | 26 | 6 | reserved, zero |

use super::rollback_rule::{RollbackFacts, RollbackRefusal};

pub const FACTS_VERSION: u16 = 1;
pub const FACTS_LEN: usize = 32;

pub const RECORD_ABSENT: u8 = 0;
pub const RECORD_REFUSED: u8 = 1;
pub const RECORD_ACCEPTED: u8 = 2;

pub fn encode(
    rollback: Option<Result<RollbackFacts, RollbackRefusal>>,
    complete: bool,
    reason: u8,
) -> [u8; FACTS_LEN] {
    let mut out = [0u8; FACTS_LEN];
    out[0..2].copy_from_slice(&FACTS_VERSION.to_le_bytes());
    out[2..4].copy_from_slice(&(FACTS_LEN as u16).to_le_bytes());
    out[6] = u8::from(complete);
    out[7] = reason;
    out[25] = match rollback {
        None => RECORD_ABSENT,
        Some(Err(_)) => RECORD_REFUSED,
        Some(Ok(_)) => RECORD_ACCEPTED,
    };
    if let Some(Ok(r)) = rollback {
        out[4] = r.state;
        out[5] = r.scheme;
        out[8..16].copy_from_slice(&r.index.to_le_bytes());
        out[16..24].copy_from_slice(&r.floor.to_le_bytes());
        out[24] = r.key_class;
    }
    out
}
