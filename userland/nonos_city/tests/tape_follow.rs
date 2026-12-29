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
//! A tape following a log as it is written holds the city replayed from the
//! whole log; the numbers on the display count what the city holds.

use nonos_city::{City, Stats, Tape};
use nonos_eventlog::*;

fn edit(path: &str, agent: u16) -> Event<'_> {
    Event::Edit(Edit { task: 1, agent, added: 10, removed: 0, size: 1, path })
}

#[test]
fn following_a_growing_log_is_replaying_it() {
    let mut w = LogWriter::new(LogHeader { log_id: [2; 16], start_ms: 0 });
    let mut follow = Tape::new(City::new(), 0);
    for i in 0..300u16 {
        let path = format!("src/m{}/f{i}.rs", i % 7);
        w.append(i as u64 * 10, &edit(&path, i % 5)).unwrap();
        if i % 37 == 0 {
            follow.catch_up(w.bytes()).unwrap();
        }
    }
    assert!(follow.catch_up(w.bytes()).unwrap() > 0);
    assert_eq!(follow.catch_up(w.bytes()).unwrap(), 0, "nothing new, nothing folded");
    let mut whole = City::new();
    LogReader::new(w.bytes()).unwrap().for_each(|r| whole.apply(&r.unwrap()));
    assert_eq!(*follow.head(), whole);
}

#[test]
fn the_numbers_are_the_citys() {
    let mut c = City::new();
    c.apply_event(1, &edit("a/b.rs", 1));
    c.apply_event(2, &edit("a/c.rs", 2));
    let halt = Command { op: CommandOp::Halt, agent: 2, task: 1, arg: "" };
    c.apply_event(3, &Event::Command(halt));
    let start = CapsuleStart { pid: 4, caps: 0, measurement: [0; 32], capsule: "x" };
    c.apply_event(4, &Event::CapsuleStart(start));
    c.apply_event(5, &Event::Refusal(Refusal { pid: 4, syscall: 1, killed: false, capsule: "x" }));
    let boxed = BoxRun {
        started: true,
        exit: 0,
        refused: [2, 0, 0, 0, 0, 0, 0, 0, 1, 0],
        policy: [0; 32],
        preset: "",
    };
    c.apply_event(6, &Event::BoxRun(boxed));
    let s = Stats::of(&c);
    assert_eq!(
        (s.agents, s.working, s.buildings, s.districts, s.capsules, s.refusals),
        (2, 1, 2, 1, 1, 4)
    );
}

/// A box's memory refusals, BOX REPORT v2's tenth kind, are in the City's
/// tally and its count of refusals as every other kind is.
#[test]
fn a_memory_refusal_is_tallied_with_the_other_kinds() {
    let mut c = City::new();
    let boxed = BoxRun {
        started: true,
        exit: 1,
        refused: [0, 0, 0, 0, 0, 0, 0, 0, 0, 3],
        policy: [0; 32],
        preset: "strict",
    };
    c.apply_event(1, &Event::BoxRun(boxed));
    assert_eq!(c.boxes[9], 3);
    assert_eq!(Stats::of(&c).refusals, 3);
}

/// The log of a run as its file stands after each of its steps.
fn steps(n: u16) -> Vec<Vec<u8>> {
    let mut w = LogWriter::new(LogHeader { log_id: [3; 16], start_ms: 0 });
    let mut out = vec![w.bytes().to_vec()];
    for i in 0..n {
        let path = format!("calc{i}.py");
        w.append(u64::from(i) * 100, &edit(&path, 1)).unwrap();
        out.push(w.bytes().to_vec());
    }
    out
}

#[test]
fn a_recording_followed_as_its_file_grows_draws_each_step() {
    use nonos_city::recorder::follow;
    let files = steps(5);
    let mut tape = Tape::new(City::new(), 0);
    tape.catch_up(&files[1]).unwrap();
    let mut log = files[1].clone();
    assert_eq!(follow(&mut tape, &mut log, files[3].clone()), Ok(2));
    assert_eq!(log, files[3]);
    assert_eq!(follow(&mut tape, &mut log, files[3].clone()), Ok(0), "nothing new");
    assert_eq!(follow(&mut tape, &mut log, files[5].clone()), Ok(2));
    let mut whole = City::new();
    LogReader::new(&files[5]).unwrap().for_each(|r| whole.apply(&r.unwrap()));
    assert_eq!(*tape.head(), whole, "following is replaying the whole file");
}

#[test]
fn a_file_that_shrank_is_another_log_or_does_not_read_changes_nothing() {
    use nonos_city::recorder::follow;
    let files = steps(4);
    let mut tape = Tape::new(City::new(), 0);
    tape.catch_up(&files[3]).unwrap();
    let before = tape.head().clone();
    let mut log = files[3].clone();
    assert_eq!(follow(&mut tape, &mut log, files[2].clone()), Ok(0), "shorter");
    let mut other = LogWriter::new(LogHeader { log_id: [4; 16], start_ms: 0 });
    for i in 0..9u64 {
        other.append(i, &edit("x.py", 2)).unwrap();
    }
    assert_eq!(follow(&mut tape, &mut log, other.bytes().to_vec()), Ok(0), "another log");
    // Read while the run rewrites it: its last record cut short.
    let torn = files[4][..files[4].len() - 3].to_vec();
    assert_eq!(follow(&mut tape, &mut log, torn), Err("a recording that does not read"));
    assert_eq!(log, files[3]);
    assert_eq!(*tape.head(), before);
}

#[test]
fn a_follow_is_due_at_the_live_end_every_two_seconds() {
    use nonos_city::recorder::{follow_due, FOLLOW_EVERY_MS};
    assert_eq!(FOLLOW_EVERY_MS, 2000);
    assert!(follow_due(true, 5000, 3000));
    assert!(!follow_due(true, 4999, 3000));
    assert!(!follow_due(false, 9000, 0), "a held or playing slider is not followed");
    assert!(follow_due(true, 0, 0) == false);
}
