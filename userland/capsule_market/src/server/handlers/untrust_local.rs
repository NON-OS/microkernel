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
//! `OP_UNTRUST_LOCAL`: the person stops trusting a local developer key, to
//! rotate it or because it is lost. Taken only from the desktop shell, which
//! asks the person in its own prompt first; from any other sender it is
//! refused with `E_PERM`. Before vfs has loaded its store it is `E_STALE`:
//! the keys of earlier boots, not read yet, would bring the key back. A key
//! not trusted is `E_NODATA`. The keys left are written for the next boot;
//! a write that did not reach the disk is `E_IO`, the key untrusted this
//! boot only.

use nonos_app_skeleton::clients::vfs;

use super::trust_local::shell_pid;
use crate::local_keep::{kept_status, save_keys};
use crate::protocol::{Request, E_INVAL, E_IO, E_NODATA, E_PERM, E_STALE};
use crate::server::error::reply_status;
use crate::store::Store;

pub(crate) fn handle(store: &mut Store, sender: u32, body: &[u8], req: &Request, tx: &mut [u8]) {
    if sender == 0 || shell_pid() != Some(sender) {
        return reply_status(tx, req, E_PERM);
    }
    let Ok(key) = <[u8; 32]>::try_from(body) else {
        return reply_status(tx, req, E_INVAL);
    };
    if vfs::store_settled() == Ok(false) {
        return reply_status(tx, req, E_STALE);
    }
    if !store.untrust(&key) {
        return reply_status(tx, req, E_NODATA);
    }
    let kept = save_keys(store.trusted_keys());
    reply_status(tx, req, kept_status(kept, E_IO));
}
