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

//! Who may end a process with MkKill. A process may end its own children,
//! a foreign supervisor the guests it hosts, and a holder of ProcessControl
//! or Admin any other process; but a core service (the names
//! services/registry/reserved.rs keeps for them) is ended by an Admin holder
//! alone, whoever else asks. Pure, so kernel_proofs holds it by path.

/// What the kernel knows of a kill request.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct KillAsk {
    /// The target's parent is the caller's process.
    pub parent: bool,
    /// The caller is the foreign supervisor that hosts the target.
    pub supervises: bool,
    /// The caller holds ProcessControl.
    pub control: bool,
    /// The caller holds Admin.
    pub admin: bool,
    /// The target's process owns a core service's endpoint.
    pub core: bool,
}

/// Whether the request may end the target.
pub(crate) fn may_kill(ask: KillAsk) -> bool {
    if ask.core {
        return ask.admin;
    }
    ask.parent || ask.supervises || ask.control || ask.admin
}
