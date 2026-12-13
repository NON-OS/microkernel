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

//! Picking up consent given on an earlier boot, once the disk has loaded.

use crate::consent::{self, Restore};
use crate::state::Context;

/// Ask the disk once. True when the answer changed what is on screen.
pub fn poll(ctx: &mut Context) -> bool {
    match consent::restore() {
        Restore::NotYet => {
            ctx.local_pending = true;
            false
        }
        Restore::Refused => poll_known(ctx, false),
        Restore::Known(was) => poll_known(ctx, was),
    }
}

fn poll_known(ctx: &mut Context, was: bool) -> bool {
    ctx.local_pending = false;
    ctx.local_was = was;
    if was {
        super::say::say(b"[SETUP] consent restored from an earlier boot\n");
    }
    /* Past the step that asks, what the person chose stands. */
    if was && ctx.navigation.may_restore_software() {
        ctx.local_sel = 1;
    }
    was
}
