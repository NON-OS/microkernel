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
//! Calls to the Vyper machine bond the release deploys
//! (nox/vyper/src/NoxMachineBond.vy, bond_admit.vy): register and reattest
//! with the quote a NØNOS kernel signs under nonos.attest.bind.v4. A
//! registration names the measured image and the registry anchor its
//! release was accepted under; the posture carries the release set beside
//! the registry root (src/security/attest_registry/release_set.rs). The
//! bond computes the release as keccak256(release tag, image, release set).
//! tests/fixtures/bond_calls.txt pins the bytes; nox/vyper
//! test_bond_calls.py encodes the same inputs with the compiled Vyper ABI and
//! holds them equal, so the OS and the deployed bond cannot drift apart.

use alloc::vec::Vec;

use nonos_marketplace_abi::Keccak;
use nonos_nox_config::MACHINE_TAG;

use crate::abi::{addr_word, encode, u128_word, u64_word, word, Arg};

/// register((bytes32,bytes32,bytes32,address,address,bytes32,bytes32,uint64),
/// (bytes32,bytes32,uint8,bool,uint32,uint32),bytes,bytes32,bytes32,bytes32[],uint256).
pub const BOND_REGISTER: [u8; 4] = [0x66, 0xab, 0x16, 0x5a];
/// reattest(bytes32,bytes32,bytes32,uint64,(bytes32,bytes32,uint8,bool,uint32,uint32),
/// bytes,bytes32,bytes32).
pub const BOND_REATTEST: [u8; 4] = [0x12, 0x22, 0x8a, 0x9f];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BondRegistration {
    pub ek_hash: [u8; 32],
    pub ak_x: [u8; 32],
    pub ak_y: [u8; 32],
    pub operator: [u8; 20],
    pub owner: [u8; 20],
    /// The image id the quote PCR selection and digest give.
    pub image: [u8; 32],
    /// The registry anchor the release was accepted under; zero for a
    /// genesis release in its first 180 days.
    pub anchor_id: [u8; 32],
    pub ref_block: u64,
}

impl BondRegistration {
    pub fn words(&self) -> [[u8; 32]; 8] {
        [
            self.ek_hash,
            self.ak_x,
            self.ak_y,
            addr_word(&self.operator),
            addr_word(&self.owner),
            self.image,
            self.anchor_id,
            u64_word(self.ref_block),
        ]
    }

    /// keccak256(abi.encode(MACHINE_TAG, ekHash)): one TPM, one machine.
    pub fn machine_id(&self, k: &impl Keccak) -> [u8; 32] {
        k.keccak256(&[MACHINE_TAG, self.ek_hash].concat())
    }
}

/// What a NØNOS kernel folds beside the challenge (nonos.attest.bind.v4),
/// as its attest document (NONOSATT version 6) reports it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BondPosture {
    pub registry_root: [u8; 32],
    pub release_set: [u8; 32],
    pub dma_vendor: u8,
    pub dma_enforcing: bool,
    pub unconfined_grants: u32,
    pub identity_devices: u32,
}

impl BondPosture {
    pub fn words(&self) -> [[u8; 32]; 6] {
        [
            self.registry_root,
            self.release_set,
            word(&[self.dma_vendor]),
            word(&[u8::from(self.dma_enforcing)]),
            word(&self.unconfined_grants.to_be_bytes()),
            word(&self.identity_devices.to_be_bytes()),
        ]
    }
}

fn each<'a>(ws: &'a [[u8; 32]]) -> impl Iterator<Item = Arg<'a>> + 'a {
    ws.iter().map(|w| Arg::Word(*w))
}

pub fn bond_register(
    r: &BondRegistration,
    p: &BondPosture,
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
    let args: Vec<Arg> = each(&rw).chain(each(&pw)).chain(tail).collect();
    encode(BOND_REGISTER, &args)
}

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
