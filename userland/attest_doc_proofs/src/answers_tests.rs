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

//! The three answers at the top of the window, over every boot the other
//! tests build: each is no better than the worst line under it, a
//! development key never answers yes, a line missing from the board is not
//! a pass, and the disk, only ever stated, keeps the last answer unproven.

use crate::boots::*;
use crate::proofs::judge::answers::*;
use crate::proofs::judge::facts::*;
use crate::proofs::judge::signed::Signed;
use crate::proofs::judge::state::State;
use crate::proofs::judge::step::Item;
use crate::proofs::judge::Board;

/// Boots that differ from a good one in one line each, under every key.
fn boots() -> Vec<Facts> {
    let own = Loader::SelfReported { measurement: LOADER, tree: tree([1; 32]) };
    let stray = programs(&[&CLEAN[..], &[P(9, "x", 0x7FFF, None)]].concat());
    let mut all = Vec::new();
    for keys in [Keys::Release, Keys::Development, Keys::Unsaid] {
        let g = Facts { rollback: Some(held(keys)), ..good() };
        all.extend([
            g.clone(),
            Facts { loader: Some(own), ..g.clone() },
            Facts { loader: Some(Loader::Refused(1)), ..g.clone() },
            Facts { loader: None, ..g.clone() },
            Facts { record: None, ..g.clone() },
            Facts { record: Some(Record { proof: 2, ..RECORD }), ..g.clone() },
            Facts { record: Some(Record { signature: 0, ..RECORD }), ..g.clone() },
            Facts { trees: None, ..g.clone() },
            Facts { programs: None, ..g.clone() },
            Facts { programs: Some(stray.clone()), ..g.clone() },
            Facts { dma: Some(Dma::Open), ..g.clone() },
            Facts { dma: Some(Dma::Shared), ..g.clone() },
            Facts { dma: None, ..g.clone() },
            Facts { keeps: Some(true), ..g.clone() },
            Facts { rollback: None, ..g.clone() },
        ]);
    }
    all
}

fn signers() -> [Signed; 4] {
    [signed(), Signed::Refused, Signed::NoChallenge, Signed::Changed]
}

fn states(b: &Board, lines: &[Item]) -> Vec<State> {
    lines.iter().map(|i| b.step(*i).expect("every item has a line").state).collect()
}

#[test]
fn an_answer_is_no_better_than_the_worst_line_under_it() {
    for f in boots() {
        for s in signers() {
            let b = judged(&f, &s);
            for a in answers(&b) {
                let under = states(&b, a.lines);
                let failed = under.contains(&State::Failed);
                assert_eq!(a.state == State::Failed, failed, "{} {under:?}", a.question);
                if a.state == State::Proven {
                    assert!(under.iter().all(|s| *s == State::Proven), "{}", a.question);
                }
                if under.iter().any(|s| *s != State::Proven) {
                    assert_ne!(a.state, State::Proven, "{} {under:?}", a.question);
                }
                assert!(a.said.ends_with('.'), "{}", a.said);
            }
        }
    }
}

#[test]
fn a_development_image_never_answers_that_it_was_released() {
    for f in boots().into_iter().filter(|f| f.keys() == Keys::Development) {
        for s in signers() {
            let a = released(&judged(&f, &s));
            assert_ne!(a.state, State::Proven);
            assert_ne!(a.word, "Yes");
            if a.state != State::Failed {
                assert_eq!((a.state, a.word), (State::NotCovered, "Development image"));
            }
        }
    }
}

#[test]
fn only_release_keys_answer_released_yes() {
    for f in boots() {
        for s in signers() {
            let a = released(&judged(&f, &s));
            if a.word == "Yes" {
                assert_eq!((a.state, f.keys()), (State::Proven, Keys::Release));
            }
        }
    }
    let unsaid = Facts { rollback: Some(held(Keys::Unsaid)), ..good() };
    let a = released(&judged(&unsaid, &signed()));
    assert_eq!((a.state, a.word), (State::NotChecked, "Not shown"));
}

