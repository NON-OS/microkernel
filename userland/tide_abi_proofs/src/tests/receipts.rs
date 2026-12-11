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
//! The digest of the receipt is SHA-256 of its first 288 bytes, and a receipt
//! whose bytes were changed is refused.

use super::samples::*;
use nonos_hash::{sha256, Sha256};
use tide_abi::{prefix_id, token_digest, Body, EndState, Reader, Receipt, WireError};

#[test]
fn the_digest_covers_every_sealed_byte() {
    let sealed = receipt().sealed();
    assert_eq!(sealed[288..], sha256(&sealed[..288]));
    for at in [0, 5, 17, 200, 241, 287] {
        let mut b = sealed;
        b[at] ^= 1;
        let got = Receipt::get(&mut Reader::new(&b));
        assert!(got.is_err(), "a change at byte {at} must not verify");
    }
    assert_eq!(Receipt::get(&mut Reader::new(&sealed)), Ok(receipt()));
}

#[test]
fn an_unfinished_request_has_no_receipt() {
    let running = Receipt { end_state: EndState::Running, ..receipt() };
    let got = Receipt::get(&mut Reader::new(&running.sealed()));
    assert_eq!(got, Err(WireError::BadValue));
}

#[test]
fn digests_are_the_ones_the_page_defines() {
    let tokens = [1u32, 0x0102_0304, u32::MAX];
    let mut raw = Vec::new();
    tokens.iter().for_each(|t| raw.extend_from_slice(&t.to_le_bytes()));
    assert_eq!(token_digest(tokens), sha256(&raw));
    let mut h = Sha256::new();
    h.update(b"tide.prefix.v1");
    h.update(&d(9));
    h.update(&raw);
    assert_eq!(prefix_id(&d(9), tokens), h.finalize());
    assert_ne!(prefix_id(&d(9), tokens), prefix_id(&d(8), tokens), "the model is part of the id");
}
