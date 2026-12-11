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

//! The slot rule over both formats: a format 8 proof passes as its own
//! verifier passes it, and no header or word change carries it through.
//! The proof is STARKs' pinned format 8 kernel slot
//! (spec/attest8/kernel/proof.bin at the pinned commit, keccak256 1117ae61…0319).

use nox_verify::gate::{format_of, Format, Refusal};
use nox_verify::statements::ATTEST;

use crate::gate::slot::{verify_slot, ACCEPTED};

const PROOF8: &[u8] = include_bytes!("fixture/attest8_kernel.bin");
const WORDS: [u64; 9] = [
    12200428387471562247,
    3754152803502662410,
    5841948330045489719,
    12637359072148329562,
    5047405864239286085,
    16230985442899241358,
    2514647883927016814,
    16571258725944002391,
    0,
];

#[test]
fn every_slot_takes_format_8() {
    assert!(ACCEPTED.contains(&Format::Eight));
    assert_eq!(format_of(PROOF8), Some(Format::Eight));
    assert_eq!(verify_slot(PROOF8, &WORDS), Ok(()));
}

#[test]
fn another_statement_refuses_the_proof() {
    for i in 0..WORDS.len() {
        let mut w = WORDS;
        w[i] ^= 1;
        assert!(matches!(verify_slot(PROOF8, &w), Err(Refusal::Eight(_))), "word {i}");
    }
}

#[test]
fn a_header_naming_format_7_or_none_never_reaches_format_8() {
    let mut seven = PROOF8.to_vec();
    seven[..5].copy_from_slice(b"NOXP\x07");
    assert!(matches!(verify_slot(&seven, &WORDS), Err(Refusal::Seven(_) | Refusal::Format)));
    let mut none = PROOF8.to_vec();
    none[0] = b'X';
    assert_eq!(verify_slot(&none, &WORDS), Err(Refusal::Format));
}

#[test]
fn a_flipped_byte_is_refused() {
    for at in [8, PROOF8.len() / 2, PROOF8.len() - 1] {
        let mut bad = PROOF8.to_vec();
        bad[at] ^= 1;
        assert!(verify_slot(&bad, &WORDS).is_err(), "byte {at}");
    }
}

#[test]
fn a_format_8_proof_fits_the_bound_every_trailer_parse_uses() {
    // The gates parse a v4 trailer with ATTEST.max_proof_bytes, sized for
    // format 7; every format 8 proof is one length, and must sit under it.
    assert_eq!(PROOF8.len(), nox_verify::format8::proof_bytes());
    assert!(
        PROOF8.len() < ATTEST.max_proof_bytes,
        "{} >= {}",
        PROOF8.len(),
        ATTEST.max_proof_bytes
    );
}
