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

//! What the line of the TPM document says for each way asking can end.

use crate::boots::*;
use crate::proofs::judge::facts::Facts;
use crate::proofs::judge::signed::{Checked, Signed};
use crate::proofs::judge::state::State::*;
use crate::proofs::judge::step::{Item, Step};

fn step(s: &Signed) -> Step {
    line(&good(), s, Item::Document)
}

#[test]
fn a_checked_document_is_proven_with_every_value_it_signed() {
    let s = step(&signed());
    assert_eq!((s.state, s.result.as_str()), (Proven, "signed 10:00:00"));
    assert_eq!(s.values.len(), 5);
    let no_log = step(&with_doc(Checked { log: false, ..checked() }));
    assert_eq!(no_log.state, Proven);
    assert!(no_log.reason.contains("no log to check"), "what was not checked is said");
}

#[test]
fn no_document_is_not_a_failure_and_a_bad_one_is() {
    for s in
        [Signed::NotAsked, Signed::NoChallenge, Signed::Paced, Signed::Refused, Signed::Changed]
    {
        assert_eq!(step(&s).state, NotChecked, "{s:?}");
    }
    assert_eq!(step(&Signed::Refused).word, "No document");
    assert_eq!(step(&Signed::Malformed).state, Failed);
    let failed = step(&Signed::Failed("the challenge"));
    assert_eq!((failed.state, failed.result.as_str()), (Failed, "the challenge"));
}

#[test]
fn a_document_over_another_list_is_out_of_date() {
    for registry in [None, Some([1; 32])] {
        let s = line(&Facts { registry, ..good() }, &signed(), Item::Document);
        assert_eq!((s.state, s.word), (NotCovered, "Out of date"));
    }
}
