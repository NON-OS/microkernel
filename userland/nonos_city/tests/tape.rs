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
//! The tape stands in any moment exactly: the city at a time, or after a
//! record, is the city replaying the log that far gives, at every moment of
//! a long log whose keyframes have been thinned.

use nonos_city::recorder::{Tape, MAX_KEYS};
use nonos_city::City;
use nonos_eventlog::*;

fn long_log(n: u32) -> LogWriter {
    let mut w = LogWriter::new(LogHeader { log_id: [5; 16], start_ms: 1_000 });
    for i in 0..n {
        let path = format!("src/m{}/f{}.rs", i % 11, i % 97);
        let e = Edit {
            task: i / 50,
            agent: (i % 9) as u16,
            added: i % 40 + 1,
            removed: i % 7,
            size: 9,
            path: &path,
        };
        w.append(i as u64 * 7 / 3, &Event::Edit(e)).unwrap();
        if i % 13 == 0 {
            let tests = TestRun {
                task: i / 50,
                passed: i % 5,
                failed: i % 3,
                ignored: 0,
                duration_ms: 1,
                sealed: false,
                suite: "s",
            };
            w.append(i as u64 * 7 / 3, &Event::TestRun(tests)).unwrap();
        }
    }
    w
}

fn replay_until(log: &[u8], keep: impl Fn(&RecordHead) -> bool) -> City {
    let mut c = City::new();
    LogReader::new(log)
        .unwrap()
        .map(Result::unwrap)
        .take_while(|r| keep(&r.head))
        .for_each(|r| c.apply(&r));
    c
}

#[test]
fn every_moment_is_the_replay_to_it() {
    let w = long_log(5000);
    let mut tape = Tape::new(City::new(), 0);
    tape.catch_up(w.bytes()).unwrap();
    let (first, last) = tape.span();
    assert_eq!(first, 0);
    for t in (first..=last + 5).step_by(397).chain([1, 2, last - 1, last]) {
        assert_eq!(tape.at(w.bytes(), t), replay_until(w.bytes(), |h| h.t_ms <= t), "at {t}");
    }
}

#[test]
fn every_record_is_the_replay_through_it_however_the_log_grew() {
    let whole = long_log(3000);
    let mut w = LogWriter::new(LogHeader { log_id: [5; 16], start_ms: 1_000 });
    let mut tape = Tape::new(City::new(), 0);
    for (n, r) in LogReader::new(whole.bytes()).unwrap().map(Result::unwrap).enumerate() {
        if !matches!(r.event().unwrap(), Event::Seal(_)) {
            w.append(r.head.t_ms, &r.event().unwrap()).unwrap();
        }
        if n % 211 == 0 {
            tape.catch_up(w.bytes()).unwrap();
        }
    }
    tape.catch_up(w.bytes()).unwrap();
    assert_eq!(w.bytes(), whole.bytes(), "the same log, grown a record at a time");
    for seq in [0u64, 1, 255, 256, 257, 1023, 2999] {
        assert_eq!(
            tape.at_record(w.bytes(), seq),
            replay_until(w.bytes(), |h| h.seq <= seq),
            "seq {seq}"
        );
    }
}

#[test]
fn a_long_tape_keeps_a_bounded_number_of_keyframes() {
    let w = long_log(60_000);
    let mut tape = Tape::new(City::new(), 0);
    tape.catch_up(w.bytes()).unwrap();
    assert!(tape.keyframes() <= MAX_KEYS, "{} keyframes kept", tape.keyframes());
    let t = tape.span().1 / 3;
    assert_eq!(tape.at(w.bytes(), t), replay_until(w.bytes(), |h| h.t_ms <= t));
}

#[test]
fn a_scrub_moved_forward_and_back_is_the_replay_to_each_moment() {
    let w = long_log(4000);
    let mut tape = Tape::new(City::new(), 0);
    tape.catch_up(w.bytes()).unwrap();
    let mut s = tape.scrub(w.bytes(), 100);
    for t in [100u64, 101, 900, 900, 4000, 2000, 2001, 9000, 9300, 50] {
        tape.forward(w.bytes(), &mut s, t);
        assert_eq!(s.city, replay_until(w.bytes(), |h| h.t_ms <= t), "at {t}");
    }
}
