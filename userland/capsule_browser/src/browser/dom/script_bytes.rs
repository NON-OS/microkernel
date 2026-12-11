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
//! Bytes the scripts of a page put into the strings of the document.
//!
//! The parser charges attribute bytes to MAX_ATTR_BYTES, but cloneNode,
//! setAttribute, text writes and innerHTML grafts copied strings with only
//! the node count capped, so one MiB-long attribute cloned many times ran
//! the fixed heap of the browser out (NKA-2026-100). Each now takes the bytes it
//! adds from MAX_SCRIPT_BYTES, given back the bytes a string it replaces
//! held, and is refused, writing nothing, past it.

use alloc::string::String;

use super::limits::MAX_SCRIPT_BYTES;
use super::node::Node;
use super::tree::Dom;

/// The bytes the text of a node and attributes hold.
pub fn node_bytes(n: &Node) -> usize {
    n.attrs.iter().fold(n.text.len(), |sum, (k, v)| sum.saturating_add(k.len() + v.len()))
}

impl Dom {
    /// Take `add` bytes, `freed` being given back first; false, and
    /// nothing taken, when the script bytes of the document would pass the cap.
    pub fn take_script_bytes(&mut self, add: usize, freed: usize) -> bool {
        let next = self.script_bytes.saturating_sub(freed).saturating_add(add);
        if next > MAX_SCRIPT_BYTES {
            return false;
        }
        self.script_bytes = next;
        true
    }

    /// A script write of node `id` text; false, the text unchanged, when
    /// the budget refuses it.
    pub fn set_text(&mut self, id: usize, text: String) -> bool {
        let Some(old) = self.nodes.get(id).map(|n| n.text.len()) else { return false };
        if !self.take_script_bytes(text.len(), old) {
            return false;
        }
        self.nodes[id].text = text;
        true
    }
}
