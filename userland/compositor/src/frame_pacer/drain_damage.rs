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

//! The damage of one frame, shown rectangle by rectangle.
//!
//! A rectangle leaves the accumulator when it is drained, before it is shown.
//! When the display refuses it (a gfx driver call that timed out under load,
//! a present the kernel turned down) it goes back into the damage, so the
//! frame after shows it again. Dropped there, it would be composed into the
//! canvas but never on the screen, stale until other damage happened to
//! cover it or the following periodic full frame, seconds later.

use crate::state::damage::{DamageAccumulator, Rect};

/// Drain `damage(ctx)`, handing each rectangle to `show`. Stops at the first
/// error, with the refused rectangle damaged again for the next frame.
pub fn drain_damage<C, E>(
    ctx: &mut C,
    damage: fn(&mut C) -> &mut DamageAccumulator,
    mut show: impl FnMut(&mut C, Rect) -> Result<(), E>,
) -> Result<(), E> {
    while let Some(rect) = damage(ctx).drain() {
        if let Err(e) = show(ctx, rect) {
            damage(ctx).accumulate(rect);
            return Err(e);
        }
    }
    Ok(())
}
