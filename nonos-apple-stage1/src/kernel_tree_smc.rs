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
//! `smc`), read from the ADT and written into the tree of the kernel as the
//! binding of Asahi Linux names it (`apple,smc`, at 201be96): the ASC window,
//! whose mailbox lies at +0x8000 as in every ASC, which the kernel wakes the
//! RTKit of the SMC through. The SRAM of the SMC, where its shared buffer
//! lies, is in none of the windows of the node on the M5: `iop-smc-nub` below
//! it names the region (`region-base`, `region-size`), which macOS uses as it
//! is, with no bus translation (26.7.3, 25G342). It is the second window,
//! `sram`. A node of another type, or a window too short for the mailbox, is
//! not written.

use crate::adt::{Adt, Lineage};
use crate::fdt_write::{FdtWriteError, FdtWriter};
use crate::kernel_tree::{reg2, Name};

/// The end of the mailbox in the ASC window: +0x8000, 0x4000 long.
const WINDOW_LEN: u64 = 0xc000;
const PAGE: u64 = 0x4000;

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

/// The region of the shared buffer: whole pages of 16 KiB, clear of `ram`, a
/// base and a size. None where the ADT names none or another.
pub fn region(adt: &Adt<'_>, ram: (u64, u64)) -> Option<(u64, u64)> {
    let nub = adt.path("/arm-io/smc/iop-smc-nub")?;
    let (base, size) = (nub.u64("region-base").ok()?, nub.u64("region-size").ok()?);
    let end = base.checked_add(size)?;
    let clear = end <= ram.0 || base >= ram.0.checked_add(ram.1)?;
    (clear && size != 0 && (base | size) % PAGE == 0).then_some((base, size))
}

pub fn write(
    w: &mut FdtWriter<'_>,
    (base, size): (u64, u64),
    region: Option<(u64, u64)>,
) -> Result<(), FdtWriteError> {
    w.begin_node(Name::new("smc", Some(base)).as_str())?;
    w.prop_strings("compatible", &["apple,smc"])?;
    let asc = reg2(base, size);
    match region.map(|(base, size)| reg2(base, size)) {
        Some(r) => {
            w.prop_cells("reg", &[asc[0], asc[1], asc[2], asc[3], r[0], r[1], r[2], r[3]])?;
            w.prop_strings("reg-names", &["smc", "sram"])?;
        }
        None => w.prop_cells("reg", &asc)?,
    }
    w.end_node()
}
