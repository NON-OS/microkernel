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

//! Fit a window's initial geometry to the real display. Manifests are written
//! against an assumed screen; on a smaller panel an oversized window would
//! cover everything and an off-screen origin would hide it. Clamp the size to
//! the work area (with a small margin so the desktop stays visible) and pull
//! the origin back so the whole window is on screen, centring when it had to
//! shrink. Applies to normal windows only; docks and overlays place themselves.
//!
//! A manifest's size is logical: the content area grows by the scale the
//! widgets draw at before the frame is added round it, so an app laid out in
//! scaled sizes fits the window it opens.

use nonos_toolkit::design::scale::scale;

use crate::app::{AppManifest, WindowKind};
use crate::clients::{compositor, wm};
use crate::discover::Peers;

use super::fit_rule::fit_manifest;
use super::half_fit::{named_least, takes_half};
use super::min_size::least;
use super::request_id::next;

/// The manifest fitted; the least size its window is made: the app's
/// `min_size`, `named` in logical pixels, grown as the manifest's size is
/// (min_size.rs `least`); and whether it may open on a half of the screen
/// (half_fit.rs).
pub(super) fn fit_to_display(
    mut manifest: AppManifest,
    named: Option<(u32, u32)>,
    peers: &Peers,
    request_id: &mut u32,
) -> (AppManifest, (u32, u32), bool) {
    let unfitted = |m: AppManifest| (m, least(None, (m.width, m.height)), false);
    if manifest.kind != WindowKind::Normal {
        return unfitted(manifest);
    }
    let Ok(di) = compositor::display_info(peers.compositor, next(request_id)) else {
        return unfitted(manifest);
    };
    if di.width == 0 || di.height == 0 {
        return unfitted(manifest);
    }
    super::chrome::learn_display(di.width, di.height);
    let s = scale();
    manifest.width = s.px(manifest.width);
    manifest.height = s.px(manifest.height);
    // The band the window manager keeps for the dock; none when it answers
    // nothing, as with no dock, so the window takes the whole height.
    let band = wm::bottom_band(peers.wm, next(request_id)).unwrap_or(0);
    let fitted = fit_manifest(manifest, di.width, di.height, band);
    let least = match named {
        Some(n) => named_least(n, di.width, di.height),
        None => least(None, (fitted.width, fitted.height)),
    };
    (fitted, least, takes_half(least, di.width, di.height, band))
}
