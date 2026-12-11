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

//! `OP_TRUST_LOCAL`: the person trusts a local developer key. Taken only
//! from the desktop shell, which asks the person in its own prompt before it
//! sends the key; from any other sender it is refused with `E_PERM`.

use nonos_libc::slice::service::service_lookup_into;

use crate::protocol::{Request, E_INVAL, E_MSGSIZE, E_PERM};
use crate::server::error::reply_status;
use crate::store::Store;

const SHELL: &[u8] = b"desktop_shell";

fn shell_pid() -> Option<u32> {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(SHELL, Some(&mut port), Some(&mut pid));
    (rc >= 0 && pid != 0).then_some(pid)
}

pub(crate) fn handle(store: &mut Store, sender: u32, body: &[u8], req: &Request, tx: &mut [u8]) {
    if sender == 0 || shell_pid() != Some(sender) {
        return reply_status(tx, req, E_PERM);
    }
    let Ok(key) = <[u8; 32]>::try_from(body) else {
        return reply_status(tx, req, E_INVAL);
    };
    let status = if store.trust(key).is_ok() { 0 } else { E_MSGSIZE };
    reply_status(tx, req, status);
}
