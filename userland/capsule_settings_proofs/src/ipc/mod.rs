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

//! The settings panel's policy-call error and the pass that reads every stored
//! value when the panel opens, grouped as they sit in the capsule's `ipc`
//! module so the pass's `super::error` resolves the same way. The calls
//! themselves are syscalls and stay out, but for the read of one value,
//! which the tests run over the stand-in libc.

#[path = "../../../capsule_settings/src/settings/ipc/error.rs"]
pub mod error;
#[path = "../../../capsule_settings/src/settings/ipc/exchange.rs"]
pub mod exchange;
#[path = "../../../capsule_settings/src/settings/ipc/hydrate_pass.rs"]
pub mod hydrate_pass;
#[path = "../../../capsule_settings/src/settings/ipc/save_report.rs"]
pub mod save_report;

/* The read of one stored value, as Settings' first page makes it, over the
 * stand-in libc: the call, its reply budget and the decode of the answer. */
#[cfg(test)]
#[path = "../../../capsule_settings/src/settings/ipc/call.rs"]
pub mod call;
#[cfg(test)]
#[path = "../../../capsule_settings/src/settings/ipc/op_get.rs"]
pub mod op_get;
#[cfg(test)]
#[path = "../../../capsule_settings/src/settings/ipc/timeout.rs"]
pub mod timeout;

/// A read never tells the shell anything (only a set does, call.rs); the
/// stand-in libc has no one-way send to give the real one.
#[cfg(test)]
pub mod notify_shell {
    pub fn notify_applied() {
        panic!("a read of a stored value told the shell it was set");
    }
}
