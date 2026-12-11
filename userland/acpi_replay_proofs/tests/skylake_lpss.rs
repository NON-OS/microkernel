// NONOS Operating System (AGPL-3.0-or-later)
//! The regression fixture for HW-T2-001 (docs/hardware/failures.md): the
//! ASRock H170 Pro4S processor-power SSDT, whose LPSS package declares a
//! PkgLength of 995 bytes for 16 entries that end after 531. It loads now,
//! with LPSS cut to its 16 entries and the TPSS after it read whole.

use std::path::Path;

use nonos_aml::arena::Limits;
use nonos_aml::exec::{ExecLimits, Machine};
use nonos_aml::load::Aml;
use nonos_aml::namespace::{write_path, Id, Namespace, ROOT};
use acpi_replay_proofs::aml::NoHardware;

fn table(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus/418B3B8D51D7").join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn paths(ns: &Namespace, id: Id, out: &mut Vec<String>) {
    for kid in ns.children(id) {
        let mut s = String::new();
        if write_path(ns, kid, &mut s).is_ok() {
            out.push(s);
        }
        paths(ns, kid, out);
    }
}

#[test]
fn the_over_long_lpss_loads_and_the_tpss_after_it_too() {
    let mut aml = Aml::new(Limits::DEFAULT);
    let mut host = NoHardware::new();
    let mut m = Machine::new(&mut aml, &mut host, ExecLimits::DEFAULT);
    m.load_table(&mut aml, table("DSDT.0.table")).expect("the DSDT loads");
    let r = m.load_table(&mut aml, table("SSDT.5.table"));
    assert!(r.is_ok(), "{:?}", r.map_err(|e| (e.kind, e.at)));
    let mut all = Vec::new();
    paths(&aml.ns, ROOT, &mut all);
    for want in ["LPSS", "TPSS"] {
        assert!(all.iter().any(|p| p.ends_with(want)), "{want} is not in the namespace");
    }
}
