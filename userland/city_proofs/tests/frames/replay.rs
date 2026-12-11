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
//! Replay is exact: the same log draws the same frame every time, folding
//! it in pieces draws what folding it whole draws, and the fixture frame
//! has one hash, held here, that the integer-only renderer must give on
//! every architecture the proofs run on.

use city_proofs::{draw, frame_hash, replay, replay_to, TERMINAL16};
use nonos_city::City;
use nonos_eventlog::LogReader;

/// The fixture at the time of its last record, 1280x720.
const FIXTURE_END_1280X720: &str =
    "db82123aaa98662ee712005492f121fc734dfbe27ba65f86a403fcb728782f58";

#[test]
fn a_log_replayed_twice_draws_the_same_frame() {
    let (a, b) = (replay(TERMINAL16), replay(TERMINAL16));
    assert_eq!(a, b);
    assert_eq!(draw(&a, a.t_ms, 1280, 720), draw(&b, b.t_ms, 1280, 720));
}

#[test]
fn folding_in_pieces_is_folding_whole() {
    let whole = replay(TERMINAL16);
    let mut pieces = City::new();
    let records: Vec<_> = LogReader::new(TERMINAL16).unwrap().map(Result::unwrap).collect();
    for chunk in records.chunks(37) {
        let mut copy = pieces.clone();
        chunk.iter().for_each(|r| copy.apply(r));
        pieces = copy;
    }
    assert_eq!(pieces, whole);
}

#[test]
fn a_rewind_is_the_city_as_it_was() {
    let records = LogReader::new(TERMINAL16).unwrap().count();
    let early = replay_to(TERMINAL16, records / 3);
    let mut again = City::new();
    LogReader::new(TERMINAL16).unwrap().take(records / 3).for_each(|r| again.apply(&r.unwrap()));
    assert_eq!(draw(&early, early.t_ms, 640, 360), draw(&again, early.t_ms, 640, 360));
    assert!(early.buildings.len() < replay(TERMINAL16).buildings.len());
}

#[test]
fn the_fixture_frame_has_its_hash() {
    let city = replay(TERMINAL16);
    let got = frame_hash(&draw(&city, city.t_ms, 1280, 720));
    assert_eq!(got, FIXTURE_END_1280X720);
}
