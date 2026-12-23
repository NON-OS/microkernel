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

//! The Proofs view: the way in and out of each page, the chosen line, and
//! when the TPM is asked.

use crate::about::data::boots::{self, checked, good, signed, with_doc, CLEAN, P};
use crate::about::data::proofs::judge::facts::Facts;
use crate::about::data::proofs::judge::signed::{Checked, Signed};
use crate::about::data::proofs::judge::step::Item;
use crate::about::data::proofs::{pass, seat, will_answer};
use crate::about::view::{Proofs, View, LIST_HEAD};

/// The view after its first frame, the tick that asks and the one that takes
/// the answer.
fn opened() -> Proofs {
    let mut p = Proofs::new();
    p.refresh();
    p.tick();
    p.tick();
    p
}

fn show(p: &mut Proofs, f: Facts) {
    p.board = Some(boots::judged(&f, &p.signed));
    p.facts = Some(f);
}

#[test]
fn it_opens_on_the_board_and_never_waits_for_the_tpm() {
    let mut p = Proofs::new();
    p.refresh();
    assert_eq!((p.view, &p.signed, p.ask), (View::Board, &Signed::NotAsked, true));
    let proven = |p: &Proofs| p.board.as_ref().unwrap().step(Item::Document).unwrap().proven();
    p.tick();
    assert!(p.asking && !p.ask && !proven(&p), "the question is out and nothing is claimed");
    assert!(p.step(1) && p.note.is_empty(), "the window answers meanwhile");
    p.tick();
    assert!(!p.asking && !p.ask && proven(&p));
    assert_eq!(p.note, "Checked at 10:00:00");
}

#[test]
fn without_a_worker_nothing_is_asked_and_the_question_stands() {
    seat(false);
    let mut p = opened();
    assert!((p.ask, p.asking, &p.signed) == (true, false, &Signed::NotAsked));
    seat(true);
    p.tick();
    p.tick();
    assert!(matches!(p.signed, Signed::Checked(_)));
}

#[test]
fn a_document_over_an_old_list_is_asked_for_again() {
    let mut p = opened();
    p.signed = with_doc(Checked { registry: [1; 32], ..checked() });
    p.tick();
    assert!(p.asking, "the list changed since it was signed");
    p.tick();
    assert!(p.board.as_ref().unwrap().step(Item::Document).unwrap().proven());
}

#[test]
fn a_document_that_grows_old_is_asked_for_and_kept_until_the_next_one() {
    let mut p = opened();
    p.tick();
    assert!(!p.asking);
    pass(240_000);
    will_answer(Signed::Refused);
    p.tick();
    assert!(p.asking);
    p.tick();
    assert!(matches!(p.signed, Signed::Checked(_)), "a refusal takes no document away");
    assert_eq!(p.note, "No document at 10:00:00", "and is not called a check");
    pass(60_000);
    p.refresh();
    let line = p.board.as_ref().unwrap().step(Item::Document).unwrap();
    assert_eq!(line.word, "Out of date");
}

#[test]
fn an_answer_at_the_wrong_moment_is_asked_for_again() {
    for wrong in [Signed::Paced, Signed::Changed] {
        let mut p = opened();
        p.check_again();
        will_answer(wrong);
        p.tick();
        will_answer(signed());
        p.tick();
        assert!(p.asking && p.note == "Checking again" && p.signed == signed());
        p.tick();
        assert_eq!(p.note, "Checked at 10:00:00");
    }
}

#[test]
fn checking_again_asks_on_the_next_tick_and_not_at_once() {
    let mut p = opened();
    p.signed = Signed::Refused;
    p.check_again();
    assert_eq!((p.note.as_str(), &p.signed), ("Checking again", &Signed::Refused));
    p.tick();
    p.tick();
    assert!(matches!(p.signed, Signed::Checked(_)));
}

#[test]
fn a_copy_that_names_the_machine_is_made_on_the_second_press() {
    let mut p = opened();
    p.copy();
    assert!(p.warned && p.note.contains("names this machine"));
    p.tick();
    p.open();
    assert!(!p.warned, "another page asks anew");
    p.copy();
    p.copy();
    assert!(!p.warned && !p.note.contains("names this machine"));
    p.signed = Signed::Refused;
    p.copy();
    assert!(!p.warned, "without a document nothing in it names the machine");
}

#[test]
fn every_line_opens_its_own_page_and_leads_back() {
    let mut p = opened();
    let items = p.items();
    assert_eq!(items.len(), 11);
    for (i, item) in items.into_iter().enumerate() {
        p.choose(i);
        p.scroll = 40;
        p.open();
        let want = if item == Item::Programs { View::Programs } else { View::Step(item) };
        assert_eq!((p.view, p.scroll), (want, 0));
        assert!(p.back());
        assert_eq!((p.view, p.line), (View::Board, i), "the line stays chosen");
    }
    assert!(!p.back(), "nothing is outside the board");
}

#[test]
fn the_program_list_opens_how_they_are_checked_and_then_each_program() {
    let mut p = opened();
    p.view = View::Programs;
    p.open();
    assert_eq!(p.view, View::Step(Item::Programs));
    p.back();
    assert_eq!(p.view, View::Programs);
    for i in 0..p.rows().len() {
        let pid = p.rows()[i].pid;
        p.choose(i + LIST_HEAD);
        p.open();
        assert_eq!(p.view, View::Program(pid));
        assert!(p.page().is_some());
        p.back();
    }
}

#[test]
fn the_page_of_a_program_that_left_is_gone_and_never_another_one() {
    let mut p = opened();
    p.view = View::Program(3);
    assert_eq!(p.page().unwrap().title, "net.anon");
    show(&mut p, Facts { programs: Some(boots::programs(&CLEAN[..2])), ..good() });
    assert_eq!(p.page(), None);
}

#[test]
fn the_choice_is_held_to_a_list_that_grew_shorter() {
    let mut p = opened();
    assert!(p.step(3) && p.line == 3);
    assert!(p.step(-100) && p.line == 0);
    assert!(!p.step(-1), "already the first");
    assert!(p.choose(usize::MAX) && p.line == 10);
    p.view = View::Programs;
    p.choose(5);
    show(
        &mut p,
        Facts { programs: Some(boots::programs(&[CLEAN[0], P(9, "x", 1, None)])), ..good() },
    );
    p.step(0);
    assert!(p.list().is_some_and(|(len, at)| at < len));
    p.view = View::Code;
    assert!(p.list().is_none() && !p.step(1));
}

#[test]
fn without_a_reading_there_is_no_line_no_page_and_no_code() {
    let mut p = Proofs::new();
    assert!(p.items().is_empty() && p.code().is_none());
    p.open();
    assert_eq!(p.view, View::Board);
    p.view = View::Step(Item::Loader);
    assert_eq!(p.page(), None);
}
