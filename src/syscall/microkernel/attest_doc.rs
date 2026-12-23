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

//! `MkAttestDoc`: a signed statement of what this machine is running.
//!
//! Unlike `MkAttestStatus`, which reports what the bootloader recorded, this
//! produces a document a third party can check: the TPM signs the boot
//! measurements together with a digest of every capsule currently running,
//! under a challenge the asker chose.
//!
//! The challenge comes from the caller and is never generated here. A nonce
//! the machine picks for itself proves nothing to anybody else.

use spin::Mutex;

use super::errnos::{ERRNO_AGAIN, ERRNO_FAULT, ERRNO_NOMEM, ERRNO_PERM};
use crate::security::attest_doc::attest;
use crate::security::attest_doc::pace::{Pace, Shares};

/// Callers must supply exactly this many bytes of challenge. A short challenge
/// is refused rather than padded, because padding would let a caller narrow
/// the space an attacker has to precompute.
const CHALLENGE_LEN: usize = 32;

/// More than any document is long: its log at the most, and 64 KiB for its
/// fixed fields, quote and signature.
const DOC_MOST: u64 = crate::security::attest_doc::MAX_LOG as u64 + (64 << 10);

/// One bucket for every caller (NKA-2026-092), publish quotes included
/// (workbench_consent quote.rs). A refusal is not logged: a
/// line per refused call would cost the serial time the pace saves.
pub(super) static PACE: Mutex<Pace> = Mutex::new(Pace::new());

/// Each asking process's own share of PACE (pace.rs): one that keeps asking
/// leaves the rest of the machine's documents to the others.
static SHARES: Mutex<Shares<64>> = Mutex::new(Shares::new());

/// A document's turn for the calling process, from its share and the
/// machine's pace; the shares are always taken first, then the pace.
fn turn() -> bool {
    let Some(group) = crate::services::registry::caller_group() else { return false };
    let now = crate::sys::timer::uptime::uptime_ms();
    SHARES.lock().take(group, now, &mut PACE.lock())
}

pub fn sys_attest_doc(challenge_ptr: u64, out_ptr: u64, out_len: u64) -> i64 {
    let mut challenge = [0u8; CHALLENGE_LEN];
    if crate::usercopy::copy_from_user(challenge_ptr, &mut challenge).is_err() {
        return ERRNO_FAULT;
    }

    // A buffer that cannot take a document spends no turn: checked as far as
    // the largest document reaches, its log and the quote and signature after it.
    let reach = out_len.min(DOC_MOST) as usize;
    if crate::usercopy::validate_user_write(out_ptr, reach).is_err() {
        return ERRNO_FAULT;
    }
    if !turn() {
        return ERRNO_AGAIN;
    }
    let doc = match attest(&challenge) {
        Ok(doc) => doc,
        // The reason is on the console, not in the errno: a caller that could
        // distinguish "no TPM" from "registry incomplete" learns about the
        // the state of the machine without being entitled to an attestation of it.
        Err(e) => {
            let mut l = crate::sys::serial::Line::new();
            l.str(b"[ATTEST] refused: ").str(e.as_str().as_bytes()).end();
            return ERRNO_PERM;
        }
    };

    let encoded = doc.encode();
    if encoded.len() as u64 > out_len {
        // The length is not returned on overflow. A caller sizing a buffer
        // should ask with a large one and read the returned length, rather
        // than probing to learn how much the machine is running.
        return ERRNO_NOMEM;
    }
    if crate::usercopy::write_user_bytes(out_ptr, &encoded).is_err() {
        return ERRNO_FAULT;
    }
    encoded.len() as i64
}
