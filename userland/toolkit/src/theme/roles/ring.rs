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

//! The focus ring's colour: the accent where it can show focus on every
//! ground a control is drawn on, else the text, at the least alpha it takes.

use super::super::contrast::{at_least, LARGE};
use super::super::derive::{mix, with_alpha};

/// The thinnest ring tried, and how much more is tried at each step.
const FROM: u8 = 0x80;
const STEP: u8 = 8;

/// The most a ring may cover: short of opaque, so a ring stays a ring.
const MOST: u8 = 0xF8;

/*
 * A focus indicator has to change the pixels it covers by 3:1 (WCAG 2.2,
 * 2.4.13), and a ring is drawn over whatever ground the control is on,
 * selected and hovered ones too. The accent is tried first, at the least
 * alpha that holds over every ground; where no alpha of the accent can, as
 * on a selected ground tinted towards it, the text is, which reads at the
 * body floor on every ground and so always can. A tenth is kept to spare:
 * the ring is drawn antialiased, so its fullest pixels fall a little short.
 */
pub(super) fn focus_ring(accent: u32, text: u32, grounds: &[u32]) -> u32 {
    let holds = |ink: u32, a: u8| grounds.iter().all(|&g| at_least(mix(g, ink, a), g, LARGE + 1));
    for ink in [accent, text] {
        let mut a = FROM;
        loop {
            if holds(ink, a) {
                return with_alpha(ink, a);
            }
            if a >= MOST {
                break;
            }
            a = a.saturating_add(STEP).min(MOST);
        }
    }
    with_alpha(text, MOST)
}
