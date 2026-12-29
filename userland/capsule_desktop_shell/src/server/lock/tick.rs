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

//! Each tick: write a blob not yet on disk, hand the blob back to a keyring
//! that lost it, tell the router again while locked and look whether the
//! wallpaper service still runs, and ask once a boot for a passphrase where
//! none is set. The locked clock is shown by
//! refresh_clock, the band it changed alone (lock::geometry::tick_bounds).

use super::{keep, router, start};
use crate::state::Context;

const STANDING_MS: i64 = 5000;

pub fn tick(ctx: &mut Context, now_ms: i64) {
    // Before anything else is asked of the keyring: the lock it was not yet
    // told of. Once the screen is open again, a right check has opened what
    // the shut would take, so it is no longer asked.
    match crate::state::lock::shut_rule::shut_step(ctx.lock.shut_due, ctx.lock.screen.covers()) {
        crate::state::lock::shut_rule::Shut::Ask => super::shut(ctx),
        crate::state::lock::shut_rule::Shut::Drop => ctx.lock.shut_due = false,
        crate::state::lock::shut_rule::Shut::Idle => {}
    }
    if ctx.lock.unread.tick(ctx.lock.verifier.waiting(), now_ms) && ctx.lock.screen.covers() {
        router::tell(ctx);
        crate::server::repaint::repaint(ctx);
    }
    if let Some(blob) = ctx.lock.verifier.due_write().map(alloc::vec::Vec::from) {
        if keep::write(&blob) {
            ctx.lock.verifier.written();
            ctx.lock.kept_due = Some(blob);
        }
    }
    // The keyring keys no new home under a master until it hears the blob
    // that carries it is on the disk. Any answer settles it: one that is no
    // longer the blob held is followed by that blob's own write.
    if let Some(blob) = ctx.lock.kept_due.take() {
        let rid = ctx.issue_request_id();
        if crate::keyring_client::kept(rid, &blob).is_none() {
            ctx.lock.kept_due = Some(blob);
        }
    }
    if now_ms.saturating_sub(ctx.lock.standing_ms) >= STANDING_MS {
        ctx.lock.standing_ms = now_ms;
        let answered = start::refresh(ctx);
        start::disk(ctx);
        settled(ctx);
        let lost = ctx.lock.verifier.known() == crate::state::lock::Known::Absent;
        if answered && lost && !ctx.lock.verifier.blob().is_empty() {
            let blob = ctx.lock.verifier.blob().to_vec();
            start::load(ctx, &blob);
        }
    }
    if ctx.lock.screen.covers() {
        if now_ms.saturating_sub(ctx.lock.told_ms) >= router::RETELL_MS {
            router::tell(ctx);
            // The picture gone or back: the ground is opaque without one.
            if ctx.lock.picture.look(crate::setup::try_wallpaper()) {
                crate::server::repaint::repaint(ctx);
            }
        }
        return;
    }
    if ctx.lock.verifier.ask_due() && ctx.lock.choose.is_none() {
        super::ask_first(ctx);
    }
}

/// Once the disk has said, a screen held only for it opens.
pub(super) fn settled(ctx: &mut Context) {
    if ctx.lock.held_for_disk && !ctx.lock.verifier.waiting() {
        open_after_disk(ctx);
    }
}

/// The screen locked only while the disk had not said: it opens once the
/// disk says no passphrase is set, and stays as a passphrase lock when the
/// record came back.
fn open_after_disk(ctx: &mut Context) {
    ctx.lock.held_for_disk = false;
    if ctx.lock.offered() || !ctx.lock.screen.covers() {
        return;
    }
    ctx.lock.screen.open();
    super::check::released(ctx);
}
