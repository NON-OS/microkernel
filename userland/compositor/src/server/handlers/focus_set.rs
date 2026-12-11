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

use nonos_libc::slice::service::service_lookup_into;

use crate::protocol::{Request, E_INVAL, E_PERM};
use crate::server::respond;
use crate::state::{raise_rule, scene_raise, Context};

const WM_SERVICE: &[u8] = b"wm";

/// The pid of the window manager now, looked up on every request so a restarted
/// window manager is recognised at once.
pub(super) fn wm_pid() -> Option<u32> {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(WM_SERVICE.as_ref(), Some(&mut port), Some(&mut pid));
    (rc >= 0 && pid != 0).then_some(pid)
}

pub fn handle(
    ctx: &mut Context,
    sender_pid: u32,
    req: &Request,
    body: &[u8],
    tx: &mut [u8],
) -> Result<(), &'static str> {
    if !raise_rule::may_raise(sender_pid, wm_pid()) {
        return respond::status(sender_pid, req, E_PERM, tx);
    }
    let Some(target_pid) = crate::requests::pointer::focus_set(body) else {
        return respond::status(sender_pid, req, E_INVAL, tx);
    };
    // The window manager sends this whenever a window is focused or raised in
    // its stack, so the layer of the target goes on top of its band here too and
    // the two orders stay one order. Only where the raised layer was covered
    // by a layer it rose over can show anything new, and that is what
    // raise_by_pid hands back to repaint (state/scene_raise.rs).
    ctx.focus.set(target_pid);
    if let Some(rect) = scene_raise::raise_by_pid(&mut ctx.scene, target_pid) {
        ctx.damage.accumulate(rect);
    }
    respond::status(sender_pid, req, 0, tx)
}
