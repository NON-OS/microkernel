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

//! `find`: walks the tree for the first PLIC node up to `MAX_DEPTH` and
//! reads its first `reg` address with the cell sizes of its parent.

use crate::arch::fdt::error::FdtError;
use crate::arch::fdt::parser::Fdt;
use crate::arch::fdt::walker::Event;

use super::compatible::matches;
use super::info::PlicInfo;

/// Nodes deeper than this are walked past, not read: a PLIC sits at depth
/// one or two (`/plic@..`, `/soc/plic@..`).
const MAX_DEPTH: usize = 8;

/// The first node, at any depth up to MAX_DEPTH, whose compatible names a
/// PLIC, and its first reg address in its parent #address-cells and
/// #size-cells. A node is judged when it closes, so its reg may come before
/// or after its compatible.
pub fn find(fdt: &Fdt) -> Result<Option<PlicInfo>, FdtError> {
    let mut walker = fdt.walker();
    let mut depth: usize = 0;
    // The cells each open node declares for its children; the root
    // defaults are those of the specification, 2 and 1.
    let mut cells = [(2u32, 1u32); MAX_DEPTH + 1];
    let mut matched = [false; MAX_DEPTH + 1];
    let mut base: [Option<u64>; MAX_DEPTH + 1] = [None; MAX_DEPTH + 1];
    let mut started = false;

    while let Some(event) = walker.next_event()? {
        match event {
            Event::BeginNode { .. } => {
                if started {
                    depth += 1;
                }
                started = true;
                if depth <= MAX_DEPTH {
                    cells[depth] = (2, 1);
                    matched[depth] = false;
                    base[depth] = None;
                }
            }
            Event::EndNode => {
                if depth <= MAX_DEPTH && matched[depth] {
                    if let Some(b) = base[depth] {
                        return Ok(Some(PlicInfo { base: b }));
                    }
                }
                depth = depth.saturating_sub(1);
            }
            Event::Property(prop) if depth <= MAX_DEPTH => {
                if prop.name == b"#address-cells" {
                    cells[depth].0 = prop.u32()?;
                } else if prop.name == b"#size-cells" {
                    cells[depth].1 = prop.u32()?;
                } else if prop.name == b"compatible" {
                    matched[depth] = matches(&prop);
                } else if prop.name == b"reg" && depth > 0 {
                    let (a, s) = cells[depth - 1];
                    base[depth] = prop.reg_iter(a, s).next().map(|(b, _)| b);
                }
            }
            Event::Property(_) => {}
        }
    }
    Ok(None)
}
