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

//! The signed peer list of a tool program (ADR 0006, amendment A7). A
//! manifest whose namespace has a tool tree is held, on every kernel, to a
//! signed list equal to the local-build list, the file service alone: no
//! list, an empty list or any other name is refused. The whole order of the
//! peer gate is here, so the tool clause comes before the signed list is
//! taken and before a listless manifest is let through.

use super::tool_trees::ToolTree;
use crate::services::registry::peers::LOCAL_PEERS;

/// What the peer gate does with a verified manifest.
#[derive(Debug, PartialEq, Eq)]
pub enum Peers<'a, S> {
    /// Held to the signed list it carries.
    Signed(&'a [S]),
    /// No list, on a kernel that admits a listless manifest.
    Open,
    /// A tool namespace without a signed list equal to the local-build list.
    Tool,
    /// No list, on a kernel that admits none.
    Unlisted,
}

/// The tool clause: a manifest with no tool tree passes; one with a tree
/// passes only with a signed list equal to the local-build list.
pub fn admitted<S: AsRef<str>>(tree: Option<&ToolTree>, list: Option<&[S]>) -> bool {
    if tree.is_none() {
        return true;
    }
    list.is_some_and(|l| {
        l.len() == LOCAL_PEERS.len() && l.iter().zip(LOCAL_PEERS).all(|(a, b)| a.as_ref() == *b)
    })
}

/// The answer of the peer gate, the tool clause first.
pub fn decide<'a, S: AsRef<str>>(
    tree: Option<&ToolTree>,
    list: Option<&'a [S]>,
    listless: bool,
) -> Peers<'a, S> {
    if !admitted(tree, list) {
        return Peers::Tool;
    }
    match list {
        Some(l) => Peers::Signed(l),
        None if listless => Peers::Open,
        None => Peers::Unlisted,
    }
}
