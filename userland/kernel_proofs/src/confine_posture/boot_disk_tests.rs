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

//! The storage slot of a boot with no IOMMU, over the claims of whole machines:
//! after a start from a disk it is the controller of that disk that gets it,
//! whichever driver asks first, and a wrong name opens it to nobody.

use super::boot_disk_rule::{storage_slot, StorageSlot};
use super::slots::Slots;
use super::unconfined_rule::{DISPLAY, MASS_STORAGE};
use crate::proofs_7::dma_handoff::dma::{
    DmaHandoff, DmaMaster, DMA_HANDOFF_MAGIC, DMA_REASON_BOOT_DISK,
};
use crate::proofs_7::dma_handoff::dma_plan::boot_disk;

const AHCI: u64 = 4;
const NVME: u64 = 6;
const USB: u64 = 8;
const SCREEN: u64 = 9;
const SERIAL_BUS: u8 = 0x0C;

/// The functions of a PC: id, devfn on bus 0 and base class.
const PC: [(u64, u8, u8); 4] = [
    (AHCI, 0xFA, MASS_STORAGE),
    (NVME, 0x30, MASS_STORAGE),
    (USB, 0xA0, SERIAL_BUS),
    (SCREEN, 0x10, DISPLAY),
];

/// The hand-off record naming the function at `devfn` as the boot disk.
fn named(devfn: Option<u8>) -> DmaHandoff {
    let mut r = DmaHandoff { magic: DMA_HANDOFF_MAGIC, ..Default::default() };
    if let Some(devfn) = devfn {
        r.count = 1;
        r.masters[0] =
            DmaMaster { segment: 0, bus: 0, devfn, reason: DMA_REASON_BOOT_DISK, reserved: [0; 3] };
    }
    r
}

/// A boot of the PC from the function at `devfn`, `gone` no longer answering.
struct Boot {
    slots: Slots,
    rec: DmaHandoff,
    gone: Option<u64>,
}

impl Boot {
    fn from(devfn: Option<u8>) -> Self {
        Boot { slots: Slots::new(), rec: named(devfn), gone: None }
    }

    /// As boot_disk.rs looks the name up.
    fn slot(&self) -> StorageSlot {
        let Some((0, 0, devfn)) = boot_disk(&self.rec) else {
            return storage_slot(false, None, None);
        };
        let found = PC.iter().find(|d| d.1 == devfn);
        let class = found.filter(|d| Some(d.0) != self.gone).map(|d| d.2);
        storage_slot(true, found.map(|d| d.0), class)
    }

    fn claim(&self, id: u64) -> bool {
        let class = PC.iter().find(|d| d.0 == id).map(|d| d.2);
        self.slots.take(class, || self.slot(), id).is_ok()
    }
}

#[test]
fn an_nvme_the_loader_came_from_gets_the_slot_past_an_ahci_that_asks_first() {
    /* An empty AHCI gives its claim back and asks again, one with a data disk
     * holds on: neither ever gets the slot, so what it finds is no matter. */
    let boot = Boot::from(Some(0x30));
    assert!(!boot.claim(AHCI) && !boot.claim(AHCI), "the SATA controller asks first");
    assert!(boot.claim(NVME), "the disk of the system");
    assert!(!boot.claim(AHCI), "still one storage controller in the boot");
}

#[test]
fn an_ahci_the_loader_came_from_gets_it_past_the_nvme() {
    let boot = Boot::from(Some(0xFA));
    assert!(!boot.claim(NVME));
    assert!(boot.claim(AHCI));
    assert!(!boot.claim(NVME));
}

#[test]
fn a_driver_that_died_gets_its_controller_back_and_nobody_else_does() {
    for start in [Some(0x30), None] {
        let boot = Boot::from(start);
        assert!(boot.claim(NVME));
        /* Its capsule exits: the claim goes, the slot stays its own. */
        assert!(!boot.claim(AHCI), "{start:?}: another driver while it is away");
        assert!(boot.claim(NVME), "{start:?}: its driver started again");
    }
}

#[test]
fn a_network_or_usb_start_leaves_the_slot_to_the_first() {
    for (first, second) in [(AHCI, NVME), (NVME, AHCI)] {
        let boot = Boot::from(None);
        assert!(boot.claim(first) && !boot.claim(second) && boot.claim(first));
    }
}

#[test]
fn a_name_that_is_no_disk_opens_the_slot_to_nobody() {
    for devfn in [0xA0, 0x10] {
        let boot = Boot::from(Some(devfn));
        assert_eq!(boot.slot(), StorageSlot::NotStorage);
        assert!(!boot.claim(AHCI) && !boot.claim(NVME) && !boot.claim(USB), "{devfn:#x}");
        assert!(boot.claim(SCREEN), "the display has a slot of its own");
    }
}

#[test]
fn a_name_for_a_device_that_is_gone_opens_the_slot_to_nobody() {
    /* No function there at all, and one the broker lists that answers no more. */
    let mut left = Boot::from(Some(0x30));
    left.gone = Some(NVME);
    for boot in [Boot::from(Some(0x77)), left] {
        assert_eq!(boot.slot(), StorageSlot::Gone);
        assert!(!boot.claim(AHCI) && !boot.claim(NVME));
        assert!(boot.claim(SCREEN));
    }
}

/// Whatever is named, whoever asks: never more devices than with no name, and
/// never two storage controllers.
#[test]
fn a_name_only_ever_narrows() {
    let ids = [AHCI, NVME, USB, SCREEN];
    for devfn in (0..=u8::MAX).map(Some).chain([None]) {
        for first in ids {
            for second in ids {
                let (boot, today) = (Boot::from(devfn), Boot::from(None));
                let got = [first, second].map(|id| boot.claim(id));
                assert!(!got[0] || today.claim(first), "{devfn:?}: {first}");
                let both = [first, second].iter().all(|id| [AHCI, NVME].contains(id));
                assert!(!(both && first != second && got[0] && got[1]), "{devfn:?}");
                assert!(![(first, got[0]), (second, got[1])].contains(&(USB, true)));
            }
        }
    }
}

/// The kernel reads the class at the claim, from configuration space.
#[test]
fn the_kernel_reads_what_is_there_and_not_what_it_was_told() {
    let read = include_str!("../../../../src/hardware/broker/confine/boot_disk.rs");
    assert!(read.contains("h.has_flag(flags::DMA_HANDOFF)"));
    assert!(read.contains("(a.segment, a.bus, a.device << 3 | a.function) == key"));
    assert!(read.contains("cfg.vendor_id().is_ok_and(|v| v != 0xFFFF)"));
    assert!(read.contains("cfg.class_code().ok().filter(|_| there)"));
    let claim = include_str!("../../../../src/hardware/broker/confine/unconfined.rs");
    assert!(claim.contains("HELD.take(class_of(device_id), super::boot_disk::slot, device_id)"));
}
