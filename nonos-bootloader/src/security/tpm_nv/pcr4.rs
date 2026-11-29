// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! `TPM2_PCR_Read` of PCR 4 in the SHA-256 bank (TPM 2.0 Part 3, 22.4): the
//! value the floor's approvals are bound to, logged at boot so the release
//! measures it per platform, and so a development boot shows what
//! `make dev-floor-approve` signs. Pure.

use alloc::vec::Vec;

use super::policy_digest::PCR_SELECTION;
use super::submit::{send, Submit};
use super::wire::{checked, frame, u32_at, TPM_ST_NO_SESSIONS};

const TPM_CC_PCR_READ: u32 = 0x0000_017E;

pub fn pcr_read() -> Vec<u8> {
    frame(TPM_ST_NO_SESSIONS, TPM_CC_PCR_READ, &PCR_SELECTION)
}

/// PCR 4 from a PCR_Read answer: the selection read back must be the one
/// asked for, then exactly one 32-byte digest.
pub fn parse_pcr4(resp: &[u8], n: usize) -> Option<[u8; 32]> {
    let r = checked(resp, n)?;
    /* updateCounter, then pcrSelectionOut, then the digests. */
    if r.get(14..24)? != PCR_SELECTION || u32_at(r, 24)? != 1 || r.get(28..30)? != [0, 32] {
        return None;
    }
    r.get(30..62)?.try_into().ok()
}

/// PCR 4 as the TPM holds it now.
pub fn pcr4_with(mut submit: impl Submit) -> Option<[u8; 32]> {
    let (r, n) = send(&mut submit, &pcr_read())?;
    parse_pcr4(&r, n)
}
