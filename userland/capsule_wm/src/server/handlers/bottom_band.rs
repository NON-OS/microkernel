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

//! The band at the foot of the screen: set by the desktop shell alone, by the
//! pid the kernel stamps on the request, and read by anyone sizing a window.

use nonos_libc::mk_ipc_reply;

use crate::protocol::{
    response_header, write_status, Request, BOTTOM_BAND_LEN, E_INVAL, E_PERM, HDR_LEN, STATUS_LEN,
};
use crate::server::respond;
use crate::state::Context;

use super::shell_pid::shell_pid;
use super::u32_at::u32_at;

/// OP_BOTTOM_BAND_SET: the band at scale 1, u32. Any sender but the shell is
/// refused, so no app can push other windows off part of the screen.
pub fn set(ctx: &mut Context, sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    let shell = shell_pid();
    if sender_pid == 0 || sender_pid != shell {
        let _ = respond::status(sender_pid, req, E_PERM, tx);
        return;
    }
    let logical = match (body.len(), u32_at(body, 0)) {
        (BOTTOM_BAND_LEN, Some(v)) => v,
        _ => {
            let _ = respond::status(sender_pid, req, E_INVAL, tx);
            return;
        }
    };
    let rc = if ctx.bottom_band.set(sender_pid, logical) { 0 } else { E_INVAL };
    let _ = respond::status(sender_pid, req, rc, tx);
}

/// OP_BOTTOM_BAND: the band at scale 1 while the shell that set it runs, 0
/// when none is kept.
pub fn query(ctx: &Context, sender_pid: u32, req: &Request, tx: &mut [u8]) {
    let logical = ctx.bottom_band.logical_for(shell_pid());
    let off = HDR_LEN + STATUS_LEN;
    tx[off..off + BOTTOM_BAND_LEN].copy_from_slice(&logical.to_le_bytes());
    response_header(tx, req, (STATUS_LEN + BOTTOM_BAND_LEN) as u32);
    write_status(tx, 0);
    let _ = mk_ipc_reply(sender_pid, tx.as_ptr(), off + BOTTOM_BAND_LEN);
}
