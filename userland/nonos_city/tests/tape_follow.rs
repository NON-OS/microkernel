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
