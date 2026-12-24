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

//! When the spawn plan starts each driver the boot disk is looked for
//! behind (boot_groups.rs), as the census reads it (census.rs).

use crate::hardware::inventory::HardwareFamily as F;

/// When the spawn plan starts a driver (src/userspace/init/spawn_plan).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum When {
    /// A function of any of these families is in the device table.
    Any(&'static [F]),
    /// More virtio-blk functions than the instance index.
    Function(usize),
    /// The Hyper-V SynIC is up.
    VmBus,
    /// A driver this table does not know: never taken for absent.
    Unknown,
}

/// The USB host families a driver exists for (spawn_plan/usb_host.rs).
pub(super) const USB_HOSTS: &[F] = &[F::UsbXhci, F::UsbEhci, F::UsbOhci, F::UsbUhci];
/// The spawn condition of each block-wire driver, by the name it runs
/// under (spawn_plan drivers_sdhci.rs, drivers_ufs.rs, vm/storage.rs). An
/// unknown name is never taken for absent (census.rs).
pub(super) fn wire_when(service: &str) -> When {
    match service {
        "driver.sdhci0" => When::Any(&[F::StorageEmmc, F::StorageSdhci]),
        "driver.ufs0" => When::Any(&[F::StorageUfs]),
        "driver.piix_ide0" => When::Any(&[F::StorageIde]),
        "driver.virtio_scsi0" => When::Any(&[F::StorageVirtioScsi]),
        "driver.pvscsi0" => When::Any(&[F::StorageVmwarePvscsi]),
        "driver.buslogic0" => When::Any(&[F::StorageBuslogic]),
        "driver.mpt0" => When::Any(&[F::StorageMpt]),
        "driver.storvsc0" => When::VmBus,
        _ => When::Unknown,
    }
}
