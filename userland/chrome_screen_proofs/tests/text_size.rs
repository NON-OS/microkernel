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

//! The title bar and a tab strip in it, at every display scale and every
//! text size: the title's line fits the bar, and a tab placed in the bar's
//! widget area is tall enough for its label's line and stays inside that
//! area. At the usual text size both keep the sizes they always had, so no
//! window moves for people who never change the setting.

use nonos_toolkit::decorations::{accessory_rect_at, scaled_px, titlebar_h_at, TITLE_PX};
use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::design::text_role::TextRole;
use nonos_toolkit::font::ttf::{line_height, text_scale};
use nonos_toolkit::widgets::Tabs;

/// The text size step the policy store defaults to, which every window
/// is drawn at until the setting is changed.
fn line(px: f32) -> u32 {
    line_height(px).max(0) as u32
}

#[test]
fn the_title_bar_and_its_tabs_fit_their_text_at_every_size() {
    let labels = ["Inbox", "Notes"];
    for q in [4u32, 5, 6, 8] {
        set_scale(q);
        for step in 0..text_scale::step_count() {
            text_scale::set_steps(step);
            let at = format!("q={q} text step {step}");
            let bar = titlebar_h_at(q);
            assert!(line(scaled_px(TITLE_PX, q)) <= bar, "{at}: title over a {bar} px bar");
            let a = accessory_rect_at(1600, 900, false, 600, q).expect("room beside the title");
            let tab = Tabs::new(&labels, 0).tab(a, 0).expect("a first tab");
            let label = line(scale().font(TextRole::Body.px()));
            assert!(label <= tab.h, "{at}: a {label} px label in a {} px tab", tab.h);
            assert!(tab.y >= a.y && tab.y + tab.h <= a.y + a.h, "{at}: tab outside the bar");
        }
    }
    text_scale::set_steps(1);
}
