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

//! Keys and time: a machine nobody is at starts, a key holds it, a
//! resolution nobody keeps goes back, and nothing is saved unasked.

use super::model::place;
use super::{laptop, model, Bytes};
use crate::handoff::types::setup as rec;
use crate::setup::flow::*;
use crate::setup::machine::{Entry, Machine};
use crate::setup::model::Model;
use crate::tui::setup::{Cursor, Key as Move};

fn at(flow: &mut Flow, slot: usize) {
    let (section, row) = place(slot);
    flow.at = Cursor { section, row };
}

/// How the loop of setup polls with no key: 50 ms at a time.
const REST: u32 = 50;

/// `key`, pressed by a person who read the page first.
fn press(f: &mut Flow, m: &mut Model, key: Key) -> Act {
    f.step(m, None, SETTLE_MS);
    f.step(m, Some(key), 0)
}

/// Milliseconds until something other than the countdown happens.
fn wait(flow: &mut Flow, m: &mut Model) -> (u32, Act) {
    for n in 1..10_000 {
        match flow.step(m, None, REST) {
            Act::Nothing | Act::Draw => {}
            act => return (n * REST, act),
        }
    }
    (0, Act::Nothing)
}

#[test]
fn a_machine_nobody_is_at_starts_with_what_is_kept() {
    let (mut m, mut f) = (model(laptop()), Flow::new(true));
    assert_eq!(f.seconds(), Some(OPEN_S));
    assert_eq!(wait(&mut f, &mut m), (OPEN_S * 1000, Act::Start));
    assert_eq!(m.values(), m.kept());
}

#[test]
fn a_key_holds_the_countdown_and_setup_asked_for_has_none() {
    let (mut m, mut f) = (model(laptop()), Flow::new(true));
    f.step(&mut m, None, REST);
    assert_eq!(f.step(&mut m, Some(Key::Other), REST), Act::Draw);
    assert_eq!(f.seconds(), None);
    assert_eq!(wait(&mut f, &mut m).0, 0);
    assert_eq!(wait(&mut Flow::new(false), &mut m).0, 0);
}

#[test]
fn the_screen_is_drawn_once_a_second_while_it_counts() {
    let (mut m, mut f) = (model(laptop()), Flow::new(true));
    let draws = (0..3000 / REST).filter(|_| f.step(&mut m, None, REST) == Act::Draw).count();
    assert_eq!((draws, f.seconds()), (3, Some(OPEN_S - 3)));
}

/// Limits count the time that passed, however the loop spent it.
#[test]
fn a_slow_screen_and_a_stream_of_keys_do_not_stretch_a_limit() {
    let (mut m, mut f) = (model(laptop()), Flow::new(true));
    assert_eq!(f.step(&mut m, None, OPEN_S * 1000), Act::Start, "one long wait");
    let mut f = Flow::new(false);
    at(&mut f, rec::MODE);
    assert_eq!(press(&mut f, &mut m, Key::Enter), Act::SetMode(1));
    let steps = (1..).find(|_| f.step(&mut m, Some(Key::Other), 200) == Act::SetMode(0));
    assert_eq!(steps, Some(MODE_S * 5), "a key that does not answer");
}

/// A key held down or pressed ahead confirms nothing: not the resolution it
/// chose, not the list of changes, not a save as setup opens.
#[test]
fn a_held_key_answers_no_page_it_did_not_wait_for() {
    const HELD: [u32; 3] = [0, 33, 500];
    for key in [Key::Enter, Key::Save] {
        for gap in HELD {
            let (mut m, mut f) = (model(laptop()), Flow::new(false));
            for _ in 0..40 {
                assert_eq!(f.step(&mut m, Some(key), gap), Act::Draw, "opening");
            }
            assert!(m.changes().is_empty());

            at(&mut f, rec::MODE);
            assert_eq!(press(&mut f, &mut m, Key::Enter), Act::SetMode(1));
            for _ in 0..20 {
                let act = f.step(&mut m, Some(key), gap);
                assert!(matches!(act, Act::Nothing | Act::Draw), "the resolution: {act:?}");
            }
            assert!(matches!(f.page, Page::KeepMode { .. }));
            assert_eq!(press(&mut f, &mut m, Key::Enter), Act::Draw);

            for _ in 0..20 {
                assert_eq!(f.step(&mut m, Some(Key::Save), gap), Act::Draw);
                assert_eq!(f.page, Page::Options);
            }
            assert_eq!(press(&mut f, &mut m, Key::Save), Act::Draw);
            for _ in 0..40 {
                assert_eq!(f.step(&mut m, Some(key), gap), Act::Nothing, "the list");
            }
            assert_eq!(press(&mut f, &mut m, key), Act::Save);
        }
    }
}

