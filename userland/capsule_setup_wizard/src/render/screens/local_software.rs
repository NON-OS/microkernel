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

//! The one place a person lets this machine run software it installs.

use crate::render::{self, widgets::rows};
use crate::server::step::{default_key, list_nav, Outcome};
use crate::state::Context;

/// Short enough for the list box: the longer wording ran past its edge.
const MODES: &[&[u8]] = &[b"Only NONOS software", b"Also software installed here"];

/// Shown when a boot that kept its answers asks again (`consent::again`).
const ASK_AGAIN: &[u8] =
    b"The consent kept on this disk no longer holds here. Allow installed software again?";

pub fn draw(ctx: &Context) {
    let (sub, keys): (&[u8], &[u8]) = if ctx.asking_again.is_some() {
        (ASK_AGAIN, b"ENTER CHOOSE  ESC ONLY NONOS SOFTWARE")
    } else {
        (
            b"Programs the store installs are proved by this machine. Allow them to run?",
            b"ENTER NEXT  ESC BACK",
        )
    };
    render::frame(ctx, b"Installed software", sub, keys);
    let cv = &mut render::canvas(ctx);
    let l = render::layout_of(ctx);
    rows::list(cv, l.col_x, l.body_y, MODES, ctx.local_sel as usize);
}

pub fn on_key(ctx: &mut Context, code: u32) -> Outcome {
    if let Some(o) = list_nav(&mut ctx.local_sel, MODES.len() as u8, code) {
        return o;
    }
    default_key(code)
}
