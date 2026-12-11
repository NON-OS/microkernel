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

//! The calldata of the work calls a machine or a buyer makes. Selectors are
//! the compiled contracts', pinned in the kind table of settle_proto, and every
//! encoding is held to the contracts' own abi.encodeCall by the parity
//! fixture (tests/fixtures/work_calls.txt).

use alloc::vec::Vec;

use crate::abi::{encode, u128_word, Arg};
use crate::registration::Posture;
use crate::{Listing, Registration, Statement};

pub const LIST: [u8; 4] = [0xac, 0x19, 0x6d, 0xd1];
pub const BUY: [u8; 4] = [0x0d, 0xde, 0xb6, 0x32];
pub const BUY_ESCROWED: [u8; 4] = [0xbb, 0xae, 0xda, 0xe7];
pub const CLAIM_BOUNTY: [u8; 4] = [0x4c, 0x00, 0xe7, 0xf5];
pub const REGISTER: [u8; 4] = [0xe4, 0x73, 0xb8, 0x9c];
pub const REGISTER_BOUND: [u8; 4] = [0x27, 0xca, 0x3f, 0x77];

fn words<'a>(ws: &'a [[u8; 32]]) -> impl Iterator<Item = Arg<'a>> + 'a {
    ws.iter().map(|w| Arg::Word(*w))
}

/// list(Listing, Statement, bytes signature).
pub fn list(l: &Listing, s: &Statement, sig: &[u8; 65]) -> Vec<u8> {
    let (lw, sw) = (l.words(), s.words());
    let args: Vec<Arg> = words(&lw).chain(words(&sw)).chain([Arg::Bytes(sig)]).collect();
    encode(LIST, &args)
}

/// claimBounty(bountyId, Statement, bytes signature).
pub fn claim_bounty(bounty_id: &[u8; 32], s: &Statement, sig: &[u8; 65]) -> Vec<u8> {
    let sw = s.words();
    let args: Vec<Arg> =
        [Arg::Word(*bounty_id)].into_iter().chain(words(&sw)).chain([Arg::Bytes(sig)]).collect();
    encode(CLAIM_BOUNTY, &args)
}

/// buy(listingId, maxPrice): a paid install.
pub fn buy(listing_id: &[u8; 32], max_price: u128) -> Vec<u8> {
    encode(BUY, &[Arg::Word(*listing_id), Arg::Word(u128_word(max_price))])
}

/// buyEscrowed(listingId, maxPrice): held until confirmed, collected or judged.
pub fn buy_escrowed(listing_id: &[u8; 32], max_price: u128) -> Vec<u8> {
    encode(BUY_ESCROWED, &[Arg::Word(*listing_id), Arg::Word(u128_word(max_price))])
}

/// register(Registration, bytes quoteInfo, bytes32 r, bytes32 s,
/// bytes32[] enrolProof, uint256 amount).
pub fn register(
    r: &Registration,
    quote: &[u8],
    sig: (&[u8; 32], &[u8; 32]),
    enrol_proof: &[[u8; 32]],
    amount: u128,
) -> Vec<u8> {
    let rw = r.words();
    let tail = [
        Arg::Bytes(quote),
        Arg::Word(*sig.0),
        Arg::Word(*sig.1),
        Arg::Words(enrol_proof),
        Arg::Word(u128_word(amount)),
    ];
    let args: Vec<Arg> = words(&rw).chain(tail).collect();
    encode(REGISTER, &args)
}

/// registerBound(Registration, Posture, bytes quoteInfo, bytes32 r,
/// bytes32 s, bytes32[] enrolProof, uint256 amount): the registration a
/// NØNOS the quote makes of kernel, its qualifyingData folding the nonce
/// with the posture.
pub fn register_bound(
    r: &Registration,
    p: &Posture,
    quote: &[u8],
    sig: (&[u8; 32], &[u8; 32]),
    enrol_proof: &[[u8; 32]],
    amount: u128,
) -> Vec<u8> {
    let (rw, pw) = (r.words(), p.words());
    let tail = [
        Arg::Bytes(quote),
        Arg::Word(*sig.0),
        Arg::Word(*sig.1),
        Arg::Words(enrol_proof),
        Arg::Word(u128_word(amount)),
    ];
    let args: Vec<Arg> = words(&rw).chain(words(&pw)).chain(tail).collect();
    encode(REGISTER_BOUND, &args)
}
