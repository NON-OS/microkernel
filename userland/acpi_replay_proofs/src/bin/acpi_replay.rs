// NONOS Operating System (AGPL-3.0-or-later)
//! acpi-replay CORPUS [REPORT.tsv]
//!
//! Every machine of the corpus through the replay, then every prefix of
//! every fixed table (sweep.rs). One line per table to REPORT (machine,
//! table, index, outcome, detail), and the totals on stdout. Exit 0 when
//! nothing panicked, 1 when anything did, 2 when the corpus cannot be read.
//! With CORPUS/pci.tsv present, every PCI function in it goes through the
//! device matcher too, one line each to REPORT with "-pci" before ".tsv".

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use acpi_replay_proofs::corpus;
use acpi_replay_proofs::outcome::Outcome;
use acpi_replay_proofs::{pci, pci_summary, replay, sweep};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(dir) = args.first() else {
        eprintln!("usage: acpi-replay CORPUS [REPORT.tsv]");
        return ExitCode::from(2);
    };
    let machines = match corpus::read(&PathBuf::from(dir)) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("acpi-replay: corpus: {e:?}");
            return ExitCode::from(2);
        }
    };
    // The payload is kept in the outcome; the default hook would only repeat it.
    std::panic::set_hook(Box::new(|_| {}));
    let mut report = String::from("machine\ttable\tn\toutcome\tdetail\n");
    let (mut tables, mut taken, mut panics) = (0usize, 0usize, 0usize);
    let mut refused: BTreeMap<String, usize> = BTreeMap::new();
    for m in &machines {
        for r in replay::machine(m) {
            tables += 1;
            match &r.outcome {
                Outcome::Taken(_) => taken += 1,
                Outcome::Refused(name) => *refused.entry(format!("{}:{name}", r.sig)).or_default() += 1,
                Outcome::Panicked(_) => panics += 1,
            }
            report.push_str(&format!("{}\t{}\t{}\t{}\n", m.name, r.sig, r.n, r.outcome));
        }
    }
    let mut swept = sweep::Swept::default();
    for m in &machines {
        for t in &m.tables {
            sweep::fixed_prefixes(t, &mut swept);
        }
    }
    for p in &swept.panics {
        report.push_str(&format!("sweep\t-\t-\tpanicked\t{p}\n"));
    }
    if let Some(path) = args.get(1) {
        if let Err(e) = fs::write(path, &report) {
            eprintln!("acpi-replay: {path}: {e}");
            return ExitCode::from(2);
        }
    }
    let named: usize = refused.values().sum();
    println!("acpi-replay: {} machines, {tables} tables: {taken} taken, {named} refused with a name, {panics} panicked",
             machines.len());
    for (name, count) in &refused {
        println!("  refused {name}: {count}");
    }
    println!("acpi-replay: {} prefixes of fixed tables, {} panicked", swept.cases, swept.panics.len());
    let pci_panics = match pci_list(dir, args.get(1)) {
        Ok(n) => n,
        Err(code) => return code,
    };
    if panics > 0 || !swept.panics.is_empty() || pci_panics > 0 {
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

fn pci_list(dir: &str, report: Option<&String>) -> Result<usize, ExitCode> {
    let path = PathBuf::from(dir).join("pci.tsv");
    if !path.exists() {
        println!("acpi-replay: no pci.tsv, so no device list replayed");
        return Ok(0);
    }
    let list = pci::read(&path).map_err(|e| {
        eprintln!("acpi-replay: pci.tsv: {e:?}");
        ExitCode::from(2)
    })?;
    let s = pci_summary::summarise(&list);
    if let Some(r) = report {
        let out = r.strip_suffix(".tsv").unwrap_or(r).to_string() + "-pci.tsv";
        let body = String::from("report\taddress\tclass\tids\toutcome\tdetail\n") + &s.lines;
        fs::write(&out, body).map_err(|e| {
            eprintln!("acpi-replay: {out}: {e}");
            ExitCode::from(2)
        })?;
    }
    let named: usize = s.refused.values().sum();
    println!("acpi-replay: {} PCI functions of {} machines: {} matched a driver, {named} unclaimed with a name, {} panicked",
             s.functions, s.machines.len(), s.taken, s.panics.len());
    for (name, count) in &s.refused {
        println!("  unclaimed {name}: {count}");
    }
    for (kind, (have, claimed)) in &s.kinds {
        println!("  {kind}: {} of {} machines with such a controller have one a driver is matched to",
                 claimed.len(), have.len());
    }
    Ok(s.panics.len())
}