#[test]
fn a_good_release_boot_answers_yes_yes_and_not_proven() {
    let b = judged(&good(), &signed());
    let said: Vec<_> = answers(&b).iter().map(|a| (a.state, a.word)).collect();
    let stated = b.step(Item::Kept).unwrap().state;
    assert_eq!(said, [(State::Proven, "Yes"), (State::Proven, "Yes"), (stated, "In part")]);
    assert!(answers(&b)[0].said.contains("newest release is not shown"));
    assert!(answers(&b)[0].said.contains("another machine that has enrolled it"));
    let a = &answers(&b)[2];
    assert!(a.said.contains("document of the TPM binds it"), "{}", a.said);
    assert!(a
        .said
        .ends_with(&format!("word of the kernel alone: {}", b.step(Item::Kept).unwrap().reason)));
}

#[test]
fn memory_the_kernel_alone_states_is_not_called_proven() {
    // No current document of the TPM: the kernel's word for memory and disk.
    for keeps in [Some(true), Some(false)] {
        let f = Facts { keeps, ..good() };
        let b = judged(&f, &Signed::NotAsked);
        assert_ne!(b.step(Item::Memory).unwrap().state, State::Proven);
        let a = outside(&b);
        assert_eq!(a.word, "Not proven", "{}", a.said);
        assert!(!a.said.contains("binds it"), "{}", a.said);
    }
}

#[test]
fn a_disk_the_kernel_did_not_answer_for_is_not_hidden_behind_memory() {
    let f = Facts { keeps: None, ..good() };
    let b = judged(&f, &signed());
    let a = outside(&b);
    assert_eq!(a.word, "Not proven");
    assert!(a.said.contains("did not answer"), "{}", a.said);
}

#[test]
fn the_disk_keeps_the_outside_answer_from_ever_being_proven() {
    for f in boots() {
        for s in signers() {
            let b = judged(&f, &s);
            assert_ne!(b.step(Item::Kept).unwrap().state, State::Proven);
            assert_ne!(outside(&b).state, State::Proven);
        }
    }
}

#[test]
fn memory_a_device_can_reach_answers_the_outside_question_yes() {
    let f = Facts { dma: Some(Dma::Open), ..good() };
    let b = judged(&f, &signed());
    assert_eq!(b.step(Item::Memory).unwrap().state, State::Failed);
    let a = outside(&b);
    assert_eq!((a.state, a.word), (State::Failed, "Yes, memory is open"));
}

#[test]
fn a_line_missing_from_the_board_is_not_a_pass() {
    for item in [Item::Proof, Item::Programs, Item::Memory] {
        let mut b = judged(&good(), &signed());
        b.chain.retain(|s| s.item != item);
        b.facts.retain(|s| s.item != item);
        for a in answers(&b).into_iter().filter(|a| a.lines.contains(&item)) {
            assert_ne!(a.state, State::Proven, "{item:?} {}", a.question);
            assert!(a.said.contains("missing"), "{}", a.said);
        }
    }
}

#[test]
fn a_failed_line_names_itself_in_the_answer() {
    for (f, s) in [
        (Facts { loader: Some(Loader::Refused(1)), ..good() }, signed()),
        (Facts { record: Some(Record { signature: 0, ..RECORD }), ..good() }, Signed::Changed),
    ] {
        let b = judged(&f, &s);
        let a = released(&b);
        assert_eq!((a.state, a.word), (State::Failed, "No"));
        let failed = b.steps().find(|s| s.state == State::Failed).unwrap();
        assert!(a.said.contains(&failed.reason), "{}", a.said);
    }
}

#[test]
fn a_program_nobody_admitted_answers_the_second_question_no() {
    let stray = programs(&[&CLEAN[..], &[P(9, "x", 0x7FFF, None)]].concat());
    let b = judged(&Facts { programs: Some(stray), ..good() }, &signed());
    let a = admitted(&b);
    assert_eq!((a.state, a.word), (State::Failed, "No"));
    assert_eq!(released(&b).word, "Yes");
}
