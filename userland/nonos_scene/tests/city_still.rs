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

//! A machine at rest, with the figure standing, gives a still street but
//! for the figure's breath, which costs no bytes between its frames.

use nonos_scene::{Inputs, Renderer};

#[test]
fn a_machine_at_rest_with_the_figure_still_is_a_still_picture_but_for_breath() {
    let mut r = Renderer::new(243, 66);
    let rest = Inputs::default();
    for _ in 0..30 {
        r.frame(&rest, 0.1);
    }
    // The idle figure breathes five frames a second; within one, nothing
    // moves (3.1 s to 3.11 s are both in its sixteenth).
    let a = r.frame(&rest, 0.1).to_vec();
    let b = r.frame(&rest, 0.01).to_vec();
    assert_eq!(a.iter().zip(&b).filter(|(x, y)| x != y).count(), 0);
}
