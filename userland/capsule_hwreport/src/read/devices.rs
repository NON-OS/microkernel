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

//! The devices the broker shows this process, as the PCI lines of the report.

use alloc::vec;
use alloc::vec::Vec;

use nonos_hwreport::pci::Function;
use nonos_libc::{mk_device_list, slice::broker::device_list, DeviceRecord};

use crate::pure::pci::{function, Record};

/// Asks the count first, then that many records. A device that appeared
/// between the two calls is in the next report.
pub fn pci() -> Result<Vec<Function>, i64> {
    let total = mk_device_list(0, core::ptr::null_mut(), 0);
    let total = usize::try_from(total).map_err(|_| total)?;
    let mut buf = vec![DeviceRecord::empty(); total];
    let n = device_list(0, &mut buf[..total as usize]);
    let n = usize::try_from(n).map_err(|_| n)?;
    Ok(buf.iter().take(n).filter_map(|d| function(&record(d))).collect())
}

fn record(d: &DeviceRecord) -> Record {
    Record {
        bus_kind: d.bus_kind,
        vendor: d.vendor,
        device: d.device,
        class: d.pci_class,
        subclass: d.pci_subclass,
        progif: d.pci_progif,
        flags: d.flags,
    }
}
