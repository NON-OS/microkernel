// NONOS Operating System (AGPL-3.0-or-later)
//! Firmware whose device code is broken, loaded as the ACPI service loads
//! it (`aml::loaded`): a DSDT that is garbage, cut short or wrongly summed
//! is refused, no SSDT is loaded on top and no AML is served; an SSDT whose
//! load-time code never ends is cut short by the evaluation budget and the
//! rest load; and a method that loops for ever, busy or asleep, stops at
//! the step or the time budget. Each ends, well inside the test's clock.

use std::time::{Duration, Instant};

use acpi_replay_proofs::aml::loaded;
use acpi_replay_proofs::aml::NoHardware;
use acpi_replay_proofs::outcome::Outcome::{Refused, Taken};
use nonos_aml::exec::{ExecLimits, FaultKind, Machine};
use nonos_aml::namespace::ROOT;

/// Far longer than any of these takes: a hang is a failure, not a wait.
const HANG: Duration = Duration::from_secs(60);

/// A definition block: the 36-byte header, summed to zero, then `aml`.
fn block(sig: &[u8; 4], aml: &[u8]) -> Vec<u8> {
    let mut t = Vec::with_capacity(36 + aml.len());
    t.extend_from_slice(sig);
    t.extend_from_slice(&((36 + aml.len()) as u32).to_le_bytes());
    t.push(2);
    t.push(0);
    t.extend_from_slice(b"NONOS ");
    t.extend_from_slice(b"BROKEN  ");
    t.extend_from_slice(&1u32.to_le_bytes());
    t.extend_from_slice(b"NONO");
    t.extend_from_slice(&1u32.to_le_bytes());
    t.extend_from_slice(aml);
    let sum = t.iter().fold(0u8, |a, b| a.wrapping_add(*b));
    t[9] = 0u8.wrapping_sub(sum);
    t
}

/// Method(name, 0) { body }, its PkgLength one byte.
fn method(name: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let len = 1 + 4 + 1 + body.len();
    assert!(len < 0x40, "one PkgLength byte");
    let mut m = vec![0x14, len as u8];
    m.extend_from_slice(name);
    m.push(0);
    m.extend_from_slice(body);
    m
}

/// While (One) { body }.
fn forever(body: &[u8]) -> Vec<u8> {
    let mut w = vec![0xA2, (2 + body.len()) as u8, 0x01];
    w.extend_from_slice(body);
    w
}

/// Name(NAME, One).
fn name(n: &[u8; 4]) -> Vec<u8> {
    let mut v = vec![0x08];
    v.extend_from_slice(n);
    v.push(0x01);
    v
}

fn timed<T>(f: impl FnOnce() -> T) -> T {
    let t0 = Instant::now();
    let r = f();
    assert!(t0.elapsed() < HANG, "took {:?}", t0.elapsed());
    r
}

#[test]
fn a_broken_dsdt_serves_no_aml_and_loads_nothing_on_top() {
    let ssdt = block(b"SSDT", &name(b"SSD1"));
    let good = block(b"DSDT", &name(b"DSD1"));
    let mut summed_wrong = good.clone();
    summed_wrong[9] ^= 0x5A;
    let mut cut = good.clone();
    cut.truncate(20);
    let garbage = block(b"DSDT", &[0x5B, 0xFF, 0xFF, 0x14, 0x7F, 0x00]);
    for (what, dsdt, why) in [
        ("summed wrong", summed_wrong, "aml-checksum"),
        ("cut inside its header", cut, "aml-header"),
        ("garbage after its header", garbage, ""),
    ] {
        let (aml, out) = timed(|| loaded(&[dsdt, ssdt.clone()]));
        let Refused(first) = out[0] else { panic!("{what}: the DSDT was taken: {:?}", out[0]) };
        assert!(why.is_empty() || first == why, "{what}: {first}");
        assert_eq!(out[1], Refused("aml-dsdt-refused-first"), "{what}");
        assert!(aml.ns.child(ROOT, *b"SSD1").is_none(), "{what}: nothing on top");
        assert!(aml.ns.child(ROOT, *b"DSD1").is_none(), "{what}: no AML served");
    }
    let (aml, out) = loaded(&[good, ssdt]);
    assert!(matches!(out[..], [Taken(_), Taken(_)]), "{out:?}");
    assert!(aml.ns.child(ROOT, *b"DSD1").is_some() && aml.ns.child(ROOT, *b"SSD1").is_some());
}

