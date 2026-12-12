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

//! The calldata of the calls a juror, or anyone, makes on NoxJury and
//! NoxTpmChallenge (abi/NOX_WORK_V1_CALLS.md): the draw and the audit, with
//! the RLP header of their seed block as proof of its RANDAO mix or with
//! none once the proof window has passed (jury_plan.rs), the commit and
//! reveal of a vote, resolve and finalize. Selectors are pinned in settle_proto kinds
//! 29 and 32; nox/vyper/tests/test_jury_calls.py holds every encoding to
//! the compiled ABI through tests/fixtures/jury_calls.txt.

use alloc::vec::Vec;

use nonos_marketplace_abi::Keccak;

use crate::abi::{encode, u128_word, Arg};

pub const DRAW: [u8; 4] = [0x62, 0x93, 0x74, 0xab];
pub const DRAW_PROVED: [u8; 4] = [0xa0, 0xf7, 0x8c, 0x76];
pub const AUDIT: [u8; 4] = [0x1d, 0xdc, 0x0e, 0xf0];
pub const AUDIT_PROVED: [u8; 4] = [0xec, 0x01, 0x41, 0x3d];
pub const COMMIT_VOTE: [u8; 4] = [0xce, 0x54, 0x70, 0xd7];
pub const REVEAL_VOTE: [u8; 4] = [0x87, 0x48, 0xcb, 0x63];
pub const RESOLVE: [u8; 4] = [0x5c, 0x23, 0xbd, 0xf5];
pub const FINALIZE: [u8; 4] = [0x92, 0x58, 0x4d, 0x80];

/// draw(juryId, header) with a header, draw(juryId) with none.
pub fn draw(jury: &[u8; 32], header: Option<&[u8]>) -> Vec<u8> {
    match header {
        Some(h) => encode(DRAW_PROVED, &[Arg::Word(*jury), Arg::Bytes(h)]),
        None => encode(DRAW, &[Arg::Word(*jury)]),
    }
}

/// audit(header) with a header, audit() with none.
pub fn audit(header: Option<&[u8]>) -> Vec<u8> {
    match header {
        Some(h) => encode(AUDIT_PROVED, &[Arg::Bytes(h)]),
        None => encode(AUDIT, &[]),
    }
}

/// keccak256(abi_encode(juryId, machineId, vote, salt)), what a juror
/// commits before it reveals.
pub fn vote_commit(
    k: &impl Keccak,
    jury: &[u8; 32],
    machine: &[u8; 32],
    vote: u128,
    salt: &[u8; 32],
) -> [u8; 32] {
    let mut b = Vec::with_capacity(128);
    for w in [*jury, *machine, u128_word(vote), *salt] {
        b.extend_from_slice(&w);
    }
    k.keccak256(&b)
}

pub fn commit_vote(jury: &[u8; 32], machine: &[u8; 32], commitment: &[u8; 32]) -> Vec<u8> {
    encode(COMMIT_VOTE, &[Arg::Word(*jury), Arg::Word(*machine), Arg::Word(*commitment)])
}

pub fn reveal_vote(jury: &[u8; 32], machine: &[u8; 32], vote: u128, salt: &[u8; 32]) -> Vec<u8> {
    let args =
        [Arg::Word(*jury), Arg::Word(*machine), Arg::Word(u128_word(vote)), Arg::Word(*salt)];
    encode(REVEAL_VOTE, &args)
}

pub fn resolve(jury: &[u8; 32]) -> Vec<u8> {
    encode(RESOLVE, &[Arg::Word(*jury)])
}

pub fn finalize(jury: &[u8; 32]) -> Vec<u8> {
    encode(FINALIZE, &[Arg::Word(*jury)])
}
