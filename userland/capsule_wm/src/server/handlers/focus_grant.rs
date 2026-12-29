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

//! OP_FOCUS_GRANT, from the desktop shell only: let one process take focus
//! without a press, once, within GRANT_MS (focus/focus_grant.rs). The body is
//! a pid (u32), then nothing for a running process, or with pid 0 the name of
//! an instance about to start. The shell is the process the registry names
//! desktop_shell now, so a pid it held before a restart counts for nothing.

use crate::focus::{granted_window, press_focus, Target};
use crate::protocol::{Request, E_INVAL, E_NOENT, E_PERM};
use crate::server::respond;
use crate::state::Context;

use super::focus_asker::{asker, group_of};
use super::shell_pid::shell_pid;
use super::u32_at::u32_at;

/// The grant `body` names, and when it is issued, as the process table shows
/// them now: the clock a take is measured on.
pub(crate) fn target_of(body: &[u8]) -> Result<(Target, u64), i32> {
    let pid = u32_at(body, 0).ok_or(E_INVAL)?;
    let name = &body[4..];
    if pid != 0 && !name.is_empty() {
        return Err(E_INVAL);
    }
    let a = asker(pid);
    let now = a.now_ms.ok_or(E_NOENT)?;
    if pid == 0 {
        return Target::starting(name).map(|t| (t, now)).ok_or(E_INVAL);
    }
    match (a.group, a.started_ms) {
        (Some(group), Some(started_ms)) => Ok((Target::Running { group, started_ms }, now)),
        _ => Err(E_NOENT),
    }
}

/// OP_FOCUS_GRANT, for an open the press of a person caused, and with `passed`
/// OP_FOCUS_GRANT_PASSED, for an open another process asked of the shell:
/// its body opens with the pid of that requester, and it is held only when the
/// requester passed (OP_FOCUS_PASS) and still holds focus; the pass is used.
pub fn handle(
    ctx: &mut Context,
    sender_pid: u32,
    req: &Request,
    body: &[u8],
    tx: &mut [u8],
    passed: bool,
) {
    let shell = shell_pid();
    if sender_pid == 0 || sender_pid != shell {
        let _ = respond::status(sender_pid, req, E_PERM, tx);
        return;
    }
    let (requester, body) = match (passed, u32_at(body, 0)) {
        (true, Some(pid)) => (group_of(pid), &body[4..]),
        (true, None) => {
            let _ = respond::status(sender_pid, req, E_INVAL, tx);
            return;
        }
        (false, _) => (None, body),
    };
    let rc = match target_of(body) {
        Ok((target, now)) if passed => {
            let holder = ctx.focus.current().and_then(|f| group_of(f.owner_pid));
            if ctx.grants.offer_passed(target, now, requester, holder) {
                bring_forward(ctx, target);
                0
            } else {
                E_PERM
            }
        }
        Ok((target, now)) => {
            ctx.grants.offer(target, now);
            bring_forward(ctx, target);
            0
        }
        Err(e) => e,
    };
    let _ = respond::status(sender_pid, req, rc, tx);
}

/// A grant to a running process focuses and raises its top window here and
/// now, as a press would (focus/granted.rs), so the keys never stay behind
/// with the window it covers. One about to start opens focused on its own.
pub(super) fn bring_forward(ctx: &mut Context, target: Target) {
    let Target::Running { group, .. } = target else { return };
    let Some((pid, id)) = granted_window(&ctx.windows, |owner| group_of(owner) == Some(group))
    else {
        return;
    };
    if let Ok(p) = press_focus(&mut ctx.windows, &mut ctx.z, &mut ctx.focus, pid, id) {
        if p.restacked() {
            crate::server::tell_compositor::lift(ctx, pid, id);
        }
    }
}
