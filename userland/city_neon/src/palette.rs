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
//! The palette of the art bible (docs/art-bible.md, section 2): the night
//! ramp and the four neon accents with their fixed roles. No other file
//! writes a colour literal.

/// The night, darkest first.
pub const VOID: u32 = 0x0005_060C;
pub const NIGHT: u32 = 0x000A_0D1A;
pub const DUSK: u32 = 0x0012_1730;
pub const SLATE: u32 = 0x001C_2340;
pub const STEEL: u32 = 0x002C_3558;
pub const MIST: u32 = 0x0045_507A;

/// Healthy: tests passing, signed, sealed, online.
pub const CYAN: u32 = 0x002C_F2FF;
/// Agents at work.
pub const MAGENTA: u32 = 0x00FF_2BD6;
/// Warnings: high load, waiting on the owner.
pub const AMBER: u32 = 0x00FF_B02E;
/// Failures and refusals.
pub const RED: u32 = 0x00FF_3048;
/// Interiors lit with no state of their own.
pub const LAMP: u32 = 0x00FF_D9A0;
/// The ink of the HUD.
pub const INK: u32 = 0x00EC_EEF6;

/// An accent four: the core, the hot centre of a tube, the halo, and
/// the light it spills on a surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ramp {
    pub core: u32,
    pub hot: u32,
    pub glow: u32,
    pub spill: u32,
}

pub const fn ramp(core: u32) -> Ramp {
    Ramp { core, hot: mix(core, 0x00FF_FFFF, 140), glow: scale(core, 115), spill: scale(core, 38) }
}

/// `a` toward `b` by `k` of 256.
pub const fn mix(a: u32, b: u32, k: u32) -> u32 {
    let k = if k > 256 { 256 } else { k };
    let rb = ((a & 0x00FF_00FF) * (256 - k) + (b & 0x00FF_00FF) * k) >> 8;
    let g = ((a & 0x0000_FF00) * (256 - k) + (b & 0x0000_FF00) * k) >> 8;
    (rb & 0x00FF_00FF) | (g & 0x0000_FF00)
}

/// `c` at `k` of 256 of its brightness.
pub const fn scale(c: u32, k: u32) -> u32 {
    mix(0, c, k)
}

/// `a` with `b` added, each channel held at 255.
pub fn add(a: u32, b: u32) -> u32 {
    let r = ((a >> 16) & 0xFF) + ((b >> 16) & 0xFF);
    let g = ((a >> 8) & 0xFF) + ((b >> 8) & 0xFF);
    let bl = (a & 0xFF) + (b & 0xFF);
    let cap = |v: u32| if v > 255 { 255 } else { v };
    (cap(r) << 16) | (cap(g) << 8) | cap(bl)
}

/// `a` lit by `light`: each channel times those of the light, over 255.
pub fn lit(a: u32, light: u32) -> u32 {
    let ch = |s: u32| (((a >> s) & 0xFF) * ((light >> s) & 0xFF) / 255) << s;
    ch(16) | ch(8) | ch(0)
}

/// The brightness of a colour, 0 to 255.
pub const fn luma(c: u32) -> u32 {
    (((c >> 16) & 0xFF) * 54 + ((c >> 8) & 0xFF) * 183 + (c & 0xFF) * 19) >> 8
}
