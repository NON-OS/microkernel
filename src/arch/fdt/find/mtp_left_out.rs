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

//! Whether the first stage of an Apple machine left MTP out of the tree though
//! the machine has one (nonos-apple-stage1 kernel_tree_mtp.rs, `left_out`), so
//! that a missing keyboard is told and not taken for a machine without one.

use crate::arch::fdt::parser::Fdt;

const LEFT_OUT: &[&[u8]] = &[b"nonos,mtp-left-out"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeftOut {
    /// It could not be read, or the reason is not one known here.
    Unread,
    /// The stage kept no DART for it.
    NoDart,
}

pub fn find(fdt: &Fdt) -> Option<LeftOut> {
    let node = fdt.devices(LEFT_OUT).next()?.ok()?.0;
    let why = fdt.property(&node, b"nonos,why").ok().flatten().and_then(|p| p.u32().ok());
    Some(if why == Some(2) { LeftOut::NoDart } else { LeftOut::Unread })
}
