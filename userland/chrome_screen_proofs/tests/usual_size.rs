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

use nonos_toolkit::decorations::{accessory_rect_at, titlebar_h_at, TITLEBAR_H};
use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::design::size::TABS_H;
use nonos_toolkit::font::ttf::text_scale;
use nonos_toolkit::widgets::Tabs;

const USUAL: u8 = 1;

/* The sizes every window has today: at the usual text size the title bar is
 * TITLEBAR_H at the display scale, and a tab in it is TABS_H tall. A change
 * that lets the chrome follow the text size must keep these. */
#[test]
fn at_the_usual_text_size_the_bar_and_its_tabs_keep_their_sizes() {
    let labels = ["Inbox", "Notes"];
    text_scale::set_steps(USUAL);
    for q in [4u32, 5, 6, 8] {
        set_scale(q);
        let bar = titlebar_h_at(q);
        assert_eq!(bar, TITLEBAR_H * q / 4, "q={q}: the usual bar moved");
        let a = accessory_rect_at(1600, 900, false, 600, q).expect("room beside the title");
        let tab = Tabs::new(&labels, 0).tab(a, 0).expect("a first tab");
        assert_eq!(tab.h, scale().px(TABS_H).min(a.h), "q={q}: the usual tab moved");
        assert!(tab.y >= a.y && tab.y + tab.h <= a.y + a.h, "q={q}: tab outside the bar");
    }
}
