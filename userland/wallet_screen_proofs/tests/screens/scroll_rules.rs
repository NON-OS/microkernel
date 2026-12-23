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

//! The two largest Text sizes, where a screen is taller than the window:
//! the main area scrolls by wheel under a column and a row of buttons that
//! stay, and a control takes presses only while it is in sight.

use nonos_app_skeleton::{InputEvent, InputKind};
use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::ttf::text_scale::set_steps;
use wallet_screen_proofs::wallet::event::on_event;
use wallet_screen_proofs::wallet::look::ink::GROUND;
use wallet_screen_proofs::wallet::screen::hits::{self, Press};
use wallet_screen_proofs::wallet::state::State;

use crate::golden::check;
use crate::sides::{shot, USUAL};

/// "Very large" and "Largest", the last twice the usual size.
const LARGEST: [u8; 2] = [6, 7];

fn drawn(state: &State, steps: u8) -> Vec<Press> {
    shot(state, 6, steps);
    (0..hits::count()).filter_map(|i| hits::nth(i).map(|(p, _)| p)).collect()
}

/// Turn the wheel `notches` down at `steps`, as the wallet takes it.
fn wheel(state: &mut State, steps: u8, notches: i32) {
    drawn(state, steps);
    set_scale(6);
    set_steps(steps);
    let e = InputEvent {
        kind: InputKind::Wheel,
        flags: 0,
        code: 0,
        x: 900,
        y: 500,
        delta_x: 0,
        delta_y: -notches,
        timestamp_ns: 0,
    };
    on_event(state, e);
    set_steps(USUAL);
}

/// The screens drawn scrolled, by golden name, at 1920x1080, as a release has
/// them: a development build lists one more network.
fn screens() -> Vec<(&'static str, State, u8, i32)> {
    if nonos_nox_config::SEPOLIA_SHIELD {
        return Vec::new();
    }
    vec![
        ("side_s6_settings", crate::settings_states::refused(), 6, 0),
        ("side_s7_settings_end", crate::settings_states::settings(), 7, 50),
        ("side_s7_send_private_end", crate::private_states::filled(), 7, 50),
        ("side_s7_review_private", crate::private_states::review(), 7, 0),
        ("side_s7_review_public", crate::send_states::review(), 7, 0),
        ("side_s7_home_unread", crate::side_states::unread(), 7, 0),
        ("side_s7_notes_end", crate::notes_states::notes(), 7, 50),
    ]
}

/// The route, network and block stand under the last place at every Text
/// size, and no place reaches into them.
fn foot_in_sight(state: &State) {
    use wallet_screen_proofs::wallet::look::kind::Kind;
    use wallet_screen_proofs::wallet::look::pen::line;
    for steps in 0..=7 {
        let s = shot(state, 6, steps);
        set_steps(steps);
        let l = line(Kind::Foot);
        set_steps(USUAL);
        let top = s.h - scale().px(30) - 3 * l;
        let places = (0..hits::count()).filter_map(hits::nth);
        let low = places.filter(|(p, _)| matches!(p, Press::Place(_))).map(|(_, r)| r.y + r.h);
        assert!(low.max().expect("places") <= top, "a place reaches the foot at {steps}");
        for n in 0..3 {
            let mut band = (top + n * l)..(top + (n + 1) * l);
            let lit = |y: u32| (0..scale().px(224)).any(|x| s.px[(y * s.w + x) as usize] != GROUND);
            assert!(band.any(lit), "line {n} of the foot is missing at {steps}");
        }
    }
}

/// No control of the content reaches into the row of buttons, where the
/// content is cleared.
fn above_buttons(state: &State, steps: u8) {
    shot(state, 6, steps);
    let all: Vec<_> = (0..hits::count()).filter_map(hits::nth).collect();
    let row = all.iter().find(|(p, _)| *p == Press::Footer(0)).map(|(_, r)| r.y);
    let row = row.expect("a row of buttons");
    for (p, r) in all.iter().filter(|(p, _)| !matches!(p, Press::Footer(_) | Press::Place(_))) {
        assert!(r.y + r.h < row, "{p:?} reaches into the buttons");
    }
}

pub fn scroll_all() {
    for state in [crate::private_states::review(), crate::side_states::unread()] {
        foot_in_sight(&state);
    }
    for steps in LARGEST {
        above_buttons(&crate::private_states::filled(), steps);
        above_buttons(&crate::pool_forms::withdraw(), steps);
    }
    for steps in LARGEST {
        let mut s = crate::settings_states::refused();
        assert!(!drawn(&s, steps).contains(&Press::Row(8)), "the last row is out of sight");
        wheel(&mut s, steps, 50);
        assert!(s.scroll > 0 && s.scroll == hits::limit(), "the wheel stops at the end");
        assert!(drawn(&s, steps).contains(&Press::Row(8)), "scrolled, it takes presses");
        assert!(drawn(&s, steps).contains(&Press::Place(5)), "the column stays");
    }
    let mut s = crate::activity_states::many();
    wheel(&mut s, USUAL, 50);
    assert!(s.scroll > 0, "every row of Activity can be reached");
    let mut s = crate::settings_states::settings();
    wheel(&mut s, USUAL, 50);
    assert_eq!(s.scroll, 0, "nothing to scroll at the usual size");
    /* Unscrolled, what a home draws in the top margin, the wolf's ears,
     * is kept: only scrolled content is cleared there. */
    let home = shot(&crate::side_states::private_home(), 6, USUAL);
    let (left, margin) = (scale().px(232) + 4, scale().px(44));
    let ears = (0..margin).flat_map(|y| (left..home.w).map(move |x| (x, y)));
    assert!(ears.filter(|(x, y)| home.px[(y * home.w + x) as usize] != GROUND).count() > 0);
    for (name, mut state, steps, notches) in screens() {
        if notches > 0 {
            wheel(&mut state, steps, notches);
        }
        check(name, &shot(&state, 6, steps));
    }
}
