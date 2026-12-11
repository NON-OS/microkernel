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
//! The timeline of the capsule: live draws the head of the tape; a held moment draws
//! the replay to it; a fork cut at the moment shown hands back the log it
//! was cut from, and its tape is what replaying the fork on that log gives.

use city_proofs::TERMINAL16;
use nonos_city::recorder::{fork_tape, Bounds, Playhead, Tape};
use nonos_city::City;
use nonos_eventlog::*;

use super::city::timeline::Timeline;

fn live_log() -> (LogWriter, Tape) {
    let mut w = LogWriter::new(LogHeader { log_id: [6; 16], start_ms: 0 });
    for r in LogReader::new(TERMINAL16).unwrap().map(Result::unwrap) {
        let e = r.event().unwrap();
        if !matches!(e, Event::Seal(_)) {
            w.append(r.head.t_ms, &e).unwrap();
        }
    }
    let mut tape = Tape::new(City::new(), 0);
    tape.catch_up(w.bytes()).unwrap();
    (w, tape)
}

#[test]
fn live_is_the_head_and_a_held_moment_is_the_replay_to_it() {
    let (w, tape) = live_log();
    let now = tape.span().1 + 5_000;
    let b = Bounds { clock: now, first: tape.span().0, end: now };
    let mut tl = Timeline::new();
    assert_eq!(tl.city(&tape, w.bytes(), b), (tape.head(), now));
    tl.playhead.seek(-20_000, b);
    let at = tl.playhead.moment(b);
    let (city, shown) = tl.city(&tape, w.bytes(), b);
    assert_eq!((city, shown), (&tape.at(w.bytes(), at), at));
}

#[test]
fn a_fork_hands_back_its_parent_and_replays_on_it() {
    let (mut w, mut tape) = live_log();
    let now = tape.span().1 + 1_000;
    let b = Bounds { clock: now, first: tape.span().0, end: now };
    let mut tl = Timeline::new();
    assert!(tl.fork(&mut w, &mut tape, b, [7; 16]).unwrap().is_none(), "live has no past to cut");
    tl.playhead.seek(-15_000, b);
    let parent = tl.fork(&mut w, &mut tape, b, [7; 16]).unwrap().expect("a fork");
    assert_eq!(tl.playhead, Playhead::Live);
    assert_eq!(LogHeader::decode(w.bytes()).unwrap().log_id, [7; 16]);
    let edit = Edit { task: 99, agent: 3, added: 80, removed: 0, size: 1, path: "fork/new.rs" };
    w.append(now - tape.shift(), &Event::Edit(edit)).unwrap();
    tape.catch_up(w.bytes()).unwrap();
    let mut ptape = Tape::new(City::new(), 0);
    ptape.catch_up(parent.bytes()).unwrap();
    let replayed = fork_tape(&ptape, parent.bytes(), w.bytes()).unwrap();
    assert_eq!(replayed.head(), tape.head());
    assert_eq!(tape.head().t_ms, now, "the fork goes on at the present");
}

#[test]
fn a_saved_prefix_of_the_live_fork_replays_to_the_live_tape_at_its_last_record() {
    let (mut w, mut tape) = live_log();
    let now = tape.span().1 + 1_000;
    let b = Bounds { clock: now, first: tape.span().0, end: now };
    let mut tl = Timeline::new();
    tl.playhead.seek(-15_000, b);
    let parent = tl.fork(&mut w, &mut tape, b, [8; 16]).unwrap().expect("a fork");
    let mut saved = Vec::new();
    for (i, task) in (100u32..104).enumerate() {
        let edit = Edit { task, agent: 2, added: 10, removed: 1, size: 1, path: "fork/more.rs" };
        w.append(now - tape.shift() + i as u64, &Event::Edit(edit)).unwrap();
        if i == 1 {
            saved = w.bytes().to_vec();
        }
    }
    tape.catch_up(w.bytes()).unwrap();
    let records = LogReader::new(&saved).unwrap().count() as u64;
    let mut ptape = Tape::new(City::new(), 0);
    ptape.catch_up(parent.bytes()).unwrap();
    let replayed = fork_tape(&ptape, parent.bytes(), &saved).unwrap();
    assert_eq!(replayed.head(), &tape.at_record(w.bytes(), records - 1));
    assert_ne!(replayed.head(), tape.head(), "the live tape went on past the saved file");
}
