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

//! `Event`: one step of a structure-block walk, a node opening with its
//! name and body offset, a node closing, or a property.

use crate::arch::fdt::property::Property;

#[derive(Debug)]
pub enum Event<'a> {
    /// `body` is the structure offset just past the name, where the node
    /// own tokens begin; a `NodeRef` keeps it to come back to the node.
    BeginNode {
        name: &'a [u8],
        body: usize,
    },
    EndNode,
    Property(Property<'a>),
}
