// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.
//! `nonos-verify <receipt>`: the receipt chain of abi/receipt_chain.md
//! checked offline, step by step (nonos_receipt_check). A file followed by
//! attachments is a proof bundle and must carry every artifact its links
//! name; a bare receipt says what it was not given. Exit 0 when every step
//! passes, 1 when one fails.

use std::fmt::Write;

use nonos_receipt::split;
use nonos_receipt_check::{check, Mode, Note, Report, Status, Why};

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn why(w: &Why) -> String {
    match w {
        Why::Format(e) => format!("does not decode: {e:?}"),
        Why::Differs => "differs from what it must equal".into(),
        Why::Absent => "absent".into(),
        Why::OutOfRange(n) => format!("{n} is out of range"),
        Why::NotPassed(i) => format!("sealed test {i} did not pass"),
        Why::Attest(r) => format!("refused by the attestation check: {r:?}"),
        Why::Unbound => "attached, but no link field binds it".into(),
    }
}

fn kind(k: u8) -> &'static str {
    match k {
        1 => "kind 1, vendor",
        2 => "kind 2, path only",
        3 => "kind 3, developer root",
        // Never "vendor": a local build is shown as what it is.
        4 => "kind 4, local build",
        _ => "an unknown kind",
    }
}

fn note(n: &Note) -> String {
    match n {
        Note::NoTests => "no tests".into(),
        Note::TestFilesNotGiven => "test files not given: the seal root is not recomputed".into(),
        Note::SourceNotGiven => "source not given: the tree hash is not recomputed".into(),
        Note::ElfNotGiven => "ELF not given: its digest is not recomputed".into(),
        Note::InferencesNotGiven(n) => format!("{n} inference records not given"),
        Note::ProofSourcesNotGiven => {
            "Lean sources not given: lean_tree_hash not recomputed".into()
        }
        Note::ProofsNotRechecked => {
            "proofs not re-checked: only their digests were compared".into()
        }
        Note::ExtraAxioms(n) => format!("{n} axioms beyond propext, Classical.choice, Quot.sound"),
        Note::AdmissionKind(k) => format!("admitted as {}", kind(*k)),
        Note::TrailerNotGiven => "trailer not given: its digest is not recomputed".into(),
        Note::RegistryNotCompared => {
            "registry entry not compared: the program may have ended".into()
        }
    }
}

pub fn render(r: &Report) -> String {
    let mut out = String::new();
    for s in &r.steps {
        let status = match &s.status {
            Status::Pass => "pass".to_string(),
            Status::Fail { field, why: w } => {
                format!("FAIL at {}.{field}: {}", s.link.name(), why(w))
            }
            Status::NotReached => "not reached".to_string(),
        };
        let _ = writeln!(out, "{} {:<10} {status}", s.link.kind(), s.link.name());
        for n in &s.notes {
            let _ = writeln!(out, "             {}", note(n));
        }
    }
    let id = r.receipt_id.map_or("none: the receipt does not frame".into(), |i| hex(&i));
    let _ = writeln!(out, "receipt id {id}");
    let _ = writeln!(out, "this shows it happened once, not that it is current (no nonce)");
    out
}

/// The mode the bytes ask for: attachments after link 7 make a bundle.
pub fn mode(bytes: &[u8]) -> Mode {
    match split(bytes) {
        Ok(f) if !f.rest.is_empty() => Mode::Bundle,
        _ => Mode::Receipt,
    }
}

pub fn run(path: &str) -> std::io::Result<bool> {
    let bytes = std::fs::read(path)?;
    let mode = mode(&bytes);
    let report = check(&bytes, mode);
    let what = if mode == Mode::Bundle { "proof bundle" } else { "receipt" };
    print!("{path}: {what}\n{}", render(&report));
    let first = report.first_failure().map(|s| s.link);
    match first {
        None => println!("every step passed"),
        Some(l) => println!(
            "failed at link {} ({}); the steps after it were not reached",
            l.kind(),
            l.name()
        ),
    }
    Ok(report.passed())
}

#[cfg(test)]
#[path = "receipt_tests.rs"]
mod tests;