#[test]
fn an_ssdt_that_loops_while_loading_is_cut_short_and_the_rest_load() {
    let dsdt = block(b"DSDT", &name(b"DSD1"));
    let looping = block(b"SSDT", &forever(&[]));
    let after = block(b"SSDT", &name(b"SSD2"));
    let (aml, out) = timed(|| loaded(&[dsdt, looping, after]));
    assert!(matches!(out[0], Taken(_)), "{out:?}");
    assert_eq!(out[1], Refused("aml-budget"), "cut short by the budget");
    assert!(matches!(out[2], Taken(_)), "{out:?}");
    assert!(aml.ns.child(ROOT, *b"DSD1").is_some() && aml.ns.child(ROOT, *b"SSD2").is_some());
}

#[test]
fn a_method_that_loops_for_ever_stops_at_its_budget() {
    let sleep_1s = [0x5B, 0x22, 0x0B, 0xE8, 0x03];
    let ssdt = block(
        b"SSDT",
        &[method(b"BUSY", &forever(&[])), method(b"NAPS", &forever(&sleep_1s))].concat(),
    );
    let (mut aml, out) = loaded(&[block(b"DSDT", &name(b"DSD1")), ssdt]);
    assert!(matches!(out[..], [Taken(_), Taken(_)]), "{out:?}");
    for (m, kind) in [(*b"BUSY", FaultKind::Steps), (*b"NAPS", FaultKind::Time)] {
        let id = aml.ns.child(ROOT, m).expect("the method is loaded");
        let mut host = NoHardware::new();
        let r = timed(|| {
            Machine::new(&mut aml, &mut host, ExecLimits::DEFAULT).evaluate(&mut aml, id, vec![])
        });
        let f = r.expect_err("a loop that never ends does not return");
        assert_eq!(f.kind, kind, "{}", String::from_utf8_lossy(&m));
    }
    let id = aml.ns.child(ROOT, *b"DSD1").unwrap();
    let r = Machine::new(&mut aml, &mut NoHardware::new(), ExecLimits::DEFAULT).evaluate(
        &mut aml,
        id,
        vec![],
    );
    assert!(r.is_ok(), "the namespace still answers after: {r:?}");
}

/// The tables the acpi-loop boot row hands QEMU (capsule_acpi/test/
/// acpi_loop_ssdt.py), on a DSDT that loads: the first is cut short while it
/// loads, the second loads, and both its devices' _INI end at a budget.
#[test]
fn the_boot_rows_tables_end_as_the_row_expects() {
    let load = include_bytes!("../../capsule_acpi/test/loop-load.aml").to_vec();
    let ini = include_bytes!("../../capsule_acpi/test/loop-ini.aml").to_vec();
    let (mut aml, out) = timed(|| loaded(&[block(b"DSDT", &name(b"DSD1")), load, ini]));
    assert!(matches!(out[0], Taken(_)), "{out:?}");
    assert_eq!(out[1], Refused("aml-budget"));
    assert!(matches!(out[2], Taken(_)), "{out:?}");
    let sb = aml.ns.child(ROOT, *b"_SB_").expect("\\_SB");
    for (dev, kind) in [(*b"LPBZ", FaultKind::Steps), (*b"LPSL", FaultKind::Time)] {
        let d = aml.ns.child(sb, dev).expect("the device is loaded");
        let ini = aml.ns.child(d, *b"_INI").expect("its _INI");
        let mut host = NoHardware::new();
        let r = timed(|| {
            Machine::new(&mut aml, &mut host, ExecLimits::DEFAULT).evaluate(&mut aml, ini, vec![])
        });
        assert_eq!(r.expect_err("it never returns").kind, kind);
    }
}
