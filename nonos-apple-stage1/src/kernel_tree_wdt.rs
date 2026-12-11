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

//! The watchdog (`/arm-io/wdt`, `wdt,s5l8960x`), read from the ADT and
//! written into the tree of the kernel as Asahi Linux binding names it
//! (`apple,wdt`, at 201be96): the window its registers lie in, which the
//! kernel restarts the machine through. A node of another kind, or a
//! window shorter than the registers, is not written.

use crate::adt::{Adt, Lineage};
use crate::fdt_write::{FdtWriteError, FdtWriter};
use crate::kernel_tree::{reg2, Name};

/// The bytes of the window the driver of the kernel reaches (wdt.rs).
const WINDOW_LEN: u64 = 0x20;

/// The first window of the watchdog, None when the ADT has none the kernel can
/// drive.
pub fn find(adt: &Adt<'_>) -> Option<(u64, u64)> {
    let l = Lineage::<4>::of(adt, "/arm-io/wdt")?;
    if !l.node().is_compatible("wdt,s5l8960x") {
        return None;
    }
    let (base, size) = l.reg(0).ok()?;
    (size >= WINDOW_LEN && base.checked_add(size).is_some()).then_some((base, size))
}

pub fn write(w: &mut FdtWriter<'_>, (base, size): (u64, u64)) -> Result<(), FdtWriteError> {
    w.begin_node(Name::new("watchdog", Some(base)).as_str())?;
    w.prop_strings("compatible", &["apple,wdt"])?;
    w.prop_cells("reg", &reg2(base, size))?;
    w.end_node()
}
