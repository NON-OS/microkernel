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
//! The gate of the flight recorder: a game recorded frame by frame, then rewound
//! to moments in it, replayed from its bytes alone, and forked and replayed,
//! draws every frame it drew while it was played, pixel for pixel.

use city_proofs::{draw, TERMINAL16};
use nonos_city::recorder::{fork, fork_tape, Tape};
use nonos_city::City;
use nonos_eventlog::*;

const W: u32 = 480;
const H: u32 = 270;

/// The records of the fixture played into a new log one at a time, the owner
/// halting agents as it goes; a frame drawn whenever the clock is about to
/// move on, as the capsule draws after a look has written all of its
/// moment records.
fn play(steps: usize) -> (LogWriter, Vec<(u64, Vec<u32>)>) {
    let mut w = LogWriter::new(LogHeader { log_id: [3; 16], start_ms: 9_000 });
    let mut tape = Tape::new(City::new(), 0);
    let mut frames = Vec::new();
    let records: Vec<_> = LogReader::new(TERMINAL16).unwrap().map(Result::unwrap).collect();
    for (i, r) in records.iter().take(steps).enumerate() {
        let event = r.event().unwrap();
        if matches!(event, Event::Seal(_)) {
            continue;
        }
        w.append(r.head.t_ms, &event).unwrap();
        if i % 40 == 7 {
            let halt = Command { op: CommandOp::Halt, agent: (i % 16) as u16, task: 0, arg: "" };
            w.append(r.head.t_ms, &Event::Command(halt)).unwrap();
        }
        tape.catch_up(w.bytes()).unwrap();
        let moves_on = records.get(i + 1).is_none_or(|next| next.head.t_ms > r.head.t_ms);
        if i % 25 == 0 && moves_on {
            let now = tape.head().t_ms;
            frames.push((now, draw(tape.head(), now, W, H)));
        }
    }
    (w, frames)
}

#[test]
fn a_rewound_game_draws_every_frame_it_drew() {
    let (w, frames) = play(600);
    assert!(frames.len() >= 15, "{} frames recorded", frames.len());
    let mut tape = Tape::new(City::new(), 0);
    tape.catch_up(w.bytes()).unwrap();
    for (now, frame) in frames.iter().rev() {
        assert_eq!(&draw(&tape.at(w.bytes(), *now), *now, W, H), frame, "at {now}");
    }
}

#[test]
fn a_game_replayed_from_its_bytes_alone_is_the_same_game() {
    let (w, frames) = play(400);
    let saved = w.bytes().to_vec();
    let mut tape = Tape::new(City::new(), 0);
    tape.catch_up(LogWriter::resume(saved.clone()).unwrap().bytes()).unwrap();
    let (now, last) = frames.last().unwrap();
    assert_eq!(&draw(&tape.at(&saved, *now), *now, W, H), last);
}

#[test]
fn a_forked_game_replays_exactly_on_its_parent() {
    let (w, _) = play(500);
    let mut ptape = Tape::new(City::new(), 0);
    ptape.catch_up(w.bytes()).unwrap();
    let cut = 211;
    let mut f = fork(w.bytes(), cut, [4; 16]).unwrap();
    let mut live = Tape::new(ptape.at_record(w.bytes(), cut), ptape.at_record(w.bytes(), cut).t_ms);
    live.catch_up(f.bytes()).unwrap();
    let mut frames = Vec::new();
    for i in 0..30u16 {
        let path = format!("fork/branch/f{i}.rs");
        let e = Edit { task: 900, agent: i % 4, added: 60, removed: 0, size: 1, path: &path };
        f.append(i as u64 * 50, &Event::Edit(e)).unwrap();
        live.catch_up(f.bytes()).unwrap();
        frames.push((live.head().t_ms, draw(live.head(), live.head().t_ms, W, H)));
    }
    let replayed = fork_tape(&ptape, w.bytes(), f.bytes()).unwrap();
    for (now, frame) in &frames {
        assert_eq!(&draw(&replayed.at(f.bytes(), *now), *now, W, H), frame, "fork at {now}");
    }
}
