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

//! `handleOps(PackedUserOperation[], beneficiary)` of EntryPoint v0.7, as an
//! ERC-4337 bundler sends it, with one pool withdrawal per operation.

use shielded_pool_core::account::abi::{claim_call, signature};
use stark8::keccak::keccak256;

const SIG: &str =
    "handleOps((address,uint256,bytes,bytes,bytes32,uint256,bytes32,bytes,bytes)[],address)";

fn uint(v: usize) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[24..].copy_from_slice(&(v as u64).to_be_bytes());
    w
}

fn tail(b: &[u8]) -> Vec<u8> {
    let mut out = uint(b.len()).to_vec();
    out.extend_from_slice(b);
    out.resize(out.len().next_multiple_of(32), 0);
    out
}

/// Head words, each None the offset of the next tail, then the tails.
fn encode(head: &[Option<[u8; 32]>], tails: &[Vec<u8>]) -> Vec<u8> {
    let (mut out, mut rest, mut next) = (Vec::new(), Vec::new(), tails.iter());
    for slot in head {
        let word = slot.unwrap_or_else(|| uint(32 * head.len() + rest.len()));
        if slot.is_none() {
            rest.extend_from_slice(next.next().map_or(&[][..], Vec::as_slice));
        }
        out.extend_from_slice(&word);
    }
    out.extend(rest);
    out
}

/// The signature field of a withdrawal of `record` inserting `idx`.
pub fn op_signature(record: &[u8], idx: &[u64]) -> Vec<u8> {
    signature(record, &[0xcd; 200], idx)
}

fn operation(signature: &[u8]) -> Vec<u8> {
    let pool = Some(uint(0x5001));
    let word = |b: u8| Some([b; 32]);
    let head = [pool, word(0), None, None, word(1), word(0), word(2), None, None];
    let call = claim_call(&[0x44; 20], &[0; 20]);
    encode(&head, &[tail(&[]), tail(&call), tail(&[]), tail(signature)])
}

/// The complete calldata of one bundle of these signatures.
pub fn handle_ops(signatures: &[Vec<u8>]) -> Vec<u8> {
    let ops: Vec<Vec<u8>> = signatures.iter().map(|s| operation(s)).collect();
    let mut array = uint(ops.len()).to_vec();
    array.extend(encode(&vec![None; ops.len()], &ops));
    let mut out = keccak256(SIG.as_bytes())[..4].to_vec();
    out.extend(encode(&[None, Some(uint(0xbe))], &[array]));
    out
}
