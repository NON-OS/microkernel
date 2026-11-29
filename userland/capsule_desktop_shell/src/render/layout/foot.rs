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

//! What the shell keeps at the foot of the screen: the dock's band when it
//! draws a dock, nothing when it does not. Toasts and the right-click menu
//! stop above it; the window manager is told the band (setup/prime), and
//! places windows clear of it.

/// The dock's height and the gap under it, at scale 1 (dock.rs draws them).
#[cfg(feature = "desktop-dock")]
pub(super) const DOCK_H_LOGICAL: u32 = 64;
#[cfg(feature = "desktop-dock")]
pub(super) const DOCK_BOTTOM_INSET_LOGICAL: u32 = 16;

/// The band at scale 1, in logical pixels: the dock and the gap under it, or
/// none with no dock. The window manager scales it as the shell scales the
/// dock, by the brand's rule.
#[cfg(feature = "desktop-dock")]
pub const FOOT_BAND_LOGICAL: u32 = DOCK_H_LOGICAL + DOCK_BOTTOM_INSET_LOGICAL;

/// The top of what is kept at the foot of a `width` by `height` screen: the
/// dock's top, or the bottom edge with no dock.
#[cfg(feature = "desktop-dock")]
pub fn foot_top(width: u32, height: u32) -> u32 {
    super::rects::bottom_dock_rect(width, height).y
}

#[cfg(not(feature = "desktop-dock"))]
pub fn foot_top(_width: u32, height: u32) -> u32 {
    height
}
