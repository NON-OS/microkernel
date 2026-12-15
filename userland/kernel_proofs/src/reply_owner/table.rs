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

//! The endpoint list and the inbox names of the registry, for the real
//! adopt.rs, reply_owner.rs and unregister.rs to run against on the host.
//! The claim and the release of a reply name are those of reply_name.rs,
//! whose inbox registry is kernel only; the teardown releases as
//! process/exit/finalize.rs does, and a slot is free as
//! from_vfs/load/slot.rs asks it. One global: every test holds `IN_USE`.

use std::sync::Mutex as Serial;

use spin::Mutex;

use super::endpoint::ServiceEndpoint;
use super::error::RegError;
use super::take::take_if_owned;
use super::unregister::unregister_endpoints_for_pid;

pub static ENDPOINTS: Mutex<Vec<ServiceEndpoint>> = Mutex::new(Vec::new());
static INBOXES: Mutex<Vec<String>> = Mutex::new(Vec::new());
pub(super) static IN_USE: Serial<()> = Serial::new(());
/// `MAX_SERVICES` of registry.rs.
const MAX_SERVICES: usize = 256;

/// Start from an empty registry.
pub(super) fn clear() {
    ENDPOINTS.lock().clear();
    INBOXES.lock().clear();
}

/// The claim of reply_name.rs: the inbox, then its endpoint unowned, at pid
/// 0, refused as register_endpoint refuses (registry.rs): a name or port
/// already registered, or a full list.
pub(super) fn claim(inbox: &str, port: u32) -> Result<(), RegError> {
    let mut names = INBOXES.lock();
    if !names.iter().any(|n| n == inbox) {
        names.push(inbox.to_string());
    }
    let mut eps = ENDPOINTS.lock();
    if eps.iter().any(|e| e.name == inbox || e.port == port) {
        return Err(RegError::Exists);
    }
    if eps.len() >= MAX_SERVICES {
        return Err(RegError::Full);
    }
    eps.push(ServiceEndpoint::new(inbox, port, 0, 0));
    Ok(())
}

/// The release of reply_name.rs: the inbox goes only with an endpoint `pid`
/// owns.
pub(super) fn release(inbox: &str, pid: u32) -> bool {
    let owned = take_if_owned(&mut ENDPOINTS.lock(), inbox, pid);
    if owned {
        INBOXES.lock().retain(|n| n != inbox);
    }
    owned
}

/// The spawn teardown of `pid` holding `reply`: release_names, the reply
/// name, then every endpoint of the pid; then settle takes those back again.
pub(super) fn teardown(pid: u32, reply: &str) {
    let _ = release(reply, pid);
    let _ = unregister_endpoints_for_pid(pid);
    let _ = unregister_endpoints_for_pid(pid);
}

/// Whether the pair is free, as slot.rs asks it: neither name nor port live.
pub(super) fn free(pair: [(&str, u32); 2]) -> bool {
    let eps = ENDPOINTS.lock();
    pair.iter().all(|(n, p)| !eps.iter().any(|e| e.name == *n || e.port == *p))
}

/// Whether any name of `reply` is left: its endpoint or its inbox.
pub(super) fn left(reply: &str) -> (bool, bool) {
    let ep = ENDPOINTS.lock().iter().any(|e| e.name == reply);
    (ep, INBOXES.lock().iter().any(|n| n == reply))
}
