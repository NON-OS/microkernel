// NONOS Operating System (AGPL-3.0-or-later)
//! The device matcher on the committed machines' PCI lists (corpus/pci.tsv,
//! from github.com/linuxhw/LsPCI), and on every class, subclass and
//! interface byte for each vendor those machines carry.

use std::collections::BTreeSet;
use std::path::Path;

use acpi_replay_proofs::hardware::inventory::{classify_family, family_driver, HardwareFamily};
use acpi_replay_proofs::pci::{self, Function};
use acpi_replay_proofs::pci_summary::summarise;

fn list() -> Vec<Function> {
    match pci::read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus/pci.tsv")) {
        Ok(l) => l,
        Err(e) => panic!("corpus/pci.tsv does not read: {e:?}"),
    }
}

#[test]
fn the_committed_machines() {
    let s = summarise(&list());
    assert!(s.panics.is_empty(), "{:?}", s.panics);
    assert_eq!((s.functions, s.machines.len(), s.taken), (491, 11, 92));
    assert_eq!(s.refused.get("family-without-driver"), Some(&341));
    assert_eq!(s.refused.get("no-family"), Some(&58));
    let claimed = |k: &str| s.kinds.get(k).map_or((0, 0), |(h, c)| (c.len(), h.len()));
    assert_eq!(claimed("storage"), (9, 10));
    assert_eq!(claimed("network"), (8, 11));
    assert_eq!(claimed("display"), (5, 11));
}

#[test]
fn every_class_byte_for_every_vendor_seen() {
    let vendors: BTreeSet<u16> = list().iter().map(|f| f.vendor).collect();
    let devices: BTreeSet<u16> = list().iter().map(|f| f.device).collect();
    let mut cases = 0u64;
    for &vendor in &vendors {
        for code in 0..=0x00FF_FFFFu32 {
            let [_, class, sub, progif] = code.to_be_bytes();
            let family = classify_family(class, sub, progif, vendor, 0);
            assert!(family != HardwareFamily::Unknown || family_driver(family).is_none());
            cases += 1;
        }
    }
    for &vendor in &vendors {
        for &device in &devices {
            for class in 0..=0x13u8 {
                for sub in [0x00, 0x01, 0x02, 0x03, 0x05, 0x06, 0x08, 0x80] {
                    let _ = family_driver(classify_family(class, sub, 0, vendor, device));
                    cases += 1;
                }
            }
        }
    }
    assert!(cases > 100_000_000, "{cases}");
}
