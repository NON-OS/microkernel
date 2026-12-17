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

//! A release vouched for on this machine reads as the trust of the person on
//! the catalogue and validation gates, never as the operator, and only when
//! the release names this machine as its validator.

use alloc::string::String;

use nonos_market_proto::{BondCode, LOCAL_VALIDATOR};
use nonos_toolkit::widgets::text::{truncate, width};

use crate::readiness_tests::fixture::release;
use crate::release_wire::encode;
use crate::store::gate_by::{By, CHAIN_FAILED, CHAIN_PASSED};
use crate::store::gate_words::{said, FAILED, PASSED, VOUCHED};
use crate::store::ui::metrics::metrics;
use crate::store::vouched::vouched;

const LOCAL: [(usize, &str); 3] = [
    (0, "Published and signed on this machine"),
    (3, "You trusted this developer key on this machine"),
    (5, "Proved by this machine at build, not portable"),
];

fn words(gate: usize, pass: bool, local: bool) -> &'static str {
    let by = if local { By::ThisMachine } else { By::Operator };
    said_by(gate, pass, by)
}

fn said_by(gate: usize, pass: bool, by: By) -> &'static str {
    core::str::from_utf8(said(gate, pass, BondCode::Unread, by)).unwrap()
}

#[test]
fn a_vouched_release_says_the_person_trusted_it() {
    for (gate, sentence) in LOCAL {
        assert_eq!(words(gate, true, true), sentence, "gate {gate}");
        assert_eq!(words(gate, true, false).as_bytes(), PASSED[gate], "operator, gate {gate}");
        assert_eq!(words(gate, false, true).as_bytes(), FAILED[gate], "failing, gate {gate}");
    }
    assert_eq!(VOUCHED.len(), LOCAL.len());
}

#[test]
fn every_other_gate_reads_alike_vouched_or_not() {
    for gate in (0..PASSED.len()).filter(|g| LOCAL.iter().all(|(l, _)| l != g)) {
        for pass in [true, false] {
            assert_eq!(words(gate, pass, true), words(gate, pass, false), "gate {gate}");
        }
    }
}

#[test]
fn a_community_release_not_vouched_for_names_the_chain_on_both_gates() {
    assert_eq!(By::of(b"community.hello", false), By::Chain);
    assert_eq!(By::of(b"community.hello", true), By::ThisMachine);
    assert_eq!(By::of(b"nonos.app.hello", false), By::Operator);
    for (gate, pass, sentence) in [
        (0, true, "Its registry row on chain is proven to hold it"),
        (3, true, "Bonded machines reproduced it from its source"),
        (0, false, "No proven registry row on chain holds it yet"),
        (3, false, "Bonded machines have not reproduced it yet"),
    ] {
        assert_eq!(said_by(gate, pass, By::Chain), sentence, "gate {gate}");
    }
    for gate in (0..PASSED.len()).filter(|g| *g != 0 && *g != 3) {
        for pass in [true, false] {
            assert_eq!(said_by(gate, pass, By::Chain), words(gate, pass, false), "gate {gate}");
        }
    }
}

#[test]
fn each_vouched_sentence_is_whole_on_one_gate_row() {
    let m = metrics();
    let room = m.detail_w - m.detail_pad * 2;
    let chain = CHAIN_PASSED.iter().chain(CHAIN_FAILED.iter());
    let chain = chain.map(|(g, s)| (*g, core::str::from_utf8(s).unwrap()));
    for (_, s) in LOCAL.into_iter().chain(chain) {
        assert!(width(s, m.small_px) <= room, "{s:?} is wider than {room}");
        assert_eq!(truncate(s, room, m.small_px), s, "drawn whole");
        assert!(!s.contains('\''), "no apostrophe");
        assert!(PASSED.iter().chain(FAILED.iter()).all(|p| *p != s.as_bytes()), "{s:?}");
    }
}

#[test]
fn only_this_machine_as_validator_vouches_for_the_release() {
    let mut rel = release("x86_64-linux", 0);
    assert!(!vouched(&encode(&rel)), "the operator validated it");
    rel.validation.validator_id = String::from(LOCAL_VALIDATOR);
    let body = encode(&rel);
    assert!(vouched(&body), "this machine vouched for it");
    // The validation time, the escrow fields and the count of proof anchors
    // (none here) follow the validator.
    for n in 0..body.len() - 8 - 32 - 8 - 4 {
        assert!(!vouched(&body[..n]), "cut at {n}");
    }
    rel.validation.validator_id = String::from("this machine too");
    assert!(!vouched(&encode(&rel)), "a validator merely like it");
}
