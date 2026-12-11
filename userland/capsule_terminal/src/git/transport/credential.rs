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

//! The credential a remote asks for, from the keyring.
//!
//! Asked only when a remote has answered 401, for exactly the host and
//! repository path the transfer is bound to. The keyring decides: the
//! terminal must hold KEYRING, the person must have granted this workbench
//! the host, and an enrolled credential must cover the path, over https.
//! The header built from the answer is a Secret, wiped when the transfer
//! lets it go; the reply that carried the token is wiped here.

use nonos_gitcred::client::{basic, release_request, released, Secret, RELEASE_REPLY_MAX};
use nonos_gitcred::wipe::wipe;
use nonos_libc::{mk_getpid, mk_ipc_call_timeout, slice::service::service_lookup_into};

const SERVICE: &[u8] = b"keyring";
/// The keyring answers from its table; it derives nothing for a RELEASE.
const TIMEOUT_MS: u64 = 5_000;
const SEQ: u32 = 1;

/// The Authorization header for `host` and `path`, or None when no
/// credential came, whatever the reason: the person is told the same thing
/// either way (fail.rs), and nothing the keyring said is shown.
pub(super) fn authorization(host: &str, path: &str) -> Option<Secret> {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(SERVICE.as_ref(), Some(&mut port), Some(&mut pid));
    if rc < 0 || port == 0 {
        return None;
    }
    let request = release_request(SEQ, mk_getpid(), b"https", host.as_bytes(), path.as_bytes())?;
    let mut rx = [0u8; RELEASE_REPLY_MAX];
    let n = mk_ipc_call_timeout(
        port as u64,
        request.as_ptr(),
        request.len(),
        rx.as_mut_ptr(),
        rx.len(),
        TIMEOUT_MS,
    );
    let header = usize::try_from(n)
        .ok()
        .filter(|&n| n <= rx.len())
        .and_then(|n| released(&rx[..n], SEQ).ok())
        .map(|r| basic(&r));
    wipe(&mut rx);
    header
}
