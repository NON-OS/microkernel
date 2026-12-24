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

//! The line a device that left is said with: on a root port, the words the
//! boot row waits for, then that its keys and buttons are let up; below a
//! hub, that it was below a hub, since its virtual port names no socket.

use super::gone_line::{gone_line, GONE_BELOW_HUB, GONE_ROOT};

#[test]
fn a_root_port_and_a_port_below_a_hub_each_get_their_line() {
    for port in [1, 3, 0x7f] {
        assert_eq!(gone_line(port), GONE_ROOT, "root port {port}");
    }
    for port in [0x80, 0x9f, 0xff] {
        assert_eq!(gone_line(port), GONE_BELOW_HUB, "virtual port {port}");
    }
    let below = core::str::from_utf8(GONE_BELOW_HUB).unwrap();
    assert!(below.contains("below a hub") && below.contains("let up"), "{below}");
}

#[test]
fn virtual_ports_start_where_the_host_starts_them() {
    let table = include_str!("../../../nonos_usb_virt/src/table.rs");
    assert!(table.contains("pub const VPORT_BASE: u8 = 0x80;"));
    let line =
        include_str!("../../../capsule_driver_usb_hid/src/orchestrator/enumerate/gone_line.rs");
    assert!(line.contains("const BELOW_A_HUB: u8 = 0x80;"));
}

#[test]
fn the_boot_row_still_finds_its_words_and_each_line_fits() {
    let steps = include_str!("../../boot/usb-kbd-unplug.steps");
    let waited = steps
        .lines()
        .filter_map(|l| l.strip_prefix("until:"))
        .find(|l| l.contains("unplugged"))
        .and_then(|l| l.rsplit_once(':'))
        .map(|(text, _)| text)
        .expect("the row waits for a line");
    assert!(GONE_ROOT.starts_with(waited.as_bytes()), "{waited}");
    let prefix = b"[usb-hid] port 255: ".len();
    for line in [GONE_ROOT, GONE_BELOW_HUB] {
        assert!(prefix + line.len() < 160, "a line is cut at 160 bytes");
    }
    let forget =
        include_str!("../../../capsule_driver_usb_hid/src/orchestrator/enumerate/forget.rs");
    assert!(forget.contains("say_port(port, gone_line(port));"));
}
