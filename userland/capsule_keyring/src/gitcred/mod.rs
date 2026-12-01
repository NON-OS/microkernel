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

//! Git credentials: the table nonos_gitcred decides for, the sealing that
//! keeps it across boots, and the six ops (nonos_gitcred::wire) that reach
//! it. The keyring never shows a prompt or asks for one: the person grants a
//! workbench a host's credential from the workbench panel, in the kernel's
//! own strip, and the keyring only asks the kernel whether that grant is
//! held (grant.rs). So nothing here reveals, by prompting, which hosts have
//! a credential.
//!
//! No op hands a token to desktop_shell, which keeps the sealed blobs: ENROL
//! answers with sealed blobs, LIST with metadata, INDEX, LOAD and REMOVE
//! with none. A shell taken over can enrol, remove, list and deny service
//! (an empty INDEX first at boot strands the old entries as Stale), but it
//! can never read a token; that is what splitting keeping from releasing is
//! for. RELEASE answers an app.terminal* only.

mod grant;
mod grant_rule;
mod handlers;
mod seal;

pub use handlers::handle;
pub use nonos_gitcred::Table;
