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

//! A FLUSH of the primary during SCANOUT brings the primary back whole, then
//! lets the client's buffer go.

use super::wire_direct_tests::{clean, direct_rig, req, shadow, A};
use crate::engine::pipe::Pipe;
use crate::tests::wire_rig::{h0, shadow_bytes};
use nonos_gfx_serve::Display;
use nonos_gfx_wire::Rect;

#[test]
fn a_flush_brings_the_primary_back_whole_then_lets_the_client_go() {
    let (mut d, model) = direct_rig();
    let px = shadow_bytes(0xFF12_3456);
    d.scanout(0, &req(A), &shadow(&px)).unwrap();
    // The compositor composes whole on leaving; the driver copies whole
    // whatever it sends.
    let small = Rect { x: 0, y: 0, width: 8, height: 8 };
    d.flush(0, &[small], &shadow(&px)).unwrap();
    let m = model.borrow();
    assert_eq!(m.pixel(Pipe::A, 1000, 900), Some(0xFF12_3456), "the primary, everywhere");
    assert_eq!(m.shown(Pipe::A, 1900, 8), m.pixel(Pipe::A, 1900, 8), "the band plane is off");
    drop(m);
    assert!(h0(&d).frames.lent.is_empty());
    assert_eq!(h0(&d).frames.given, [A]);
    assert!(h0(&d).direct.shown.is_none());
    // And the next flush keeps both surfaces whole.
    d.flush(0, &[small], &shadow(&px)).unwrap();
    assert_eq!(model.borrow().pixel(Pipe::A, 1000, 900), Some(0xFF12_3456));
    clean(&model);
}
