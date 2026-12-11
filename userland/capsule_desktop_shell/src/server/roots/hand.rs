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

//! The hand-over: the sealed list as the store holds it, or no file, to the
//! keyring, once a boot. A list that cannot be read whole is held back, so
//! the keyring gives up and enrolment of release apps stays shut: the
//! kernel opens enrolment on any hand-over, and "no file" must be true.

use nonos_lock::roots_wire::{Handed, ROOTS_MAX};

use super::disk::Disk;
use super::say::say;
use crate::state::roots::{carried, find, step, words, Boot, Step};
use crate::state::Context;

pub(super) fn hand(ctx: &mut Context) {
    let found = find(&mut Disk, ROOTS_MAX);
    match step(&found) {
        Step::Wait => ctx.roots.pace().heard(),
        Step::Quiet => ctx.roots.pace().quiet(),
        Step::Withhold(why) => {
            ctx.roots.withhold();
            say(ctx, words::withheld(why), Some(words::SHUT));
        }
        Step::Hand(handed) => {
            // A keyring not started yet costs nothing: the next round asks.
            if !crate::keyring_client::roots::up() {
                return ctx.roots.pace().heard();
            }
            let rid = ctx.issue_request_id();
            ctx.roots.handing(carried(handed));
            let Some((status, _)) = crate::keyring_client::roots::load(rid, handed) else {
                return ctx.roots.pace().quiet();
            };
            ctx.roots.pace().heard();
            ctx.roots.answered(status);
            let taken = ctx.roots.boot() == Boot::Handed;
            let line = words::answered(status, handed != Handed::NoFile, taken);
            say(ctx, line, (!taken).then_some(words::NOT_SAVED));
        }
    }
}
