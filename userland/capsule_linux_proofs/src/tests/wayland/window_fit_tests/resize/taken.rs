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

//! What a client may ask: an edge or a corner and nothing else, and a resize
//! told only to a window in its own size.

use crate::fit::place::origin;
use crate::fit::{Fit, Held, Mode, Sides};

#[test]
fn a_client_names_an_edge_or_a_corner_and_nothing_else() {
    let s = |e| Sides::of_edge(e);
    assert_eq!(s(10), Sides { right: true, bottom: true, ..Sides::default() });
    assert_eq!(s(5), Sides { left: true, top: true, ..Sides::default() });
    assert_eq!(s(1), Sides { top: true, ..Sides::default() });
    for none in [0, 3, 12, 15, 16, 26, u32::MAX] {
        assert!(!s(none).any(), "{none}");
    }
}

#[test]
fn a_resize_is_told_only_to_a_window_in_its_own_size() {
    let mut fit = Fit::default();
    let rect = (100, 80, 450, 330);
    let told = fit.resize(rect, Held::default(), 7).expect("in its own size");
    assert_eq!((told.mode, told.rect, told.serial), (Mode::Normal, Some(rect), 7));
    fit.ack(7);
    assert_eq!(origin(fit.due(), Some((100, 80)), 474, 370), (100, 80));
    fit.shown();
    let fill = (0, 30, 1920, 1050);
    let s = fit.ask(Mode::Maximized, Some(rect), fill, 8).expect("maximize").serial;
    assert!(fit.resize(rect, Held::default(), 9).is_none(), "on its way to filling the display");
    fit.ack(s);
    fit.shown();
    assert!(fit.resize(rect, Held::default(), 10).is_none(), "maximized");
}
