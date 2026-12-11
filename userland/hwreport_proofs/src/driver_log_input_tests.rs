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

//! The log reader handles malformed and incomplete records.

use super::{read, HW};

#[test]
fn a_mangled_hw_line_gives_nothing() {
    for hw in [
        "[HW] 1af4-1001 01/00 driven by driver_virtio_blk\n",
        "[HW] 1af4:1001 ZZ/00 driven by driver_virtio_blk\n",
        "[HW] 1af4:1001 01-00 driven by driver_virtio_blk\n",
        "[HW] 1ag4:1001 01/00 driven by driver_virtio_blk\n",
        "[HW] 1af4:1001 01/00 driven by virtio_blk\n",
        "[HW] 1af4:1001 01/00 driven  by driver_virtio_blk\n",
        "[HW]1af4:1001 01/00 driven by driver_virtio_blk\n",
    ] {
        assert!(read(&format!("{hw}[DRIVER-VIRTIO-BLK] capsule spawned\n")).is_empty(), "{hw}");
    }
}

#[test]
fn every_cut_of_a_log_reads_without_a_panic() {
    let log = format!("{HW}[ERROR] DRIVER-VIRTIO-BLK: capsule ELF load failed\n");
    for cut in 0..=log.len() {
        let got = read(&log[..cut]);
        assert_eq!(got.len(), usize::from(cut == log.len()), "cut {cut}");
    }
}
