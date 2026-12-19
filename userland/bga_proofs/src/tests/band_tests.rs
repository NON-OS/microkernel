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

//! The consent strip on bga: handed rows written into video memory, frames
//! cut at the strip so none covers it, the picture copied back when the ask
//! ends, and the band asked again whenever the screen it was painted for
//! is gone.

use nonos_gfx_serve::{Display, Shadow};
use nonos_gfx_wire::Rect;
use nonos_libc::{band_asks, band_next};

use crate::dispi::DispiMode;
use crate::display::Bga;
use crate::edid::Panel;
use crate::model::{fences, Adapter};

const W: u32 = 640;
const H: u32 = 480;
const TOP: u32 = H - 76;
const BAND: u32 = 0x00F0_C040;
const PICTURE: u32 = 0x0011_2233;

fn bga(a: &mut Adapter) -> Bga {
    a.bga(Panel::default(), DispiMode { width: W, height: H, stride: W * 4 })
}

fn picture() -> Vec<u8> {
    (0..W * H).flat_map(|_| PICTURE.to_le_bytes()).collect()
}

fn shadow(bytes: &[u8]) -> Shadow<'_> {
    Shadow { bytes, width: W, height: H, stride: W * 4, cursor_offset: 0 }
}

fn show_band(b: &mut Bga, src: &[u8]) {
    band_next((1 << 32) | i64::from(TOP), vec![BAND; (W * (H - TOP)) as usize]);
    b.band_turn(&shadow(src));
}

/// Video memory shows the band from TOP down and `above` over it.
fn band_over(a: &Adapter, above: u32) -> bool {
    let px = a.vram[..(W * H * 4) as usize].chunks_exact(4);
    px.map(|p| u32::from_le_bytes([p[0], p[1], p[2], p[3]]))
        .enumerate()
        .all(|(i, p)| p == if i as u32 / W >= TOP { BAND } else { above })
}

#[test]
fn a_handed_band_is_written_over_the_picture_and_fenced() {
    let (mut a, src) = (Adapter::new(), picture());
    let mut b = bga(&mut a);
    b.flush(0, &[Rect { x: 0, y: 0, width: W, height: H }], &shadow(&src)).unwrap();
    let before = fences();
    show_band(&mut b, &src);
    assert!(band_over(&a, PICTURE));
    assert!(fences() > before, "the rows must be fenced");
}

#[test]
fn a_frame_over_the_whole_screen_leaves_the_band_standing() {
    let (mut a, src) = (Adapter::new(), picture());
    let mut b = bga(&mut a);
    show_band(&mut b, &src);
    let frame: Vec<u8> = (0..W * H).flat_map(|_| 0x00AB_CDEFu32.to_le_bytes()).collect();
    b.flush(0, &[Rect { x: 0, y: 0, width: W, height: H }], &shadow(&frame)).unwrap();
    assert!(band_over(&a, 0x00AB_CDEF));
}

#[test]
fn the_picture_comes_back_when_the_ask_ends() {
    let (mut a, src) = (Adapter::new(), picture());
    let mut b = bga(&mut a);
    b.flush(0, &[Rect { x: 0, y: 0, width: W, height: H }], &shadow(&src)).unwrap();
    show_band(&mut b, &src);
    band_next((2 << 32) | i64::from(TOP), Vec::new());
    b.band_turn(&shadow(&src));
    let px = a.vram[..(W * H * 4) as usize].chunks_exact(4);
    assert!(px.into_iter().all(|p| p == PICTURE.to_le_bytes()));
}

#[test]
fn the_band_is_asked_again_for_a_new_screen_and_only_then() {
    let (mut a, src) = (Adapter::new(), picture());
    let mut b = bga(&mut a);
    b.band_turn(&shadow(&src));
    b.band_turn(&shadow(&src));
    b.mode = DispiMode { width: 800, height: 600, stride: 3200 };
    b.band_turn(&shadow(&src));
    let asks = band_asks();
    assert_eq!(asks, [(640, 480, 1), (640, 480, 0), (800, 600, 1)]);
}

#[test]
fn a_strip_painted_for_another_mode_cuts_no_frame() {
    let (mut a, src) = (Adapter::new(), picture());
    let mut b = bga(&mut a);
    show_band(&mut b, &src);
    b.mode = DispiMode { width: 800, height: 600, stride: 3200 };
    assert_eq!(b.strip(), None);
    b.mode = DispiMode { width: W, height: H, stride: W * 4 };
    assert!(b.strip().is_some_and(|s| s.top == TOP));
}
