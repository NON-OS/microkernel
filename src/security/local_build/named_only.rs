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

//! The tool form to a tool of a pack tree (ADR 0006, C2 of the go run
//! page): a caller whose tool tree has a pack starts its children by name
//! alone, so every child in the build root it shares is an image the
//! kernel carries, never bytes the caller sends. The tree is the one of
//! the signed namespace of the caller, which the kernel sets; the answer
//! reads no root, no order of starts and no record. The named arm never
//! asks it: its gate asks `start_rule::admits` alone. Pure.

use super::named_pack::{Pack, PACKS};
use super::tool_trees::ToolTree;

/// Whether `tree` has a pack among `packs`, by the compare the named
/// lookup makes (`named_pack::image_in`); a process of no tree has none.
pub fn packed(packs: &[Pack], tree: Option<&ToolTree>) -> bool {
    tree.is_some_and(|t| packs.iter().any(|p| p.tree == t))
}

/// Whether this kernel refuses the tool form to a caller of `tree`: EPERM
/// for a tree that has a pack among `PACKS`.
pub fn refuses_tool_form(tree: Option<&ToolTree>) -> bool {
    packed(PACKS, tree)
}
