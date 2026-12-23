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

//! What the window holds after each answer of the TPM, how long a document
//! speaks for the machine, and when the window asks again by itself.

use crate::boots::*;
use crate::proofs::judge::signed::{Checked, Signed, LAPSES_MS};

fn unsettled() -> [Signed; 5] {
    [Signed::NotAsked, Signed::NoChallenge, Signed::Paced, Signed::Refused, Signed::Changed]
}

#[test]
fn an_answer_that_settles_nothing_replaces_no_document_and_hides_no_failure() {
    for held in [signed(), Signed::Failed("the signature"), Signed::Malformed] {
        for answer in unsettled() {
            assert_eq!(held.clone().after(answer), held);
        }
        for answer in [signed(), Signed::Failed("the challenge"), Signed::Malformed] {
            assert_eq!(held.clone().after(answer.clone()), answer);
        }
    }
    for held in unsettled() {
        assert_eq!(held.after(Signed::Refused), Signed::Refused);
    }
}

#[test]
fn a_document_speaks_for_five_minutes_and_for_its_own_list() {
    let s = signed();
    let at = |after| s.current(Some(LIST), Some(NOW + after));
    assert!(at(0) && at(LAPSES_MS - 1) && !at(LAPSES_MS));
    assert!(!s.current(Some([1; 32]), Some(NOW)) && !s.current(None, Some(NOW)));
    assert!(!s.current(Some(LIST), Some(NOW - 1)), "signed after now");
    assert!(!s.current(Some(LIST), None), "without a clock its age is not known");
    assert!(!with_doc(Checked { at_ms: None, ..checked() }).current(Some(LIST), Some(NOW)));
    assert!(unsettled().iter().all(|s| !s.current(Some(LIST), Some(NOW))));
}

#[test]
fn the_tpm_is_asked_again_before_the_document_lapses_and_not_every_second() {
    let due = |s: &Signed, registry, after, settled| {
        s.due(Some(registry), Some(NOW + after), (NOW, settled))
    };
    let s = signed();
    assert!(!due(&s, LIST, 239_999, true) && due(&s, LIST, 240_000, true));
    assert!(!due(&s, [1; 32], 999, true) && due(&s, [1; 32], 1_000, true), "the list moved");
    assert!(!due(&s, [1; 32], 9_999, false) && due(&s, [1; 32], 10_000, false));
    for (s, again) in [
        (Signed::NotAsked, true),
        (Signed::Paced, true),
        (Signed::Changed, true),
        (Signed::NoChallenge, false),
        (Signed::Refused, false),
        (Signed::Malformed, false),
        (Signed::Failed("the signature"), false),
    ] {
        assert_eq!(due(&s, LIST, 60_000, false), again, "{s:?}");
        assert!(!s.due(Some(LIST), None, (0, true)), "never without a clock");
    }
}
