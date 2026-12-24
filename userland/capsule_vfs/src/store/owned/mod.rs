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

//! Trees of the store that belong to one capsule (trees.rs).

mod lookup;
mod owners;
mod tool_trees;
mod trees;
mod work_root;

pub use lookup::{hidden, holds_owned, tree_of};
pub use owners::Tree;
pub use tool_trees::{holds_tool_tree, tool_tree_of, START_TREES, TOOL_TREES, TREES};
pub use trees::OWNED;
pub use work_root::work_root;