/// Repeats of a held key come up to half a second apart, and quiet polls
/// between them do not add up to a rest.
#[test]
fn only_an_unbroken_rest_settles_a_page() {
    const { assert!(SETTLE_MS > 500) };
    let mut s = Settle::new();
    for _ in 0..50 {
        s.pass(500);
        assert!(!s.key());
    }
    s.pass(SETTLE_MS - 1);
    assert!(!s.key());
    s.pass(SETTLE_MS);
    assert!(s.key() && s.key(), "settled, it stays so");
}

#[test]
fn the_keys_typed_before_a_page_are_dropped_with_it() {
    let (mut m, mut f) = (model(laptop()), Flow::new(false));
    assert!(f.came_up() && !f.came_up());
    at(&mut f, rec::NETWORK);
    press(&mut f, &mut m, Key::Enter);
    assert!(!f.came_up(), "the same page");
    press(&mut f, &mut m, Key::Save);
    assert!(f.came_up(), "the list");
    press(&mut f, &mut m, Key::Esc);
    assert!(f.came_up(), "back");
    let run = include_str!("../../../src/setup/run.rs");
    let looped = &run[run.find("let save = loop {").expect("the loop")..];
    let came = looped.find("if flow.came_up() {").expect("asks");
    let drops = looped.find("drop_typed(bs);").expect("drops");
    assert!(came < drops && drops < looped.find("let key = poll(bs);").expect("then reads"));
}

#[test]
fn an_escape_held_from_a_page_drops_no_changes() {
    let (mut m, mut f) = (model(laptop()), Flow::new(false));
    at(&mut f, rec::NETWORK);
    press(&mut f, &mut m, Key::Enter);
    press(&mut f, &mut m, Key::Save);
    assert_eq!(f.step(&mut m, Some(Key::Esc), 0), Act::Draw);
    for _ in 0..20 {
        assert_eq!(f.step(&mut m, Some(Key::Esc), 33), Act::Draw);
    }
    assert_eq!(m.changes().len(), 1);
    assert_eq!(press(&mut f, &mut m, Key::Esc), Act::Start);
}

#[test]
fn a_save_shows_the_changes_first() {
    let (mut m, mut f) = (model(laptop()), Flow::new(false));
    assert_eq!(
        press(&mut f, &mut m, Key::Save),
        Act::Save,
        "nothing changed: the defaults are kept"
    );
    at(&mut f, rec::NETWORK);
    assert_eq!(press(&mut f, &mut m, Key::Move(Move::Right)), Act::Draw);
    assert_eq!(press(&mut f, &mut m, Key::Save), Act::Draw);
    assert_eq!(f.page, Page::Review);
    assert_eq!(press(&mut f, &mut m, Key::Undo), Act::Nothing);
    assert_eq!(press(&mut f, &mut m, Key::Esc), Act::Draw);
    assert_eq!(f.page, Page::Options);
    press(&mut f, &mut m, Key::Save);
    assert_eq!(press(&mut f, &mut m, Key::Enter), Act::Save);
}

#[test]
fn leaving_without_saving_drops_the_changes() {
    let (mut m, mut f) = (model(laptop()), Flow::new(false));
    at(&mut f, rec::NETWORK);
    press(&mut f, &mut m, Key::Enter);
    assert!(Model::record(m.values()).network());
    assert_eq!(press(&mut f, &mut m, Key::Esc), Act::Start);
    assert!(!Model::record(m.values()).network());
}

