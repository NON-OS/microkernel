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

//! The magnifier in the status cluster, which opens the Launchpad: drawn only
//! with the dock, as there is no Launchpad without it.

use crate::state::Context;

#[cfg(feature = "desktop-dock")]
pub(super) fn magnifier(ctx: &Context, btext: &[u8], when: &[u8]) {
    if let Some((sx, sy, _)) = super::cluster::search_box(ctx, btext, when) {
        super::search_glyph::search_glyph(ctx, sx, sy);
    }
}

#[cfg(not(feature = "desktop-dock"))]
pub(super) fn magnifier(_ctx: &Context, _btext: &[u8], _when: &[u8]) {}
