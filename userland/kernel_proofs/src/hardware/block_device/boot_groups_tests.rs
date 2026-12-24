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

//! Each group of the boot disk walk (src/hardware/block_device/boot_groups.rs)
//! starts when the spawn plan starts its driver, and is named as that
//! driver runs, so its census and its recorded end are its own.

use crate::proofs_8::transport_takeover::text::code;

const K: &str = "../../src/";
const GROUPS: &str = include_str!("../../../../../src/hardware/block_device/boot_groups.rs");
const WHEN: &str = include_str!("../../../../../src/hardware/block_device/boot_when.rs");

fn spawn(file: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/{K}userspace/init/spawn_plan/{file}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_else(|e| panic!("{file}: {e}"))
}

#[test]
fn each_group_starts_when_the_spawn_plan_starts_its_driver() {
    let when = code(WHEN);
    let pairs = [
        ("drivers_storage.rs", "HardwareFamily::StorageNvme", "When::Any(&[F::StorageNvme])"),
        ("drivers_storage.rs", "HardwareFamily::StorageAhci", "When::Any(&[F::StorageAhci])"),
        ("drivers_ufs.rs", "HardwareFamily::StorageUfs", "\"driver.ufs0\" => When::Any(&[F::StorageUfs]),"),
        ("drivers_sdhci.rs", "!has(HardwareFamily::StorageEmmc) && !present(\"DRIVER-SDHCI\", HardwareFamily::StorageSdhci)", "\"driver.sdhci0\" => When::Any(&[F::StorageEmmc, F::StorageSdhci]),"),
        ("vm/storage.rs", "HardwareFamily::StorageIde", "\"driver.piix_ide0\" => When::Any(&[F::StorageIde]),"),
        ("vm/storage.rs", "HardwareFamily::StorageVirtioScsi", "\"driver.virtio_scsi0\" => When::Any(&[F::StorageVirtioScsi]),"),
        ("vm/storage.rs", "HardwareFamily::StorageVmwarePvscsi", "\"driver.pvscsi0\" => When::Any(&[F::StorageVmwarePvscsi]),"),
        ("vm/storage.rs", "HardwareFamily::StorageBuslogic", "\"driver.buslogic0\" => When::Any(&[F::StorageBuslogic]),"),
        ("vm/storage.rs", "HardwareFamily::StorageMpt", "\"driver.mpt0\" => When::Any(&[F::StorageMpt]),"),
        ("vm/storage.rs", "if !crate::arch::hv_vmbus_ready() {", "\"driver.storvsc0\" => When::VmBus,"),
        ("drivers_virtio_io.rs", "let functions = count(HardwareFamily::StorageVirtioBlk);", "When::Function(k)"),
        ("usb_host.rs", "HardwareFamily::UsbXhci, HardwareFamily::UsbEhci, HardwareFamily::UsbOhci, HardwareFamily::UsbUhci,", "pub(super) const USB_HOSTS: &[F] = &[F::UsbXhci, F::UsbEhci, F::UsbOhci, F::UsbUhci];"),
    ];
    for (file, plan, group) in pairs {
        assert!(code(&spawn(file)).contains(&code(plan)), "{file} starts on another condition");
        assert!(when.contains(&code(group)) || code(GROUPS).contains(&code(group)), "{group}");
    }
}

#[test]
fn each_group_is_named_as_its_driver_runs() {
    let groups = code(GROUPS);
    for (name, spawn) in [("ahci", "ahci_capsule"), ("nvme", "nvme_capsule")] {
        let file = format!("{}/{K}hardware/{spawn}/spawn.rs", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(file).expect("spawn");
        assert!(text.contains(&format!("const SERVICE_NAME: &str = \"driver.{name}0\";")));
        assert!(groups.contains(&format!("\"driver.{name}0\"")), "{name}");
    }
    let wire = ["sdhci", "ufs", "storvsc", "piix_ide", "virtio_scsi", "pvscsi", "buslogic", "mpt"];
    for name in wire {
        let file = format!("{}/{K}hardware/{name}_capsule/endpoint.rs", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(file).expect("endpoint");
        assert!(text.contains(&format!("service: \"driver.{name}0\",")), "{name}");
        assert!(code(WHEN).contains(&code(&format!("\"driver.{name}0\" =>"))), "{name}");
    }
    assert!(groups.contains(&code("Some(one(at.name, state(), built, When::Function(k), b))")));
}

#[test]
fn an_unknown_driver_is_never_absent() {
    assert!(code(WHEN).contains(&code("_ => When::Unknown,")), "an unknown driver read as absent");
}
