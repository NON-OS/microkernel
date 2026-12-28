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

/*
 * What screen 1 says while the store of the disk this boot came from has
 * not loaded (keep::Kept::Late): that it has not, what to look at, and what
 * becomes of the answers.
 */

use crate::render;
use crate::render::canvas::Canvas;
use crate::render::ink::Style;
use crate::render::theme::{HINT, REFUSED};
use crate::render::widgets::lines;
use crate::state::Context;

pub const SAID: &[u8] =
    b"The disk this computer started from has not loaded. From a USB stick? Check it is in.";
pub const WAY: &[u8] = b"What an earlier start kept returns if the disk loads while this screen \
is shown; new answers are kept once it has loaded.";

/*
 * Under what screen 1 shows above it, from `y`. Beside the keyless notice
 * only the first line is said, so both fit the smallest display.
 */
pub fn notice(ctx: &Context, cv: &mut Canvas, y: u32) -> u32 {
    let l = render::layout_of(ctx);
    let y = lines::say(cv, y + l.gap, SAID, Style::Body, REFUSED);
    if ctx.keyless.offered {
        return y;
    }
    lines::say(cv, y + l.pad, WAY, Style::Hint, HINT)
}
