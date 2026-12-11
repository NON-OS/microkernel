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
//! The head of the inference record at the offsets abi/engine.toml pins, its
//! receipt whole inside it; a head whose counts disagree with its receipt
//! is refused; and a record holds exactly the streams its receipt names.

use super::layout_check::{check_bytes, encoded, V::*};
use super::samples::receipt;
use tide_abi::{token_digest, Body, Reader, Receipt, RecordHead, WireError};

fn head() -> RecordHead {
    let context = [7u32, 8, 9, 10, 11, 12, 13];
    let output = [1u32, 2, 3, 4, 5, 6];
    let receipt = Receipt {
        start_position: 2,
        n_input: 5,
        n_output: 6,
        input_sha256: token_digest(context),
        output_sha256: token_digest(output),
        ..receipt()
    };
    RecordHead { n_context: 7, receipt }
}

#[test]
fn head_layout() {
    let h = head();
    let bytes = encoded(&h);
    let mut expect =
        vec![("format", N(1)), ("n_context", N(7)), ("n_output", N(6)), ("reserved", N(0))];
    expect.push(("receipt", Bytes(h.receipt.sealed().to_vec())));
    check_bytes("inference_record_v1", &bytes, &expect);
    assert_eq!(RecordHead::get(&mut Reader::new(&bytes)), Ok(h));
    assert_eq!((h.tails(), h.digest()), ([7, 6], h.receipt.digest()));
}

#[test]
fn heads_that_disagree_are_refused() {
    let good = encoded(&head());
    let word = |at: usize, v: u32| {
        let mut b = good.clone();
        b[at..at + 4].copy_from_slice(&v.to_le_bytes());
        RecordHead::get(&mut Reader::new(&b)).err()
    };
    assert_eq!(word(0, 2), Some(WireError::BadVersion));
    assert_eq!(word(4, 8), Some(WireError::BadValue), "context is not start_position + n_input");
    assert_eq!(word(8, 5), Some(WireError::BadValue), "n_output is not the receipt's");
    assert_eq!(word(12, 1), Some(WireError::BadValue), "reserved");
}

#[test]
fn streams_the_receipt_names() {
    let h = head();
    let (context, output) = ([7u32, 8, 9, 10, 11, 12, 13], [1u32, 2, 3, 4, 5, 6]);
    assert!(h.holds(&context, &output));
    assert!(!h.holds(&context[1..], &output));
    assert!(!h.holds(&context, &[1, 2, 3, 4, 5, 7]));
    assert!(!h.holds(&output, &context));
}
