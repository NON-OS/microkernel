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

//! The contents of one ADT node: its properties, name and children, and its
//! values read as words, addresses and compatible strings, each read
//! checked against the blob as adt.rs walks it.

use crate::adt::{
    node_end, prop_end, u32_at, AdtError, Node, Prop, NAME_LEN, NODE_HEADER, PROP_HEADER, SIZE_MASK,
};

impl<'a> Node<'a> {
    fn counts(&self) -> (usize, usize) {
        // Checked by `Adt::new`.
        let props = u32_at(self.blob, self.at).unwrap_or(0) as usize;
        let children = u32_at(self.blob, self.at + 4).unwrap_or(0) as usize;
        (props, children)
    }

    /// Every property, in order.
    pub fn props(&self) -> impl Iterator<Item = Prop<'a>> + 'a {
        let blob = self.blob;
        let (count, _) = self.counts();
        let mut cursor = self.at + NODE_HEADER;
        (0..count).map_while(move |_| {
            let name_field = blob.get(cursor..cursor + NAME_LEN)?;
            let name_len = name_field.iter().position(|b| *b == 0).unwrap_or(NAME_LEN);
            let len = (u32_at(blob, cursor + NAME_LEN).ok()? & SIZE_MASK) as usize;
            let value = blob.get(cursor + PROP_HEADER..cursor + PROP_HEADER + len)?;
            let prop = Prop { name: &name_field[..name_len], value };
            cursor = prop_end(blob, cursor).ok()?;
            Some(prop)
        })
    }

    pub fn prop(&self, name: &str) -> Option<&'a [u8]> {
        self.props().find(|p| p.name == name.as_bytes()).map(|p| p.value)
    }

    /// The name of the node, from its `name` property, without the NUL.
    pub fn name(&self) -> &'a [u8] {
        let value = self.prop("name").unwrap_or(&[]);
        let len = value.iter().position(|b| *b == 0).unwrap_or(value.len());
        &value[..len]
    }

    /// Every child, in order.
    pub fn children(&self) -> impl Iterator<Item = Node<'a>> + 'a {
        let blob = self.blob;
        let (props, children) = self.counts();
        let mut cursor = self.at + NODE_HEADER;
        for _ in 0..props {
            cursor = prop_end(blob, cursor).unwrap_or(blob.len());
        }
        (0..children).map_while(move |_| {
            if cursor >= blob.len() {
                return None;
            }
            let node = Node { blob, at: cursor };
            let mut visited = 0;
            cursor = node_end(blob, cursor, 0, &mut visited).ok()?;
            Some(node)
        })
    }

    /// The child named `name`.
    pub fn child(&self, name: &str) -> Option<Node<'a>> {
        self.children().find(|c| c.name() == name.as_bytes())
    }

    /// A u32 property.
    pub fn u32(&self, name: &str) -> Result<u32, AdtError> {
        let v = self.prop(name).ok_or(AdtError::BadValue)?;
        if v.len() != 4 {
            return Err(AdtError::BadValue);
        }
        u32_at(v, 0)
    }

    /// A u64 property.
    pub fn u64(&self, name: &str) -> Result<u64, AdtError> {
        let v = self.prop(name).ok_or(AdtError::BadValue)?;
        let bytes: [u8; 8] = v.try_into().map_err(|_| AdtError::BadValue)?;
        Ok(u64::from_le_bytes(bytes))
    }

    /// Whether `compatible` lists `name`.
    pub fn is_compatible(&self, name: &str) -> bool {
        self.prop("compatible")
            .map(|v| v.split(|b| *b == 0).any(|s| s == name.as_bytes()))
            .unwrap_or(false)
    }

    /// Cells per address and per size for the children of this node: its own
    /// `#address-cells` and `#size-cells`, 2 and 2 when absent.
    pub fn cells(&self) -> Result<(usize, usize), AdtError> {
        let count = |name| self.prop(name).map_or(Ok(2), |_| self.u32(name));
        Ok((count("#address-cells")? as usize, count("#size-cells")? as usize))
    }
}
