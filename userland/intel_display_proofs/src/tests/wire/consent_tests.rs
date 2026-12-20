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
//! The consent strip of the kernel on the taken-over engine: laid into the
//! back surface and flipped to, kept over every flush that reaches it, the
//! picture shown again once the ask ends, and no client buffer on the
//! plane while it shows.

use nonos_gfx_serve::band::Answer;
use nonos_gfx_serve::{Display, Shadow};
use nonos_gfx_wire::errno::EBUSY;
use nonos_gfx_wire::{Rect, Scanout};

use crate::display::Plug;
use crate::engine::pipe::Pipe;
use crate::tests::wire_rig::{h0, h0m, rig, shadow_bytes, Rig};

const STRIP: u32 = 0xFF0C_0FEE;
const TOP: u32 = 1000;

fn shadow(bytes: &[u8]) -> Shadow<'_> {
    Shadow { bytes, width: 1920, height: 1080, stride: 7680, cursor_offset: 0 }
}

/// The rows the kernel would write, then its answer that they show.
fn hand(d: &mut Rig, bytes: &[u8]) {
    let (w, h, again, px) = d.consent_rows().unwrap();
    assert_eq!((w, h, again), (1920, 1080, true));
    px.fill(STRIP);
    d.consent_heed(Answer::Show { top: TOP }, &shadow(bytes));
}

#[test]
fn the_strip_shows_once_the_kernel_hands_it() {
    let (mut d, model) = rig();
    let bg = shadow_bytes(0xFF00_0011);
    hand(&mut d, &bg);
    let m = model.borrow();
    assert_eq!(m.pixel(Pipe::A, 0, TOP), Some(STRIP));
    assert_eq!(m.pixel(Pipe::A, 1919, 1079), Some(STRIP));
    assert_eq!(m.pixel(Pipe::A, 0, TOP - 1), Some(0xFF00_00BB), "only the strip rows");
    assert_eq!(h0(&d).scan.front, 1, "laid in the back surface and flipped to");
}

#[test]
fn a_flush_over_the_strip_leaves_it_on_screen() {
    let (mut d, model) = rig();
    let bg = shadow_bytes(0xFF00_0011);
    hand(&mut d, &bg);
    let whole = Rect { x: 0, y: 0, width: 1920, height: 1080 };
    for _ in 0..2 {
        d.flush(0, &[whole], &shadow(&bg)).unwrap();
        let m = model.borrow();
        assert_eq!(m.pixel(Pipe::A, 7, 1050), Some(STRIP), "on both surfaces");
        assert_eq!(m.pixel(Pipe::A, 7, 7), Some(0xFF00_0011));
    }
}

#[test]
fn the_picture_comes_back_where_the_strip_was() {
    let (mut d, model) = rig();
    let bg = shadow_bytes(0xFF00_0022);
    hand(&mut d, &bg);
    d.consent_heed(Answer::Clear { top: TOP }, &shadow(&bg));
    assert_eq!(model.borrow().pixel(Pipe::A, 7, 1050), Some(0xFF00_0022));
    d.flush(0, &[Rect { x: 0, y: 0, width: 4, height: 4 }], &shadow(&bg)).unwrap();
    assert_eq!(model.borrow().pixel(Pipe::A, 7, 1050), Some(0xFF00_0022), "on both surfaces");
    assert!(!d.consent_shown(0));
}

#[test]
fn a_client_buffer_is_refused_the_plane_while_the_strip_shows() {
    let (mut d, _) = rig();
    let bg = shadow_bytes(0xFF00_0011);
    hand(&mut d, &bg);
    let band = Rect { x: 1836, y: 0, width: 84, height: 16 };
    let s = Scanout {
        handle: 0xA1,
        serial: 1,
        width: 1920,
        height: 1080,
        stride: 7680,
        format: 1,
        band,
    };
    assert_eq!(d.scanout(0, &s, &shadow(&bg)), Err(EBUSY));
    assert!(h0(&d).direct.shown.is_none());
}

#[test]
fn the_rows_are_asked_again_after_the_surfaces_were_drawn_whole() {
    let (mut d, _) = rig();
    assert!(d.consent_rows().unwrap().2, "the first ask");
    assert!(!d.consent_rows().unwrap().2, "nothing drawn since");
    h0m(&mut d).generation += 1;
    assert!(d.consent_rows().unwrap().2, "a mode set or a plug since");
}

#[test]
fn a_dark_output_is_handed_no_strip() {
    let (mut d, _) = rig();
    h0m(&mut d).plug = Plug::Out;
    assert!(d.consent_rows().is_none());
    assert!(!d.consent_shown(0));
}
