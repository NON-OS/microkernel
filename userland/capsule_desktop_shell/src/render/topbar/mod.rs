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

//! The menu bar across the top of the desktop: the real NØNOS logo and wordmark
//! on the left, the menu titles, the tray's labels, and a live status cluster
//! on the right holding the battery (when there is a reading), the speaker
//! (while sound plays), network and clock, and with the dock the magnifier that opens the Launchpad. Styled to
//! match the dock so the two bars read as one system.

mod airplane;
mod background;
mod battery_glyph;
mod brand;
mod brand_hit;
mod cluster;
mod glyph_w;
mod heat;
mod magnifier;
mod metrics;
mod more_mark;
mod net_glyph;
mod paint;
mod search_box;
#[cfg(feature = "desktop-dock")]
mod search_glyph;
#[cfg(feature = "desktop-dock")]
mod search_hit;
mod sound_glyph;
mod status;
mod tip;
mod tray;

pub(crate) use metrics::brand_right;

pub use brand_hit::brand_hit;
pub use paint::paint;
#[cfg(feature = "desktop-dock")]
pub use search_hit::search_hit;
pub use tip::{icon_at, paint_tip, tip_rect};
