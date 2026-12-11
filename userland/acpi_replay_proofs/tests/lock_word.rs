// NONOS Operating System (AGPL-3.0-or-later)
//! The FACS Global Lock of the replay host is a compare-and-swap on one word, as
//! the Host contract of nonos_aml says: it returns the word found, which equals
//! `old` only when `new` was stored. Answering with `new` instead tells the
//! interpreter every take failed, and a Lock field then waits out the whole
//! time budget: on the full corpus that stopped 319 of 662 DSDTs with
//! aml-budget at the default limits. With the word kept honestly, every DSDT
//! loads at those same limits, so the budget was never what stopped them.

use nonos_aml::arena::Limits;
use nonos_aml::error::ErrorKind;
use nonos_aml::exec::{ExecLimits, Host, Machine};
use nonos_aml::load::Aml;

use acpi_replay_proofs::aml::NoHardware;
use acpi_replay_proofs::lost_take::LostTake;

const OWNED: u32 = 1 << 1;

#[test]
fn take_and_release_like_a_free_lock() {
    let mut h = NoHardware::new();
    assert_eq!(h.lock_word(0, OWNED), Some(0), "a free word is taken");
    assert_eq!(h.lock_word(0, OWNED), Some(OWNED), "a held word is not taken again");
    assert_eq!(h.lock_word(OWNED, 0), Some(OWNED), "the holder releases it");
    assert_eq!(h.lock_word(0, OWNED), Some(0), "and it can be taken once more");
}

#[test]
fn every_committed_dsdt_loads_within_the_default_budget() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus");
    let machines = match acpi_replay_proofs::corpus::read(&dir) {
        Ok(m) => m,
        Err(e) => panic!("corpus: {e:?}"),
    };
    for m in &machines {
        let dsdt: Vec<Vec<u8>> = m.tables.iter().filter(|t| t.sig == "DSDT").map(|t| t.bytes.clone()).collect();
        let out = acpi_replay_proofs::aml::load(&dsdt);
        assert!(out.iter().all(|o| o.kind() == "taken"), "{}: {out:?}", m.name);
    }
}

/// The same DSDT under the same default limits: stopped by the budget when
/// the lock word lied, loaded whole when it is kept. ASRock H170 Pro4S is in
/// the committed corpus and is one of the 319.
#[test]
fn the_budget_stop_was_the_lock_word() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus/418B3B8D51D7/DSDT.0.table");
    let dsdt = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) => panic!("{}: {e}", path.display()),
    };
    let mut aml = Aml::new(Limits::DEFAULT);
    let mut lost = LostTake(NoHardware::new());
    let before = Machine::new(&mut aml, &mut lost, ExecLimits::DEFAULT).load_table(&mut aml, dsdt.clone());
    assert_eq!(before.map_err(|e| e.kind), Err(ErrorKind::Budget));
    let mut aml = Aml::new(Limits::DEFAULT);
    let mut kept = NoHardware::new();
    let after = Machine::new(&mut aml, &mut kept, ExecLimits::DEFAULT).load_table(&mut aml, dsdt);
    assert!(after.is_ok(), "{:?}", after.map_err(|e| (e.kind, e.at)));
}
