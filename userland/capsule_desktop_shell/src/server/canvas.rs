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

//! The desktop kept the canvas's size, asked once a tick: a display plugged
//! in or pulled out changes the canvas, and the compositor says so only in
//! its display info (server/reshape.rs moves the desktop onto it). Windows
//! are the window manager's and each app's to bring back on screen.

use nonos_libc::slice::debug_held::debug_line_if_held;

use super::reshape::{reshape, Surfaces};
use crate::compositor_client::output_rects::output_rects;
use crate::compositor_client::{push_damage_commit, push_scene_submit, query_display_info};
use crate::setup::prime::{overlay, register};
use crate::state::main_display::main_of;
use crate::state::Context;

/// The compositor and the memory system as the booted shell has them.
struct Live;

impl Surfaces for Live {
    fn register(
        &mut self,
        ctx: &mut Context,
        o: &overlay::Overlay,
        z: u32,
    ) -> Result<u64, &'static str> {
        let rid = ctx.issue_request_id();
        register::register_overlay(ctx.ports.compositor_port, rid, o, z)
    }

    fn place(&mut self, ctx: &mut Context, handle: u64, z: u32) -> Result<(), &'static str> {
        let rid = ctx.issue_request_id();
        let whole = (0, 0, ctx.width, ctx.height);
        push_scene_submit(ctx.ports.compositor_port, rid, handle, whole, z)
    }

    fn release(&mut self, handle: u64) {
        let _ = nonos_libc::mk_surface_release(handle);
    }

    fn unmap(&mut self, va: u64, byte_len: u64) {
        let _ = nonos_libc::mk_munmap(va as *mut u8, byte_len as usize);
    }
}

pub fn follow(ctx: &mut Context) {
    let rid = ctx.issue_request_id();
    let Ok(d) = query_display_info(ctx.ports.compositor_port, rid) else { return };
    let canvas = (d.width, d.height, d.stride);
    if !ctx.readings.canvas.due((ctx.width, ctx.height, ctx.stride), canvas) {
        return;
    }
    let from = (ctx.width, ctx.height);
    // Output 0's part of the new canvas before the new frame is painted, so
    // the bar is drawn on it; the old kept if the desktop stays.
    let main = read_main(ctx, (canvas.0, canvas.1));
    let was = core::mem::replace(&mut ctx.main, main);
    match follow_to(ctx, canvas) {
        Ok(()) => {
            ctx.readings.canvas.followed();
            say(b"[SHELL] display ", from, b" -> ", (canvas.0, canvas.1), b"");
            after(ctx);
        }
        Err(e) => {
            ctx.main = was;
            if ctx.readings.canvas.refused(canvas) {
                say(b"[SHELL] desktop stays ", from, b", not ", (canvas.0, canvas.1), e.as_bytes());
            }
        }
    }
}

/// The overlays registered again, at the canvas it shows now, with a
/// compositor that holds none of them (peer_follow.rs).
pub fn again(ctx: &mut Context) -> Result<(), &'static str> {
    let rid = ctx.issue_request_id();
    let d = query_display_info(ctx.ports.compositor_port, rid)?;
    let canvas = (d.width, d.height, d.stride);
    let main = read_main(ctx, (canvas.0, canvas.1));
    let was = core::mem::replace(&mut ctx.main, main);
    if let Err(e) = follow_to(ctx, canvas) {
        ctx.main = was;
        return Err(e);
    }
    ctx.readings.canvas.followed();
    after(ctx);
    Ok(())
}

/// Output 0's size on a `canvas` while the displays are extended
/// (state/main_display.rs); None mirrored, alone, or not answered.
pub fn read_main(ctx: &mut Context, canvas: (u32, u32)) -> Option<(u32, u32)> {
    let rid = ctx.issue_request_id();
    let rects = output_rects(ctx.ports.compositor_port, rid)?;
    main_of(&rects, canvas)
}

fn follow_to(ctx: &mut Context, canvas: (u32, u32, u32)) -> Result<(), &'static str> {
    let got = allocate_four(ctx, canvas)?;
    let [d0, d1, c0, c1] = got;
    let (desk, chrome) = ([d0, d1], [c0, c1]);
    reshape(ctx, [&desk, &chrome], &mut Live).inspect_err(|_| {
        desk.iter().chain(&chrome).for_each(overlay::free);
    })
}

/// Four backings of the canvas's size; any mapped before one fails, or one
/// the canvas changed under, given back.
fn allocate_four(
    ctx: &mut Context,
    canvas: (u32, u32, u32),
) -> Result<[overlay::Overlay; 4], &'static str> {
    let mut got = alloc::vec::Vec::with_capacity(4);
    for _ in 0..4 {
        let rid = ctx.issue_request_id();
        let o = overlay::allocate(ctx.ports.compositor_port, rid);
        match o {
            Ok(o) if (o.width, o.height, o.stride) == canvas => got.push(o),
            other => {
                let why = match other {
                    Ok(o) => {
                        overlay::free(&o);
                        "the display changed again"
                    }
                    Err(e) => e,
                };
                got.iter().for_each(overlay::free);
                return Err(why);
            }
        }
    }
    got.try_into().map_err(|_| "overlay count")
}

/// The new frame shown whole, the chrome kept in its band (and the lock
/// screen marked again), the dock's window moved to the new foot, and the
/// toasts' presses claimed where they now are.
fn after(ctx: &mut Context) {
    let rid = ctx.issue_request_id();
    let _ = push_damage_commit(ctx.ports.compositor_port, rid, 0, 0, ctx.width, ctx.height);
    super::trusted_band::sync(ctx);
    #[cfg(feature = "desktop-dock")]
    dock_window(ctx);
    if !ctx.toasts.is_empty() {
        crate::render::sync_toast_layer(ctx);
    }
}

fn say(head: &[u8], (w0, h0): (u32, u32), mid: &[u8], (w1, h1): (u32, u32), why: &[u8]) {
    let mut line = alloc::vec::Vec::with_capacity(80);
    line.extend_from_slice(head);
    for (i, v) in [w0, h0, w1, h1].into_iter().enumerate() {
        line.extend_from_slice(match i {
            1 | 3 => b"x",
            2 => mid,
            _ => b"",
        });
        line.extend_from_slice(alloc::format!("{v}").as_bytes());
    }
    if !why.is_empty() {
        line.extend_from_slice(b": ");
        line.extend_from_slice(why);
    }
    line.push(b'\n');
    debug_line_if_held(&line);
}

/// The dock's window opened again over the dock's new rectangle: the window
/// manager takes an open of a window it holds as a move there, so the
/// presses at the new foot reach the dock and windows open clear of it.
#[cfg(feature = "desktop-dock")]
fn dock_window(ctx: &mut Context) {
    const WINDOW_KIND_POPUP: u32 = 3;
    let r = crate::render::layout::bottom_dock_rect(ctx.width, ctx.height);
    let rid = ctx.issue_request_id();
    let id = crate::state::chrome::TASKBAR_WINDOW_ID;
    let at = (r.x, r.y, r.w, r.h);
    if crate::wm_client::window_open(ctx.ports.wm_port, rid, id, WINDOW_KIND_POPUP, at).is_err() {
        debug_line_if_held(b"[SHELL] the dock's window was not moved to the new foot\n");
    }
}
