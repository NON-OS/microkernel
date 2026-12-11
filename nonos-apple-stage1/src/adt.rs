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

//! Reading the Apple device tree (ADT) iBoot hands its boot object.
//!
//! The ADT is not a flattened device tree. Each node is a header of two
//! little-endian u32s, its property count and its child count, then its
//! properties, then its children, each child a node laid out the same way.
//! A property is a 32-byte NUL-padded name, a u32 length whose top bit
//! marks a placeholder iBoot fills in (masked off here), and the value
//! padded to four bytes. The name of a node is its `name` property. The layout
//! is the one m1n1 and the Apple support of Linux read; none of their code is
//! used.
//!
//! The tree comes from firmware, so nothing in it is trusted: every offset
//! and length is checked against the blob, nesting is bounded, and a walk
//! stops at a fixed number of nodes. Reading never allocates.

/// Nesting deeper than this is refused; the trees of Apple are under twelve.
pub const MAX_DEPTH: usize = 32;
/// A walk visits at most this many nodes; the trees of Apple have about two
/// thousand.
pub const MAX_NODES: usize = 1 << 16;

const NAME_LEN: usize = 32;
const PROP_HEADER: usize = NAME_LEN + 4;
const NODE_HEADER: usize = 8;
const SIZE_MASK: u32 = 0x7fff_ffff;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdtError {
    /// A header or value runs past the end of the blob.
    Truncated,
    /// Nesting deeper than `MAX_DEPTH`, or more nodes than `MAX_NODES`.
    TooLarge,
    /// The value of a property is not the shape asked for.
    BadValue,
    /// An address does not translate through its parents' `ranges`.
    Untranslatable,
}

fn u32_at(blob: &[u8], at: usize) -> Result<u32, AdtError> {
    let bytes =
        blob.get(at..at.checked_add(4).ok_or(AdtError::Truncated)?).ok_or(AdtError::Truncated)?;
    Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn pad4(n: usize) -> Option<usize> {
    n.checked_add(3).map(|v| v & !3)
}

/// A whole tree, from the blob iBoot left in memory.
#[derive(Clone, Copy)]
pub struct Adt<'a> {
    blob: &'a [u8],
}

/// One node: where its header starts in the blob.
#[derive(Clone, Copy)]
pub struct Node<'a> {
    blob: &'a [u8],
    at: usize,
}

impl<'a> Adt<'a> {
    /// The tree in `blob`, checked whole before anything is read from it:
    /// every node and property in bounds, nesting and size within limits.
    pub fn new(blob: &'a [u8]) -> Result<Self, AdtError> {
        // Every header and value is checked against the blob as it is
        // walked, so a walk that finishes ends inside it.
        let mut visited = 0;
        node_end(blob, 0, 0, &mut visited)?;
        Ok(Self { blob })
    }

    pub fn root(&self) -> Node<'a> {
        Node { blob: self.blob, at: 0 }
    }

    /// The node at `path`, names separated by '/', from the root: "/arm-io/aic".
    pub fn path(&self, path: &str) -> Option<Node<'a>> {
        path.split('/')
            .filter(|s| !s.is_empty())
            .try_fold(self.root(), |node, name| node.child(name))
    }
}

/// Where the node starting at `at` ends, checking it and everything under it.
fn node_end(blob: &[u8], at: usize, depth: usize, visited: &mut usize) -> Result<usize, AdtError> {
    if depth > MAX_DEPTH {
        return Err(AdtError::TooLarge);
    }
    *visited += 1;
    if *visited > MAX_NODES {
        return Err(AdtError::TooLarge);
    }
    let props = u32_at(blob, at)? as usize;
    let children = u32_at(blob, at + 4)? as usize;
    let mut cursor = at.checked_add(NODE_HEADER).ok_or(AdtError::Truncated)?;
    for _ in 0..props {
        cursor = prop_end(blob, cursor)?;
    }
    for _ in 0..children {
        cursor = node_end(blob, cursor, depth + 1, visited)?;
    }
    Ok(cursor)
}

/// Where the property starting at `at` ends, its value in bounds.
fn prop_end(blob: &[u8], at: usize) -> Result<usize, AdtError> {
    let len =
        (u32_at(blob, at.checked_add(NAME_LEN).ok_or(AdtError::Truncated)?)? & SIZE_MASK) as usize;
    let value = at.checked_add(PROP_HEADER).ok_or(AdtError::Truncated)?;
    let end = value.checked_add(len).ok_or(AdtError::Truncated)?;
    if end > blob.len() {
        return Err(AdtError::Truncated);
    }
    pad4(end).ok_or(AdtError::Truncated)
}

/// One property: its name and its value, padding excluded.
#[derive(Clone, Copy)]
pub struct Prop<'a> {
    pub name: &'a [u8],
    pub value: &'a [u8],
}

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
    pub fn cells(&self) -> (usize, usize) {
        let a = self.u32("#address-cells").unwrap_or(2) as usize;
        let s = self.u32("#size-cells").unwrap_or(2) as usize;
        (a, s)
    }
}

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

    pub fn node(&self) -> Node<'a> {
        // `of` always fills at least the root.
        self.nodes[self.len - 1].unwrap_or_else(|| unreachable!())
    }

    /// Entry `index` of the node `reg`, as a physical address and size:
    /// decoded with the cell counts of its parent, then carried up through every
    /// ancestor `ranges` (child address, parent address, size, each in the
    /// cells that level gives). An ancestor without `ranges` passes addresses
    /// through as they are; one with `ranges` must hold the address in one of
    /// its windows.
    pub fn reg(&self, index: usize) -> Result<(u64, u64), AdtError> {
        if self.len < 2 {
            return Err(AdtError::BadValue);
        }
        let parent = self.nodes[self.len - 2].ok_or(AdtError::BadValue)?;
        let (ac, sc) = parent.cells();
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
        // Up from the parent: each bus maps its children addresses into its
        // the space of own parent.
        for level in (1..self.len - 1).rev() {
            let bus = self.nodes[level].ok_or(AdtError::BadValue)?;
            let above = self.nodes[level - 1].ok_or(AdtError::BadValue)?;
            addr = translate(bus, above, addr, size)?;
        }
        Ok((addr, size))
    }
}

/// `addr` in `bus` child space, in `above` space through `bus`
/// `ranges`. The whole of `[addr, addr + size)` must fit one window.
fn translate(bus: Node<'_>, above: Node<'_>, addr: u64, size: u64) -> Result<u64, AdtError> {
    let Some(ranges) = bus.prop("ranges") else {
        return Ok(addr);
    };
    let (child_ac, child_sc) = bus.cells();
    let (parent_ac, _) = above.cells();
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
