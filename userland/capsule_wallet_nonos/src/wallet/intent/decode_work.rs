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

/*
 * The work calls read back from their calldata for review. Each is parsed
 * into its fields, encoded again with nonos_nox_work, and accepted only
 * when the two are byte for byte the same: no offset, padding or high bit
 * the wallet would not itself have written can reach a signature.
 */

use alloc::vec::Vec;

use nonos_nox_work::{Listing, Registration, Statement};

use super::abi::word_u64;
use super::call::Publisher;
use super::decode_words::{address, amount, uint8};
use super::encode::encode;

/// A TPMS_ATTEST is a few hundred bytes; the enrolment tree is at most
/// 2^20 leaves deep.
pub const MAX_QUOTE: usize = 1024;
pub const MAX_PROOF: usize = 20;

/// The calldata after its selector as whole words, or None if it is empty
/// or ends mid-word.
fn words(data: &[u8]) -> Option<Vec<[u8; 32]>> {
    let body = data.get(4..)?;
    if body.is_empty() || body.len() % 32 != 0 {
        return None;
    }
    Some(body.chunks(32).filter_map(|c| c.try_into().ok()).collect())
}

fn u32_word(w: &[u8; 32]) -> Option<u32> {
    word_u64(w).and_then(|n| u32::try_from(n).ok())
}

fn listing(w: &[[u8; 32]]) -> Option<Listing> {
    Some(Listing {
        kind: uint8(&w[0])?,
        price_model: uint8(&w[1])?,
        unit: w[2],
        price: amount(&w[3])?,
        payout: address(&w[4])?,
        content_hash: w[5],
        claim_hash: w[6],
        stake: amount(&w[7])?,
        salt: w[8],
    })
}

fn statement(w: &[[u8; 32]]) -> Option<Statement> {
    Some(Statement {
        machine_id: w[0],
        kind: uint8(&w[1])?,
        subject: w[2],
        seq: word_u64(&w[3])?,
        body: w[4],
        release: w[5],
        attestation: u32_word(&w[6])?,
    })
}

fn registration(w: &[[u8; 32]]) -> Option<Registration> {
    Some(Registration {
        ek_hash: w[0],
        ak_x: w[1],
        ak_y: w[2],
        operator: address(&w[3])?,
        owner: address(&w[4])?,
        release: w[5],
        ref_block: word_u64(&w[6])?,
    })
}

/// The bytes the offset word points of a dynamic argument at, by its length word.
fn tail<'a>(data: &'a [u8], offset: &[u8; 32], unit: usize, max: usize) -> Option<&'a [u8]> {
    let at = 4 + usize::try_from(word_u64(offset)?).ok()?;
    let n = usize::try_from(word_u64(data.get(at..at + 32)?.try_into().ok()?)?).ok()?;
    (n <= max).then_some(())?;
    data.get(at + 32..at + 32 + n * unit)
}

/// The decoded call, kept only when encoding it gives back `data` exactly.
/// The address stands in for those of the contract: neither call encodes it.
fn same(p: Publisher, data: &[u8]) -> Option<Publisher> {
    (encode(&p, |_| Some([0; 20]))? == data).then_some(p)
}

pub fn list(data: &[u8]) -> Option<Publisher> {
    let w = words(data)?;
    let (l, s) = (listing(w.get(..9)?)?, statement(w.get(9..16)?)?);
    let sig: [u8; 65] = tail(data, w.get(16)?, 1, 65)?.try_into().ok()?;
    same(Publisher::List { listing: l, statement: s, sig }, data)
}

pub fn register(data: &[u8]) -> Option<Publisher> {
    let w = words(data)?;
    let registration = registration(w.get(..7)?)?;
    let quote = tail(data, w.get(7)?, 1, MAX_QUOTE)?.to_vec();
    let proof = tail(data, w.get(10)?, 32, MAX_PROOF)?;
    let enrol_proof: Vec<[u8; 32]> = proof.chunks(32).filter_map(|c| c.try_into().ok()).collect();
    let (sig_r, sig_s, amount) = (*w.get(8)?, *w.get(9)?, amount(w.get(11)?)?);
    same(Publisher::Register { registration, quote, sig_r, sig_s, enrol_proof, amount }, data)
}
