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

//! Who reaches an owned tree (store/owned/): only the capsule that owns it,
//! named by the service name and port its signed manifest declares. Every
//! other caller is told the path does not exist.
//!
//! A tool tree has no owner and is never asked here: its gate reads the
//! file root of the caller alone (tool_tree.rs).
//!
//! Pure: the caller of these functions asks the registry who owns each name.

pub use crate::store::owned::{holds_owned, holds_tool_tree, tool_tree_of, tree_of, Tree};

/// Whether `caller` may reach `tree`, given `owner_of`, the registry pid
/// and port for a name. Pid 0 is never an owner: the client of the kernel is
/// let through before this is asked, by its exact pid.
pub fn owns(tree: &Tree, caller: u32, owner_of: impl Fn(&[u8]) -> Option<(u32, u32)>) -> bool {
    caller != 0
        && tree
            .owners
            .iter()
            .any(|o| owner_of(o.name).is_some_and(|(pid, port)| pid == caller && port == o.port))
}
