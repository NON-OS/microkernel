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

//! A layer with no area, flat in one direction or both: a change of what it
//! draws repaints nothing, as it covers no pixel of the screen.

use crate::damage::Rect;
use crate::scene::Content;
use crate::state::content_rule::repaint;
use crate::tests::scene::frame_util::layer;

#[test]
fn a_change_of_content_on_a_flat_layer_repaints_nothing() {
    let c = Content { handle: 9, x: 0, y: 0, opaque: true, view: (0, 0, 4, 4) };
    let area = Rect { x: 0, y: 0, width: 4, height: 4 };
    for (w, h) in [(0, 30), (40, 0), (0, 0)] {
        let was = layer(7, 100, 50, w, h, 2);
        assert!(repaint(&was, c, area).is_none(), "a {w}x{h} layer covers nothing");
    }
    let was = layer(7, 100, 50, 1, 1, 2);
    let one = repaint(&was, c, area).map(|r| (r.x, r.y, r.width, r.height));
    assert_eq!(one, Some((100, 50, 1, 1)), "one pixel is still the whole layer");
}
