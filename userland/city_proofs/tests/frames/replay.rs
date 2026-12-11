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
use nonos_city::{City, Frame, Renderer};
use nonos_eventlog::{LogError, LogReader, HEADER_LEN};

/// The fixture at the time of its last record, 1280x720.
const FIXTURE_END_1280X720: &str =
    "1bc3a514433c295f3676c3d32e816cbff559c09cff79c44c836b1a360e3da69c";

#[test]
fn a_log_replayed_twice_draws_the_same_frame() {
    let (a, b) = (
        replay(TERMINAL16).expect("the recorded log reads"),
        replay(TERMINAL16).expect("the recorded log reads"),
    );
    assert_eq!(a, b);
    assert_eq!(draw(&a, a.t_ms, 1280, 720), draw(&b, b.t_ms, 1280, 720));
}

#[test]
fn a_log_that_does_not_read_is_refused_not_drawn() {
    assert_eq!(replay(&TERMINAL16[..8]), Err(LogError::Truncated));
    let mut cut = TERMINAL16.to_vec();
    cut[HEADER_LEN + 1] ^= 0xff;
    assert!(replay(&cut).is_err());
}

#[test]
fn folding_in_pieces_is_folding_whole() {
    let whole = replay(TERMINAL16).expect("the recorded log reads");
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
    let early = replay_to(TERMINAL16, records / 3).expect("the recorded log reads");
    let mut again = City::new();
    LogReader::new(TERMINAL16).unwrap().take(records / 3).for_each(|r| again.apply(&r.unwrap()));
    assert_eq!(draw(&early, early.t_ms, 640, 360), draw(&again, early.t_ms, 640, 360));
    assert!(
        early.buildings.len() < replay(TERMINAL16).expect("the recorded log reads").buildings.len()
    );
}

#[test]
fn the_fixture_frame_has_its_hash() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let got = frame_hash(&draw(&city, city.t_ms, 1280, 720));
    assert_eq!(got, FIXTURE_END_1280X720);
}

#[test]
fn the_cached_renderer_draws_what_render_draws() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let mut renderer = Renderer::new();
    for (now, (w, h)) in [(0, (640, 360)), (city.t_ms, (640, 360)), (city.t_ms + 50, (800, 600))] {
        let mut px = vec![0u32; w * h];
        let mut f = Frame::new(&mut px, w, w as u32, h as u32).unwrap();
        renderer.render(&city, now, &mut f).expect("a test frame fits");
        assert_eq!(px, draw(&city, now, w as u32, h as u32), "at {now}, {w}x{h}");
    }
}
