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

//! The NØNOS design tokens (the UI identity rules) hold their own rules: the
//! brand's 1.2 type ramp from a 17 px body, the spacing scale, short ordered
//! motion, and two curves that never go back on themselves.

use crate::design::easing::{apply, Curve, UNIT};
use crate::design::motion::{leave_ms, MOVE_MS, QUICK_MS, SETTLE_MS};
use crate::design::spacing::SPACE;
use crate::design::text_role::TextRole;

const RAMP: [TextRole; 3] = [TextRole::Body, TextRole::Title, TextRole::Headline];

#[test]
fn the_type_ramp_steps_by_the_brand_ratio_from_the_body() {
    for w in RAMP.windows(2) {
        let step = w[1].px() / w[0].px();
        assert!((1.14..=1.26).contains(&step), "{:?} to {:?} is {step:.2}", w[0], w[1]);
    }
    assert_eq!(TextRole::Body.px(), 17.0, "the brand's 17 px body");
}

#[test]
fn spacing_is_the_scale_and_only_the_scale() {
    let on_scale = SPACE.windows(2).all(|w| w[0] < w[1]) && SPACE.iter().all(|s| s % 4 == 0);
    assert!(on_scale && SPACE[..2] == [4, 8], "a half step, a unit, then the scale");
}

#[test]
fn motion_is_short_and_ordered() {
    let all = [QUICK_MS, SETTLE_MS, MOVE_MS];
    assert!(all.windows(2).all(|w| w[0] < w[1]) && all[2] <= 300, "{all:?}");
    for d in all {
        assert!(leave_ms(d) < d && leave_ms(d) > 0, "leaving is quicker than arriving");
    }
}

#[test]
fn settle_and_leave_run_from_start_to_end_and_never_back() {
    for c in [Curve::Settle, Curve::Leave] {
        assert_eq!((apply(c, 0), apply(c, UNIT)), (0, UNIT));
        assert!((1..=UNIT).all(|t| apply(c, t) >= apply(c, t - 1)), "{c:?} goes back");
    }
    for t in 1..UNIT {
        assert!(apply(Curve::Settle, t) >= t && apply(Curve::Leave, t) <= t);
        let m = apply(Curve::Settle, t) as i32 + apply(Curve::Leave, UNIT - t) as i32 - UNIT as i32;
        assert!(m.abs() <= 1, "not mirrors at {t}");
    }
}
