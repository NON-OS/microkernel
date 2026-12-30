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
//! What a call to driver.xhci0 says of the host (heard.rs). The host
//! answers every call inside `HOST_ANSWERS_MS`: its own waits, one abort and
//! its reply (capsule_driver_xhci controller/budget.rs). A call given that
//! long with no reply is the host's failure, not the device's; any reply, a
//! failure of the device's own included, says the host is there; a call a
//! shorter window cut off says neither. Pure, so the proofs mount it beside
//! their own record.

/// The longest driver.xhci0 takes to answer a call: its waits, one abort
/// and its reply, all inside the 12 s its callers wait.
pub const HOST_ANSWERS_MS: u64 = 11_000;

/// Whether the host is unanswered after a call that waited `waited` ms and
/// got a reply (`answered`) or none, when it was `before`.
pub const fn after(before: bool, answered: bool, waited: u64) -> bool {
    if answered {
        false
    } else if waited >= HOST_ANSWERS_MS {
        true
    } else {
        before
    }
}
