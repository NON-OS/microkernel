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
//! An app follows the animations of the owner setting (app_skeleton
//! runner/motion_follow.rs): with it off, an animation started afterwards is
//! at its end at once; with it on again, the animation moves; a store that
//! does not answer changes nothing. One test, since the switch is per process.

use nonos_app_skeleton::runner::motion_follow::take;
use nonos_toolkit::animation::easing::Curve;
use nonos_toolkit::animation::state::Animation;
use nonos_toolkit::animation::timing::DurationMs;
use nonos_toolkit::design::motion::SETTLE_MS;

fn started() -> Animation {
    let mut a = Animation::idle(0);
    a.start(0, 100, DurationMs(SETTLE_MS), Curve::Linear);
    a
}

#[test]
fn the_store_s_setting_decides_whether_an_animation_moves() {
    assert!(started().active, "motion is on by default");
    assert!(take(Some(false)), "turning motion off is a change");
    let off = started();
    assert_eq!((off.value, off.active), (100, false), "off: at its end at once");
    assert!(!take(Some(false)), "the same answer again changes nothing");
    assert!(!take(None), "a store that does not answer changes nothing");
    assert!(!started().active, "still off after no answer");
    assert!(take(Some(true)));
    let on = started();
    assert_eq!((on.value, on.active), (0, true), "on: it starts from where it was");
}
