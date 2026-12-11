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

//! Setup content bounds under the shared layout.

use crate::displays::{canvases, Canvas};
use crate::wizard_layout::{layout, most_body, window, Layout, QWEN_AFTER_LINES};

fn each() -> Vec<(Canvas, Layout)> {
    canvases().into_iter().map(|c| (c, layout(c.width, c.height))).collect()
}

/// What each screen puts under its title at most: list rows, body lines and
/// gaps between them, as its draw function lays them out.
const SCREENS: [(&str, u32, u32, u32); 12] = [
    // As many rows as the keyboard drivers have layouts.
    ("keyboard", nonos_keymap::POLICY_LAYOUTS.len() as u32, 0, 0),
    // The name as typed; the three rules; why the last key was refused.
    ("name", 1, 4, 2),
    ("time zone", 1, 0, 0),
    // Three modes and up to six explanation lines.
    ("mode", 3, 6, 1),
    // No network and six heard; the driver, the passphrase and its rule, what
    // the row does, WPA3, remembering, the wired card.
    ("network", 7, 7, 1),
    // Three routes; three lines on the route, a blank, two on changing it.
    ("route", 3, 6, 1),
    ("privacy", 0, 8, 0),
    ("appearance", 6, 0, 0),
    // Every optional app; "Required", its three, and three on what off means.
    ("apps", 8, 7, 2),
    ("installed software", 2, 0, 0),
    // The name as typed; four rules; why it was refused.
    ("computer name", 1, 5, 2),
    // Seven answers; six lines on what is kept.
    ("review", 0, 13, 1),
];

#[test]
fn every_screen_fits_above_the_keys() {
    for (c, l) in each() {
        let room = l.body_end - l.body_y;
        for (name, rows, lines, gaps) in SCREENS {
            // The closing rule fits in the gap after the list.
            let need = rows * l.row_h + lines * l.line_h + gaps * l.gap;
            assert!(need <= room, "{}x{}: {name} needs {need}, has {room}", c.width, c.height);
        }
        let tallest = most_body(l.row_h / l.unit) * l.unit;
        assert!(tallest <= room, "{}x{}: the tallest screen", c.width, c.height);
    }
}

/// The Qwen list is twenty-one rows: on a short canvas it shows a run of them
/// around the chosen row, and what it shows still fits.
#[test]
fn the_qwen_list_shows_what_fits_and_keeps_the_choice_in_view() {
    let rows = crate::qwen_labels::LABELS.len() as u32 + 1;
    for (c, l) in each() {
        let room = l.line_rows(QWEN_AFTER_LINES, 2);
        assert!(room >= 8, "{}x{}: only {room} Qwen rows", c.width, c.height);
        let (_, shown) = window(rows, room, 0);
        let need = shown * l.line_h + QWEN_AFTER_LINES * l.line_h + 2 * l.gap;
        assert!(need <= l.body_end - l.body_y, "{}x{}: Qwen needs {need}", c.width, c.height);
    }
    assert_eq!(rows, 21);
    for room in 1..=20 {
        for sel in 0..rows {
            let (first, shown) = window(rows, room, sel);
            assert_eq!(shown, rows.min(room));
            assert!(first <= sel && sel < first + shown, "room {room}, row {sel}");
            assert!(first + shown <= rows);
        }
    }
}
