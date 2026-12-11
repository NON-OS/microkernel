// NONOS Operating System (AGPL-3.0-or-later)
//! The committed corpus (corpus/NOTICE names each machine and its source):
//! every table replayed, every prefix of every fixed table, and cuts of the
//! smaller definition blocks. Nothing may panic, and the refusals are the
//! ones listed here, by machine, table and name.

use std::path::Path;

use acpi_replay_proofs::corpus::{read, Machine};
use acpi_replay_proofs::outcome::Outcome;
use acpi_replay_proofs::{replay, sweep};

const REFUSED: &[(&str, &str, u32, &str)] = &[
    ("All In One/Dell/Inspiron/Inspiron One 2310/5F83FBD970E4", "SSDT", 2, "aml-checksum"),
    ("Desktop/ASRock/H170/H170 Pro4S/418B3B8D51D7", "SSDT", 5, "aml-misplaced"),
    ("Notebook/ASUSTek Computer/ASUS/ASUS TUF Gaming A16 FA607PV_FA607PV/FC0103F0D68C", "SSDT", 9, "aml-misplaced"),
    ("Notebook/ASUSTek Computer/ASUS/ASUS TUF Gaming A16 FA607PV_FA607PV/FC0103F0D68C", "SSDT", 23, "aml-misplaced"),
];

fn corpus() -> Vec<Machine> {
    match read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus")) {
        Ok(m) => m,
        Err(e) => panic!("the committed corpus does not read: {e:?}"),
    }
}

#[test]
fn every_table_replays_and_only_the_listed_refuse() {
    let machines = corpus();
    assert_eq!(machines.len(), 11);
    let mut refused = Vec::new();
    let mut tables = 0;
    for m in &machines {
        for r in replay::machine(m) {
            tables += 1;
            match r.outcome {
                Outcome::Taken(_) => {}
                Outcome::Refused(name) => refused.push((m.name.clone(), r.sig, r.n, name)),
                Outcome::Panicked(why) => panic!("{} {} {}: {why}", m.name, r.sig, r.n),
            }
        }
    }
    assert_eq!(tables, 120);
    let want: Vec<_> = REFUSED.iter().map(|(m, s, n, w)| (m.to_string(), s.to_string(), *n, *w)).collect();
    assert_eq!(refused, want);
}

#[test]
fn every_prefix_of_every_fixed_table() {
    let mut s = sweep::Swept::default();
    for m in corpus() {
        for t in &m.tables {
            sweep::fixed_prefixes(t, &mut s);
        }
    }
    assert_eq!(s.cases, 8727, "one case per prefix of every fixed table");
    assert!(s.panics.is_empty(), "{:?}", &s.panics[..s.panics.len().min(5)]);
}

#[test]
fn cuts_of_the_smaller_definition_blocks() {
    let mut s = sweep::Swept::default();
    for m in corpus() {
        for t in m.tables.iter().filter(|t| t.sig == "SSDT" && t.bytes.len() <= 4096) {
            sweep::block_cuts(t, 1, &mut s);
        }
    }
    assert!(s.cases > 5_000, "{} cases", s.cases);
    assert!(s.panics.is_empty(), "{:?}", &s.panics[..s.panics.len().min(5)]);
}

#[test]
fn a_resealed_cut_checks() {
    let m = corpus();
    let t = &m[0].tables.iter().find(|t| t.sig == "SSDT").expect("an SSDT").bytes;
    for len in [0, 1, 17, t.len() - 36] {
        let b = sweep::resealed(t, len, b"DSDT");
        assert_eq!(b.len(), 36 + len);
        assert_eq!(u32::from_le_bytes([b[4], b[5], b[6], b[7]]) as usize, b.len());
        assert!(acpi_replay_proofs::tables::checksum_ok(&b));
    }
}
