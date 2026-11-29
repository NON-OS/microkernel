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

//! A capsule's reply name, its endpoint and its kernel-owned inbox, taken
//! at spawn and given back at exit under one lock, so a release never runs
//! between a relaunch's inbox and its endpoint, and gives back only what the
//! releasing pid still owns (reply_owner.rs says why).
//!
//! Lock order: REPLY_NAMES first; under it the inbox registry and the
//! endpoint list are each taken and dropped in turn, never one inside the
//! other.

use spin::Mutex;

use super::{register_endpoint, reply_owner, RegError, ENDPOINTS};
use crate::ipc::nonos_inbox;

static REPLY_NAMES: Mutex<()> = Mutex::new(());

/// Register `inbox` and its endpoint on `port`, unowned until the spawn
/// adopts it. A name already registered is refused, as before.
pub(crate) fn claim(inbox: &str, port: u32) -> Result<(), RegError> {
    let _names = REPLY_NAMES.lock();
    nonos_inbox::register_or_get_bootstrap_inbox(inbox);
    register_endpoint(inbox, port, 0, 0)
}

/// Give back `inbox` and its endpoint if `pid` still owns the endpoint; pid
/// 0 is a spawn that failed before it had a pid. Returns whether it did.
pub(crate) fn release(inbox: &str, pid: u32) -> bool {
    let _names = REPLY_NAMES.lock();
    let owned = reply_owner::take_if_owned(&mut ENDPOINTS.lock(), inbox, pid);
    if owned {
        let _ = nonos_inbox::unregister_inbox(inbox);
    }
    owned
}
