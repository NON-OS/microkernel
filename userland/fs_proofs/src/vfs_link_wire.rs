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

//! The link handlers and the link pass of dispatch, mounted in the module
//! shape they compile against in the capsule (`super::path`, `super::util`,
//! `super::fs_gate::named`, `super::handlers::path`), with their tests.

pub(crate) use crate::vfs_path as path;
pub(crate) use crate::vfs_util as util;
mod fs_gate {
    pub(crate) use crate::server::paths::named;
}
mod handlers {
    pub(crate) use crate::vfs_path as path;
}
#[path = "../../capsule_vfs/src/server/link_walk.rs"]
mod link_walk;
#[path = "../../capsule_vfs/src/server/handlers/links.rs"]
mod links;
#[path = "vfs_link_maker_tests.rs"]
mod maker_tests;
#[path = "vfs_link_wire_tests.rs"]
mod tests;
