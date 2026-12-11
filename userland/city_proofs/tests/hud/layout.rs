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
//! Nothing at the top centre overlaps: while a recording is replayed, the
//! banner and the street or spectate caption below it are apart at both
//! sizes the design set is taken at.

use nonos_app_skeleton::PaintBuffer;

use super::city::hud::layout::{banner, spectate, street, top_centre, Rect};

fn apart(a: Rect, b: Rect) -> bool {
    a.0 + a.2 <= b.0 || b.0 + b.2 <= a.0 || a.1 + a.3 <= b.1 || b.1 + b.3 <= a.1
}

#[test]
fn the_replay_banner_never_covers_a_caption() {
    for (w, h) in [(1920u32, 1080u32), (3840, 2160)] {
        let mut px = vec![0u32; (w * h) as usize];
        let fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
        let b = banner(&fb, "0123456789abcdef0123456789abcdef.nevl");
        for caption in [street(w, true, false), street(w, true, true), spectate(w, true)] {
            assert!(apart(b, caption), "{w}x{h}: banner {b:?} over caption {caption:?}");
        }
        assert!(!apart(b, street(w, false, false)), "{w}x{h}: without the move they would meet");
    }
}

#[test]
fn with_no_replay_the_captions_keep_the_top() {
    assert!(top_centre(false) < top_centre(true));
    assert_eq!(street(1920, false, false).1, top_centre(false));
    assert_eq!(spectate(1920, false).1, top_centre(false));
}
