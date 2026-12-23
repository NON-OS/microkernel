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

//! Who may answer the code of a waiting grant: the Terminal, the one
//! program a person types the code into, in any of its windows. An answer
//! from any other process is not read, and the request goes on waiting for
//! the person. Pure, so kernel_proofs holds it by path.

/// The endpoints of the Terminal and its windows
/// (userspace/capsule_terminal/spawn.rs, instances.rs), which only its own
/// spawn registers: no capsule claims one at run time
/// (services/registry/reserved.rs).
pub(crate) const TERMINALS: [&str; 4] =
    ["app.terminal", "app.terminal.1", "app.terminal.2", "app.terminal.3"];

/// Whether the caller, which owns the endpoints `owns` says it owns, is
/// the Terminal.
pub(crate) fn from_terminal(owns: impl Fn(&str) -> bool) -> bool {
    TERMINALS.iter().any(|t| owns(t))
}
