// NONOS Operating System (AGPL-3.0-or-later)
//! A Package whose PkgLength runs past its last element into the objects
//! after it (docs/hardware/failures.md HW-T2-001, six Skylake boards'
//! LPSS). Once the declared elements are read, an opcode that cannot be an
//! element ends the package where it starts; before then it is refused.

use crate::consts::{at, Consts};
use crate::enc::*;
use crate::error::ErrorKind;
use crate::namespace::Origin;
use crate::load::Aml;

/// `Name (LPSS, Package (declared) { 0 .. present })` whose PkgLength also
/// covers the `Name (TPSS, Package (1) { 7 })` after it, then that Name.
fn overrun(code: u16, declared: u8, present: u8) -> Vec<u8> {
    let tail = name_obj("TPSS", &package(1, &[int(7)]));
    let elements: Vec<u8> = (0..present).flat_map(|i| int(u64::from(i) + 1)).collect();
    let count = if code == 0x12 { vec![declared] } else { int(u64::from(declared)) };
    let body = cat(&[&count, &elements, &tail]);
    let pkg = cat(&[&op(code), &pkg_len(body.len()), &body]);
    cat(&[&name_obj("LPSS", &pkg), &tail])
}

fn load(ssdt: &[u8]) -> Result<Aml, ErrorKind> {
    let mut aml = Aml::default();
    let mut exec = Consts::default();
    aml.load_table(table(b"DSDT", 2, &[]), &mut exec).expect("an empty DSDT loads");
    let r = aml.load_table(table(b"SSDT", 2, &scope("\\_SB", ssdt)), &mut exec);
    r.map(|_| aml).map_err(|e| e.kind)
}

/// The number of elements the arena holds for the package of LPSS.
fn elements(aml: &Aml) -> usize {
    let id = at(aml, "\\_SB.LPSS").expect("LPSS is defined");
    let Origin::Table { table, node } = aml.ns.get(id).unwrap().origin else { panic!("from a table") };
    let t = &aml.tables[table as usize];
    let pkg = t.arena.kids(node)[1];
    t.arena.kids(t.arena.kids(pkg)[1]).len()
}

#[test]
fn every_declared_count_against_every_count_present() {
    for declared in 0..=4u8 {
        for present in 0..=4u8 {
            let got = load(&overrun(0x12, declared, present));
            if present >= declared {
                let aml = got.unwrap_or_else(|e| panic!("{declared} {present}: {e:?}"));
                assert_eq!(elements(&aml), present as usize, "{declared} {present}");
                assert!(at(&aml, "\\_SB.TPSS").is_some(), "the Name after it is read");
            } else {
                assert!(matches!(got.err(), Some(ErrorKind::Misplaced(_))), "{declared} {present}");
            }
        }
    }
}

#[test]
fn a_var_package_is_not_cut_short() {
    for present in 0..=3u8 {
        let got = load(&overrun(0x13, 0, present));
        assert!(matches!(got.err(), Some(ErrorKind::Misplaced(_))), "{present}");
    }
}

#[test]
fn a_package_that_ends_where_it_says_is_unchanged() {
    let ssdt = cat(&[&name_obj("LPSS", &package(2, &[int(1), int(2)])), &name_obj("TPSS", &int(3))]);
    let aml = load(&ssdt).expect("loads");
    assert_eq!(elements(&aml), 2);
    assert!(at(&aml, "\\_SB.TPSS").is_some());
}
