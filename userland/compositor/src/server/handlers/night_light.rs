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

//! NCMP 0x000E NIGHT_LIGHT: the colour temperature of the shell for the screen,
//! kelvin u32 (0 or 6500 and above: true colour; 1000 the warmest). The
//! shell keeps the schedule (sunset, a fade) and sends each step; the
//! compositor looks every composed pixel up through the ramps and repaints
//! the whole canvas. Only desktop_shell may send it (E_PERM otherwise).

use nonos_libc::slice::service::service_lookup_into;

use crate::display::night_rule::{active, ramps};
use crate::protocol::{Request, E_INVAL, E_PERM};
use crate::server::respond;
use crate::state::Context;

const SHELL: &[u8] = b"desktop_shell";

fn shell_pid() -> Option<u32> {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(SHELL.as_ref(), Some(&mut port), Some(&mut pid));
    (rc >= 0 && pid != 0).then_some(pid)
}

pub fn handle(
    ctx: &mut Context,
    sender: u32,
    req: &Request,
    body: &[u8],
    tx: &mut [u8],
) -> Result<(), &'static str> {
    if sender == 0 || shell_pid() != Some(sender) {
        return respond::status(sender, req, E_PERM, tx);
    }
    let Some(k) = crate::requests::toggles::night_light(body) else {
        return respond::status(sender, req, E_INVAL, tx);
    };
    ctx.looks.night = active(k).then(|| alloc::boxed::Box::new(ramps(k)));
    ctx.looks.rebuild();
    ctx.damage.mark_full(ctx.width, ctx.height);
    respond::status(sender, req, 0, tx)
}
