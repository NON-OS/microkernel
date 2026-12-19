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
//! The consent strip the kernel hands this driver: laid over output 0 when
//! shown, laid again over a frame that reaches its rows, and the picture
//! loaded back when the ask ends. The first ask after bring-up asks for
//! the band even unchanged, so a driver started again shows a standing ask.

use nonos_gfx_wire::ops;
use nonos_libc::{band_asks, band_next};

use super::ask::{ask, words};
use super::kit::{draw, fill, shown};
use super::rig::{rig, Rig};

const W: u32 = 640;
const H: u32 = 480;
const TOP: u32 = H - 76;
const BAND: u32 = 0x00F0_C040;

fn turn(r: &mut Rig) {
    if let Some(p) = r.d.server.slots[0].current {
        r.d.server.with_shadow(p, |gpu, shadow| gpu.band_turn(shadow));
    }
}

fn show_band(r: &mut Rig) {
    band_next((1 << 32) | i64::from(TOP), vec![BAND; (W * (H - TOP)) as usize]);
    turn(r);
}

/// Output 0 shows the band from TOP down and `picture` above it.
fn band_over(r: &Rig, picture: u32) -> bool {
    let px = shown(r, 0).expect("shown");
    px.iter().enumerate().all(|(i, &p)| p == if i as u32 / W >= TOP { BAND } else { picture })
}

#[test]
fn a_handed_band_is_shown_over_the_picture() {
    let mut r = rig();
    draw(&mut r, 0, 0x0011_2233);
    show_band(&mut r);
    assert!(band_over(&r, 0x0011_2233));
}

#[test]
fn a_frame_that_reaches_the_band_has_it_laid_over_again() {
    let mut r = rig();
    let s = draw(&mut r, 0, 0x0011_2233);
    show_band(&mut r);
    fill(&mut r, 0, 0x00AB_CDEF);
    assert_eq!(ask(&mut r, ops::FLUSH, 0, &words(&[s.serial, 1, 0, 0, W, H])).0, 0);
    assert!(band_over(&r, 0x00AB_CDEF), "the frame covered the strip");
}

#[test]
fn the_picture_comes_back_when_the_ask_ends() {
    let mut r = rig();
    draw(&mut r, 0, 0x0011_2233);
    show_band(&mut r);
    band_next((2 << 32) | i64::from(TOP), Vec::new());
    turn(&mut r);
    assert!(shown(&r, 0).expect("shown").iter().all(|&p| p == 0x0011_2233), "a strip left");
}

#[test]
fn the_first_ask_wants_the_band_even_unchanged_and_the_next_does_not() {
    let mut r = rig();
    draw(&mut r, 0, 0x0011_2233);
    turn(&mut r);
    turn(&mut r);
    let (w, h) = (u64::from(W), u64::from(H));
    assert_eq!(band_asks(), [(w, h, 1), (w, h, 0)]);
}
