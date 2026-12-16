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
//! the NONOS readiness wire of mio against net.sockets' own.

// The half of the selector: parse, tokens, waits, the WATCH body.
#[path = "../../vendor/mio/src/sys/nonos/ready.rs"]
pub mod ready;

// The half of the service: the doorbell it writes.
pub mod watch;

#[cfg(test)]
mod ready_tests;
#[cfg(test)]
mod refuse_tests;
#[cfg(test)]
mod wire_tests;

// The handle a net.sockets reply carries (NKA-2026-143).
#[cfg(test)]
#[path = "../../vendor/mio/src/sys/nonos/handle.rs"]
mod handle;
#[cfg(test)]
mod handle_tests;
