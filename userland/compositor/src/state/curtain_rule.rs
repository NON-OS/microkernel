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

//! What is drawn under the lock screen: the wallpaper, and nothing else.
//!
//! The desktop shell marks the layer of its lock screen as a curtain when it
//! places it. While a curtain is in the scene no layer under it is composed
//! but the one the wallpaper service itself placed at the bottom, so the
//! shell may let the picture show through without a window, an icon or a
//! notice ever showing with it. The mark is part of the layer: it comes with
//! the submit that places it and goes with the layer, in one step, so no
//! frame is composed of one without the other. It counts while the layer is
//! in the scene, whether its surface could be mapped or not.

use super::scene::Layer;
use super::trusted_rule::reserved;

/// The band the wallpaper service places its picture in.
pub const WALLPAPER_Z: u32 = 0;

/// Whether a layer may be placed with the mark: only in the trusted band,
/// which is the shell's alone (`trusted_rule::may_submit`).
pub fn may_mark(z: u32) -> bool {
    reserved(z)
}

/// Whether a curtain is in the scene.
pub fn up<'a>(layers: impl IntoIterator<Item = &'a Layer>) -> bool {
    layers.into_iter().any(marked)
}

/// Whether `l` is a curtain.
pub fn marked(l: &Layer) -> bool {
    l.in_use && l.curtain && reserved(l.z)
}

/// Whether `l` is composed while a curtain is up: the trusted band, and the
/// picture of `wallpaper`, the pid of that service now (None when it does
/// not run). A client that places a layer at the bottom is not it.
pub fn shows(l: &Layer, wallpaper: Option<u32>) -> bool {
    reserved(l.z) || (l.z == WALLPAPER_Z && wallpaper.is_some_and(|w| w != 0 && w == l.owner_pid))
}
