// NONOS Operating System (AGPL-3.0-or-later)
//! cargo run --release --example scan_cost -- CORPUS [RUNS]
//!
//! The time the ACPI scan of a boot takes on each machine of the corpus, in
//! the order capsule_acpi runs it: the DSDT and each SSDT loaded, the
//! regions connected (_REG for memory, I/O and PCI config), _PIC, the _STA
//! and _INI walk, then the device inventory. No hardware answers, as in the
//! replay: a region read fails, so a method that reads one stops there.
//! Each step is timed RUNS times (21 if not given) and the fastest printed,
//! in microseconds, one tab-separated row per machine and step, with the
//! count of what the step found so two commits can be seen doing the same
//! work. scan_cost.py runs it at two commits and compares.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use acpi_replay_proofs::aml::NoHardware;
use acpi_replay_proofs::corpus;
use nonos_aml::arena::Limits;
use nonos_aml::exec::{ExecLimits, Machine};
use nonos_aml::load::Aml;
use nonos_aml::platform::{initialize, inventory, set_pic, PIC_APIC};
use nonos_aml::region::Space;

const STEPS: [&str; 5] = ["load", "reg", "pic", "ini", "inventory"];
const SPACES: [Space; 3] = [Space::SYSTEM_MEMORY, Space::SYSTEM_IO, Space::PCI_CONFIG];

/// One scan of one machine: the microseconds of each step, and its count.
fn scan(blocks: &[Vec<u8>]) -> [(u128, usize); 5] {
    let mut out = [(0, 0); 5];
    let mut aml = Aml::new(Limits::DEFAULT);
    let mut host = NoHardware::new();
    let t = Instant::now();
    for b in blocks {
        let r =
            Machine::new(&mut aml, &mut host, ExecLimits::DEFAULT).load_table(&mut aml, b.clone());
        out[0].1 += usize::from(r.is_ok());
    }
    out[0].0 = t.elapsed().as_micros();
    let t = Instant::now();
    for space in SPACES {
        out[1].1 +=
            Machine::new(&mut aml, &mut host, ExecLimits::DEFAULT).connect(&mut aml, space).len();
    }
    out[1].0 = t.elapsed().as_micros();
    let mut eval = |aml: &mut Aml, id, args| {
        let mut host = NoHardware::new();
        Machine::new(aml, &mut host, ExecLimits::DEFAULT).evaluate(aml, id, args)
    };
    let t = Instant::now();
    out[2].1 = usize::from(matches!(set_pic(&mut aml, &mut eval, PIC_APIC), Some(Ok(()))));
    out[2].0 = t.elapsed().as_micros();
    let t = Instant::now();
    out[3].1 = initialize(&mut aml, &mut eval).ran.len();
    out[3].0 = t.elapsed().as_micros();
    let t = Instant::now();
    out[4].1 = inventory(&mut aml, &mut eval).0.len();
    out[4].0 = t.elapsed().as_micros();
    out
}

/// The fastest run: the scan does the same work each time, so a slower run
/// is the host doing something else.
fn fastest(v: impl Iterator<Item = u128>) -> u128 {
    v.min().unwrap_or(0)
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(dir) = args.next() else {
        eprintln!("usage: scan_cost CORPUS [RUNS]");
        return ExitCode::from(2);
    };
    let runs = args.next().and_then(|r| r.parse::<usize>().ok()).unwrap_or(21).max(1);
    let machines = match corpus::read(&PathBuf::from(dir)) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("scan_cost: corpus: {e:?}");
            return ExitCode::from(2);
        }
    };
    println!("machine\tstep\tfastest_us\tcount");
    for m in &machines {
        let mut blocks: Vec<Vec<u8>> =
            m.tables.iter().filter(|t| t.sig == "DSDT").map(|t| t.bytes.clone()).collect();
        blocks.extend(m.tables.iter().filter(|t| t.sig == "SSDT").map(|t| t.bytes.clone()));
        if blocks.is_empty() {
            continue;
        }
        let all: Vec<[(u128, usize); 5]> = (0..runs).map(|_| scan(&blocks)).collect();
        for (i, step) in STEPS.iter().enumerate() {
            let us = fastest(all.iter().map(|r| r[i].0));
            println!("{}\t{step}\t{us}\t{}", m.hwid, all[0][i].1);
        }
    }
    ExitCode::SUCCESS
}
