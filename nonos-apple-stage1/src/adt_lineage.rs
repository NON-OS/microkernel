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

//! A node with its ancestors, so a `reg` is read with its parent cell
//! counts and translated up through each bus `ranges` to a CPU address.

use crate::adt::{u32_at, Adt, AdtError, Node};

/// A value of `cells` little-endian u32 cells, low cell first, as the ADT
/// lays out a 64-bit address in two cells.
fn read_cells(v: &[u8], at: usize, cells: usize) -> Result<u64, AdtError> {
    match cells {
        0 => Ok(0),
        1 => u32_at(v, at).map(u64::from),
        2 => Ok(u64::from(u32_at(v, at)?) | (u64::from(u32_at(v, at + 4)?) << 32)),
        _ => Err(AdtError::BadValue),
    }
}

/// The ancestors of a node, root first, ending with the node: what `reg`
/// needs to translate. Found by walking down from the root.
pub struct Lineage<'a, const N: usize> {
    nodes: [Option<Node<'a>>; N],
    len: usize,
}

impl<'a, const N: usize> Lineage<'a, N> {
    /// The nodes from the root down to the one at `path`.
    pub fn of(adt: &Adt<'a>, path: &str) -> Option<Self> {
        let mut nodes = [None; N];
        let mut node = adt.root();
        nodes[0] = Some(node);
        let mut len = 1;
        for name in path.split('/').filter(|s| !s.is_empty()) {
            node = node.child(name)?;
            *nodes.get_mut(len)? = Some(node);
            len += 1;
        }
        Some(Self { nodes, len })
    }

    /// The lineage of `child`, a child of the node this one ends with.
    pub fn below(mut self, child: Node<'a>) -> Option<Self> {
        *self.nodes.get_mut(self.len)? = Some(child);
        self.len += 1;
        Some(self)
    }

    pub fn node(&self) -> Node<'a> {
        // `of` always fills at least the root.
        self.nodes[self.len - 1].unwrap_or_else(|| unreachable!())
    }

    /// Entry `index` of the node `reg`, as a physical address and size:
    /// decoded with the cell counts of its parent, then carried up through every
    /// ancestor `ranges` (child address, parent address, size, each in the
    /// cells that level gives). An ancestor without `ranges` passes addresses
    /// through as they are; one with `ranges` must hold the address in one of
    /// its windows, and the whole entry below the top of the address space.
    pub fn reg(&self, index: usize) -> Result<(u64, u64), AdtError> {
        if self.len < 2 {
            return Err(AdtError::BadValue);
        }
        let parent = self.nodes[self.len - 2].ok_or(AdtError::BadValue)?;
        let (ac, sc) = parent.cells()?;
        let reg = self.node().prop("reg").ok_or(AdtError::BadValue)?;
        let stride = (ac + sc) * 4;
        if stride == 0 {
            return Err(AdtError::BadValue);
        }
        let at = index.checked_mul(stride).ok_or(AdtError::BadValue)?;
        if at + stride > reg.len() {
            return Err(AdtError::BadValue);
        }
        let mut addr = read_cells(reg, at, ac)?;
        let size = read_cells(reg, at + ac * 4, sc)?;
        // Up from the parent: each bus maps child addresses into the space above.
        for level in (1..self.len - 1).rev() {
            let bus = self.nodes[level].ok_or(AdtError::BadValue)?;
            let above = self.nodes[level - 1].ok_or(AdtError::BadValue)?;
            addr = translate(bus, above, addr, size)?;
        }
        // `ranges` bound the end of the window in child space only.
        addr.checked_add(size).ok_or(AdtError::Untranslatable)?;
        Ok((addr, size))
    }
}

/// `addr` in `bus` child space, in `above` space through `bus`
/// `ranges`. The whole of `[addr, addr + size)` must fit one window.
fn translate(bus: Node<'_>, above: Node<'_>, addr: u64, size: u64) -> Result<u64, AdtError> {
    let Some(ranges) = bus.prop("ranges") else {
        return Ok(addr);
    };
    let (child_ac, child_sc) = bus.cells()?;
    let (parent_ac, _) = above.cells()?;
    let entry = (child_ac + parent_ac + child_sc) * 4;
    if entry == 0 || ranges.len() % entry != 0 {
        return Err(AdtError::BadValue);
    }
    let end = addr.checked_add(size).ok_or(AdtError::Untranslatable)?;
    for at in (0..ranges.len()).step_by(entry) {
        let child = read_cells(ranges, at, child_ac)?;
        let parent = read_cells(ranges, at + child_ac * 4, parent_ac)?;
        let len = read_cells(ranges, at + (child_ac + parent_ac) * 4, child_sc)?;
        let window_end = child.checked_add(len).ok_or(AdtError::BadValue)?;
        if addr >= child && end <= window_end {
            return parent.checked_add(addr - child).ok_or(AdtError::Untranslatable);
        }
    }
    Err(AdtError::Untranslatable)
}
