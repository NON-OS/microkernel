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

//! The calldata of version 1.2 calls a machine, a poster, a publisher or
//! anyone makes (abi/NOX_WORK_V1_2.md): the bond warm, the appeal of the jury,
//! finalize and withdrawCredit, the proof bounty posts and claims, and the
//! release the anchors of the registry. Selectors are pinned in settle_proto kinds
//! 28 to 31, and every encoding is held to the contracts' abi.encodeCall by
//! tests/fixtures/v12_calls.txt.

use alloc::vec::Vec;

use crate::abi::{addr_word, encode, u128_word, u64_word, Arg};

pub const WARM: [u8; 4] = [0xaa, 0xfc, 0xbb, 0x76];
pub const APPEAL: [u8; 4] = [0xec, 0xe1, 0xde, 0x44];
pub const FINALIZE: [u8; 4] = [0x92, 0x58, 0x4d, 0x80];
pub const WITHDRAW_CREDIT: [u8; 4] = [0x6c, 0x8c, 0xc9, 0xd9];
pub const POST: [u8; 4] = [0x6a, 0x4b, 0x80, 0x32];
pub const POST_SEALED: [u8; 4] = [0x7b, 0xd7, 0x3d, 0xb5];
pub const COMMIT: [u8; 4] = [0xe4, 0xe5, 0xb2, 0x58];
pub const REVEAL: [u8; 4] = [0x83, 0x29, 0x13, 0xc6];
pub const JUDGE: [u8; 4] = [0xe4, 0x10, 0x31, 0x43];
pub const PUBLISH: [u8; 4] = [0x15, 0x5c, 0x4a, 0x4e];
pub const ATTEST: [u8; 4] = [0x83, 0xc3, 0x08, 0x71];
pub const CHALLENGE: [u8; 4] = [0xad, 0xa3, 0xa7, 0x64];
pub const RELEASE_LOCK: [u8; 4] = [0xbe, 0xc9, 0x88, 0x58];

fn words(selector: [u8; 4], ws: &[[u8; 32]]) -> Vec<u8> {
    let args: Vec<Arg> = ws.iter().map(|w| Arg::Word(*w)).collect();
    encode(selector, &args)
}

/// One bytes32 argument: warm(machineId), appeal(juryId),
/// finalize(juryId), judge(bountyId).
pub fn one(selector: [u8; 4], id: &[u8; 32]) -> Vec<u8> {
    words(selector, &[*id])
}

/// withdrawCredit(to), on whichever contract holds the credit.
pub fn withdraw_credit(to: &[u8; 20]) -> Vec<u8> {
    words(WITHDRAW_CREDIT, &[addr_word(to)])
}

/// The deadlines a proof bounty is posted with.
pub struct Windows {
    pub commit_end: u64,
    pub reveal_end: u64,
}

/// post(statement, reward, commitEnd, revealEnd), or postSealed with a vault
/// commitment as its statement.
pub fn post(sealed: bool, statement: &[u8; 32], reward: u128, w: &Windows) -> Vec<u8> {
    let sel = if sealed { POST_SEALED } else { POST };
    let ws = [*statement, u128_word(reward), u64_word(w.commit_end), u64_word(w.reveal_end)];
    words(sel, &ws)
}

pub fn commit(bounty: &[u8; 32], machine: &[u8; 32], commitment: &[u8; 32]) -> Vec<u8> {
    words(COMMIT, &[*bounty, *machine, *commitment])
}

pub fn reveal(bounty: &[u8; 32], machine: &[u8; 32], proof: &[u8; 32], salt: &[u8; 32]) -> Vec<u8> {
    words(REVEAL, &[*bounty, *machine, *proof, *salt])
}

/// publish(sourceHash, recipeDigest, digest).
pub fn publish(source: &[u8; 32], recipe: &[u8; 32], digest: &[u8; 32]) -> Vec<u8> {
    words(PUBLISH, &[*source, *recipe, *digest])
}

/// attest(anchorId, machineId, digest).
pub fn attest(anchor: &[u8; 32], machine: &[u8; 32], digest: &[u8; 32]) -> Vec<u8> {
    words(ATTEST, &[*anchor, *machine, *digest])
}

/// challenge(anchorId, digest).
pub fn challenge(anchor: &[u8; 32], digest: &[u8; 32]) -> Vec<u8> {
    words(CHALLENGE, &[*anchor, *digest])
}

/// releaseLock(anchorId, machineId).
pub fn release_lock(anchor: &[u8; 32], machine: &[u8; 32]) -> Vec<u8> {
    words(RELEASE_LOCK, &[*anchor, *machine])
}
