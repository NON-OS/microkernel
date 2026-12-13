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
//! kept no longer holds (`crate::consent::again`).

use nonos_libc::mk_exit;
use nonos_policy_proto::apps::exit_status;

use super::order::LOCAL_SOFTWARE;
use super::step::Outcome;
use crate::state::Context;

/// Open on the step that asks, on "Only NONOS software": a token on disk
/// is no proof the person wants more, so Enter alone grants nothing.
pub fn asking(mut ctx: Context, apps_off: u8) -> Context {
    ctx.step = LOCAL_SOFTWARE;
    ctx.local_sel = 0;
    ctx.asking_again = Some(apps_off);
    ctx
}

/// End setup once the asking step is decided, and start the desktop with
/// the answers kept.
pub fn end_if_decided(ctx: &Context, outcome: &Outcome) {
    let Some(apps_off) = ctx.asking_again else { return };
    let Some(allow) = crate::consent::again::decide(outcome, ctx.local_sel) else { return };
    crate::consent::again::again(allow);
    let _ = crate::clients::compositor::push_scene_remove(ctx.compositor_port, 3);
    mk_exit(exit_status(0, apps_off));
}
