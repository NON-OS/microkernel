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

//! The digits of every 2048 tile read on their tile at WCAG AA, 4.5:1 or more, in
//! every theme the setting offers and in high contrast, measured by WCAG
//! own formula here rather than those of the toolkit. The game-over line reads at
//! 4.5:1 on its band of the ground too. The tiles take the theme roles
//! (`tile_color`, `tile_ink`), mounted whole so the proof calls them as drawn.

#[path = "../../../capsule_game_2048/src/game/decimal.rs"]
mod decimal;
#[path = "../../../capsule_game_2048/src/game/manifest.rs"]
mod manifest;
mod paint {
    include!("../../../capsule_game_2048/src/game/paint.rs");

    pub fn tile(r: &Roles, v: u64) -> (u32, u32) {
        let tile = tile_color(r, v);
        (tile, tile_ink(r, tile))
    }
}

use nonos_toolkit::theme::{from_theme, theme_of, Roles, SCHEMES};

const PAINT: &str = include_str!("../../../capsule_game_2048/src/game/paint.rs");
/// Every value a tile shows, 2 up past 2048, where the palette stops changing.
const VALUES: [u64; 12] = [2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096];

fn luminance(c: u32) -> f64 {
    let lin = |v: u32| {
        let s = v as f64 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin((c >> 16) & 0xFF) + 0.7152 * lin((c >> 8) & 0xFF) + 0.0722 * lin(c & 0xFF)
}

fn contrast(a: u32, b: u32) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

fn every_theme() -> impl Iterator<Item = (String, Roles)> {
    let named = (0..SCHEMES.len() as u8).map(|i| (format!("theme {i}"), theme_of(i, false)));
    let high = core::iter::once((String::from("high contrast"), theme_of(0, true)));
    named.chain(high).map(|(at, t)| (at, from_theme(&t)))
}

#[test]
fn every_tiles_digits_read_on_it() {
    for (at, r) in every_theme() {
        for v in VALUES {
            let (tile, ink) = paint::tile(&r, v);
            let got = contrast(ink, tile);
            assert!(got >= 4.5, "{at}, tile {v}: {ink:08X} on {tile:08X} is {got:.2}:1");
        }
    }
}

#[test]
fn the_digits_are_drawn_in_their_tiles_ink_and_game_over_on_the_ground() {
    let flat: String = PAINT.split_whitespace().collect();
    assert!(flat.contains("digits,tile_ink(&theme,tile),"), "the digits use tile_ink");
    assert!(flat.contains("s.px(OVER_BAND.2),s.px(OVER_BAND.3),theme.bg.argb());"), "a band");
    let over = "fb.text_scaled(x,y,b\"GAMEOVER\",theme.accent_text.argb(),g);";
    assert!(flat.contains(over), "in the accent's text role");
    for (at, r) in every_theme() {
        let (gold, ground) = (r.accent_text.argb(), r.bg.argb());
        let got = contrast(gold, ground);
        assert!(got >= 4.5, "{at}: game over {gold:08X} on {ground:08X} is {got:.2}:1");
    }
}
