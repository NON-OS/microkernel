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
/// An NVMe drive behind a root port, and the bus the firmware gave that port.
const BEHIND: u64 = 11;
const PORT_BUS: u8 = 3;

/// The functions of a PC: id, bus and devfn, and base class.
const PC: [(u64, (u8, u8), u8); 5] = [
    (AHCI, (0, 0xFA), MASS_STORAGE),
    (NVME, (0, 0x30), MASS_STORAGE),
    (USB, (0, 0xA0), SERIAL_BUS),
    (SCREEN, (0, 0x10), DISPLAY),
    (BEHIND, (PORT_BUS, 0), MASS_STORAGE),
];

/// The hand-off record naming the function at `at` as the boot disk.
fn named(at: Option<(u8, u8)>) -> DmaHandoff {
    let mut r = DmaHandoff { magic: DMA_HANDOFF_MAGIC, ..Default::default() };
    if let Some((bus, devfn)) = at {
        r.count = 1;
        r.masters[0] =
            DmaMaster { segment: 0, bus, devfn, reason: DMA_REASON_BOOT_DISK, reserved: [0; 3] };
    }
    r
}

/// A boot of the PC from the function at some bus and devfn, `gone` no longer
/// answering, the root port over the drive on `port_bus` as the kernel finds it.
struct Boot {
    slots: Slots,
    rec: DmaHandoff,
    gone: Option<u64>,
    port_bus: u8,
}

impl Boot {
    fn from(devfn: Option<u8>) -> Self {
        Self::at(devfn.map(|d| (0, d)))
    }

    fn at(at: Option<(u8, u8)>) -> Self {
        Boot { slots: Slots::new(), rec: named(at), gone: None, port_bus: PORT_BUS }
    }

    /// As boot_disk.rs looks the name up.
    fn slot(&self) -> StorageSlot {
        let Some((0, bus, devfn)) = boot_disk(&self.rec) else {
            return storage_slot(false, None, None);
        };
        let place = |d: &(u64, (u8, u8), u8)| match d.0 {
            BEHIND => (self.port_bus, d.1 .1),
            _ => d.1,
        };
        let found = PC.iter().find(|d| place(d) == (bus, devfn));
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

/// The disk of most laptops: behind a root port, on the bus the firmware gave.
#[test]
fn a_disk_behind_a_bridge_is_found_on_the_bus_the_loader_wrote() {
    let boot = Boot::at(Some((PORT_BUS, 0)));
    assert_eq!(boot.slot(), StorageSlot::Only(BEHIND));
    assert!(!boot.claim(AHCI) && !boot.claim(NVME), "the ones on bus 0 ask first");
    assert!(boot.claim(BEHIND));
}

/// Were the bridge given another bus after the loader wrote its own down, the
/// boot has no disk, and it says so in the log and in About.
#[test]
fn a_bridge_on_another_bus_leaves_no_disk_and_the_boot_says_why() {
    let mut boot = Boot::at(Some((PORT_BUS, 0)));
    boot.port_bus = PORT_BUS + 1;
    assert_eq!(boot.slot(), StorageSlot::Gone);
    assert!(!boot.claim(BEHIND) && !boot.claim(AHCI) && !boot.claim(NVME));
    for (slot, none, line) in [
        (StorageSlot::First, false, None),
        (StorageSlot::Only(BEHIND), false, Some("kept for the boot disk")),
        (StorageSlot::Gone, true, Some("boot disk gone: nothing answers")),
        (StorageSlot::NotStorage, true, Some("boot disk gone: another device answers")),
    ] {
        assert_eq!(slot.opens_to_none(), none, "{slot:?}");
        let said = slot.said().map(|l| std::str::from_utf8(l).unwrap());
        assert_eq!(said.is_some(), line.is_some(), "{slot:?}");
        assert!(line.is_none_or(|l| said.unwrap().contains(l)), "{slot:?}: {said:?}");
    }
}

/// The bus numbers are the firmware's from the loader to the last claim: the
/// one place that writes them is the domain behind an Intel VMD, whose drives
/// the loader never names, and AML may not (acpi/rule/bridge.rs).
#[test]
fn no_bus_number_changes_between_the_loader_and_the_kernel() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src");
    let names = ["CFG_PRIMARY_BUS", "CFG_SECONDARY_BUS", "CFG_SUBORDINATE_BUS", "REG_BUSES"];
    let (mut todo, mut writers) = (vec![src.clone()], Vec::new());
    while let Some(dir) = todo.pop() {
        for e in std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
            if e.is_dir() {
                todo.push(e);
            } else if e.extension().is_some_and(|x| x == "rs") {
                let text = std::fs::read_to_string(&e).unwrap();
                let writes = |l: &str| l.contains("write") && names.iter().any(|n| l.contains(n));
                if text.lines().any(writes) {
                    writers.push(e.strip_prefix(&src).unwrap().to_owned());
                }
            }
        }
    }
    assert_eq!(writers, [std::path::Path::new("drivers/pci/vmd/domain/bridge.rs")]);
    let aml = include_str!("../../../../src/hardware/broker/acpi/rule/bridge.rs");
    assert!(aml.contains("pub const ROUTING: (u16, u16) = (0x18, 0x30);"));
}

/// Whatever is named, whoever asks: never more devices than with no name, and
/// never two storage controllers.
#[test]
fn a_name_only_ever_narrows() {
    let ids = [AHCI, NVME, USB, SCREEN, BEHIND];
    let places = (0..=u8::MAX).flat_map(|d| [Some((0, d)), Some((PORT_BUS, d))]);
    for at in places.chain([None]) {
        for first in ids {
            for second in ids {
                let (boot, today) = (Boot::at(at), Boot::from(None));
                let got = [first, second].map(|id| boot.claim(id));
                assert!(!got[0] || today.claim(first), "{at:?}: {first}");
                let both = [first, second].iter().all(|id| [AHCI, NVME, BEHIND].contains(id));
                assert!(!(both && first != second && got[0] && got[1]), "{at:?}");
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
    /* What it finds is said before any claim, and handed to About. */
    assert!(read.contains("MISSING.store(slot.opens_to_none(), Ordering::Release);"));
    let seed = include_str!("../../../../src/kernel_core/init/platform/hardware_broker.rs");
    let (known, said) = (seed.find("init_from_pci(").unwrap(), seed.find("report_boot_disk()"));
    assert!(said.is_some_and(|at| at > known));
    let flags = include_str!("../../../../src/syscall/microkernel/procstat_boot.rs");
    assert!(flags.contains("boot_disk_missing() { BOOT_DISK_MISSING }"));
}
