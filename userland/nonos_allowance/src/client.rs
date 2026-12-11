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

//! The frames a caller sends for each allowance op, and the refusal list
//! it reads back: the other side of `wire`.

use alloc::vec::Vec;

use crate::log::Refused;
use crate::table::{Allowance, Refusal};

/// ALLOW, from the owner with pid `pid`, to last `for_ms` from when the
/// keyring reads it. Its `owner_pid`, `spent` and `expires` are the
/// keyring to set and are not sent.
pub fn allow(pid: u32, a: &Allowance, for_ms: u64) -> Vec<u8> {
    let mut out = pid.to_le_bytes().to_vec();
    out.extend_from_slice(&a.agent);
    out.extend_from_slice(&a.key.to_le_bytes());
    out.extend_from_slice(&a.chain.to_le_bytes());
    out.extend_from_slice(&a.max_fee.to_le_bytes());
    out.extend_from_slice(&for_ms.to_le_bytes());
    out.extend_from_slice(&a.limit.to_le_bytes());
    out.push(a.recipients.len() as u8);
    a.recipients.iter().for_each(|r| out.extend_from_slice(r));
    out
}

/// SPEND: `tx` is the frame of OP_SIGN_TX from its chain id on.
pub fn spend(pid: u32, agent: &[u8; 32], tx: &[u8]) -> Vec<u8> {
    [&pid.to_le_bytes()[..], agent, tx].concat()
}

/// REVOKE of `agent` allowance.
pub fn revoke(pid: u32, agent: &[u8; 32]) -> Vec<u8> {
    [&pid.to_le_bytes()[..], agent].concat()
}

/// REFUSED, for every refusal numbered `from` or later.
pub fn refused(pid: u32, from: u32) -> Vec<u8> {
    [pid.to_le_bytes(), from.to_le_bytes()].concat()
}

/// REFUSED reply body, or `None` for one that is not whole.
pub fn read_refused(b: &[u8]) -> Option<Vec<Refused>> {
    let (count, mut b) = b.split_first()?;
    let mut out = Vec::with_capacity(usize::from(*count));
    for _ in 0..*count {
        let (number, rest) = b.split_first_chunk::<4>()?;
        let (agent, rest) = rest.split_first_chunk::<32>()?;
        let (recipient, rest) = rest.split_first_chunk::<20>()?;
        let (amount, rest) = rest.split_first_chunk::<16>()?;
        let (why, rest) = rest.split_first()?;
        out.push(Refused {
            number: u32::from_le_bytes(*number),
            agent: *agent,
            recipient: *recipient,
            amount: u128::from_le_bytes(*amount),
            why: Refusal::from_code(*why)?,
        });
        b = rest;
    }
    b.is_empty().then_some(out)
}
