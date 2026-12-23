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

//! The picture behind the screens, read once the first of them is drawn and
//! the store of this boot has loaded: it comes off the disk, and setup is
//! not held up by it. Without one, setup stays on a plain ground.

use crate::state::Context;

/// Read it when it is due; true when there is one, so the screen is drawn
/// again.
pub fn read(ctx: &mut Context) -> bool {
    if !ctx.art_due || !nonos_brand::pictures::settled() {
        return false;
    }
    ctx.art_due = false;
    let spx = ctx.stride as usize / 4;
    let art = nonos_brand::pictures::backdrop(spx, ctx.width, ctx.height);
    ctx.art = art.map_or(0, |px| px.as_ptr() as u64);
    ctx.art != 0
}
