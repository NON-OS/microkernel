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
//! A failure the city meets is named on the display: the latest shows in
//! The type of the display holds 4.5:1 on its glass whatever the city lights
//! behind it. The glass is the surface of the design system seen through, so the
//! worst ground is the glass over white, the brightest pixel the city could
//! put there; every channel of the blend only grows with the pixel behind,
//! so a colour that holds over white holds over every frame.

use nonos_app_skeleton::PaintBuffer;

use super::city::hud::style::{
    glass, ACCENT, BANNER, EMBER, GOLD, INK, MUTED, ON_FILL, SEALED, SELECT, WARM,
};
#[path = "../../../theme_proofs/src/wcag.rs"]
#[allow(dead_code)]
mod wcag;

/// Every colour the display writes text in on its glass.
const ON_GLASS: [(&str, u32); 6] =
    [("ink", INK), ("muted", MUTED), ("accent", ACCENT), ("ember", EMBER), ("gold", GOLD), ("warm", WARM)];

/// The colour a 64x64 panel shows at its centre, painted by `paint` over
/// `behind`, read back through the shipping blend.
fn painted(behind: u32, paint: impl Fn(&mut PaintBuffer, u32)) -> u32 {
    let (w, h) = (64u32, 64u32);
    let mut px = vec![behind; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    paint(&mut fb, w);
    px[(h / 2 * w + w / 2) as usize] & 0x00FF_FFFF
}

fn glass_over(behind: u32) -> u32 {
    painted(behind, |fb, w| glass(fb, 0, 0, w, w))
}

#[test]
fn every_text_colour_holds_body_contrast_on_glass_over_white() {
    let ground = glass_over(0xFFFF_FFFF);
    for (name, c) in ON_GLASS {
        let r = wcag::ratio(c & 0x00FF_FFFF, ground);
        assert!(r >= wcag::BODY, "{name} {c:08x} on glass {ground:06x}: {r:.2}:1");
    }
}

#[test]
fn the_glass_over_black_is_no_lighter_than_over_white() {
    let (dark, light) = (glass_over(0xFF00_0000), glass_over(0xFFFF_FFFF));
    assert!(wcag::luminance(dark) <= wcag::luminance(light), "{dark:06x} {light:06x}");
    for (name, c) in ON_GLASS {
        let r = wcag::ratio(c & 0x00FF_FFFF, dark);
        assert!(r >= wcag::BODY, "{name} {c:08x} on glass {dark:06x}: {r:.2}:1");
    }
}

#[test]
fn dark_type_holds_body_contrast_on_every_filled_chip() {
    // The chips the display fills: live, held, playing, sealed, open, closed.
    for (name, fill) in [("accent", ACCENT), ("ember", EMBER), ("warm", WARM), ("sealed", SEALED)] {
        let r = wcag::ratio(ON_FILL & 0x00FF_FFFF, fill & 0x00FF_FFFF);
        assert!(r >= wcag::BODY, "dark on {name} {fill:08x}: {r:.2}:1");
    }
}

#[test]
fn the_recording_banner_holds_dark_type_over_any_pixel() {
    // Dark type: the worst ground is the banner over black.
    for behind in [0xFF00_0000, 0xFFFF_FFFF] {
        let ground = painted(behind, |fb, w| fb.fill_round(0, 0, w, w, w / 4, BANNER));
        let r = wcag::ratio(ON_FILL & 0x00FF_FFFF, ground);
        assert!(r >= wcag::BODY, "dark on banner {ground:06x}: {r:.2}:1");
    }
}

#[test]
fn ink_holds_body_contrast_on_a_picked_row_on_glass() {
    let ground = painted(0xFFFF_FFFF, |fb, w| {
        glass(fb, 0, 0, w, w);
        fb.fill_round(4, 4, w - 8, w - 8, 6, SELECT);
    });
    let r = wcag::ratio(INK & 0x00FF_FFFF, ground);
    assert!(r >= wcag::BODY, "ink on a picked row {ground:06x}: {r:.2}:1");
}
