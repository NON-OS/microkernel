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

//! DGON, the device-gone notice: what the kernel builds a driver reads back,
//! and nothing else is one; an eject request reads only as one, never as a
//! departure, and the depart that is refused for a holder sends it. A
//! depart's IRQ grants are remembered as gone, for that pid alone, the
//! oldest dropped past the bound.

use super::acpi::dgon_wire::*;
use eject_wire::{dgon_eject, WHY_EJECT};

#[path = "../../../../../src/hardware/broker/acpi/eject_wire.rs"]
mod eject_wire;
use super::irq_gone::{departed, mark};

#[test]
fn the_notice_reads_back_and_nothing_else_is_one() {
    let d = Dgon { why: WHY_GONE, device_id: 0x1_0000_0003 };
    let b = dgon_encode(d);
    assert_eq!(&b[..4], b"DGON");
    assert_eq!(dgon_parse(&b, 0), Some(d));
    assert_eq!(dgon_parse(&b, 41), None, "only sender 0 speaks for the kernel");
    assert_eq!(dgon_parse(&b[..15], 0), None, "short");
    assert_eq!(dgon_parse(&[&b[..], &[0]].concat(), 0), None, "long");
    let with = |i: usize, v: u8| {
        let mut m = b;
        m[i] = v;
        m
    };
    assert_eq!(dgon_parse(&with(0, b'X'), 0), None, "wrong tag");
    assert_eq!(dgon_parse(&with(4, 2), 0), None, "a version this reader does not know");
    assert_eq!(dgon_parse(&with(6, 9), 0), None, "a reason this version does not define");
    assert_eq!(dgon_parse(&[], 0), None);
}

#[test]
fn an_eject_request_reads_back_only_as_one() {
    let b = dgon_encode(Dgon { why: WHY_EJECT, device_id: 0x1_0000_0009 });
    assert_eq!(dgon_eject(&b, 0), Some(0x1_0000_0009));
    assert_eq!(dgon_parse(&b, 0), None, "a driver that knows only departures keeps its card");
    assert_eq!(dgon_eject(&b, 41), None, "only sender 0 speaks for the kernel");
    assert_eq!(dgon_eject(&b[..15], 0), None, "short");
    let gone = dgon_encode(Dgon { why: WHY_GONE, device_id: 0x1_0000_0009 });
    assert_eq!(dgon_eject(&gone, 0), None, "a departure is not an eject");
    let mut old = b;
    old[4] = 2;
    assert_eq!(dgon_eject(&old, 0), None, "a version this reader does not know");
}

const DEPART: &str = include_str!("../../../../../src/hardware/broker/acpi/depart.rs");
const NOTICE: &str = include_str!("../../../../../src/hardware/broker/acpi/gone_notice.rs");

/// An eject waits for the holder, so the holder is asked each time it is
/// refused; before, nothing asked, and a bound driver held its card for good.
#[test]
fn an_eject_refused_for_its_holder_asks_the_holder_for_it() {
    let refused = DEPART.find("if let (true, Some(pid)) = (eject, holder) {").unwrap();
    let held = refused + DEPART[refused..].find("return Err(DepartError::Held(pid));").unwrap();
    assert!(DEPART[refused..held].contains("super::gone_notice::notify_eject(pid, id);"));
    let sent = format!("const WHY_EJECT: u16 = {WHY_EJECT};");
    assert!(NOTICE.contains(&sent), "the kernel sends the reason a driver reads");
    assert!(NOTICE.contains("notify(pid, Dgon { why: WHY_EJECT, device_id });"));
}

#[test]
fn departed_grants_are_remembered_per_pid_and_bounded() {
    mark(7, 100);
    assert!(departed(7, 100));
    assert!(!departed(8, 100), "another pid's grant of the same id");
    assert!(!departed(7, 101));
    for g in 0..256u64 {
        mark(9, 1000 + g);
    }
    assert!(!departed(7, 100), "the oldest went past the bound");
    assert!(departed(9, 1000) && departed(9, 1255));
}
