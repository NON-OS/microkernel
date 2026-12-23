// NONOS Operating System (AGPL-3.0-or-later)
//! Each SRAT entry kind field by field: the processor APIC domain from its
//! split bytes, the memory flags bit by bit, the x2APIC id, the GICC UID,
//! a generic initiator by PCI address or ACPI name only when enabled, and
//! a processor entry one byte short of its kind left out.

use alloc::vec::Vec;

use super::build::{le16, le32, table};
use crate::arch::x86_64::acpi::parser::other::srat_entry::{entries, Handle, SratEntry};

fn srat(entries_bytes: &[Vec<u8>]) -> Vec<SratEntry> {
    entries(&table(b"SRAT", &[&[0u8; 12][..], &entries_bytes.concat()].concat()))
}

fn apic(len: u8) -> Vec<u8> {
    let mut e = alloc::vec![0u8; usize::from(len)];
    (e[0], e[1], e[2], e[3], e[4]) = (0, len, 0x05, 7, 1);
    e[9..12].copy_from_slice(&[0x01, 0x02, 0x03]);
    e
}

fn memory(flags: u32) -> Vec<u8> {
    let mut e = alloc::vec![0u8; 40];
    (e[0], e[1]) = (1, 40);
    e[16] = 1;
    e[28..32].copy_from_slice(&le32(flags));
    e
}

fn initiator(kind: u8, flags: u32) -> Vec<u8> {
    let mut e = alloc::vec![0u8; 32];
    (e[0], e[1], e[3]) = (5, 32, kind);
    e[4..8].copy_from_slice(&le32(9));
    e[8..16].copy_from_slice(b"ACPI0007");
    e[16..20].copy_from_slice(&le32(0x55));
    e[24..28].copy_from_slice(&le32(flags));
    e
}

#[test]
fn a_processor_domain_joins_its_split_bytes() {
    assert_eq!(srat(&[apic(16)]), [SratEntry::Apic { apic_id: 7, domain: 0x0302_0105 }]);
    assert!(srat(&[apic(15)]).is_empty(), "one byte short of its kind");
}

#[test]
fn memory_flags_are_read_bit_by_bit() {
    let flags = |e: &SratEntry| match *e {
        SratEntry::Memory { hot_pluggable, non_volatile, .. } => (hot_pluggable, non_volatile),
        _ => panic!("{e:?}"),
    };
    let got: Vec<_> = srat(&[memory(1), memory(1 | 4)]).iter().map(flags).collect();
    assert_eq!(got, [(false, false), (false, true)]);
}

#[test]
fn x2apic_and_gicc_ids_are_read_at_their_offsets() {
    let mut x2 = alloc::vec![0u8; 24];
    (x2[0], x2[1]) = (2, 24);
    x2[4..8].copy_from_slice(&le32(3));
    x2[8..12].copy_from_slice(&le32(0x1_0000));
    x2[12] = 1;
    let mut gicc = alloc::vec![0u8; 18];
    (gicc[0], gicc[1]) = (3, 18);
    gicc[2..6].copy_from_slice(&le32(4));
    gicc[6..10].copy_from_slice(&le32(0x77));
    gicc[10] = 1;
    let want = [
        SratEntry::Apic { apic_id: 0x1_0000, domain: 3 },
        SratEntry::Gicc { uid: 0x77, domain: 4 },
    ];
    assert_eq!(srat(&[x2, gicc]), want);
}

#[test]
fn an_initiator_is_kept_only_when_enabled_by_its_handle() {
    let mut pci = initiator(1, 1);
    pci[8..10].copy_from_slice(&le16(2));
    (pci[10], pci[11]) = (0x3A, 0x10);
    let want = [
        SratEntry::Initiator { domain: 9, handle: Handle::Acpi { hid: *b"ACPI0007", uid: 0x55 } },
        SratEntry::Initiator {
            domain: 9,
            handle: Handle::Pci { segment: 2, bus: 0x3A, devfn: 0x10 },
        },
    ];
    assert_eq!(srat(&[initiator(0, 1), pci, initiator(0, 0)]), want);
}
