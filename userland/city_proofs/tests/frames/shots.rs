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
//! The 16-agent fixture at the end of its log and mid-way, at the sizes the
//! city window opens at; and the trace proofs' records over the fixture, so
//! every landmark is seen at work in one picture.

use city_proofs::{draw, replay, replay_to, TERMINAL16};

use super::png;
use super::samples::{context, drawn};

#[test]
fn the_fixture_city_at_its_end_and_half_way() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    assert_eq!(city.agents.len(), 16);
    for (w, h) in [(1280, 720), (1920, 1080), (800, 600)] {
        let px = draw(&city, city.t_ms, w, h);
        png::save(&format!("city_terminal16_{w}x{h}"), &px, w);
    }
    let half = replay_to(TERMINAL16, 500).expect("the recorded log reads");
    let px = draw(&half, half.t_ms, 1280, 720);
    png::save("city_terminal16_half_1280x720", &px, 1280);
}

#[test]
fn every_landmark_at_work_over_the_fixture() {
    let mut city = replay(TERMINAL16).expect("the recorded log reads");
    let t = city.t_ms;
    for e in context().into_iter().chain(drawn().into_iter().map(|(_, e)| e)) {
        city.apply_event(t, &e);
    }
    let px = draw(&city, t + 300, 1920, 1080);
    png::save("city_landmarks_1920x1080", &px, 1920);
}
