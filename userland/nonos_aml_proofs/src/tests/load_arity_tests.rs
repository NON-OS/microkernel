// NONOS Operating System (AGPL-3.0-or-later)
//! How the parser counts the arguments of a call once a namespace is loaded: from
//! methods in earlier tables, by the search rules for a lone NameSeg, and from
//! the scope of the method when a body is read.

use crate::arena::Imm;
use crate::consts::{at, load};
use crate::enc::*;
use crate::load::ParseScopes;
use crate::op::Op;
use crate::parse::body;

fn call(path: &str, args: &[Vec<u8>]) -> Vec<u8> {
    cat(&[&name(path), &args.concat()])
}

#[test]
fn an_ssdt_calls_a_dsdt_method_found_by_the_search_rules() {
    let dsdt = scope("\\_SB", &cat(&[&method("MTH2", 2, &[0xA3]), &device("PCI0", &[])]));
    let store = cat(&[&[0x70], &call("MTH2", &[int(1), int(2)]), &name("RES0")]);
    let ssdt = scope("\\_SB.PCI0", &cat(&[&name_obj("RES0", &int(0)), &store]));
    let (aml, exec) = load(&dsdt, &[ssdt]);
    assert_eq!(exec.ran, [Op::STORE]);
    assert!(aml.notes.list.is_empty());
}

#[test]
fn a_nearer_name_shadows_a_method_further_up() {
    let dsdt = scope(
        "\\_SB",
        &cat(&[&method("MTH1", 1, &[0xA3]), &device("PCI0", &name_obj("MTH1", &int(3)))]),
    );
    // From inside PCI0, MTH1 is the Name, so `Store(MTH1, Local0)` reads as
    // a Store of a name and a target, not a call that swallows Local0.
    let ssdt = scope("\\_SB.PCI0", &method("USE0", 0, &cat(&[&[0x70], &name("MTH1"), &[LOCAL0]])));
    let (mut aml, _) = load(&dsdt, &[ssdt]);
    let use0 = at(&aml, "\\_SB.PCI0.USE0").unwrap();
    let crate::namespace::Origin::Table { table, node } = aml.ns.get(use0).unwrap().origin else {
        panic!("from a table")
    };
    let t = &aml.tables[table as usize];
    let deferred = *t.arena.node(t.arena.kids(node)[2]).unwrap();
    let Imm::Bytes(span) = deferred.imm else { panic!("deferred body") };
    let mut scopes = ParseScopes::new(&aml.ns, use0);
    let t = &mut aml.tables[table as usize];
    let block = crate::block::Block { bytes: &t.bytes };
    let terms = body(&block, &mut t.arena, &mut scopes, span).expect("body parses");
    let store = t.arena.kids(terms)[0];
    let source = t.arena.kids(store)[0];
    assert_eq!(t.arena.kids(source).len(), 0, "MTH1 here is the Name");
}

/// Two AMD laptops' SSDTs (docs/hardware/failures.md HW-T2-002) define
/// `Name (ASMI, 0xB2)` and then `OperationRegion (PSMI, SystemIO, ASMI, 2)`,
/// while their DSDT has a one-argument method of the same name at the root.
/// The Name, defined earlier in the same table and nearer, is the object the
/// region offset reads; taking ASMI for the method swallowed the length as
/// its argument and refused the Field after it as misplaced.
#[test]
fn a_name_earlier_in_the_same_table_shadows_a_method_further_up() {
    let dsdt = cat(&[&method("\\ASMI", 1, &[0xA3]), &device("\\_SB.PCI0", &[])]);
    let region = cat(&[&op(0x5B80), &name("PSMI"), &[1], &name("ASMI"), &int(2)]);
    let body = cat(&[&name_obj("ASMI", &int(0xB2)), &region, &field("PSMI", 0, &[unit("SMIC", 8)])]);
    let ssdt = scope("\\_SB.PCI0", &body);
    let (aml, _) = load(&dsdt, &[ssdt]);
    assert!(at(&aml, "\\_SB.PCI0.PSMI").is_some(), "the region is defined");
    assert!(at(&aml, "\\_SB.PCI0.SMIC").is_some(), "and its field after it");
    assert!(aml.notes.list.is_empty());
}

/// The same table with no Name of its own: ASMI is the method of the DSDT, so the
/// region offset is a call that takes the next term as its argument.
#[test]
fn without_the_name_the_method_is_still_called() {
    let dsdt = cat(&[&method("\\ASMI", 1, &[0xA3]), &device("\\_SB.PCI0", &[])]);
    let region = cat(&[&op(0x5B80), &name("PSMI"), &[1], &name("ASMI"), &int(2), &int(4)]);
    let ssdt = scope("\\_SB.PCI0", &region);
    let (aml, _) = load(&dsdt, &[ssdt]);
    assert!(at(&aml, "\\_SB.PCI0.PSMI").is_some());
}
