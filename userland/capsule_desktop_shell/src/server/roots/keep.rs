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

//! A sealed list newer than the one on the disk, asked of the keyring and
//! written. A write that fails is said once and tried again each round,
//! the toast saying when a removed root would come back at the restart,
//! or that every change of the boot undoes once the writes have ended;
//! the generation counts as written only once the store persisted it. A
//! store that shows a record this shell did not hand over ends the writes
//! of the boot (`state/roots/seen.rs`).

use nonos_lock::roots_wire::{parse_state_answer, ROOTS_MAX};
use nonos_lock::wire::OK;

use super::disk::Disk;
use super::say::say;
use crate::state::roots::{keep as write, removal_waits, toast, words};
use crate::state::Context;

pub(super) fn keep(ctx: &mut Context) {
    let rid = ctx.issue_request_id();
    let Some((status, body)) = crate::keyring_client::roots::state(rid, ctx.roots.written()) else {
        return ctx.roots.pace().quiet();
    };
    ctx.roots.pace().heard();
    let offer = (status == OK).then(|| parse_state_answer(&body)).flatten();
    let Some((generation, bytes)) = offer else {
        if ctx.roots.unread() {
            say(ctx, words::NO_STATE, None);
        }
        return;
    };
    if !ctx.roots.offered(generation, bytes) {
        return;
    }
    match write(&mut Disk, ctx.roots.guard(), bytes, ROOTS_MAX) {
        Ok(()) => {
            ctx.roots.guard().landed(bytes);
            ctx.roots.kept(generation);
            say(ctx, words::KEPT, None);
        }
        Err(fail) if ctx.roots.failed(generation, fail) => {
            let waits = removal_waits(ctx.roots.guard().on_disk(), bytes);
            say(ctx, words::failed(fail), Some(toast::write_failed(fail, waits)));
        }
        Err(_) => {}
    }
}
