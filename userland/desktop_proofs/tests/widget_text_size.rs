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

//! The controls of the toolkit at every text size up to 200%, on every display
//! scale: a button (and the button row dialogs and toasts keep), a labelled
//! icon button, a navigation item, a pill, a tab strip, a tooltip and a menu
//! rows each hold the line of their label, and at the usual size each is its 1x
//! height. Every app that lays out from the size of a control gets this. Its
//! own binary, so setting the scale and the text size races no other test.

use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::design::size::{CONTROL_H, MENU_ROW_H, NAV_H, PILL_H, TABS_H};
use nonos_toolkit::design::text_role::TextRole;
use nonos_toolkit::font::ttf::{line_height, text_scale};
use nonos_toolkit::icons::IconId;
use nonos_toolkit::widgets::menu::Item;
use nonos_toolkit::widgets::{Button, IconButton, Menu, NavItem, Pill, Tabs, Tooltip};

const TABS: [&str; 3] = ["Files", "Recent", "Tagged"];
const ITEMS: [Item; 3] = [Item::new("Open"), Item::new("Rename"), Item::new("Close")];

/// The three rows of a menu: its height less those of the empty menu.
fn menu_rows() -> u32 {
    Menu::new(&ITEMS).size().1 - Menu::new(&[]).size().1
}

/// The box of a tooltip, less the shadow under it.
fn tip() -> u32 {
    let s = scale();
    Tooltip::new("Saved").size().1 - s.hair() * 2
}

fn heights() -> [u32; 8] {
    [
        Button::new("Open").size().1,
        Button::height(),
        IconButton::new(IconId::Browser).label("Web").size().1,
        NavItem::new("Library").size().1,
        Pill::new("Done").size().1,
        Tabs::new(&TABS, 0).size().1,
        tip(),
        menu_rows() / 3,
    ]
}

#[test]
fn every_control_holds_its_label_at_every_text_size() {
    for q in [4, 5, 6, 8] {
        set_scale(q);
        let s = scale();
        text_scale::set_steps(1);
        let usual = [CONTROL_H, CONTROL_H, CONTROL_H, NAV_H, PILL_H, TABS_H, PILL_H, MENU_ROW_H];
        let usual = usual.map(|n| s.px(n));
        assert_eq!(heights(), usual, "q={q}: the usual text size moved a control");
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            let label = line_height(s.font(TextRole::Body.px())).max(0) as u32;
            for (k, h) in heights().into_iter().enumerate() {
                assert!(label <= h, "q={q} text size {steps}: control {k} is {h} for {label}");
            }
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}
