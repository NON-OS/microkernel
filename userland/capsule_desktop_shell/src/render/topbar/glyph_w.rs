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

//! The widths of the status glyphs: battery, speaker, network and the
//! magnifier.

use crate::render::ui_font;

const BATT_GLYPH_W_LOGICAL: u32 = 26;
const NET_GLYPH_W_LOGICAL: u32 = 16;
const SOUND_GLYPH_W_LOGICAL: u32 = 15;
#[cfg(feature = "desktop-dock")]
const SEARCH_GLYPH_W_LOGICAL: u32 = 15;

pub(super) fn batt_glyph_w() -> u32 {
    BATT_GLYPH_W_LOGICAL * ui_font::glyph_scale()
}

pub(super) fn sound_glyph_w() -> u32 {
    SOUND_GLYPH_W_LOGICAL * ui_font::glyph_scale()
}

pub(super) fn net_glyph_w() -> u32 {
    NET_GLYPH_W_LOGICAL * ui_font::glyph_scale()
}

#[cfg(feature = "desktop-dock")]
pub(super) fn search_glyph_w() -> u32 {
    SEARCH_GLYPH_W_LOGICAL * ui_font::glyph_scale()
}

/// The room the magnifier takes in the cluster, its gap after it included;
/// none with no Launchpad for it to open.
#[cfg(feature = "desktop-dock")]
pub(super) fn search_slot_w() -> u32 {
    search_glyph_w() + super::metrics::gap()
}

#[cfg(not(feature = "desktop-dock"))]
pub(super) fn search_slot_w() -> u32 {
    0
}
