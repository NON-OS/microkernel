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

//! K14: a receive's timeout. 0 waits for ever, NO_WAIT looks once.

#[cfg(test)]
#[path = "../../../../../../src/syscall/microkernel/ipc/wait_rule.rs"]
mod rule;

#[cfg(test)]
#[path = "../../../../../../src/ipc/nonos_inbox/enqueue_wake.rs"]
mod enqueue_wake;

#[cfg(test)]
mod enqueue_wake_tests;

#[cfg(test)]
mod tests;

#[cfg(any(test, kani))]
mod wake_protocol;

#[cfg(test)]
mod wake_protocol_tests;
