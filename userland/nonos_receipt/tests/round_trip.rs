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
//! Encode then decode is the identity, for every closed value and shape.

mod common;

use nonos_receipt::*;

fn same(r: Receipt) {
    let b = r.encode().unwrap();
    assert_eq!(Receipt::decode(&b), Ok(r.clone()));
    assert_eq!(Receipt::decode(&b).unwrap().encode().unwrap(), b, "canonical");
}

#[test]
fn the_sample_reads_back_as_itself_and_its_header_is_the_specs() {
    same(common::receipt());
    let b = common::bytes();
    assert_eq!(&b[..8], MAGIC);
    assert_eq!(&b[8..16], &[1, 0, 7, 0, 0, 0, 0, 0]);
}

#[test]
fn every_closed_value_reads_back() {
    for origin in [Origin::TaskGraph, Origin::Person] {
        same(Receipt { tests: Tests { origin, ..common::receipt().tests }, ..common::receipt() });
    }
    for commit in [Commit::None, Commit::GitSha1([9; 20]), Commit::GitSha256([9; 32])] {
        let source = Source { tree_hash: [1; 32], commit };
        same(Receipt { source, ..common::receipt() });
    }
    for author in [Author::Person, Author::Agent, Author::VendorCi] {
        for reproducible in [false, true] {
            let build = Build { author, reproducible, ..common::receipt().build };
            same(Receipt { build, ..common::receipt() });
        }
    }
    for v in [Verdict::Fail, Verdict::Pass, Verdict::NotRun] {
        let mut r = common::receipt();
        r.results.outcomes[1].result = v;
        same(r);
    }
}

#[test]
fn empty_lists_and_texts_at_their_limits_read_back() {
    let mut r = common::receipt();
    r.build.inferences.clear();
    r.results.outcomes.clear();
    r.quote.document.clear();
    r.admission.cert.clear();
    same(r);
    let mut r = common::receipt();
    r.build.target = "é".repeat(MAX_TEXT / 2);
    r.build.inferences = vec![[7; 32]; MAX_INFERENCES];
    r.admission.cert = vec![1; MAX_CERT];
    r.results.outcomes =
        (0..MAX_SEALS).map(|i| common::outcome(&format!("t/{i:03}"), Verdict::Pass)).collect();
    same(r);
}

#[test]
fn a_person_written_program_with_no_tests_still_encodes() {
    let mut r = common::receipt();
    r.tests = Tests {
        origin: Origin::Person,
        graph_hash: [0; 32],
        prompt_hash: [0; 32],
        seal_count: 0,
        ..r.tests
    };
    r.results.outcomes.clear();
    same(r);
}
