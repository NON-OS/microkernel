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
//! A consent strip painted for one size of output 0, met by a flush after
//! a mode set to another: the frame is shown, the rows wait for the next
//! ask, and nothing is refused.

use nonos_gfx_serve::Display;
use nonos_gfx_wire::Rect;

use super::consent_tests::{hand, shadow};
use crate::engine::pipe::Pipe;
use crate::tests::wire_rig::{h0m, rig, shadow_bytes};

#[test]
fn a_strip_painted_for_another_size_refuses_no_frame() {
    let (mut d, model) = rig();
    let bg = shadow_bytes(0xFF00_0033);
    hand(&mut d, &bg);
    h0m(&mut d).scan.height = 1079;
    let r = Rect { x: 0, y: 1040, width: 8, height: 8 };
    d.flush(0, &[r], &shadow(&bg)).unwrap();
    assert_eq!(model.borrow().pixel(Pipe::A, 3, 1043), Some(0xFF00_0033));
}
