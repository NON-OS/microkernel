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
//! receipt whole inside it, and its digest BLAKE3 under the domain the
//! TOML names; a head whose counts or context digest disagree with its
//! receipt is refused; and a record holds exactly the streams it names.

use super::layout_check::{check_bytes, encoded, V::*};
use super::samples::receipt;
use crate::spec::text;
use tide_abi::{
    token_digest, Body, Reader, Receipt, RecordHead, ReplayCall, ReplayVerdict, WireError,
    RECORD_DOMAIN,
};

const CONTEXT: [u32; 7] = [7, 8, 9, 10, 11, 12, 13];
const OUTPUT: [u32; 6] = [1, 2, 3, 4, 5, 6];

fn head() -> RecordHead {
    let receipt = Receipt {
        start_position: 2,
        n_input: 5,
        n_output: 6,
        input_sha256: token_digest(CONTEXT),
        output_sha256: token_digest(OUTPUT),
        ..receipt()
    };
    RecordHead::new(receipt, 3, &CONTEXT)
}

#[test]
fn head_layout() {
    let h = head();
    let bytes = encoded(&h);
    let expect = vec![
        ("format", N(1)),
        ("kernel_set", N(3)),
        ("n_context", N(7)),
        ("n_prompt", N(5)),
        ("n_output", N(6)),
        ("reserved", N(0)),
        ("prompt_sha256", Bytes(token_digest(CONTEXT[2..].iter().copied()).to_vec())),
        ("context_sha256", Bytes(token_digest(CONTEXT).to_vec())),
        ("receipt", Bytes(h.receipt.sealed().to_vec())),
    ];
    check_bytes("inference_record_v1", &bytes, &expect);
    assert_eq!(bytes, h.bytes());
    assert_eq!(RecordHead::get(&mut Reader::new(&bytes)), Ok(h));
    assert_eq!(h.tails(), [7, 6]);
}

#[test]
fn the_digest_is_blake3_under_the_domain() {
    assert_eq!(text("inference_record_v1.digest", "hash"), "blake3");
    assert_eq!(text("inference_record_v1.digest", "domain").as_bytes(), RECORD_DOMAIN);
    let h = head();
    let mut want = blake3::Hasher::new();
    want.update(RECORD_DOMAIN);
    want.update(&encoded(&h));
    assert_eq!(h.digest(), *want.finalize().as_bytes());
    let other = RecordHead { kernel_set: 4, ..h };
    assert_ne!(h.digest(), other.digest(), "the kernel set is bound");
}

#[test]
fn heads_that_disagree_are_refused() {
    let good = encoded(&head());
    let patched = |at: usize, v: &[u8]| {
        let mut b = good.clone();
        b[at..at + v.len()].copy_from_slice(v);
        RecordHead::get(&mut Reader::new(&b)).err()
    };
    let word = |at: usize, v: u32| patched(at, &v.to_le_bytes());
    assert_eq!(word(0, 2), Some(WireError::BadVersion));
    assert_eq!(word(8, 8), Some(WireError::BadValue), "context is not start_position + n_input");
    assert_eq!(word(12, 4), Some(WireError::BadValue), "n_prompt is not the receipt's n_input");
    assert_eq!(word(16, 5), Some(WireError::BadValue), "n_output is not the receipt's");
    assert_eq!(word(20, 1), Some(WireError::BadValue), "reserved");
    assert_eq!(patched(56, &[0xee; 32]), Some(WireError::BadValue), "context digest");
}

#[test]
fn streams_the_record_names() {
    let h = head();
    assert!(h.holds(&CONTEXT, &OUTPUT));
    assert!(!h.holds(&CONTEXT[1..], &OUTPUT));
    assert!(!h.holds(&CONTEXT, &[1, 2, 3, 4, 5, 7]));
    assert!(!h.holds(&OUTPUT, &CONTEXT));
    let wrong_prompt = RecordHead { prompt_sha256: [0; 32], ..h };
    assert!(!wrong_prompt.holds(&CONTEXT, &OUTPUT));
}

#[test]
fn the_jury_call_and_its_verdict() {
    let call = ReplayCall { model: 3, head: head() };
    let bytes = encoded(&call);
    check_bytes(
        "replay_v1",
        &bytes,
        &[("model", N(3)), ("record", Bytes(head().bytes().to_vec()))],
    );
    assert_eq!(ReplayCall::get(&mut Reader::new(&bytes)), Ok(call));
    assert_eq!(call.tails(), [7, 6]);
    let mut zero = bytes.clone();
    zero[..8].fill(0);
    assert_eq!(ReplayCall::get(&mut Reader::new(&zero)).err(), Some(WireError::BadValue));
    for (matched, first, tokens) in [(true, 6, 6), (false, 2, 6), (false, 0, 6)] {
        let v = ReplayVerdict { matched, first_diverging: first, tokens };
        let b = encoded(&v);
        let fields = [
            ("matched", N(matched as u64)),
            ("first_diverging", N(first as u64)),
            ("tokens", N(tokens as u64)),
            ("reserved", N(0)),
        ];
        check_bytes("replay_verdict_v1", &b, &fields);
        assert_eq!(ReplayVerdict::get(&mut Reader::new(&b)), Ok(v));
    }
    for words in [[1u32, 2, 6, 0], [0, 6, 6, 0], [0, 7, 6, 0], [2, 6, 6, 0], [1, 6, 6, 1]] {
        let b: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        assert_eq!(
            ReplayVerdict::get(&mut Reader::new(&b)).err(),
            Some(WireError::BadValue),
            "{words:?}"
        );
    }
}
