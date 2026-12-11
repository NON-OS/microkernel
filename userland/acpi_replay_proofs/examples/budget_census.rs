// NONOS Operating System (AGPL-3.0-or-later)
//! cargo run --release --example budget_census -- CORPUS
//!
//! Every DSDT of the corpus loaded alone at ExecLimits::DEFAULT twice: under
//! the replay host as it first was (lost_take.rs) and under NoHardware.
//! Prints how many stop at the AML budget under each, so the two figures
//! come from one run of one commit.

use std::path::PathBuf;
use std::process::ExitCode;

use acpi_replay_proofs::aml::NoHardware;
use acpi_replay_proofs::corpus;
use acpi_replay_proofs::lost_take::LostTake;
use nonos_aml::arena::Limits;
use nonos_aml::error::ErrorKind;
use nonos_aml::exec::{ExecLimits, Host, Machine};
use nonos_aml::load::Aml;

fn budget_stop(host: &mut impl Host, dsdt: &[u8]) -> bool {
    let mut aml = Aml::new(Limits::DEFAULT);
    let r = Machine::new(&mut aml, host, ExecLimits::DEFAULT).load_table(&mut aml, dsdt.to_vec());
    matches!(r, Err(e) if e.kind == ErrorKind::Budget)
}

fn main() -> ExitCode {
    let Some(dir) = std::env::args().nth(1) else {
        eprintln!("usage: budget_census CORPUS");
        return ExitCode::from(2);
    };
    let machines = match corpus::read(&PathBuf::from(dir)) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("budget_census: corpus: {e:?}");
            return ExitCode::from(2);
        }
    };
    let (mut dsdts, mut old, mut kept) = (0usize, 0usize, 0usize);
    for t in machines.iter().flat_map(|m| m.tables.iter()).filter(|t| t.sig == "DSDT") {
        dsdts += 1;
        old += usize::from(budget_stop(&mut LostTake(NoHardware::new()), &t.bytes));
        kept += usize::from(budget_stop(&mut NoHardware::new(), &t.bytes));
    }
    println!("budget_census: {dsdts} DSDTs at ExecLimits::DEFAULT: {old} stop at the budget under the lost-take lock word, {kept} under the kept word");
    ExitCode::SUCCESS
}
