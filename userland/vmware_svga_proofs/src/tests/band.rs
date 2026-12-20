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
//! The consent strip on SVGA II: handed rows written into the framebuffer
//! and redrawn by the host, frames cut at the strip so none covers it, the
//! picture copied back when the ask ends, and the strip asked again
//! whenever the screen it was painted for is gone.

use nonos_gfx_serve::{Display, Shadow};
use nonos_gfx_wire::Rect;
use nonos_libc::{band_asks, band_next};

use super::util::up;
use crate::bench::Bench;
use crate::display::Svga;
use crate::model::with_svga;

const W: u32 = 1024;
const H: u32 = 768;
const TOP: u32 = H - 76;
const BAND: u32 = 0x00F0_C040;
const WHOLE: Rect = Rect { x: 0, y: 0, width: W, height: H };

fn picture(px: u32) -> Vec<u8> {
    (0..W * H).flat_map(|_| px.to_le_bytes()).collect()
}

fn shadow(bytes: &[u8]) -> Shadow<'_> {
    Shadow { bytes, width: W, height: H, stride: W * 4, cursor_offset: 0 }
}

fn show_band(s: &mut Svga, src: &[u8]) {
    band_next((1 << 32) | i64::from(TOP), vec![BAND; (W * (H - TOP)) as usize]);
    s.band_turn(&shadow(src));
}

/// The framebuffer shows the strip from TOP down and `above` over it.
fn band_over(bench: &Bench, s: &Svga, above: u32) -> bool {
    let (off, pitch) = (s.mode.offset as usize, s.mode.pitch as usize);
    (0..H as usize).all(|y| {
        let row = &bench.vram[off + y * pitch..off + y * pitch + W as usize * 4];
        let want = if y as u32 >= TOP { BAND } else { above };
        row.chunks_exact(4).all(|p| p == want.to_le_bytes())
    })
}

fn redrawn() -> Vec<(u32, u32, u32, u32)> {
    with_svga(|s| std::mem::take(&mut s.updates))
}

#[test]
fn a_handed_strip_is_written_over_the_picture_and_redrawn() {
    let mut bench = Bench::standard();
    let mut d = up(&mut bench, |_| {});
    let src = picture(0x0011_2233);
    d.server.display.flush(0, &[WHOLE], &shadow(&src)).unwrap();
    redrawn();
    show_band(&mut d.server.display, &src);
    assert!(band_over(&bench, &d.server.display, 0x0011_2233));
    assert_eq!(redrawn(), [(0, TOP, W, H - TOP)], "the host redraws the strip");
}

#[test]
fn a_frame_over_the_whole_screen_leaves_the_strip_standing() {
    let mut bench = Bench::standard();
    let mut d = up(&mut bench, |_| {});
    show_band(&mut d.server.display, &picture(0));
    redrawn();
    d.server.display.flush(0, &[WHOLE], &shadow(&picture(0x00AB_CDEF))).unwrap();
    assert!(band_over(&bench, &d.server.display, 0x00AB_CDEF));
    assert_eq!(redrawn(), [(0, 0, W, TOP)], "the frame is cut at the strip");
}

#[test]
fn the_picture_comes_back_when_the_ask_ends() {
    let mut bench = Bench::standard();
    let mut d = up(&mut bench, |_| {});
    let src = picture(0x0011_2233);
    d.server.display.flush(0, &[WHOLE], &shadow(&src)).unwrap();
    show_band(&mut d.server.display, &src);
    band_next((2 << 32) | i64::from(TOP), Vec::new());
    d.server.display.band_turn(&shadow(&src));
    let (off, pitch) =
        (d.server.display.mode.offset as usize, d.server.display.mode.pitch as usize);
    let last = &bench.vram[off + (H as usize - 1) * pitch..][..W as usize * 4];
    assert!(last.chunks_exact(4).all(|p| p == 0x0011_2233u32.to_le_bytes()));
    assert!(d.server.display.strip().is_none());
}

#[test]
fn the_strip_is_asked_again_for_a_new_screen_and_only_then() {
    let mut bench = Bench::standard();
    let mut d = up(&mut bench, |_| {});
    let src = picture(0);
    d.server.display.band_turn(&shadow(&src));
    d.server.display.band_turn(&shadow(&src));
    d.server.display.mode.width = 800;
    d.server.display.band_turn(&shadow(&src));
    assert_eq!(band_asks(), [(1024, 768, 1), (1024, 768, 0), (800, 768, 1)]);
}
