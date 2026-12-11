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

//! The report parser checks driver fields and rejects changed records.

use super::{report, Driver, BLK};
use nonos_hwreport::parse::{check, Fault};

#[test]
fn driver_fields_by_rule() {
    for (line, good) in [
        ("driver virtio_blk 1af4:1001 bound", true),
        ("driver virtio_blk0 1af4:1001 failed crashed", true),
        ("driver driver.virtio_blk0 1af4:1001 failed other", true),
        ("driver virtio_blk 1af4:1001 bound timeout", false),
        ("driver virtio_blk 1af4:1001 failed", false),
        ("driver virtio_blk 1af4:1001 failed gone", false),
        ("driver virtio_blk 1af4:1001 failed timeout x", false),
        ("driver virtio_blk 1AF4:1001 bound", false),
        ("driver virtio_blk 1af4-1001 bound", false),
        ("driver Virtio 1af4:1001 bound", false),
        ("driver 525400123456 1af4:1001 bound", false),
        ("driver  1af4:1001 bound", false),
        ("driver virtio_blk 1af4:1001 up", false),
    ] {
        let text = format!("NONOS-HWREPORT 1\nbuild c p\nposture confined\n{line}\nend 4\n");
        let got = check(text.as_bytes());
        assert_eq!(got.is_ok(), good, "{line}");
        if !good {
            assert_eq!(got, Err(Fault::Field(4)), "{line}");
        }
    }
}

#[test]
fn every_byte_change_of_a_driver_line_is_judged() {
    let d = Driver { failed: Some(b"spawn-refused"), ..BLK };
    let text = report(&[d]);
    let start = text.windows(7).position(|w| w == b"driver ").unwrap();
    let end = text.windows(4).position(|w| w == b"end ").unwrap();
    for at in start..end {
        for v in 0u8..=255 {
            if v == text[at] || v == b'\n' {
                continue;
            }
            let mut t = text.clone();
            t[at] = v;
            if check(&t).is_ok() {
                let line = String::from_utf8_lossy(&t[start..end]).to_string();
                let id = at >= start + 18 && at < start + 27;
                let name = at < start + 17;
                assert!(id || name, "byte {at} to {v:#x} stood: {line}");
            }
        }
    }
}
