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

//! The driver line: what it writes, the reason words it keeps, and the
//! parser over every line it writes and every byte changed in one.

use nonos_hwreport::driver::{reason, Driver, NAME_MAX, OTHER, REASONS};
use nonos_hwreport::parse::check;
use nonos_hwreport::report::Report;

fn report(drivers: &[Driver]) -> Vec<u8> {
    let mut buf = vec![0u8; 4096];
    let mut r = Report::new(&mut buf, b"c0ffee", b"standard", false);
    for d in drivers {
        assert!(r.driver(d), "{d:?}");
    }
    let (n, _) = r.finish();
    buf.truncate(n);
    buf
}

const BLK: Driver = Driver { name: b"virtio_blk", vendor: 0x1af4, device: 0x1001, failed: None };

#[test]
fn the_writer_says_bound_or_failed_with_one_word() {
    let failed =
        Driver { name: b"e1000e", vendor: 0x8086, device: 0x15b8, failed: Some(b"timeout") };
    let text = String::from_utf8(report(&[BLK, failed])).unwrap();
    assert!(text.contains("\ndriver virtio_blk 1af4:1001 bound\n"), "{text}");
    assert!(text.contains("\ndriver e1000e 8086:15b8 failed timeout\n"), "{text}");
    assert_eq!(check(text.as_bytes()).unwrap().driver, 2);
}

#[test]
fn every_word_of_the_set_stands_and_every_other_is_other() {
    for r in REASONS {
        assert_eq!(reason(r), r);
    }
    for w in ["", "other", "Timeout", "timeout ", "crash", "capsule ELF load failed", "10.0.2.15"] {
        assert_eq!(reason(w.as_bytes()), OTHER, "{w}");
    }
    for b in 0..=255u8 {
        assert_eq!(reason(&[b]), OTHER);
    }
    let d = Driver { failed: Some(b"serial S4EWNX0R123456 gone"), ..BLK };
    let text = String::from_utf8(report(&[d])).unwrap();
    assert!(text.contains("driver virtio_blk 1af4:1001 failed other\n"), "{text}");
    assert!(!text.contains("S4EWNX0R"), "{text}");
}

#[test]
fn a_name_outside_the_rule_is_refused_to_its_caller() {
    let long = [b'z'; NAME_MAX + 1];
    for name in [&b""[..], b"Virtio", b"virtio-blk", b"a b", &long, b"525400123456", b"10.0.2.15"] {
        let mut buf = vec![0u8; 512];
        let mut r = Report::new(&mut buf, b"c", b"p", false);
        assert!(!r.driver(&Driver { name, ..BLK }), "{name:?}");
        let (n, cut) = r.finish();
        assert!(!cut);
        assert_eq!(check(&buf[..n]).unwrap().driver, 0);
    }
    let mut boundary = [b'z'; NAME_MAX];
    boundary[NAME_MAX / 2] = b'.';
    assert_eq!(check(&report(&[Driver { name: &boundary, ..BLK }])).unwrap().driver, 1);
}

#[path = "driver_parse_tests.rs"]
mod input;
