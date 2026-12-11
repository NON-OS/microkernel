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
//! An installed app named by a Terminal: the consent prompt of the shell, as from
//! its Launchpad tile, never a launch by name alone. The prompt is marked as
//! those of the request, so it ignores input at first and only a click approves it
//! (state/ctx/consent_guard.rs). A prompt already up is never replaced: the
//! name would change under the pointer of the person, so the request is refused.

use alloc::vec::Vec;

use nonos_launch_proto::Status;

use super::targets::said;
use crate::state::Context;

/// Said when a prompt is already up.
pub(super) const PROMPT_UP: &[u8] = b"A prompt is already open: answer it first";

pub(super) fn installed(ctx: &mut Context, name: Vec<u8>) -> (Status, Vec<u8>) {
    let up = ctx.pending.pending_pkg_install.is_some() || ctx.pending.trust_ask.is_some();
    if ctx.pending.pending_consent.is_some() || up {
        return (Status::Refused, PROMPT_UP.to_vec());
    }
    let words = said(&name, b": allow it on the screen to open it");
    ctx.pending.pending_consent = Some(name);
    ctx.pending.consent_raised = Some(nonos_libc::mk_uptime_ms());
    crate::server::grabs::sync(ctx);
    crate::server::repaint::repaint(ctx);
    (Status::AwaitingConsent, words)
}
