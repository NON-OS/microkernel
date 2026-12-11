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
//! | 50 ALLOW | a wallet | agent [32], key u32, chain u64, max_fee u128, for_ms u64, limit u128, count u8, recipient [20] x count | none |
//! | 51 SPEND | no one yet: a forge capsule under a name init reserves | agent [32], then the frame of OP_SIGN_TX from its chain id on | the signed transaction |
//! | 52 REFUSED | a wallet | from u32 | count u8, then per refusal: number u32, agent [32], recipient [20], amount u128, why u8 |
//! | 53 REVOKE | the wallet that allowed it | agent [32] | none |
//!
//! SPEND names no key: the agent pays from the key its allowance names, and
//! only if what it asks to sign is a NOX transfer its allowance covers, on
//! the chain it names, with a fee no higher than its ceiling.

use crate::table::{Allowance, Refusal};

pub const OP_ALLOW: u16 = 50;
pub const OP_SPEND: u16 = 51;
pub const OP_REFUSED: u16 = 52;
pub const OP_REVOKE: u16 = 53;
/// Every allowance op.
pub const OPS: [u16; 4] = [OP_ALLOW, OP_SPEND, OP_REFUSED, OP_REVOKE];

pub const OK: i32 = 0;
pub const E_NOENT: i32 = -2;
pub const E_ACCES: i32 = -13;
pub const E_INVAL: i32 = -22;
pub const E_NOSPC: i32 = -28;
pub const E_DQUOT: i32 = -122;
pub const E_TIME: i32 = -62;

/// The status a refusal is answered with.
pub fn status(r: Refusal) -> i32 {
    match r {
        Refusal::NoAllowance => E_NOENT,
        Refusal::Recipient => E_ACCES,
        Refusal::OverLimit => E_DQUOT,
        Refusal::NotTransfer | Refusal::Recipients | Refusal::Chain | Refusal::Fee => E_INVAL,
        Refusal::Nothing => E_INVAL,
        Refusal::Expired => E_TIME,
        Refusal::Full => E_NOSPC,
    }
}

/// The caller pid and the rest of the frame.
pub fn caller(p: &[u8]) -> Option<(u32, &[u8])> {
    let (pid, rest) = p.split_first_chunk::<4>()?;
    Some((u32::from_le_bytes(*pid), rest))
}

/// The allowance ALLOW sets, for the owner `owner_pid` that asked at uptime
/// `now`: it expires `for_ms` later.
pub fn parse_allow(b: &[u8], owner_pid: u32, now: u64) -> Option<Allowance> {
    let (agent, b) = b.split_first_chunk::<32>()?;
    let (key, b) = b.split_first_chunk::<4>()?;
    let (chain, b) = b.split_first_chunk::<8>()?;
    let (max_fee, b) = b.split_first_chunk::<16>()?;
    let (for_ms, b) = b.split_first_chunk::<8>()?;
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
        fees: 0,
        expires: now.saturating_add(u64::from_le_bytes(*for_ms)),
        recipients,
    })
}

/// SPEND agent and its transaction frame.
pub fn parse_spend(b: &[u8]) -> Option<([u8; 32], &[u8])> {
    let (agent, tx) = b.split_first_chunk::<32>()?;
    Some((*agent, tx))
}

/// The agent of REVOKE.
pub fn parse_revoke(b: &[u8]) -> Option<[u8; 32]> {
    b.try_into().ok()
}

pub use crate::wire_refused::{parse_refused, put_refused};
