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
//! How tall a band holding text must be at the chosen text size.

use super::line_metrics::line_height;

/// `base`, or `lines` lines of `px` text with `air` around them when that is
/// taller. The usual sizes stay as they are, and text at any chosen size
/// stays inside its band without spending the height of a window on padding.
pub fn band(base: u32, px: f32, lines: u32, air: u32) -> u32 {
    let line = u32::try_from(line_height(px).max(0)).unwrap_or(0);
    base.max(lines.saturating_mul(line).saturating_add(air))
}
