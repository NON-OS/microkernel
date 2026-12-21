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
//! The ink of the duration beside a command block.
//! One character's formatting as the ribbon set it, and how it lays over the
//! style its block gives (style_marks).

use crate::doc::style::{Family, RunStyle, INK_ACCENT, INK_TEXT};

/// The formatting of one character as the ribbon set it; `None` is "as the block".
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Mark {
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub strike: Option<bool>,
    /// The colour toggle of the ribbon: the theme accent, or back to body ink.
    pub accent: Option<bool>,
    pub family: Option<Family>,
    /// Point size in px, as the size list of the ribbon offers it.
    pub size: Option<u8>,
}

impl Mark {
    /// `style` with this mark laid over it.
    pub fn apply(&self, style: &mut RunStyle) {
        if let Some(on) = self.bold {
            style.bold = on;
        }
        if let Some(on) = self.italic {
            style.italic = on;
        }
        if let Some(on) = self.underline {
            style.underline = on;
        }
        if let Some(on) = self.strike {
            style.strike = on;
        }
        if let Some(on) = self.accent {
            style.color = if on { INK_ACCENT } else { INK_TEXT };
        }
        if let Some(family) = self.family {
            style.family = family;
        }
        if let Some(px) = self.size {
            style.size_px = px as f32;
        }
    }
}
