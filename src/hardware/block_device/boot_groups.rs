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

//! The drivers the boot disk is looked for behind, one group each, in the
//! order the pass asks them: the stick, NVMe, SATA, every block-wire
//! driver, then each virtio-blk instance. Each group names its driver as
//! the kernel starts it, the state its client keeps, and when the spawn
//! plan starts it, so the census can tell a driver that will never come
//! from one still on its way (census.rs, boot_rule.rs).

use super::backend::Backend;
use super::boot_when::{wire_when, When, USB_HOSTS};
use super::rows::{AHCI, NVME, USB_MSC, VIRTIO_BLK};
use super::wire::{endpoints, rows_of, MAX_ENDPOINTS};
use crate::hardware::inventory::HardwareFamily as F;
use crate::hardware::virtio_blk_capsule::{instances::INSTANCES, STATE_FNS};
use crate::services::lifecycle::CapsuleState;

/// One driver, and the disks it serves.
#[derive(Clone, Copy)]
pub(super) struct Group {
    pub name: &'static str,
    pub state: &'static CapsuleState,
    pub built: bool,
    pub when: When,
    one: Option<Backend>,
    wire: Option<u8>,
}

const FIXED: usize = 3;
/// The most groups any kernel has: the fixed three, every block-wire
/// driver, and each virtio-blk instance.
pub(super) const MAX_GROUPS: usize = FIXED + MAX_ENDPOINTS + INSTANCES.len();

/// How many groups this kernel has.
pub(super) fn count() -> usize {
    FIXED + endpoints().count() + INSTANCES.len()
}

/// Group `i`, in the order asked; None past the last. Allocates and locks
/// nothing: the exit path asks it (end_slot.rs).
pub(super) fn group(i: usize) -> Option<Group> {
    use crate::hardware::{ahci_capsule as ahci, nvme_capsule as nvme};
    let usb = crate::userspace::capsule_driver_usb_msc::shared_state();
    let wire = endpoints().count();
    let one =
        |name, state, built, when, b| Group { name, state, built, when, one: Some(b), wire: None };
    match i {
        0 => Some(one(
            "driver.usb_msc0",
            usb,
            cfg!(feature = "nonos-capsule-driver-usb-msc"),
            When::Any(USB_HOSTS),
            Backend::of(&USB_MSC, 0),
        )),
        1 => Some(one(
            "driver.nvme0",
            nvme::shared_state(),
            cfg!(feature = "nonos-capsule-driver-nvme"),
            When::Any(&[F::StorageNvme]),
            Backend::of(&NVME, 0),
        )),
        2 => Some(one(
            "driver.ahci0",
            ahci::shared_state(),
            cfg!(feature = "nonos-capsule-driver-ahci"),
            When::Any(&[F::StorageAhci]),
            Backend::of(&AHCI, 0),
        )),
        _ if i < FIXED + wire => {
            let (n, e) = endpoints().nth(i - FIXED)?;
            let when = wire_when(e.service);
            Some(Group {
                name: e.service,
                state: e.state,
                built: true,
                when,
                one: None,
                wire: Some(n),
            })
        }
        _ => {
            let k = i.checked_sub(FIXED + wire)?;
            let (at, state) = (INSTANCES.get(k)?, STATE_FNS.get(k)?);
            let built = cfg!(feature = "nonos-capsule-driver-virtio-blk");
            let b = Backend::of(&VIRTIO_BLK, u32::try_from(k).ok()?);
            Some(one(at.name, state(), built, When::Function(k), b))
        }
    }
}

impl Group {
    /// Its one disk when its driver reports its search for the log.
    pub(super) fn reporter(&self) -> Option<Backend> {
        self.one.filter(|b| b.disk.report.is_some())
    }

    /// Its disks, in the order asked.
    pub(super) fn rows(&self) -> impl Iterator<Item = Backend> {
        self.one.into_iter().chain(self.wire.into_iter().flat_map(rows_of))
    }

    /// Whether a unit it calls empty is empty for the boot: a block-wire
    /// driver answers only once its scan is done, while the stick driver
    /// calls its unit empty for as long as it still looks for a medium.
    pub(super) fn empty_final(&self) -> bool {
        self.wire.is_some()
    }

    /// Whether it serves sticks.
    pub(super) fn usb(&self) -> bool {
        self.name == "driver.usb_msc0"
    }
}
