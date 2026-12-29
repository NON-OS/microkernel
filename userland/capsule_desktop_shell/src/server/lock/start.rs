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

//! At start: what the keyring holds, the blob on disk handed back to it
//! when it holds nothing, and the lock. A boot with a passphrase set starts
//! locked, so the passphrase is the login: without that, a reboot showed the
//! desktop to whoever was at the keyboard. A shell that restarted while
//! locked finds the lock set of the router and covers again either way.

use nonos_lock::wire::{answer, parse_standing, Answer};

use super::{cover, keep, router};
use crate::state::lock::disk::handed;
use crate::state::lock::Known;
use crate::state::Context;

pub fn start(ctx: &mut Context) {
    refresh(ctx);
    disk(ctx);
    // The screen was locked when this shell started: it stays locked
    // whatever the keyring holds, until the right passphrase.
    let was_locked = router::ask(ctx) == Some(true);
    // While the disk has not said whether a passphrase is set, the screen
    // stays locked and says so; it opens once the disk says none is.
    ctx.lock.held_for_disk = !was_locked && !ctx.lock.offered() && ctx.lock.verifier.waiting();
    if was_locked || ctx.lock.offered() || ctx.lock.held_for_disk {
        let line = crate::state::lock::words::BY_START_LINE;
        let _ = nonos_libc::slice::debug_held::debug_line_if_held(line);
        cover(ctx);
    }
}

/// Try again, while the record cannot be read: the keyring and the disk
/// asked at once, the wait counted afresh, and the screen as it then is.
pub(super) fn again(ctx: &mut Context) {
    ctx.lock.unread.again(nonos_libc::mk_uptime_ms());
    refresh(ctx);
    disk(ctx);
    super::tick::settled(ctx);
    super::router::tell(ctx);
    crate::server::repaint::repaint(ctx);
}

/// Ask the disk for the record while the lock is not settled. A record read
/// goes to a keyring that holds none, and what the keyring answers settles
/// it, not the read (state/lock/disk.rs).
pub(super) fn disk(ctx: &mut Context) {
    if !ctx.lock.verifier.ask_disk() {
        return;
    }
    let (said, blob) = keep::read();
    match blob.filter(|_| ctx.lock.verifier.known() != Known::Set) {
        Some(blob) => load(ctx, &blob),
        None => ctx.lock.verifier.set_disk(said),
    }
}

/// Ask the keyring what it holds. False when it did not answer.
pub(super) fn refresh(ctx: &mut Context) -> bool {
    let rid = ctx.issue_request_id();
    let Some((status, body)) = crate::keyring_client::state(rid) else {
        return false;
    };
    let Answer::Done(body) = answer(status, &body) else {
        return false;
    };
    let Some((set, count, blob)) = parse_standing(body) else {
        return false;
    };
    ctx.lock.verifier.standing(set, blob);
    let now = nonos_libc::mk_uptime_ms();
    ctx.lock.screen.hold_for(count.wait_ms, now);
    true
}

/// Hand `blob` to a keyring that holds nothing. Taken: the copy of the shell is
/// the one on disk. Refused by this machine (a sealed record after the boot
/// state changed, or a clear one where there is a TPM): none is set, and
/// the person is asked for a new one. No answer, or a refusal that may
/// pass, leaves the lock waiting.
pub(super) fn load(ctx: &mut Context, blob: &[u8]) {
    let rid = ctx.issue_request_id();
    let reply = crate::keyring_client::load(rid, blob);
    let answer = reply.as_ref().map(|(status, body)| answer(*status, body));
    ctx.lock.verifier.set_disk(handed(answer.as_ref()));
    match answer {
        Some(Answer::Done(_)) => {
            ctx.lock.verifier.loaded(blob);
            refresh(ctx);
        }
        Some(Answer::Held) => {
            refresh(ctx);
        }
        _ => {}
    }
}
