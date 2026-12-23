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

//! No line turns green unless everything under it was checked in this boot
//! and held. Which word each state may have is in `truth`; this is the rule
//! over all of them.

use crate::boots::*;
use crate::proofs::judge::facts::*;
use crate::proofs::judge::signed::Signed;
use crate::proofs::judge::state::State;
use crate::proofs::judge::step::Item;

#[test]
fn nothing_is_green_over_a_kernel_that_is_not_proven() {
    let (measurement, tree) = (LOADER, tree([0x66; 32]));
    let short = [
        Facts { record: None, ..good() },
        Facts { record: Some(Record { proof: 2, ..RECORD }), ..good() },
        Facts { record: Some(Record { signature: 0, ..RECORD }), ..good() },
        Facts { loader: Some(Loader::SelfReported { measurement, tree }), ..good() },
        Facts { loader: Some(Loader::NoEvidence), ..good() },
        Facts { trees: None, ..good() },
    ];
    for f in short {
        let b = judged(&f, &signed());
        let under = [Item::Signature, Item::Proof];
        for s in b.steps().filter(|s| !under.contains(&s.item)) {
            assert!(!s.proven(), "{:?} {f:?}", s.item);
        }
        assert!(b.programs.iter().all(|r| r.state != State::Proven));
    }
}

#[test]
fn every_line_that_is_not_green_says_why() {
    let empty = Facts { loader: None, record: None, trees: None, programs: None, ..good() };
    for f in [good(), empty] {
        for s in [signed(), Signed::Refused, Signed::NoChallenge, Signed::Changed] {
            for step in judged(&f, &s).steps() {
                assert!(step.reason.ends_with('.'), "{:?}: {}", step.item, step.reason);
                assert!(!step.word.is_empty());
            }
        }
    }
}

#[test]
fn a_boot_where_everything_held_is_green_but_for_the_rollback() {
    let b = judged(&good(), &signed());
    for s in b.steps() {
        let open = [Item::Rollback, Item::Kept].contains(&s.item);
        assert_eq!(s.proven(), !open, "{:?}", s.item);
    }
}
