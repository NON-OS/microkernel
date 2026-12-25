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

//! The focus ring's role holds 3:1 over every ground a control is drawn on,
//! in every theme, and stays a ring: short of opaque.

use crate::roles_tests::every_theme;
use crate::wcag::{ratio, LARGE};

fn over(ground: u32, c: u32) -> u32 {
    let a = c >> 24;
    let ch = |s: u32| (((c >> s) & 255) * a + ((ground >> s) & 255) * (255 - a) + 127) / 255;
    0xFF00_0000 | ch(16) << 16 | ch(8) << 8 | ch(0)
}

#[test]
fn the_focus_ring_holds_three_to_one_on_every_ground() {
    let mut fails = Vec::new();
    for (name, r) in every_theme() {
        let ring = r.focus_ring.argb();
        let (selected, hovered) = (r.accent_wash.argb(), r.hover_wash.argb());
        for flat in [r.bg, r.sunken, r.surface, r.inset, r.raised].map(|c| c.argb()) {
            let picked = over(flat, selected);
            for g in [flat, picked, over(flat, hovered), over(picked, hovered)] {
                let k = ratio(over(g, ring), g);
                if k < LARGE {
                    fails.push(format!("{name}: ring {ring:#010X} over {g:#010X} is {k:.2}:1"));
                }
            }
        }
        if ring >> 24 >= 0xFF {
            fails.push(format!("{name}: the ring is opaque"));
        }
    }
    assert!(fails.is_empty(), "\n{}", fails.join("\n"));
}
