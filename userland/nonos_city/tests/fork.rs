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
//! Forks: a fork names the chain of the parent where it was cut, its clock goes
//! on from the parent there, and its tape is the city of the parent at the cut
//! with the records of the fork laid on. A fork laid on a parent it was not
//! cut from, or on a parent whose prefix was changed, is refused.

use nonos_city::recorder::{fork, fork_tape, Tape};
use nonos_city::City;
use nonos_eventlog::*;

fn edit(path: &str, agent: u16) -> Event<'_> {
    Event::Edit(Edit { task: 1, agent, added: 30, removed: 0, size: 1, path })
}

fn parent() -> LogWriter {
    let mut w = LogWriter::new(LogHeader { log_id: [1; 16], start_ms: 50_000 });
    for i in 0..40u64 {
        w.append(i * 100, &edit(&format!("src/a/f{i}.rs"), (i % 3) as u16)).unwrap();
    }
    w
}

#[test]
fn a_fork_goes_on_from_the_parents_city_at_the_cut() {
    let p = parent();
    let mut ptape = Tape::new(City::new(), 0);
    ptape.catch_up(p.bytes()).unwrap();
    let mut f = fork(p.bytes(), 19, [2; 16]).unwrap();
    let header = LogHeader::decode(f.bytes()).unwrap();
    assert_eq!(header.start_ms, 50_000 + 1900, "the fork's clock starts at the cut");
    f.append(250, &edit("src/b/new.rs", 7)).unwrap();
    let tape = fork_tape(&ptape, p.bytes(), f.bytes()).unwrap();
    let mut want = ptape.at_record(p.bytes(), 19);
    want.apply_event(1900 + 250, &edit("src/b/new.rs", 7));
    let got = tape.head();
    assert_eq!(got.buildings, want.buildings);
    assert_eq!(got.agents, want.agents);
    assert_eq!(got.buildings.len(), 21, "twenty parent files and the fork's one");
    assert_eq!(tape.span().1, 2150);
}

#[test]
fn a_fork_on_another_past_is_refused() {
    let p = parent();
    let mut ptape = Tape::new(City::new(), 0);
    ptape.catch_up(p.bytes()).unwrap();
    let f = fork(p.bytes(), 10, [2; 16]).unwrap();
    let mut changed = p.bytes().to_vec();
    let body_byte = HEADER_LEN + RECORD_HEAD_LEN + 4;
    changed[body_byte] ^= 1;
    assert_eq!(fork_tape(&ptape, &changed, f.bytes()).err(), Some(LogError::SealMismatch));
    let mut other = LogWriter::new(LogHeader { log_id: [9; 16], start_ms: 50_000 });
    for r in LogReader::new(p.bytes()).unwrap().map(Result::unwrap) {
        if !matches!(r.event().unwrap(), Event::Seal(_)) {
            other.append(r.head.t_ms, &r.event().unwrap()).unwrap();
        }
    }
    assert_eq!(fork_tape(&ptape, other.bytes(), f.bytes()).err(), Some(LogError::SealMismatch));
    assert_eq!(
        fork(p.bytes(), 400, [2; 16]).err(),
        Some(LogError::Truncated),
        "no record 400 to cut after"
    );
}
