// NONOS Operating System (AGPL-3.0-or-later)
//! A hostile SSDT under the budget and limits the capsule loads with: one
//! that loops at load spends its steps and not one more, however much of the
//! table is left; an evaluation already out of budget loads nothing; and
//! every shape refused (cut short, too large, a checksum off, a second DSDT,
//! nested past the depth limit, looping) leaves every name where it was, at
//! the offset its rule names, and the next table loads.

use std::collections::BTreeSet;

use crate::arena::Limits;
use crate::enc::{cat, int, method, name_obj, pkg, scope, table};
use crate::error::ErrorKind;
use crate::exec::{ExecLimits, Machine};
use crate::load::Aml;
use crate::namespace::{absolute, Seg};
use crate::probe::Probe;

/// While (One) { body }
fn forever(body: &[u8]) -> Vec<u8> {
    pkg(0xA2, &cat(&[&int(1), body]))
}

fn names(aml: &Aml) -> BTreeSet<Vec<Seg>> {
    (0..aml.ns.len() as u32)
        .filter(|id| aml.ns.get(*id).is_some())
        .map(|id| absolute(&aml.ns, id))
        .collect()
}

/// A good DSDT with a name and a method that never returns, loaded.
fn loaded(probe: &mut Probe) -> Aml {
    let mut aml = Aml::new(Limits::DEFAULT);
    let dsdt = cat(&[&name_obj("XXXX", &int(42)), &method("LOOP", 0, &forever(&[]))]);
    let m = &mut Machine::new(&mut aml, probe, ExecLimits::DEFAULT);
    assert_eq!(m.load_table(&mut aml, table(b"DSDT", 2, &dsdt)), Ok(0));
    aml
}

/// Loads `bytes` with the default budget: the result and the steps spent.
fn load(
    aml: &mut Aml,
    probe: &mut Probe,
    bytes: Vec<u8>,
) -> (Result<u16, crate::error::Error>, u64) {
    let mut m = Machine::new(aml, probe, ExecLimits::DEFAULT);
    let r = m.load_table(aml, bytes);
    (r, m.steps())
}

#[test]
fn a_table_that_loops_at_load_spends_its_budget_and_no_more() {
    let mut probe = Probe::default();
    let mut aml = loaded(&mut probe);
    let before = names(&aml);
    // The loop, then thousands of terms and names it never reaches.
    let tail: Vec<u8> = (0..4000u32)
        .flat_map(|i| cat(&[&int(1), &name_obj(&format!("N{:03X}", i % 0x1000), &int(1))]))
        .collect();
    let ssdt = table(b"SSDT", 2, &cat(&[&forever(&[]), &tail]));
    let (r, steps) = load(&mut aml, &mut probe, ssdt);
    assert_eq!(r.map_err(|e| e.kind), Err(ErrorKind::Budget));
    assert_eq!(steps, ExecLimits::DEFAULT.steps + 1, "the walk stops where the budget did");
    assert_eq!(names(&aml), before, "nothing of it stays");
    let (next, _) = load(&mut aml, &mut probe, table(b"SSDT", 2, &name_obj("ZZZZ", &int(1))));
    assert!(next.is_ok() && crate::consts::at(&aml, "\\ZZZZ").is_some(), "the next table loads");
}

#[test]
fn an_evaluation_out_of_budget_loads_nothing() {
    let mut probe = Probe::default();
    let mut aml = loaded(&mut probe);
    let before = names(&aml);
    let id = crate::consts::at(&aml, "\\LOOP").unwrap();
    let mut m =
        Machine::new(&mut aml, &mut probe, ExecLimits { steps: 1_000, ..ExecLimits::DEFAULT });
    assert!(m.evaluate(&mut aml, id, vec![]).is_err(), "the loop ran out");
    let r = m.load_table(&mut aml, table(b"SSDT", 2, &name_obj("YYYY", &int(1))));
    assert_eq!(r.map_err(|e| e.kind), Err(ErrorKind::Budget));
    drop(m);
    assert_eq!(names(&aml), before);
}

#[test]
fn every_hostile_shape_is_refused_where_its_rule_says_and_leaves_no_name() {
    let body = name_obj("YYYY", &int(1));
    let good = table(b"SSDT", 2, &body);
    let mut checksum = good.clone();
    checksum[9] ^= 0x5A;
    let oversized = table(b"SSDT", 2, &vec![0xA3; Limits::DEFAULT.max_table - 35]);
    let deep = (0..65).fold(body.clone(), |inner, _| scope("\\", &inner));
    let shapes: Vec<(&str, Vec<u8>, ErrorKind, Option<u32>)> = vec![
        ("the header alone, cut", good[..20].to_vec(), ErrorKind::Header, Some(0)),
        ("cut inside its AML", good[..good.len() - 1].to_vec(), ErrorKind::Header, Some(4)),
        ("one byte past the size limit", oversized, ErrorKind::Size, Some(4)),
        ("a checksum off", checksum, ErrorKind::Checksum, Some(9)),
        ("a second DSDT", table(b"DSDT", 2, &body), ErrorKind::Signature, Some(0)),
        ("65 scopes deep", table(b"SSDT", 2, &deep), ErrorKind::Depth, None),
        (
            "a loop, then the name",
            table(b"SSDT", 2, &cat(&[&forever(&[]), &body])),
            ErrorKind::Budget,
            None,
        ),
    ];
    for (what, bytes, kind, at) in shapes {
        let mut probe = Probe::default();
        let mut aml = loaded(&mut probe);
        let before = names(&aml);
        let (r, steps) = load(&mut aml, &mut probe, bytes);
        let e = r.expect_err(what);
        assert_eq!(e.kind, kind, "{what}");
        assert!(at.is_none_or(|at| e.at == at), "{what}: refused at {}", e.at);
        assert!(steps <= ExecLimits::DEFAULT.steps + 1, "{what}: {steps} steps");
        assert_eq!(names(&aml), before, "{what}: no name stays");
        let (next, _) = load(&mut aml, &mut probe, good.clone());
        assert!(
            next.is_ok() && crate::consts::at(&aml, "\\YYYY").is_some(),
            "{what}: the next loads"
        );
    }
}
