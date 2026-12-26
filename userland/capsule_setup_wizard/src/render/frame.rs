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

//! The frame of a setup screen: the picture it stands on, the logo and the
//! phase rail, the title and the line under it, and the keys along the
//! bottom, each where the layout of the canvas puts it.

use alloc::vec::Vec;

use crate::render::art::ground;
use crate::render::canvas::Canvas;
use crate::render::chrome::{self, Key};
use crate::render::ink::latin1;
use crate::render::layout::{layout, Layout};
use crate::server::order::APPEARANCE;
use crate::state::Context;
use nonos_brand::screen::chrome::title as title_lines;

/// Where a screen is drawn: the off-screen frame show.rs puts on the
/// surface, or the surface itself when none could be mapped.
pub fn buffer(ctx: &Context) -> &'static mut [u32] {
    let spx = ctx.stride as usize / 4;
    let at = if ctx.back != 0 { ctx.back } else { ctx.base };
    // SAFETY: `base` and `back` are private mappings setup made at start,
    // each `stride * height` bytes with the product checked (setup/run.rs),
    // so either holds `spx * height` pixels; `back` is 0 when it could not
    // be mapped, and `base` is drawn on instead. Only this process writes
    // either; the compositor reads `base` through its own view.
    unsafe { core::slice::from_raw_parts_mut(at as *mut u32, spx * ctx.height as usize) }
}

/// The layout of the canvas of this setup.
pub fn layout_of(ctx: &Context) -> Layout {
    layout(ctx.width, ctx.height)
}

/// The canvas of this setup, over the buffer above.
pub fn canvas(ctx: &Context) -> Canvas<'_> {
    let spx = ctx.stride as usize / 4;
    Canvas { spots: Some(&ctx.spots), ..Canvas::new(buffer(ctx), spx, layout_of(ctx)) }
}

/// The shaded picture, when there is one.
fn art(ctx: &Context) -> Option<&'static [u32]> {
    let words = ctx.stride as usize / 4 * ctx.height as usize;
    // SAFETY: `art` is a private mapping of `stride * height` bytes made and
    // filled at start (setup/art.rs) and never written or unmapped after,
    // or 0 when there is none, which is not read.
    (ctx.art != 0).then(|| unsafe { core::slice::from_raw_parts(ctx.art as *const u32, words) })
}

pub fn frame(ctx: &Context, title: &[u8], sub: &[u8], keys: &[Key]) {
    ctx.spots.clear();
    let cv = &mut canvas(ctx);
    ground(cv.buf, art(ctx), ctx.step == APPEARANCE);
    chrome::rail(cv, ctx.step);
    title_lines(cv, &latin1(title), &latin1(sub));
    let editing = ctx.navigation.editing();
    let keys: Vec<Key> = keys.iter().map(|&key| chrome::escape(key, editing)).collect();
    chrome::keys(cv, &keys, "");
}
