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

//! A jury duty: what the owner of a bonded machine lets the OS sign for it
//! with no person at the screen, so a juror keeps its seat while its owner
//! is away. A duty names one chain, the NoxJury address, one machine, a gas
//! cap and fee caps. Under it the OS signs only draw, commitVote and
//! revealVote for that machine, resolve and finalize, each with no value
//! and calldata exactly as jury_calls.rs writes it; every other call, and
//! any other machine, contract or amount, is refused. duty_allows is the
//! check the signer makes on whatever it is handed. Pure.

use alloc::vec::Vec;

use crate::jury_calls as c;

/// block_mix.MAX_HEADER: the longest header a draw takes.
pub const MAX_HEADER: usize = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Duty {
    pub chain_id: u64,
    pub jury: [u8; 20],
    pub machine: [u8; 32],
    pub gas_max: u64,
    pub max_fee_per_gas: u128,
    pub max_priority_fee_per_gas: u128,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tx<'a> {
    pub chain_id: u64,
    pub to: [u8; 20],
    pub value: u128,
    pub gas: u64,
    pub max_fee_per_gas: u128,
    pub max_priority_fee_per_gas: u128,
    pub data: &'a [u8],
}

/// Whether the duty lets the OS sign `tx` with no person to ask.
pub fn duty_allows(d: &Duty, tx: &Tx) -> bool {
    tx.chain_id == d.chain_id
        && tx.to == d.jury
        && tx.value == 0
        && tx.gas <= d.gas_max
        && tx.max_fee_per_gas <= d.max_fee_per_gas
        && tx.max_priority_fee_per_gas <= d.max_priority_fee_per_gas.min(tx.max_fee_per_gas)
        && call_allowed(&d.machine, tx.data)
}

/// The call is one of the duty, written as jury_calls.rs writes it.
fn call_allowed(machine: &[u8; 32], data: &[u8]) -> bool {
    again(machine, data).is_some_and(|a| a == data)
}

/// The calldata jury_calls.rs writes, for the duty machine, for the call
/// `data` reads as: a vote of another machine never matches.
fn again(machine: &[u8; 32], data: &[u8]) -> Option<Vec<u8>> {
    let word =
        |i: usize| -> Option<[u8; 32]> { data.get(4 + 32 * i..36 + 32 * i)?.try_into().ok() };
    let (sel, jury) = (data.get(..4)?, word(0)?);
    Some(match sel {
        s if s == c::DRAW => c::draw(&jury, None),
        s if s == c::DRAW_PROVED => c::draw(&jury, Some(proved_header(data)?)),
        s if s == c::RESOLVE => c::resolve(&jury),
        s if s == c::FINALIZE => c::finalize(&jury),
        s if s == c::COMMIT_VOTE && word(2)? != [0; 32] => {
            c::commit_vote(&jury, machine, &word(2)?)
        }
        s if s == c::REVEAL_VOTE => {
            let v = word(2)?;
            let vote = u128::from_be_bytes(v[16..].try_into().ok()?);
            c::reveal_vote(&jury, machine, vote, &word(3)?)
        }
        _ => return None,
    })
}

/// The header of a proved draw, by the length word after its offset.
fn proved_header(data: &[u8]) -> Option<&[u8]> {
    let len = data.get(4 + 64..4 + 96)?;
    if len[..30].iter().any(|b| *b != 0) {
        return None;
    }
    let n = usize::from(len[30]) << 8 | usize::from(len[31]);
    (n <= MAX_HEADER).then(|| data.get(4 + 96..4 + 96 + n)).flatten()
}
