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

//! The lock screen in the trusted band of the shell. Locking covers every output
//! with the chrome above every window and popup, and tells the
//! router, which then sends the shell every event and draws the pointer only
//! over the field. The passphrase goes to the keyring, which checks it and
//! holds wrong entries back; nothing here compares or keeps it.

pub mod band;
mod check;
mod keep;
mod prompt;
mod router;
mod start;
mod tick;

pub use check::filter;
pub use prompt::{ask_change, ask_first};
pub use start::start;
pub use tick::tick;

use crate::state::lock::words;
use crate::state::toast::TOAST_TEXT_MAX;
use crate::state::{Context, NotifyLevel};

// A toast keeps its first TOAST_TEXT_MAX bytes: the lock's toasts fit whole.
const _: () = assert!(
    words::SET_FIRST.len() <= TOAST_TEXT_MAX
        && words::CHANGED.len() <= TOAST_TEXT_MAX
        && words::KEPT_THIS_BOOT.len() <= TOAST_TEXT_MAX
);

/// Lock now: Super+L, the lid, the idle count. Without a passphrase set
/// nothing is locked, and the shell says how to set one.
pub fn lock_now(ctx: &mut Context) {
    if !ctx.lock.offered() {
        ctx.toasts.push(words::SET_FIRST, NotifyLevel::Info, crate::server::toast_clock::now());
        crate::render::sync_toast_layer(ctx);
        return;
    }
    if ctx.lock.screen.covers() {
        return;
    }
    crate::server::handlers::escape_chord::close_chrome(ctx);
    ctx.lock.choose = None;
    cover(ctx);
}

/// Say what is about to bring the lock screen up, `line` of the BY_ lines
/// of words.rs, when it will come up: a passphrase set and no lock screen
/// up yet. The lock coming with no cause said could not be told apart from
/// one the person asked for.
pub fn say_why(ctx: &Context, line: &[u8]) {
    if ctx.lock.offered() && !ctx.lock.screen.covers() {
        let _ = nonos_libc::slice::debug_held::debug_line_if_held(line);
    }
}

/// The router auto-lock time passed: lock when a passphrase is set, and
/// say nothing when none is (the person is away).
pub fn lock_idle(ctx: &mut Context) {
    say_why(ctx, words::BY_IDLE_LINE);
    if ctx.lock.offered() && !ctx.lock.screen.covers() {
        crate::server::handlers::escape_chord::close_chrome(ctx);
        ctx.lock.choose = None;
        cover(ctx);
    }
}

/// The lock screen up over the outputs as they are now.
pub(crate) fn cover(ctx: &mut Context) {
    let rid = ctx.issue_request_id();
    ctx.lock.outputs =
        crate::compositor_client::output_rects::output_rects(ctx.ports.compositor_port, rid)
            .unwrap_or_else(|| alloc::vec![(0, 0, ctx.width, ctx.height)]);
    ctx.lock.screen.lock();
    // The keys the keyring opened at the last unlock go with it; asked
    // again each tick until the keyring says so (tick.rs).
    ctx.lock.shut_due = true;
    shut(ctx);
    ctx.lock.picture.look(crate::setup::try_wallpaper());
    router::tell(ctx);
    let _ = nonos_libc::slice::debug_held::debug_line_if_held(words::UP_LINE);
    crate::server::repaint::repaint(ctx);
    crate::server::grabs::sync(ctx);
    let _ = nonos_libc::slice::debug_held::debug_line_if_held(words::DRAWN_LINE);
    // With the screen covered, a kept home goes to the disk whole.
    let _ = crate::keep_client::save_now(nonos_serve_wire::save::WHY_LOCK);
}

/// Tell the keyring the screen locked: done once it answered.
pub(super) fn shut(ctx: &mut Context) {
    let rid = ctx.issue_request_id();
    if matches!(crate::keyring_client::shut(rid), Some((0, _))) {
        ctx.lock.shut_due = false;
    }
}

/// Where each output's field is, and its buttons while the record cannot
/// be read.
pub(crate) fn fields(ctx: &Context) -> alloc::vec::Vec<(u32, u32, u32, u32)> {
    crate::state::lock::geometry::fields(&ctx.lock.outputs, crate::render::lock::unit())
}

/// The fields the pointer is drawn over while locked, and the power-off
/// question while it is up over them.
pub(crate) fn shown(ctx: &Context) -> alloc::vec::Vec<(u32, u32, u32, u32)> {
    let mut at = fields(ctx);
    if ctx.trusted.power_off.showing() {
        at.extend(crate::render::prompts::panel(ctx));
    }
    at
}
