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
//! The two figures (art bible, section 7), 7 by 14 pixels at full size and
//! listed from the feet up, shaded light on their left and dark on their
//! right. A builder: boots, a work suit with a pack, a belt and shoulders
//! lit in the colour of what it is doing, a cyan visor under an amber hard
//! hat. A planner: a long coat with lit shoulders, a tablet glowing at its
//! hand, dark hair.

use super::gbuf::Texel;
use super::palette::*;

pub const BUILDER: [&[u8; 7]; 14] = [
    b".kk.kk.", b"..L.l..", b"..L.l..", b"..L.l..", b"..ttt..", b".BBbbp.", b".BBbbpp", b".BBbbp.",
    b"tBBbbbt", b"..sSS..", b"..vvv..", b"..sSS..", b".hhhhh.", b"..hhh..",
];
pub const PLANNER: [&[u8; 7]; 14] = [
    b".kk.kk.", b"..L.l..", b".CL.lc.", b"CCCcccc", b".CCccc.", b".CCccc.", b"gCCccc.", b"gCCccc.",
    b"tCCccct", b"..sSS..", b"..sSS..", b".dsSSd.", b"..ddd..", b"..ddd..",
];
/// The legs mid-stride, in place of the lowest four rows of a figure.
pub const STRIDE: [&[u8; 7]; 4] = [b"k.....k", b".L...l.", b"..L.l..", b"..L.l.."];

/// What pixel `c` of a figure is, its trims in `t`.
pub fn paint(c: u8, t: u32) -> Option<Texel> {
    // A little light of their own, so people read against the dark street.
    let plain = |a| Some(Texel { albedo: a, emit: scale(a, 60) });
    let glow = |a: u32| Some(Texel { albedo: a, emit: ramp(a).core });
    match c {
        b't' => glow(t),
        b'v' | b'g' => glow(CYAN),
        b'h' => plain(mix(AMBER, LAMP, 90)),
        b's' => plain(mix(LAMP, MIST, 60)),
        b'S' => plain(mix(LAMP, SLATE, 150)),
        b'B' => plain(mix(MIST, INK, 60)),
        b'b' => plain(mix(SLATE, MIST, 110)),
        b'p' => plain(mix(DUSK, SLATE, 120)),
        b'C' => plain(mix(STEEL, MIST, 170)),
        b'c' => plain(mix(SLATE, STEEL, 120)),
        b'd' => plain(DUSK),
        b'L' => plain(mix(STEEL, MIST, 120)),
        b'l' => plain(SLATE),
        b'k' => plain(VOID),
        _ => None,
    }
}
