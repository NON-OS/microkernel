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

//! capsule_hwreport reading its driver lines from the boot log: each line
//! the kernel writes for a driver, and the last one standing.

use crate::pure::drivers::each;
use nonos_hwreport::driver::reason;

const HW: &str = "[HW] 1af4:1001 01/00 driven by driver_virtio_blk\n";

/// (name, id, the reason word as the report writes it, or "bound").
fn read(log: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    each(log.as_bytes(), |d| {
        let state = d.failed.map_or("bound".into(), |w| String::from_utf8_lossy(reason(w)).into());
        let id = format!("{:04x}:{:04x}", d.vendor, d.device);
        out.push((String::from_utf8_lossy(d.name).into(), id, state));
    });
    out
}

fn one(after: &str) -> String {
    let got = read(&format!("{HW}{after}"));
    assert!(got.len() <= 1, "{got:?}");
    got.first().map_or("none".into(), |(n, id, s)| {
        assert_eq!((n.as_str(), id.as_str()), ("virtio_blk", "1af4:1001"));
        s.clone()
    })
}

#[test]
fn each_kernel_line_reads_as_its_outcome() {
    for (line, want) in [
        ("[DRIVER-VIRTIO-BLK] capsule spawned\n", "bound"),
        ("[DRIVER-VIRTIO-BLK] restarted after it ended\n", "bound"),
        ("[DRIVER-VIRTIO-BLK] no controller present, not spawned\n", "no-device"),
        ("[DRIVER-VIRTIO-BLK] turned off at setup, not spawned\n", "spawn-refused"),
        ("[ERROR] DRIVER-VIRTIO-BLK: not started under this boot profile\n", "spawn-refused"),
        (
            "[ERROR] DRIVER-VIRTIO-BLK: refused, its caps exceed the image ceiling\n",
            "spawn-refused",
        ),
        ("[ERROR] DRIVER-VIRTIO-BLK: N\u{d8}NOS ID cert rejected (x)\n", "spawn-refused"),
        ("[ERROR] DRIVER-VIRTIO-BLK: capsule manifest rejected (x)\n", "spawn-refused"),
        ("[ERROR] DRIVER-VIRTIO-BLK: capsule ELF load failed\n", "init-failed"),
        ("[ERROR] DRIVER-VIRTIO-BLK: reply inbox name refused\n", "init-failed"),
        ("[ERROR] DRIVER-VIRTIO-BLK: killed while it was being installed\n", "crashed"),
        ("[ERROR] DRIVER-VIRTIO-BLK: the disk 52:54:00:12:34:56 said no\n", "other"),
        ("[WARN] DRIVER-VIRTIO-BLK: ended again after 3 restarts; not restarted\n", "crashed"),
        ("[BRINGUP] t=1234 dev=DRIVER-VIRTIO-BLK ev=gave-up on=vfs\n", "timeout"),
        ("[BRINGUP] t=1234 dev=DRIVER-VIRTIO-BLK ev=spawned\n", "none"),
        ("[WARN] DRIVER-VIRTIO-BLK: 3 functions, 2 driven\n", "none"),
        ("[DRIVER-VIRTIO-BLK] probing\n", "none"),
        ("[DRIVER-VIRTIO-BLK1] capsule spawned\n", "none"),
        ("[DRIVER-VIRTIO] capsule spawned\n", "none"),
        ("x[DRIVER-VIRTIO-BLK] capsule spawned\n", "none"),
        ("[ERROR] DRIVER-NVME: capsule ELF load failed\n", "none"),
        ("[DRIVER-VIRTIO-BLK] capsule spawned", "none"),
    ] {
        assert_eq!(one(line), want, "{line}");
    }
}

#[test]
fn the_last_line_for_a_driver_stands() {
    let spawned = "[DRIVER-VIRTIO-BLK] capsule spawned\n";
    let ended = "[WARN] DRIVER-VIRTIO-BLK: ended again after 3 restarts\n";
    assert_eq!(one(&format!("{spawned}{ended}")), "crashed");
    assert_eq!(one(&format!("{ended}{spawned}")), "bound");
    assert_eq!(read(&format!("{spawned}{HW}")).len(), 1, "the [HW] line may come later");
}

#[test]
fn prefixes_with_underscores_and_digits_match_their_driver() {
    let log = "[HW] 15ad:0405 03/00 driven by driver_vmware_svga\n\
               [HW] 8086:125c 02/00 driven by driver_igc\n\
               [HW] 10ec:8168 02/00 driven by driver_rtl8169\n\
               [HW] 0000:0001 0c/05 driven by acpi\n\
               [HW] 10ec:b852 02/80 known, held: no driver\n\
               [DRIVER-VMWARE_SVGA] capsule spawned\n\
               [ERROR] DRIVER-IGC: process creation failed\n\
               [DRIVER-RTL8169] capsule spawned\n";
    let got: Vec<String> = read(log).iter().map(|(n, id, s)| format!("{n} {id} {s}")).collect();
    assert_eq!(
        got,
        ["vmware_svga 15ad:0405 bound", "igc 8086:125c init-failed", "rtl8169 10ec:8168 bound"]
    );
}

#[path = "driver_log_input_tests.rs"]
mod input;
