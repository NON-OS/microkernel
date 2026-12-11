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

//! A child style built from its parent, and the opacity and line height
//! a style resolves to.

use super::Computed;

impl Computed {
    /* Fresh element style: defaults for everything, inherited fields carried
     * over from the parent. */
    pub fn inherit_from(parent: &Computed) -> Self {
        let mut c = Computed::root();
        c.color = parent.color;
        c.bold = parent.bold;
        c.mono = parent.mono;
        c.font_size_px = parent.font_size_px;
        c.font_px = parent.font_px;
        c.em_parent = parent.font_px;
        c.italic = parent.italic;
        c.text_align = parent.text_align;
        c.white_space = parent.white_space;
        c.underline = parent.underline;
        c.line_height_px = parent.line_height_px;
        c.line_ratio = parent.line_ratio;
        c.list_none = parent.list_none;
        c.rtl = parent.rtl;
        c.text_transform = parent.text_transform;
        c.font_key = parent.font_key;
        c.icon_font = parent.icon_font;
        c.letter_spacing = parent.letter_spacing;
        c.table = parent.table.inherit();
        c
    }

    /* The opacity the box paints at: none at all while it is hidden. */
    pub fn alpha(&self) -> u8 {
        if self.hidden {
            0
        } else {
            self.opacity
        }
    }

    /* Line height in px, deriving the CSS "normal" ratio when unset. */
    pub fn line_height(&self) -> u32 {
        if self.line_ratio > 0.0 {
            (self.line_ratio * self.font_px + 0.5) as u32
        } else if self.line_height_px != 0 {
            self.line_height_px
        } else {
            (self.font_size_px * 13 + 5) / 10
        }
    }
}
