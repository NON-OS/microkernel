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

//! The DMA protection line: "on" by default, "off" once the consent is
//! set, and nothing else on the frame moves with it.

use boot_screen_proofs::bootmenu::{opening, paint, write, Held, Shows};
use boot_screen_proofs::display::term::lines::{shown, take};
use boot_screen_proofs::screen::{shoot, Shot};

use crate::menu::machine;
use crate::modes::{MODES, PAD};
use crate::png::save;

fn held(dma_consent: bool) -> Held {
    Held { dma_consent, ..Held::default() }
}

fn dma(w: u32, h: u32, dma: bool) -> Shot {
    shoot(w, h, PAD, || paint(&machine(), Shows { setup: held(dma), ..opening() }))
}

#[test]
fn the_consent_changes_one_band_of_rows() {
    for (w, h) in MODES {
        let (on, off) = (dma(w, h, false), dma(w, h, true));
        save("menu_dma_off", &off);
        let rows: Vec<u32> =
            (0..h).filter(|&y| (0..w).any(|x| off.at(x, y) != on.at(x, y))).collect();
        let (top, bottom) = (rows[0], rows[rows.len() - 1]);
        assert!(bottom - top < h / 16, "{w}x{h}: the consent moved rows {top} to {bottom}");
    }
}

/// Lines written on another thread do not look at the picture being drawn.
#[test]
fn only_the_thread_that_draws_copies_the_display() {
    let lines = || {
        write(&machine(), opening());
        assert!(!take().is_empty());
        shown().len()
    };
    shoot(800, 600, PAD, || {
        assert_eq!(std::thread::spawn(lines).join().ok(), Some(0));
        assert_eq!(lines(), 800 * 600);
    });
    assert_eq!(lines(), 0);
}

#[test]
fn the_lines_say_the_consent() {
    let line = |dma| {
        write(&machine(), Shows { setup: held(dma), ..opening() });
        take().into_iter().find(|l| l.contains("DMA protection")).expect("its line")
    };
    let (kept, given) = (line(false), line(true));
    assert!(kept.trim_end().ends_with(" on"), "{kept}");
    assert!(given.trim_end().ends_with(" off"), "{given}");
    assert!(!kept.contains("No DMA") && !given.contains("No DMA"));
}
