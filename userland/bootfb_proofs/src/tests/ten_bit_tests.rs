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

//! A panel at ten bits a channel, which Apple firmware leaves: taken,
//! drawn with the colours of the kernel console, and never past its edge.

use super::firmware_model::Model;
use super::serve::{ask, run, words};
use crate::bring_up::bring_up;
use crate::fb::{Fb, Layout};
use crate::geometry::{layout_of, XRGB2101010};
use crate::packing::Packing;
use crate::ten_bit::pack;
use nonos_gfx_serve::Shadow;
use nonos_gfx_wire::{ops, Rect};

#[test]
fn a_ten_bit_panel_is_brought_up_and_a_format_past_it_is_not() {
    let (mut m, r) = Model::new(64, 16, 256, XRGB2101010, 0);
    assert_eq!(bring_up(&mut m, &r).map(|f| f.layout), Ok(Layout::TenBit));
    assert_eq!(layout_of(XRGB2101010 + 1), None);
}

#[test]
fn each_channel_packs_as_the_kernel_console_packs_it() {
    let kernel = Packing::of(XRGB2101010);
    assert_eq!(kernel.name(), b"XRGB2101010");
    for v in 0..=255u32 {
        for shift in [0, 8, 16] {
            let rgb = v << shift | 0x00A5_5A3C & !(0xFF << shift);
            assert_eq!(pack(0xFF00_0000 | rgb), kernel.pack(rgb), "{rgb:06x}");
            assert_eq!(pack(rgb), kernel.pack(rgb), "alpha reaches no colour");
            let mut px = rgb.to_le_bytes();
            kernel.repack_bgra(&mut px);
            assert_eq!(px, pack(rgb).to_le_bytes(), "the kernel present");
        }
    }
    assert_eq!(pack(0xFFFF_0000), 0x3FC0_0000, "red is highest");
}

#[test]
fn a_flush_repacks_its_rectangle_and_nothing_beside_it() {
    let mut mem = vec![0u32; 20 * 8];
    let (mut s, sf) = run(Layout::TenBit, &mut mem);
    assert_eq!(ask(&mut s, ops::FLUSH, &words(&[sf.serial, 1, 2, 1, 3, 2])).0, 0);
    let want = pack(0xFF11_2233);
    for y in 0..8 {
        for x in 0..20 {
            let inside = (2..5).contains(&x) && (1..3).contains(&y);
            assert_eq!(mem[y * 20 + x], if inside { want } else { 0 }, "{x},{y}");
        }
    }
}

/// A `w` x `h` shadow at `stride` pixels a line, each pixel its own place.
fn places(w: u32, h: u32, stride: u32) -> (Vec<u8>, u32, u32, u32) {
    let bytes = (0..stride * h).flat_map(|i| (0xFF00_0000 | (i * 0x010203)).to_le_bytes());
    (bytes.collect(), w, h, stride * 4)
}

fn shadow((bytes, width, height, stride): &(Vec<u8>, u32, u32, u32)) -> Shadow<'_> {
    Shadow { bytes, width: *width, height: *height, stride: *stride, cursor_offset: 0 }
}

#[test]
fn each_pixel_lands_at_its_own_place() {
    let mut mem = vec![0u32; 20 * 8];
    let p = mem.as_mut_ptr() as *mut u8;
    let fb = Fb::new(p, 640, (16, 8), 80, Layout::TenBit).unwrap();
    fb.copy_in(&[Rect { x: 3, y: 2, width: 4, height: 3 }], &shadow(&places(16, 8, 18)));
    for (y, x) in (2..5).flat_map(|y| (3..7).map(move |x| (y, x))) {
        assert_eq!(mem[y * 20 + x], pack((y * 18 + x) as u32 * 0x010203), "{x},{y}");
    }
    assert_eq!(mem.iter().filter(|&&w| w != 0).count(), 12);
}

#[test]
fn a_rectangle_past_the_panel_or_the_shadow_writes_nothing() {
    let mut mem = vec![0u32; 20 * 10];
    let p = mem.as_mut_ptr() as *mut u8;
    let fb = Fb::new(p, 640, (16, 8), 80, Layout::TenBit).unwrap();
    let r = |x, y, width, height| Rect { x, y, width, height };
    // Inside the larger shadow, past the panel; then the other way round.
    let past = [r(15, 0, 2, 1), r(0, 7, 1, 2), r(u32::MAX, 0, 2, 1)];
    fb.copy_in(&past, &shadow(&places(20, 10, 20)));
    fb.copy_in(&[r(11, 0, 2, 1), r(0, 4, 1, 1)], &shadow(&places(12, 4, 16)));
    // A shadow whose bytes end before its rows do.
    let (mut bytes, w, h, stride) = places(16, 8, 16);
    bytes.truncate(100);
    fb.copy_in(&[r(0, 7, 1, 1)], &shadow(&(bytes, w, h, stride)));
    assert!(mem.iter().all(|&w| w == 0));
}
