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

//! The write refusal of the tools partition: every block write that
//! touches it is refused, before the driver sees it, by the one call that
//! writes a disk; the driver writes are seen only inside the hardware
//! module, and only the disk rows call them.

use super::sites_tests::files;
use super::tools_write::touches;
use crate::proofs_8::transport_takeover::text::code;

const WRITE: &str = include_str!("../../../../../src/hardware/block_device/write.rs");
const T: Option<(u64, u64)> = Some((100, 8));

#[test]
fn a_write_into_the_extent_is_refused_and_one_beside_it_is_not() {
    assert!(touches(T, 100, 512), "the first sector");
    assert!(touches(T, 107, 512), "the last sector");
    assert!(touches(T, 103, 1), "one byte inside");
    assert!(touches(T, 99, 513), "a write that runs into the start");
    assert!(touches(T, 50, 1 << 20), "a write over the whole extent");
    assert!(touches(T, 100, 0), "a write of no bytes at the first sector");
    assert!(!touches(T, 99, 512), "the sector before");
    assert!(!touches(T, 108, 4096), "the sector after");
    assert!(!touches(T, 0, 100 * 512), "a write that ends at the start");
    assert!(!touches(None, 100, 512), "a disk with no tools partition");
    assert!(!touches(Some((100, 0)), 100, 512), "an empty extent");
}

#[test]
fn a_write_that_cannot_be_placed_is_refused() {
    assert!(touches(T, u64::MAX, 512), "an end past 64 bits");
    assert!(touches(Some((u64::MAX, 2)), 0, 512), "an extent past 64 bits");
    assert!(touches(T, u64::MAX - 1, 4096), "a run that wraps to the start");
}

#[test]
fn the_one_disk_write_asks_before_the_driver() {
    assert_eq!(files("disk.write)"), ["hardware/block_device/write.rs"]);
    let want = "pub fn write(lba: u64, data: &[u8]) -> Result<(), BlockDeviceError> {                 let b = selected()?;                 if touches(tools().map(|e| (e.first, e.sectors)), lba, data.len())                 { return Err(BlockDeviceError::AccessDenied); }                 ";
    let text = code(WRITE);
    assert!(text.contains(&code(want)), "the write reaches the driver unasked");
    let window = "if !allows(part(p.store), part(p.plan), p.data.map(part), lba, data.len()) \
                 { return Err(BlockDeviceError::AccessDenied); } \
                 super::gone_said::note((b.disk.write)(b.key, lba, data)) }";
    assert!(text.ends_with(&code(window)), "the window is not the last thing asked");
}

const DRIVERS: [&str; 4] = [
    "hardware/ahci_capsule/client/write_blocks.rs",
    "hardware/nvme_capsule/client/write_blocks.rs",
    "hardware/usb_msc_capsule/io.rs",
    "hardware/virtio_blk_capsule/client/write_blocks.rs",
];

#[test]
fn the_driver_writes_are_called_only_by_the_disk_rows() {
    let rows = [
        "hardware/block_device/rows/ahci.rs",
        "hardware/block_device/rows/nvme.rs",
        "hardware/block_device/rows/usb_msc.rs",
        "hardware/block_device/rows/virtio.rs",
        "hardware/block_device/wire/row.rs",
        "hardware/block_device/wire/write.rs",
    ];
    let mut want: Vec<&str> = DRIVERS.iter().chain(&rows).copied().collect();
    want.sort_unstable();
    assert_eq!(files("write_blocks("), want, "a write_blocks call past the guard");
}

#[test]
fn no_driver_write_is_seen_outside_the_hardware_module() {
    let narrow = "pub(in crate::hardware)";
    for f in DRIVERS {
        let text = std::fs::read_to_string(format!("../../src/{f}")).expect("a driver");
        assert!(code(&text).contains(&code(&format!("{narrow} fn write_blocks("))), "{f}");
    }
    let mut exports = files("use write_blocks::write_blocks;");
    exports.extend(files("write_blocks;").into_iter().filter(|f| f.ends_with("_capsule/mod.rs")));
    for f in &exports {
        let mut text = code(&std::fs::read_to_string(format!("../../src/{f}")).expect("a module"));
        let narrowed = ["write_blocks::", "client::", "io::"]
            .map(|m| code(&format!("{narrow} use {m}write_blocks;")));
        let held = narrowed.iter().filter(|n| text.contains(n.as_str())).count();
        for n in narrowed.iter().chain([&code("mod write_blocks;")]) {
            text = text.replace(n.as_str(), "");
        }
        assert_eq!(held, 1, "{f} does not narrow its re-export");
        assert!(!text.contains("write_blocks"), "{f} shows write_blocks wider");
    }
    assert_eq!(exports.len(), 7, "a re-export the pin does not know");
    let wire = code(include_str!("../../../../../src/hardware/block_device/wire/write.rs"));
    assert!(wire.contains(&code("pub(super) fn write_blocks(")));
}
