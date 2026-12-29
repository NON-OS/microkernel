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

//! Whether a window may open on a half of the screen: a normal window whose
//! least size (min_size.rs `least`) is no larger than a half asks the window
//! manager for one (TAKES_HALF), and draws at the rect it is given. A window
//! whose layout needs more room than a half opens centred at its own size.

use nonos_toolkit::design::scale::scale;

use super::chrome::{quarters_for, work_area};
use super::fit_rule::grown;
use super::min_size::least;
use super::snap_rule::halves::{half, Half};

/// The least size, in window pixels, of an app whose `min_size` names
/// `named` logical pixels, on a `width` by `height` display: scaled as its
/// manifest is and grown by the frame (fit_display.rs). Asked once the
/// display is learnt (chrome.rs `learn_display`).
pub fn named_least(named: (u32, u32), width: u32, height: u32) -> (u32, u32) {
    let s = scale();
    least(Some(grown(s.px(named.0), s.px(named.1), width, height)), (0, 0))
}

/// True when a window made no smaller than `least` fits a half of a `width`
/// by `height` display with a band of `band` logical pixels at its foot.
pub fn takes_half(least: (u32, u32), width: u32, height: u32, band: u32) -> bool {
    if width == 0 || height == 0 {
        return false;
    }
    let work = work_area(width, height, band);
    let (_, _, w, h) = half(Half::Left, work, quarters_for(width, height));
    least.0 <= w && least.1 <= h
}
