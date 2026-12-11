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
//! An honest bundle passes every step, and says what it did not re-check.

mod common;

use nonos_receipt::{Chain, Link};
use nonos_receipt_check::{check, Mode, Note, Status};

#[test]
fn an_honest_bundle_passes_every_step() {
    let b = common::bundle(4);
    let r = check(&b, Mode::Bundle);
    assert!(r.passed(), "{:#?}", r.steps);
    assert_eq!(r.receipt_id, Some(Chain::decode(&b).unwrap().id()));
    let notes = |l: Link| r.steps[l.kind() as usize - 1].notes.clone();
    assert!(notes(Link::Proofs).contains(&Note::ProofsNotRechecked), "never claims a re-run");
    assert!(notes(Link::Proofs).contains(&Note::ExtraAxioms(0)));
    assert_eq!(notes(Link::Admission), [Note::AdmissionKind(4)], "kind 4 shown as kind 4");
    assert!(r.steps.iter().all(|s| s.status == Status::Pass));
}