#[test]
fn a_resolution_nobody_keeps_goes_back_after_fifteen_seconds() {
    let (mut m, mut f) = (model(laptop()), Flow::new(true));
    at(&mut f, rec::MODE);
    assert_eq!(press(&mut f, &mut m, Key::Enter), Act::SetMode(1));
    assert_eq!(f.seconds(), Some(MODE_S));
    assert_eq!(wait(&mut f, &mut m), (MODE_S * 1000, Act::SetMode(0)));
    assert_eq!((f.page, m.effective()[rec::MODE]), (Page::Options, 0));
    assert!(m.changes().is_empty() && m.undo().is_none());
    assert_eq!(wait(&mut f, &mut m).0, 0, "a person was here: setup stays open");
}

#[test]
fn a_kept_resolution_stays_and_can_be_undone() {
    let (mut m, mut f) = (model(laptop()), Flow::new(false));
    at(&mut f, rec::MODE);
    press(&mut f, &mut m, Key::Enter);
    assert_eq!(press(&mut f, &mut m, Key::Other), Act::Nothing, "only Enter keeps it");
    assert_eq!(press(&mut f, &mut m, Key::Enter), Act::Draw);
    assert_eq!((f.seconds(), m.effective()[rec::MODE]), (None, 1));
    assert_eq!(press(&mut f, &mut m, Key::Undo), Act::SetMode(0));
    assert_eq!(press(&mut f, &mut m, Key::Esc), Act::SetMode(1), "going back from the undo");
    assert_eq!(m.effective()[rec::MODE], 1);
}

#[test]
fn a_resolution_the_firmware_refuses_changes_nothing() {
    let (mut m, mut f) = (model(laptop()), Flow::new(false));
    at(&mut f, rec::MODE);
    press(&mut f, &mut m, Key::Enter);
    f.mode_refused(&mut m);
    assert_eq!((f.page, f.seconds(), m.effective()[rec::MODE]), (Page::Options, None, 0));
    assert_eq!(f.note, b"The firmware refused that resolution");
}

#[test]
fn a_locked_line_says_so() {
    let m = Machine { entry: Entry::AirGapped, ..laptop() };
    let (mut m, mut f) = (model(m), Flow::new(false));
    at(&mut f, crate::setup::table::DMA);
    assert_eq!(press(&mut f, &mut m, Key::Enter), Act::Draw);
    assert_eq!(f.note, b"Locked");
    assert_eq!(press(&mut f, &mut m, Key::Undo), Act::Draw);
    assert_eq!(f.note, b"Nothing to undo");
}

/// The display always shows the resolution the values name, a save comes
/// only from a key, and every road from any page leads out.
#[test]
fn any_keys_in_any_order_keep_the_display_and_the_values_together() {
    const KEYS: [Key; 11] = [
        Key::Move(Move::Up),
        Key::Move(Move::Down),
        Key::Move(Move::Left),
        Key::Move(Move::Right),
        Key::Move(Move::NextSection),
        Key::Move(Move::PrevSection),
        Key::Enter,
        Key::Esc,
        Key::Save,
        Key::Undo,
        Key::Other,
    ];
    let mut b = Bytes(23);
    for _ in 0..3000 {
        let (mut m, mut f) = (model(laptop()), Flow::new(b.next().is_multiple_of(2)));
        at(&mut f, rec::MODE);
        let mut shown = 0;
        for _ in 0..60 {
            let key = !b.next().is_multiple_of(3);
            let act = if key {
                press(&mut f, &mut m, KEYS[b.next() as usize % KEYS.len()])
            } else {
                wait(&mut f, &mut m).1
            };
            match act {
                Act::SetMode(v) if b.next().is_multiple_of(4) && f.page != Page::Options => {
                    let _ = v;
                    f.mode_refused(&mut m);
                }
                Act::SetMode(v) => shown = v,
                Act::Save => {
                    assert!(key, "saved with no key");
                    break;
                }
                Act::Start => break,
                _ => {}
            }
            assert_eq!(shown, m.effective()[rec::MODE], "{:?}", f.page);
        }
    }
}
