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

//! SCANOUT refused with the screen left as it was, and where the band image,
//! the two client slots and the band plane's display buffer run go.

use super::wire_direct_tests::{clean, direct_rig, req, shadow, A};
use crate::display::direct::layout;
use crate::engine::band_plane::{carve, trim, BLOCKS};
use crate::engine::ddb::Run;
use crate::engine::pipe::Pipe;
use crate::tests::wire_rig::{h0, h0m, shadow_bytes};
use nonos_gfx_serve::Display;
use nonos_gfx_wire::errno::{EINVAL, ENODEV, EPERM};
use nonos_gfx_wire::Scanout;

#[test]
fn a_refused_lend_leaves_the_screen_as_it_was() {
    let (mut d, model) = direct_rig();
    let px = shadow_bytes(0xFF04_080C);
    let before = model.borrow().pixel(Pipe::A, 500, 500);
    h0m(&mut d).frames.refuse = Some(ENODEV);
    assert_eq!(d.scanout(0, &req(A), &shadow(&px)), Err(ENODEV), "no IOMMU: never lent");
    h0m(&mut d).frames.refuse = None;
    assert_eq!(d.scanout(0, &req(0xC3), &shadow(&px)), Err(EPERM), "not shared with the driver");
    let wrong = Scanout { stride: 7676, ..req(A) };
    assert_eq!(d.scanout(0, &wrong, &shadow(&px)), Err(EINVAL));
    let small = Scanout { width: 1280, height: 720, stride: 5120, ..req(A) };
    assert_eq!(d.scanout(0, &small, &shadow(&px)), Err(EINVAL));
    assert_eq!(model.borrow().pixel(Pipe::A, 500, 500), before);
    assert!(h0(&d).frames.lent.is_empty() && h0(&d).direct.shown.is_none());
    clean(&model);
}

#[test]
fn the_band_and_two_slots_fit_between_the_cursor_and_the_surfaces() {
    let (band, slots) = layout((0, 1 << 20), 1 << 19, 2025).expect("room");
    assert_eq!(band, 64);
    assert_eq!(slots, [128, 128 + 2048]);
    assert!(slots.iter().all(|s| s % 64 == 0), "256 KiB aligned");
    assert_eq!(layout((0, 1 << 20), 128 + 4096 - 1, 2025), None, "a slot would meet a surface");
    assert_eq!(layout((1000, 3000), u32::MAX, 2025), None, "past the window");
}

#[test]
fn the_band_takes_its_run_from_the_end_of_plane_ones() {
    let run = Run { start: 0, end: 864 };
    let (one, two) = carve(run).expect("room");
    assert_eq!(
        (one, two),
        (Run { start: 0, end: 864 - BLOCKS }, Run { start: 864 - BLOCKS, end: 864 })
    );
    assert_eq!(carve(Run { start: 0, end: BLOCKS * 5 - 1 }), None);
    let on = |blocks: u32| (1 << 31) | (2 << 14) | blocks;
    let levels = [on(20), on(60), on(855), on(100), 0, 0, 0, 0];
    assert_eq!(trim(levels, 856), [on(20), on(60), on(855), on(100), 0, 0, 0, 0]);
    assert_eq!(trim(levels, 855), [on(20), on(60), 0, 0, 0, 0, 0, 0], "and every level above");
}
