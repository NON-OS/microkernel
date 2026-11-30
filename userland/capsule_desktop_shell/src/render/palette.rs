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

pub const PANEL: u32 = 0xE610_1A22;
/// PANEL with nothing showing through, for a panel drawn over windows whose
/// text would read through its tiles (the window switcher's strip).
pub const PANEL_SOLID: u32 = 0xFF10_1A22;
pub const BAR: u32 = 0xE004_080C;
#[cfg(feature = "desktop-dock")]
pub const DOCK: u32 = 0xB810_1A22;

pub const LINE: u32 = 0x2922_C3F0;
pub const LINE_SOFT: u32 = 0x1722_C3F0;
pub const LINE_HARD: u32 = 0x5722_C3F0;

pub const ACCENT: u32 = 0xFF22_C3F0;
pub const ACCENT_DIM: u32 = 0x2122_C3F0;
pub const ACCENT_HOVER: u32 = 0x3822_C3F0;

pub const TEXT: u32 = 0xFFE6_F1F6;
pub const TEXT_DIM: u32 = 0xFF7A_8D99;
pub const TEXT_MUTED: u32 = 0xFF4C_5D68;

pub const NEGATIVE: u32 = 0xFFE4_574F;
pub const POSITIVE: u32 = 0xFF35_D6A0;
pub const WARN: u32 = 0xFFE8_B75C;

pub const PILL_EDIT: u32 = 0xF216_242F;
/// Behind a desktop entry, so its name reads on a light wallpaper too.
pub const ICON_SCRIM: u32 = 0x8C06_0A0E;

pub const TILE_ACTIVE: u32 = 0x2E22_C3F0;
#[cfg(feature = "desktop-dock")]
pub const TILE_PULSE: u32 = 0x2EE8_B75C;
#[cfg(feature = "desktop-dock")]
pub const TILE_OPEN: u32 = 0x1A22_C3F0;
pub const TILE_FILL: u32 = 0x1222_C3F0;
/* An app turned off at first-boot setup: grey, where the others are tinted. */
pub const TILE_OFF: u32 = 0x184C_5D68;

pub const R_TILE: u32 = 8;
pub const R_CARD: u32 = 12;
#[cfg(feature = "desktop-dock")]
pub const R_DOCK: u32 = 18;
