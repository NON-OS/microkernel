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

//! The desktop's first frame is drawn on its surfaces in place: before the
//! shell has registered them nothing reads them, so no frame the size of
//! the screen is made on the heap to be copied over, and none is kept.

use demo_screen_proofs::desk::paint_seen;

#[test]
fn the_first_frame_keeps_no_frame_on_the_heap() {
    for (w, h) in [(1024, 768), (1920, 1080), (3840, 2160)] {
        let (desk, held) = paint_seen(w, h, |_| {}, |c| c.back.capacity());
        assert_eq!(held, 0, "{w}x{h}: a frame was made on the heap");
        assert!(desk.chrome.iter().any(|&p| p != 0), "{w}x{h}: the chrome was drawn");
    }
}
