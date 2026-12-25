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

//! The desktop's four surfaces sized again when the canvas changes size: a
//! second display plugged in or pulled out while the desktop is up. The
//! compositor lays its canvas out again and says so only in its display
//! info; the shell's desk and chrome stayed the old size, so with a display
//! pulled out the clock, the tray and the right half of the bar were drawn
//! past the edge and never shown, and with one plugged in the bar stopped
//! half way.
//!
//! The new backings are painted whole before the compositor sees them, then
//! registered in the order setup uses (each surface's second backing, then
//! the painted one; the desk before the chrome), each taking its band's place
//! from the old in one step. Only then are the old handles given back and
//! their memory unmapped. One that is refused puts the old ones back where
//! they were and keeps every old frame, so the desktop stays as it was.

use crate::render::band_frame::Apart;
use crate::setup::prime::bands::{CHROME_Z, DESK_Z};
pub use crate::setup::prime::overlay::Overlay;
use crate::state::ctx::flip::Flip;
use crate::state::lock::Mark;
use crate::state::trusted_rule::TRUSTED_Z;
use crate::state::Context;

/// What the reshape asks of the compositor and the memory system, so a test
/// can answer for them.
pub trait Surfaces {
    /// A backing registered and placed in band `z`; its handle.
    fn register(&mut self, ctx: &mut Context, o: &Overlay, z: u32) -> Result<u64, &'static str>;
    /// An old handle placed in band `z` again, the size the context says.
    fn place(&mut self, ctx: &mut Context, handle: u64, z: u32) -> Result<(), &'static str>;
    fn release(&mut self, handle: u64);
    fn unmap(&mut self, va: u64, byte_len: u64);
}

/// What a reshape replaces, kept until the new surfaces are in place.
struct Was {
    size: (u32, u32, u32, u32),
    backing_va: u64,
    desk: Flip,
    chrome: Flip,
    back: alloc::vec::Vec<u32>,
    band: Option<crate::render::band_frame::Rows>,
    apart: Apart,
}

fn take(ctx: &mut Context) -> Was {
    Was {
        size: (ctx.width, ctx.height, ctx.stride, ctx.scale),
        backing_va: ctx.backing_va,
        desk: ctx.desk,
        chrome: ctx.chrome,
        back: core::mem::take(&mut ctx.back),
        band: ctx.band.take(),
        apart: core::mem::replace(&mut ctx.apart, Apart::new()),
    }
}

fn put_back(ctx: &mut Context, was: Was) {
    (ctx.width, ctx.height, ctx.stride, ctx.scale) = was.size;
    (ctx.backing_va, ctx.desk, ctx.chrome) = (was.backing_va, was.desk, was.chrome);
    (ctx.back, ctx.band, ctx.apart) = (was.back, was.band, was.apart);
    crate::render::ui_font::set_scale(ctx.scale);
}

/// The band the chrome is in now: the trusted band while a prompt or the
/// lock screen is up, so a reshape never takes either out from over the
/// windows.
pub fn chrome_z(ctx: &Context) -> u32 {
    if ctx.trusted.band.up {
        TRUSTED_Z
    } else {
        CHROME_Z
    }
}

/// Move the desktop onto `desk` and `chrome`, four backings of the new
/// canvas's size, each pair's first the one painted. Err leaves the
/// context, the screen and the old backings as they were; the new ones are
/// the caller's to free then.
pub fn reshape(
    ctx: &mut Context,
    [desk, chrome]: [&[Overlay; 2]; 2],
    s: &mut impl Surfaces,
) -> Result<(), &'static str> {
    let was = take(ctx);
    let o = &chrome[0];
    (ctx.width, ctx.height, ctx.stride) = (o.width, o.height, o.stride);
    let (mw, mh) = ctx.main();
    ctx.scale = crate::state::scale::quarters_for(mw, mh);
    ctx.backing_va = o.backing_va;
    ctx.desk = Flip::single(desk[0].backing_va);
    ctx.chrome = Flip::single(o.backing_va);
    // An icon being dragged follows a pointer the old canvas placed.
    ctx.desk_ui.drag_from = None;
    ctx.desk_ui.drag_moved = false;
    crate::render::ui_font::set_scale(ctx.scale);
    crate::render::paint_chrome(ctx);
    let z = chrome_z(ctx);
    let order = [(&desk[1], DESK_Z), (&desk[0], DESK_Z), (&chrome[1], z), (&chrome[0], z)];
    let mut h = [0u64; 4];
    for (i, (o, z)) in order.into_iter().enumerate() {
        match s.register(ctx, o, z) {
            Ok(handle) => h[i] = handle,
            Err(e) => {
                put_back(ctx, was);
                undo(ctx, s, &h[..i]);
                return Err(e);
            }
        }
    }
    ctx.desk =
        Flip { va: [desk[0].backing_va, desk[1].backing_va], handle: [h[1], h[0]], shown: 0 };
    ctx.chrome = Flip { va: [o.backing_va, chrome[1].backing_va], handle: [h[3], h[2]], shown: 0 };
    // The new chrome layer was placed unmarked; the next sync marks it.
    ctx.lock.mark = Mark::Off;
    let old_len = (was.size.2 as u64) * (was.size.1 as u64);
    for f in [was.desk, was.chrome] {
        give_back(s, f, old_len);
    }
    Ok(())
}

/// A refused reshape: the old shown backings placed again in the bands the
/// new ones may have taken, then the new handles given back.
fn undo(ctx: &mut Context, s: &mut impl Surfaces, new: &[u64]) {
    if !new.is_empty() {
        let _ = s.place(ctx, ctx.desk.shown_handle(), DESK_Z);
    }
    if new.len() >= 3 {
        let z = chrome_z(ctx);
        let _ = s.place(ctx, ctx.chrome.shown_handle(), z);
    }
    for &handle in new {
        s.release(handle);
    }
}

/// Both of a surface's old handles released, then both backings unmapped.
fn give_back(s: &mut impl Surfaces, f: Flip, byte_len: u64) {
    for (i, &handle) in f.handle.iter().enumerate() {
        if handle != 0 && f.handle[..i].iter().all(|&h| h != handle) {
            s.release(handle);
        }
    }
    for (i, &va) in f.va.iter().enumerate() {
        if va != 0 && f.va[..i].iter().all(|&v| v != va) {
            s.unmap(va, byte_len);
        }
    }
}
