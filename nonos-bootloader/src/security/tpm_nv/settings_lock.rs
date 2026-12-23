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

//! PCR 12 as the lock on the settings key (settings_mac.rs): open at zero,
//! closed by any extend. The seal is given only while it is open, so on a
//! TPM with no SHA-256 bank, where the policy would bind nothing, there is
//! none. Before the hand-off the lock is read back, and a firmware that did
//! not extend it is passed by with the command itself. Pure.

extern crate alloc;
use alloc::vec::Vec;

use super::pair::TPM_ALG_SHA256;
use super::submit::{send, Submit};
use super::wire::{
    auth_area, checked, frame, u32_at, TPM_RS_PW, TPM_ST_NO_SESSIONS, TPM_ST_SESSIONS,
};

const TPM_CC_PCR_READ: u32 = 0x0000_017E;
const TPM_CC_PCR_EXTEND: u32 = 0x0000_0182;
const PCR: u32 = 12;
/// PCR 12 alone, SHA-256 bank.
const SELECTION: [u8; 10] = [0, 0, 0, 1, 0x00, 0x0B, 3, 0x00, 0x10, 0x00];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    /// PCR 12 is at zero: the settings key can be made.
    Open,
    Closed,
    /// No SHA-256 bank, or no answer: no settings key was ever made here.
    Unknown,
}

pub fn lock_state(submit: &mut impl Submit) -> Lock {
    let value = send(submit, &frame(TPM_ST_NO_SESSIONS, TPM_CC_PCR_READ, &SELECTION))
        .and_then(|(r, n)| parse(&r, n));
    match value {
        Some(v) if v == [0; 32] => Lock::Open,
        Some(_) => Lock::Closed,
        None => Lock::Unknown,
    }
}

/// The selection read back must be the one asked for, then one digest.
fn parse(resp: &[u8], n: usize) -> Option<[u8; 32]> {
    let r = checked(resp, n)?;
    if r.get(14..24)? != SELECTION || u32_at(r, 24)? != 1 || r.get(28..30)? != [0, 32] {
        return None;
    }
    r.get(30..62)?.try_into().ok()
}

pub fn extend(digest: &[u8; 32]) -> Vec<u8> {
    let mut body = Vec::with_capacity(4 + 13 + 6 + 32);
    body.extend_from_slice(&PCR.to_be_bytes());
    auth_area(&mut body, TPM_RS_PW);
    body.extend_from_slice(&1u32.to_be_bytes());
    body.extend_from_slice(&TPM_ALG_SHA256.to_be_bytes());
    body.extend_from_slice(digest);
    frame(TPM_ST_SESSIONS, TPM_CC_PCR_EXTEND, &body)
}

/// Close the lock with `digest`, and read it back. Only a lock known to be
/// open is extended: one that gives no answer may be closed already, and a
/// second extend would leave PCR 12 at a value nobody expects. It is asked
/// once more.
pub fn close(submit: &mut impl Submit, digest: &[u8; 32]) -> Lock {
    let state = settled(submit);
    if state != Lock::Open {
        return state;
    }
    let _ = send(submit, &extend(digest));
    settled(submit)
}

fn settled(submit: &mut impl Submit) -> Lock {
    match lock_state(submit) {
        Lock::Unknown => lock_state(submit),
        state => state,
    }
}
