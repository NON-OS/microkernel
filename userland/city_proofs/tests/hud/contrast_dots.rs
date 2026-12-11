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
//! The landmarks' state: the kernel quarter, the plant, the harbour, the
//! The recording banner holds its dark type over any pixel behind it. The
//! state dots the display draws on its glass (the links of a receipt, the proof
//! the rows of the panel) are not text, so they are held to the non-text bar of 3:1
//! (WCAG 1.4.11) over the glass at its lightest and darkest.

use super::city::hud::style::{BANNER, EMBER, MUTED, ON_FILL, SEALED};
use super::contrast::{glass_over, painted};
use super::wcag;

#[test]
fn every_state_dot_holds_non_text_contrast_on_glass() {
    for behind in [0xFF00_0000, 0xFFFF_FFFF] {
        let ground = glass_over(behind);
        for (name, c) in [("sealed", SEALED), ("ember", EMBER), ("muted", MUTED)] {
            let r = wcag::ratio(c & 0x00FF_FFFF, ground);
            assert!(r >= wcag::LARGE, "{name} dot {c:08x} on glass {ground:06x}: {r:.2}:1");
        }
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
