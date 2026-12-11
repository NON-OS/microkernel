// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The No DMA protection line: "off" by default, "ON" in the error red when
//! the consent is set, and nothing else on the frame moves with it.

use boot_screen_proofs::bootmenu::{default_entry, paint_dma};
use boot_screen_proofs::display::ink::palette::BAD;
use boot_screen_proofs::screen::{shoot, Shot};

use crate::ink::changed;
use crate::menu_frame::machine;
use crate::modes::{MODES, PAD};
use crate::png::save;

fn dma(w: u32, h: u32, on: bool) -> Shot {
    let sec = machine();
    shoot(w, h, PAD, || {
        let _ = paint_dma(default_entry(), 10, 10, &sec, on);
    })
}

fn red(shot: &Shot) -> usize {
    shot.px.iter().filter(|&&p| p & 0x00FF_FFFF == BAD & 0x00FF_FFFF).count()
}

#[test]
fn the_consent_reads_on_in_red_and_off_without_it() {
    for (w, h) in MODES {
        let (off, on) = (dma(w, h, false), dma(w, h, true));
        save("menu_dma_off", &off);
        save("menu_dma_on", &on);
        assert!(changed(&off, &on) > 0, "{w}x{h}: the consent does not show");
        assert!(red(&on) > red(&off), "{w}x{h}: ON is not drawn in red");
    }
}

#[test]
fn the_consent_changes_one_band_of_rows() {
    let (w, h) = (1920, 1080);
    let (off, on) = (dma(w, h, false), dma(w, h, true));
    let rows: Vec<u32> = (0..h).filter(|&y| (0..w).any(|x| off.at(x, y) != on.at(x, y))).collect();
    let (top, bottom) = (rows[0], rows[rows.len() - 1]);
    assert!(bottom - top < h / 16, "the consent moved rows {top} to {bottom}");
}
