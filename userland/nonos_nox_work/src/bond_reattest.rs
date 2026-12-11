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
//! reattest on the Vyper machine bond (nox/vyper/src/bond_admit.vy): a
//! bonded machine moves to a new release with a fresh quote, under the same
//! posture rules as register (bond_calls.rs). Pinned by
//! tests/fixtures/bond_calls.txt with register.

use alloc::vec::Vec;

use crate::abi::{encode, u64_word, Arg};
use crate::bond_calls::{each, BondPosture};

/// reattest(bytes32,bytes32,bytes32,uint64,(bytes32,bytes32,uint8,bool,uint32,uint32),
/// bytes,bytes32,bytes32).
pub const BOND_REATTEST: [u8; 4] = [0x12, 0x22, 0x8a, 0x9f];

/// Which bonded machine re-attests, onto which image and release anchor,
/// against which reference block: the first four words of reattest.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BondReattest {
    pub machine_id: [u8; 32],
    pub image: [u8; 32],
    pub anchor_id: [u8; 32],
    pub ref_block: u64,
}

impl BondReattest {
    pub fn words(&self) -> [[u8; 32]; 4] {
        [self.machine_id, self.image, self.anchor_id, u64_word(self.ref_block)]
    }
}

pub fn bond_reattest(
    r: &BondReattest,
    p: &BondPosture,
    quote: &[u8],
    sig: (&[u8; 32], &[u8; 32]),
) -> Vec<u8> {
    let (rw, pw) = (r.words(), p.words());
    let tail = [Arg::Bytes(quote), Arg::Word(*sig.0), Arg::Word(*sig.1)];
    let args: Vec<Arg> = each(&rw).chain(each(&pw)).chain(tail).collect();
    encode(BOND_REATTEST, &args)
}
