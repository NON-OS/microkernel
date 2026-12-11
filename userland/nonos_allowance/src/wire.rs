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

//! The allowance ops on the wire of the keyring.
//!
//! Every request starts with the pid of the caller, which the keyring holds to
//! the pid the kernel stamped. Integers are little-endian. A frame with a
//! byte past its last field, or short of one, is refused. Replies carry a
//! status (0, or a negative errno below) and, on success, the body here.
//!
//! | op | caller | request after pid | reply body |
//! |---|---|---|---|
//! | 50 ALLOW | a wallet | agent [32], key u32, chain u64, max_fee u128, limit u128, count u8, recipient [20] x count | none |
//! | 51 SPEND | no one yet: a forge capsule under a name init reserves | agent [32], then the frame of OP_SIGN_TX from its chain id on | the signed transaction |
//! | 52 REFUSED | a wallet | from u32 | count u8, then per refusal: number u32, agent [32], recipient [20], amount u128, why u8 |
//!
//! SPEND names no key: the agent pays from the key its allowance names, and
//! only if what it asks to sign is a NOX transfer its allowance covers, on
//! the chain it names, with a fee no higher than its ceiling.

use alloc::vec::Vec;

use crate::log::{Log, Refused};
use crate::table::{Allowance, Refusal};

pub const OP_ALLOW: u16 = 50;
pub const OP_SPEND: u16 = 51;
pub const OP_REFUSED: u16 = 52;
/// Every allowance op.
pub const OPS: [u16; 3] = [OP_ALLOW, OP_SPEND, OP_REFUSED];

pub const OK: i32 = 0;
pub const E_NOENT: i32 = -2;
pub const E_ACCES: i32 = -13;
pub const E_INVAL: i32 = -22;
pub const E_NOSPC: i32 = -28;
pub const E_DQUOT: i32 = -122;

/// The status a refusal is answered with.
pub fn status(r: Refusal) -> i32 {
    match r {
        Refusal::NoAllowance => E_NOENT,
        Refusal::Recipient => E_ACCES,
        Refusal::OverLimit => E_DQUOT,
        Refusal::NotTransfer | Refusal::Recipients | Refusal::Chain | Refusal::Fee => E_INVAL,
        Refusal::Full => E_NOSPC,
    }
}

/// The caller pid and the rest of the frame.
pub fn caller(p: &[u8]) -> Option<(u32, &[u8])> {
    let (pid, rest) = p.split_first_chunk::<4>()?;
    Some((u32::from_le_bytes(*pid), rest))
}

/// The allowance ALLOW sets, for the owner `owner_pid` that asked.
pub fn parse_allow(b: &[u8], owner_pid: u32) -> Option<Allowance> {
    let (agent, b) = b.split_first_chunk::<32>()?;
    let (key, b) = b.split_first_chunk::<4>()?;
    let (chain, b) = b.split_first_chunk::<8>()?;
    let (max_fee, b) = b.split_first_chunk::<16>()?;
    let (limit, b) = b.split_first_chunk::<16>()?;
    let (count, b) = b.split_first()?;
    if b.len() != usize::from(*count) * 20 {
        return None;
    }
    let recipients = b
        .chunks_exact(20)
        .map(|c| {
            let mut r = [0u8; 20];
            r.copy_from_slice(c);
            r
        })
        .collect();
    Some(Allowance {
        agent: *agent,
        key: u32::from_le_bytes(*key),
        owner_pid,
        chain: u64::from_le_bytes(*chain),
        max_fee: u128::from_le_bytes(*max_fee),
        limit: u128::from_le_bytes(*limit),
        spent: 0,
        recipients,
    })
}

/// SPEND agent and its transaction frame.
pub fn parse_spend(b: &[u8]) -> Option<([u8; 32], &[u8])> {
    let (agent, tx) = b.split_first_chunk::<32>()?;
    Some((*agent, tx))
}

/// The first number of REFUSED wanted.
pub fn parse_refused(b: &[u8]) -> Option<u32> {
    b.try_into().ok().map(u32::from_le_bytes)
}

/// REFUSED reply: every kept refusal numbered `from` or later.
pub fn put_refused(log: &Log, from: u32) -> Vec<u8> {
    let wanted: Vec<&Refused> = log.iter().filter(|r| r.number >= from).collect();
    let mut out = Vec::with_capacity(1 + wanted.len() * ENTRY);
    // The log keeps at most 64, which a u8 count always holds.
    out.push(wanted.len() as u8);
    for r in wanted {
        out.extend_from_slice(&r.number.to_le_bytes());
        out.extend_from_slice(&r.agent);
        out.extend_from_slice(&r.recipient);
        out.extend_from_slice(&r.amount.to_le_bytes());
        out.push(r.why as u8);
    }
    out
}

const ENTRY: usize = 4 + 32 + 20 + 16 + 1;
