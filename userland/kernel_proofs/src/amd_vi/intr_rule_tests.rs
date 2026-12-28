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

//! K4: AMD interrupt remapping's encodings as spec 48882 lays them out: the
//! entry's interrupt quadword (IV, IntTabLen 9, IntCtl 10b, the table in
//! 51:6), a fixed physical remapping entry, and the table's invalidation.

use super::command::{command_opcode, invalidate_interrupt_table};
use super::dte::{blocked, keep_interrupts, translated};
use super::intr_open::{first_open, stops_all};
use super::intr_rule::{irte, passes_any, remapped, ABORT_ALL, ENTRIES};

#[test]
fn the_interrupt_quadword_matches_the_spec() {
    let q = remapped(0x1234_5680);
    assert_eq!(q, (2 << 60) | (9 << 1) | 1 | 0x1234_5680);
    assert_eq!(remapped(0x1234_56FF) & 0xFFF, 0x6C0 | (9 << 1) | 1, "the root in bits 51:6");
    assert_eq!(ENTRIES, 1 << 9);
    assert!(!passes_any(q) && !passes_any(ABORT_ALL));
    assert!(passes_any(0), "IV clear passes everything");
    assert!(passes_any(ABORT_ALL | 1 << 58), "NMI pass");
    assert!(passes_any(ABORT_ALL | 0b01 << 60), "IntCtl forward unmapped");
    assert!(!passes_any(blocked()[2]), "a blocked device's interrupts are refused");
}

#[test]
fn a_remapping_entry_matches_the_spec() {
    // RemapEn bit 0, IntType 0 (fixed), DM 0 (physical), dest 15:8, vector 23:16.
    assert_eq!(irte(0x81, 3), 0x0081_0301);
    for v in 0..=255u8 {
        let e = irte(v, v ^ 0x5A);
        assert!(e & 1 == 1 && (e >> 16) as u8 == v && (e >> 8) as u8 == v ^ 0x5A);
        assert_eq!(e >> 24, 0);
    }
}

#[test]
fn moving_a_device_between_domains_keeps_its_interrupts() {
    let mut dte = translated(0x5000, 4, 7);
    dte[2] = remapped(0x9000);
    assert_eq!(keep_interrupts(blocked(), dte)[2], remapped(0x9000));
    assert_eq!(keep_interrupts(blocked(), dte)[0], blocked()[0]);
    assert_eq!(keep_interrupts(translated(0x6000, 4, 8), blocked())[2], ABORT_ALL);
}

#[test]
fn the_interrupt_table_invalidation_names_the_device() {
    let c = invalidate_interrupt_table(0x00A0);
    assert_eq!(command_opcode(c), 0x5);
    assert_eq!((c[0], c[2], c[3]), (0x00A0, 0, 0));
}

#[test]
fn an_entry_that_aborts_every_message_stops_the_device_with_nothing_remapped() {
    let b = blocked();
    assert!(stops_all(b[1], b[2]), "as bring-up writes every entry");
    let moved = keep_interrupts(translated(0x6000, 4, 8), b);
    assert!(stops_all(moved[1], moved[2]), "a domain move keeps it, the domain id beside it");
    assert!(!stops_all(0, 0), "IV clear passes everything");
    assert!(!stops_all(0, ABORT_ALL | 1 << 58), "NMI pass");
    assert!(!stops_all(0, ABORT_ALL | 1 << 62), "Lint0 pass");
    assert!(!stops_all(0, ABORT_ALL | 0b01 << 60), "IntCtl forward unmapped");
    assert!(!stops_all(0, remapped(0x9000)), "a table is remapping, not stopping");
    assert!(!stops_all(0b01 << 40, ABORT_ALL), "SysMgt forwards a system management message");
    assert!(!stops_all(0b01 << 35, ABORT_ALL), "IoCtl forwards port I/O");
}

/// The function at 03:00.0 behind a PCIe to PCI bridge whose alias is
/// 02:00.0, beside a group member at 03:01.0.
const FUNCTION: u16 = 0x0300;
const MEMBER: u16 = 0x0308;
const ALIAS: u16 = 0x0200;

fn table(open: u16, how: Option<(u64, u64)>) -> impl Fn(u16) -> Option<(u64, u64)> {
    let b = blocked();
    move |id| if id == open { how } else { Some((b[1], b[2])) }
}

#[test]
fn a_claim_goes_ahead_only_when_every_id_it_carries_is_stopped() {
    let ids = [FUNCTION, MEMBER, ALIAS];
    assert_eq!(first_open(&ids, table(0xFFFF, None)), None, "all stopped goes ahead");
    let nmi = Some((0, ABORT_ALL | 1 << 58));
    assert_eq!(first_open(&ids, table(ALIAS, nmi)), Some((ALIAS, true)), "an alias passing NMI");
    assert_eq!(first_open(&ids, table(MEMBER, None)), Some((MEMBER, false)), "an unread member");
    assert_eq!(first_open(&ids, table(FUNCTION, Some((0, 0)))), Some((FUNCTION, true)));
    assert_eq!(first_open(&[], table(0xFFFF, None)), Some((0, false)), "no id is no proof");
}

#[test]
fn the_ids_asked_are_the_ids_attached() {
    let gates = include_str!("../../../../src/hardware/broker/confine/gates.rs");
    let collect = gates.find("let (group, aliases) = reach(device_id)").expect("collect");
    let ask = gates
        .find("super::interrupts::admit(&requesters(device_id, &group, &aliases))?;")
        .expect("ask");
    let give = gates.find("Ok((group, aliases))").expect("then hand the same set to join.rs");
    assert!(collect < ask && ask < give);
    assert!(
        gates.contains("own.into_iter().chain(members).chain(aliases.iter().copied()).collect()")
    );
    let stopped = include_str!("../../../../src/arch/x86_64/iommu/amd_vi/intr_stopped.rs");
    assert!(stopped.contains("if !super::units::is_enforcing() || super::intr::is_remapping() {"));
    assert!(stopped.contains("match super::intr_open::first_open(ids, entry) {"));
    let gate = include_str!("../../../../src/hardware/broker/confine/interrupts.rs");
    assert!(gate.contains("AtUnit::Passes(at) => (b\" pass the unit\", at),"));
    assert!(gate.contains("AtUnit::Unread(at) => (b\" unread at the unit\", at),"));
    assert!(gate.contains("(Some(0), Some(rid)) => ids.push(rid),"), "off segment 0 is refused");
    let route = include_str!("../../../../src/hardware/broker/irq/bind/amd_route.rs");
    assert!(route.contains("(true, false) => AmdRoute::Refuse,"), "and no message bound");
}
