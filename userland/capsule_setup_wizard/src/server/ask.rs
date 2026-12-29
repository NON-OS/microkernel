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

//! The one step a boot that kept its answers shows, when the consent it
//! kept no longer holds (`crate::consent::again`), or when the person asked
//! for it in Settings (`crate::consent::mark`).

use nonos_policy_proto::apps::exit_status;

use super::order::LOCAL_SOFTWARE;
use super::step::Outcome;
use crate::consent::mark::Why;
use crate::keep::sure::Stand;
use crate::state::Context;

/// Open on the step that asks, on "Only NONOS software": a token on disk
/// is no proof the person wants more, so Enter alone grants nothing.
pub fn asking(mut ctx: Context, apps_off: u8, why: Why) -> Context {
    ctx.step = LOCAL_SOFTWARE;
    ctx.local_sel = 0;
    ctx.asking_again = Some(apps_off);
    ctx.asked_in_settings = why == Why::Marked;
    ctx
}

/// End setup once the asking step is decided, and start the desktop with
/// the answers kept; true while the consent given is being kept, which the
/// screen says and the tick ends (keep_tick).
pub fn end_if_decided(ctx: &mut Context, outcome: &Outcome) -> bool {
    let Some(apps_off) = ctx.asking_again else { return false };
    let Some(allow) = crate::consent::again::decide(outcome, ctx.local_sel) else { return false };
    let now = nonos_libc::mk_uptime_ms().max(0) as u64;
    match crate::consent::again::again(allow, now) {
        Some(sure) => {
            ctx.keeping = Some(sure);
            true
        }
        None => finish(ctx, apps_off),
    }
}

/// A round of keeping the consent given again; once it is decided, say
/// how and end setup. True when the screen should be drawn again.
pub fn keep_tick(ctx: &mut Context) -> bool {
    let (Some(sure), Some(apps_off)) = (ctx.keeping.as_mut(), ctx.asking_again) else {
        return false;
    };
    let rounds = sure.rounds;
    let now = nonos_libc::mk_uptime_ms().max(0) as u64;
    let mut disk = crate::keep::sure::Vfs(nonos_libc::mk_getpid());
    match sure.step(&mut disk, now) {
        Stand::Going => {
            if rounds == 0 && sure.rounds == 1 {
                super::say::say(b"[SETUP] the store is slow to keep the consent: trying again\n");
            }
            rounds != sure.rounds
        }
        stand => {
            crate::consent::again::kept(stand == Stand::Kept);
            finish(ctx, apps_off)
        }
    }
}

/// End setup once the question is decided and its answer kept.
fn finish(ctx: &Context, apps_off: u8) -> ! {
    /* Answered or closed, the question asked for is taken: the mark goes. */
    if ctx.asked_in_settings && !crate::consent::mark::clear() {
        super::say::say(b"[SETUP] the question asked for in Settings was not cleared on disk\n");
    }
    super::leave::leave(ctx, exit_status(0, apps_off))
}
