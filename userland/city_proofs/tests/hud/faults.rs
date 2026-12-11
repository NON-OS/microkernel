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
//! A failure the city meets is named on the display: the latest shows in
//! ember over the keys with its count, then goes once it is old.

use city_proofs::{replay, TERMINAL16};
use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::Playhead;
use nonos_city::{render, Frame, Stats};
use nonos_eventlog::LogError;

use super::city::fault::{Fault, Faults, SHOWN_MS};
use super::city::hud::{self, Hud};
use super::png;
use super::shots::slider;

#[test]
fn a_failure_is_kept_by_name_and_counted() {
    let mut f = Faults::default();
    assert_eq!(f.note(5, Ok::<u8, LogError>(3), Fault::Write), Some(3));
    assert_eq!((f.last, f.count), (None, 0), "a success leaves nothing");
    assert_eq!(f.note(9, Err::<u8, _>(LogError::TextTooLong), Fault::Write), None);
    assert_eq!(f.note(12, Err::<u8, _>("disk full"), Fault::Save), None);
    assert_eq!(f.count, 2);
    assert_eq!(f.shown(12 + SHOWN_MS - 1), Some(Fault::Save("disk full")));
    assert_eq!(f.shown(12 + SHOWN_MS), None, "and goes once it is old");
    assert_eq!(Fault::Write(LogError::TextTooLong).why(), LogError::TextTooLong.says());
}

#[test]
fn every_kind_of_failure_says_what_was_being_done() {
    let e = LogError::SeqGap;
    let all = [
        Fault::Write(e),
        Fault::Fold(e),
        Fault::Look(e),
        Fault::Fork(e),
        Fault::Save("x"),
        Fault::Recordings("x"),
        Fault::Unread("x"),
        Fault::Paint("x"),
    ];
    for (i, a) in all.iter().enumerate() {
        assert!(all[i + 1..].iter().all(|b| b.what() != a.what()), "{a:?}");
    }
}

#[test]
fn the_latest_failure_shows_over_the_keys() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let draw = |hud: &Hud| {
        let mut px = vec![0u32; 1280 * 720];
        render(&city, city.t_ms, &mut Frame::new(&mut px, 1280, 1280, 720).unwrap());
        let mut fb = PaintBuffer { pixels: &mut px, stride_words: 1280, width: 1280, height: 720 };
        hud::paint(&mut fb, hud, &Stats::of(&city), &city, &slider(&city, Playhead::Live), None, 0);
        px
    };
    let mut hud = Hud::new();
    let calm = draw(&hud);
    hud.faults.note(0, Err::<(), _>("the disk refused the write"), Fault::Save);
    let failing = draw(&hud);
    assert_ne!(calm, failing, "the fault is drawn");
    png::save("city_hud_fault_1280x720", &failing, 1280);
}
