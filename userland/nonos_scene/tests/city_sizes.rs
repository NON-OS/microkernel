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

//! The street at any size and any step: a window shrunk to nothing, a
//! sliver, or far larger than the city, a frame step that is negative, not
//! a number or hours long, and a jobs board fed bytes that are no text.
//! None of it may stop the terminal: each frame is drawn, and a click
//! anywhere is answered.

use nonos_scene::{Inputs, Renderer};

#[test]
fn any_window_and_any_step_draws_a_frame() {
    for (cols, rows) in [(0, 0), (1, 1), (0, 40), (40, 0), (2, 3), (5, 200), (3000, 2), (2000, 700)]
    {
        let mut r = Renderer::new(cols, rows);
        for i in 0..40 {
            r.walk(if i < 20 { 1.0 } else { -1.0 }, 0.0, 0.5);
            assert_eq!(r.frame(&Inputs::default(), 0.5).len(), cols * rows);
            let _ = r.pointed(cols + 50);
        }
        r.board_text(&[0xff; 4000]);
        for dt in [1e9, -1.0, f32::NAN, f32::INFINITY] {
            assert_eq!(
                r.frame(&Inputs::default(), dt).len(),
                cols * rows,
                "{cols}x{rows}, step {dt}"
            );
            r.walk(1.0, 0.0, dt);
            let x = r.figure_at().0;
            assert!((14.0..=1026.0).contains(&x), "{cols}x{rows}, step {dt}: the figure at {x}");
        }
    }
}
