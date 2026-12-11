// NONOS Operating System (AGPL-3.0-or-later)
//! A whole machine: each fixed table to its decoder, then the definition
//! blocks to the interpreter, each behind catch_unwind so a panic is counted
//! and the replay goes on to the next table.

use std::panic::{catch_unwind, AssertUnwindSafe};

use crate::aml;
use crate::corpus::Machine;
use crate::outcome::Outcome;
use crate::tables;

pub struct Replayed {
    pub sig: String,
    pub n: u32,
    pub outcome: Outcome,
}

fn guarded(f: impl FnOnce() -> Outcome) -> Outcome {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|p| {
        let why = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()));
        Outcome::Panicked(why.unwrap_or_else(|| "a panic with no message".to_string()))
    })
}

pub fn fixed(sig: &str, bytes: &[u8]) -> Option<Outcome> {
    let decode: fn(&[u8]) -> Outcome = match sig {
        "FACP" => tables::fadt,
        "APIC" => tables::madt,
        "MCFG" => tables::mcfg,
        "DMAR" => tables::dmar,
        "IVRS" => tables::ivrs,
        _ => return None,
    };
    Some(guarded(|| decode(bytes)))
}

pub fn machine(m: &Machine) -> Vec<Replayed> {
    let mut out = Vec::new();
    for t in &m.tables {
        if let Some(outcome) = fixed(&t.sig, &t.bytes) {
            out.push(Replayed { sig: t.sig.clone(), n: t.n, outcome });
        }
    }
    let mut blocks: Vec<&crate::corpus::Table> = m.tables.iter().filter(|t| t.sig == "DSDT").collect();
    blocks.extend(m.tables.iter().filter(|t| t.sig == "SSDT"));
    let bytes: Vec<Vec<u8>> = blocks.iter().map(|t| t.bytes.clone()).collect();
    let loaded = catch_unwind(AssertUnwindSafe(|| aml::load(&bytes)));
    for (i, t) in blocks.iter().enumerate() {
        let outcome = match &loaded {
            Ok(v) => v.get(i).cloned().unwrap_or(Outcome::Refused("aml-not-reached")),
            Err(_) => Outcome::Panicked("the interpreter panicked loading this machine".to_string()),
        };
        out.push(Replayed { sig: t.sig.clone(), n: t.n, outcome });
    }
    out
}
