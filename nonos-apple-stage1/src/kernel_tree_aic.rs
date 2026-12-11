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

//! The tree of the kernel: the node of the AIC, with the compatible strings for its
//! revision and its core and event windows.

use crate::fdt_write::{FdtWriteError, FdtWriter};
use crate::kernel_tree_name::{reg2, Name};
use crate::kernel_tree_write::AIC_PHANDLE;
use crate::machine::Machine;

/// The node of the interrupt controller, under `soc`.
pub(crate) fn write(w: &mut FdtWriter<'_>, m: &Machine) -> Result<(), FdtWriteError> {
    w.begin_node(Name::new("interrupt-controller", Some(m.aic.base)).as_str())?;
    match m.aic.revision {
        1 => w.prop_strings("compatible", &["apple,aic"])?,
        2 => w.prop_strings("compatible", &["apple,aic2"])?,
        _ => {
            let mut own = Name::new("apple,t", None);
            own.hex(u64::from(m.chip));
            own.push(b"-aic3");
            w.prop_strings("compatible", &[own.as_str(), "apple,t8122-aic3"])?
        }
    }
    w.prop_u32("#interrupt-cells", 3)?;
    w.prop("interrupt-controller", &[])?;
    if m.aic.revision == 1 {
        w.prop_cells("reg", &reg2(m.aic.base, m.aic.size))?;
    } else {
        let [a, b, c, d] = reg2(m.aic.base, m.aic.size);
        let [e, f, g, h] = reg2(m.aic.event, 4);
        w.prop_cells("reg", &[a, b, c, d, e, f, g, h])?;
        w.prop_strings("reg-names", &["core", "event"])?;
    }
    w.prop_u32("phandle", AIC_PHANDLE)?;
    w.end_node()?;
    Ok(())
}
