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
 * The fixed-width tuples of the work calls, word by word, each word read
 * strictly for its type: a value no canonical encoding would hold is None.
 */

use nonos_nox_work::{BondPosture, BondRegistration, Listing, Statement};

use super::abi::word_u64;
use super::decode_words::{address, amount, uint8};

fn u32_word(w: &[u8; 32]) -> Option<u32> {
    word_u64(w).and_then(|n| u32::try_from(n).ok())
}

pub(super) fn listing(w: &[[u8; 32]]) -> Option<Listing> {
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

pub(super) fn statement(w: &[[u8; 32]]) -> Option<Statement> {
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

pub(super) fn registration(w: &[[u8; 32]]) -> Option<BondRegistration> {
    Some(BondRegistration {
        ek_hash: w[0],
        ak_x: w[1],
        ak_y: w[2],
        operator: address(&w[3])?,
        owner: address(&w[4])?,
        image: w[5],
        anchor_id: w[6],
        ref_block: word_u64(&w[7])?,
    })
}

pub(super) fn posture(w: &[[u8; 32]]) -> Option<BondPosture> {
    Some(BondPosture {
        registry_root: w[0],
        release_set: w[1],
        dma_vendor: uint8(&w[2])?,
        dma_enforcing: match uint8(&w[3])? {
            0 => false,
            1 => true,
            _ => return None,
        },
        unconfined_grants: u32_word(&w[4])?,
        identity_devices: u32_word(&w[5])?,
    })
}
