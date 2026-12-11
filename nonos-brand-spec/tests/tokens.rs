// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The palette legible where it is drawn, the motion curves on their ends
//! and in their order, and the durations inside the brand window.

use nonos_brand_spec::contrast::ratio;
use nonos_brand_spec::motion::{ease, progress, Curve, ONE, PANEL_MS, QUICK_MS, STEP_MS};
use nonos_brand_spec::palette::*;
use nonos_brand_spec::type_ramp::{px, Step};

#[test]
fn contrast_matches_the_wcag_reference_points() {
    assert_eq!(ratio(0xFF00_0000, 0xFFFF_FFFF), 2100);
    assert_eq!(ratio(0xFF77_7777, 0xFFFF_FFFF), 448);
}

#[test]
fn text_reads_on_every_ground() {
    for ground in [GROUND, GROUND_FOOT, SURFACE, RAISED] {
        assert!(ratio(TEXT, ground) >= 700, "text on {ground:08x}");
        assert!(ratio(TEXT_2, ground) >= 450, "text-2 on {ground:08x}");
        assert!(ratio(TEXT_3, ground) >= 450, "text-3 on {ground:08x}");
        for status in [CYAN, WARN, BAD] {
            assert!(ratio(status, ground) >= 450, "{status:08x} on {ground:08x}");
        }
    }
}

#[test]
fn high_contrast_reads_at_seven_to_one() {
    use nonos_brand_spec::palette::high_contrast as hc;
    for t in [hc::TEXT, hc::TEXT_2, hc::TEXT_3, hc::CYAN, hc::WARN, hc::BAD] {
        assert!(ratio(t, hc::GROUND) >= 700, "{t:08x}");
    }
}

#[test]
fn the_curves_start_and_end_where_they_should_and_never_turn_back() {
    for c in [Curve::Linear, Curve::Settle, Curve::Leave] {
        assert_eq!(ease(c, 0), 0);
        assert_eq!(ease(c, ONE), ONE);
        assert!((1..=ONE).all(|t| ease(c, t) >= ease(c, t - 1)), "{c:?} turns back");
    }
    assert!((1..ONE).all(|t| ease(Curve::Settle, t) >= t && ease(Curve::Leave, t) <= t));
    assert_eq!(progress(500, 0), ONE);
    assert_eq!(progress(100, 200), ONE / 2);
}

#[test]
fn transitions_take_150_to_250_ms() {
    assert!([QUICK_MS, STEP_MS, PANEL_MS].iter().all(|&ms| (150..=250).contains(&ms)));
}

#[test]
fn the_ramp_steps_by_about_one_fifth() {
    let ramp = [Step::Label, Step::Caption, Step::Body, Step::Heading, Step::Lead];
    for w in ramp.windows(2) {
        let r = px(w[1]) * 1000 / px(w[0]);
        assert!((1130..=1270).contains(&r), "{:?} to {:?} is {r}", w[0], w[1]);
    }
}
