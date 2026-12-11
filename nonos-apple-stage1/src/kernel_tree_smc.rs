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

//! The SMC (`/arm-io/smc`, `iop,ascwrap-v6` on the M5, `device_type`
//! `smc`), read from the ADT and written into the tree of the kernel as Asahi
//! Linux binding names it (`apple,smc`, at 201be96): the ASC window,
//! whose mailbox lies at +0x8000 as the does of every ASC, which the kernel
//! wakes the RTKit of the SMC through. The SRAM of the SMC, where its shared buffer
//! lies, is in none of the windows of the node on the M5; the SMC names that
//! buffer address itself once initialized, and the kernel takes it from
//! there. A node of another type, or a window too short for the mailbox,
//! is not written.

use crate::adt::{Adt, Lineage};
use crate::fdt_write::{FdtWriteError, FdtWriter};
use crate::kernel_tree::{reg2, Name};

/// The end of the mailbox in the ASC window: +0x8000, 0x4000 long.
const WINDOW_LEN: u64 = 0xc000;

/// The ASC window of the SMC, None when the ADT has none the kernel can wake.
pub fn find(adt: &Adt<'_>) -> Option<(u64, u64)> {
    let l = Lineage::<4>::of(adt, "/arm-io/smc")?;
    let kind = l.node().prop("device_type").and_then(|v| v.split(|&b| b == 0).next());
    if kind != Some(b"smc".as_slice()) {
        return None;
    }
    let (base, size) = l.reg(0).ok()?;
    (size >= WINDOW_LEN && base.checked_add(size).is_some()).then_some((base, size))
}

pub fn write(w: &mut FdtWriter<'_>, (base, size): (u64, u64)) -> Result<(), FdtWriteError> {
    w.begin_node(Name::new("smc", Some(base)).as_str())?;
    w.prop_strings("compatible", &["apple,smc"])?;
    w.prop_cells("reg", &reg2(base, size))?;
    w.end_node()
}
