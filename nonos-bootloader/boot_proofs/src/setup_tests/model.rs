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

//! Editing: a step changes one value, an undo gives it back, and the list of
//! changes says what a save would do.

use super::{laptop, model, Bytes};
use crate::handoff::types::setup as rec;
use crate::setup::machine::Machine;
use crate::setup::model::{mode_size, Change, Model};
use crate::setup::review::review;
use crate::setup::table::{Kind, DMA, SECTIONS};
use crate::tui::setup::{Cursor, Source};
use crate::tui::text::Sink;

/// Where the line of `slot` is.
pub fn place(slot: usize) -> (usize, usize) {
    let find = |s: usize| SECTIONS[s].lines.iter().position(|l| l.kind == Kind::Choice(slot));
    (0..SECTIONS.len()).find_map(|s| find(s).map(|r| (s, r))).unwrap()
}

fn step(m: &mut Model, slot: usize, forward: bool) -> bool {
    let (s, r) = place(slot);
    m.step(s, r, forward)
}

fn value(m: &Model, slot: usize) -> &[u8] {
    let (s, r) = place(slot);
    m.row(s, r).value
}

#[test]
fn a_step_goes_round_the_values_both_ways() {
    let mut m = model(laptop());
    let seen: Vec<_> = (0..4)
        .map(|_| {
            let v = value(&m, rec::NETWORK).to_vec();
            assert!(step(&mut m, rec::NETWORK, true));
            v
        })
        .collect();
    assert_eq!(seen, [&b"Off"[..], b"Wired only", b"Wired and Wi-Fi", b"Off"]);
    assert!(step(&mut m, rec::NETWORK, false) && step(&mut m, rec::NETWORK, false));
    assert_eq!(value(&m, rec::NETWORK), b"Wired and Wi-Fi");
}

#[test]
fn a_resolution_not_offered_is_passed_over() {
    let mut m = model(laptop());
    assert_eq!(value(&m, rec::MODE), b"Native, 2560 \xD7 1600");
    let mut seen = vec![];
    for _ in 0..4 {
        assert!(step(&mut m, rec::MODE, true));
        seen.push(m.effective()[rec::MODE]);
    }
    assert_eq!(seen, [1, 2, 4, 0], "1024 by 768 is not offered");
    let mut one = model(Machine { modes: [true, false, false, false, false], ..laptop() });
    assert!(!step(&mut one, rec::MODE, true), "nothing else to pick");
    let none = model(Machine { modes: [false; 5], ..laptop() });
    assert_eq!(value(&none, rec::MODE), b"Text");
    assert_eq!((mode_size(0), mode_size(1), mode_size(9)), (None, Some((1920, 1080)), None));
}

#[test]
fn a_locked_line_and_a_fact_never_step() {
    let mut m = model(laptop());
    assert!(!step(&mut m, DMA, true));
    for (s, section) in SECTIONS.iter().enumerate() {
        for (r, l) in section.lines.iter().enumerate() {
            if matches!(l.kind, Kind::Fact(_)) {
                assert!(m.row(s, r).lock.is_some_and(|w| !w.is_empty()), "{}", l.key);
                assert!(!m.step(s, r, true), "{}", l.key);
            }
        }
    }
    assert!(m.changes().is_empty());
}

#[test]
fn any_run_of_changes_undoes_to_the_start() {
    let mut b = Bytes(11);
    for _ in 0..400 {
        let mut m = model(laptop());
        let start = *m.values();
        let mut past = vec![];
        for _ in 0..b.next() % 40 {
            let s = b.next() as usize % SECTIONS.len();
            let r = b.next() as usize % SECTIONS[s].lines.len();
            let before = *m.values();
            if m.step(s, r, b.next() % 2 == 0) {
                assert_ne!(before, *m.values());
                past.push(before);
            } else {
                assert_eq!(before, *m.values());
            }
            assert_eq!(m.changes().len(), Cursor::changes(&m));
        }
        while let Some(before) = past.pop() {
            assert!(m.undo().is_some());
            assert_eq!(*m.values(), before);
        }
        assert!(m.undo().is_none());
        assert_eq!(*m.values(), start);
    }
}

#[test]
fn the_list_says_what_was_and_what_becomes() {
    let mut m = model(laptop());
    step(&mut m, rec::NETWORK, true);
    step(&mut m, rec::CAMERA, true);
    let change = |label, from, to| Change { label, from, to };
    assert_eq!(
        m.changes(),
        [change(b"Camera", b"On", b"Off"), change(b"Network", b"Off", b"Wired only")]
    );
    struct Lines(Vec<Vec<u8>>);
    impl Sink for Lines {
        fn line(&mut self, s: &[u8]) {
            self.0.push(s.to_vec());
        }
    }
    let mut out = Lines(vec![]);
    review(&mut out, &m);
    assert_eq!(out.0.len(), 4);
    assert_eq!(out.0[2], b"   Network: Off -> Wired only");
    m.saved();
    assert!(m.changes().is_empty() && m.undo().is_none());
    step(&mut m, rec::CAMERA, true);
    m.discard();
    assert_eq!(m.values(), m.kept());
}

#[test]
fn the_record_is_the_values_on_screen() {
    let mut m = model(laptop());
    step(&mut m, rec::NETWORK, true);
    let r = Model::record(&m.effective());
    assert!(r.network() && !r.wifi());
}
