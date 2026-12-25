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
//! Airplane mode on the menu bar (state/indicators/airplane_text.rs): the
//! words "Airplane mode" while it is on, "Airplane" on a bar with room for
//! one word only, and nothing while it is off or when not even that fits.
//! The bar reads the setting with the clock's, and draws the words left of
//! the heat (render/topbar/status.rs).

use crate::airplane_text::{fitted, LONG, SHORT};

#[test]
fn off_the_bar_says_nothing() {
    assert_eq!(fitted(false, |_| true), b"");
}

#[test]
fn on_the_bar_says_airplane_mode_and_gives_up_a_word_before_the_mode() {
    assert_eq!(fitted(true, |_| true), b"Airplane mode");
    assert_eq!(fitted(true, |w| w.len() <= SHORT.len()), b"Airplane");
    assert_eq!(fitted(true, |_| false), b"", "no room at all: nothing is cut");
    assert!(LONG.starts_with(SHORT));
}

#[test]
fn the_bar_follows_the_setting_and_draws_it() {
    let refresh =
        include_str!("../../../../capsule_desktop_shell/src/server/runner/refresh_clock.rs");
    assert!(refresh.contains("airplane::follow(ctx.ports.policy_port)"));
    let status = include_str!("../../../../capsule_desktop_shell/src/render/topbar/status.rs");
    let heat = status.find("super::heat::heat(ctx, x)").expect("heat");
    let air = status.find("super::airplane::airplane(ctx, room)").expect("airplane drawn");
    assert!(heat < air, "left of the heat");
}
