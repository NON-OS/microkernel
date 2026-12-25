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
//! The committed seeds of `acpi_table_gate` (fuzz/seeds/acpi_table_gate),
//! each through the fuzz target's own check: sound tables, then each cut
//! short, grown, with a length that lies, another name or a wrong sum. The
//! gate takes the sound ones and refuses every other for its reason.

use std::path::Path;

use super::gate_check::check;
use super::table_check::{verify, TableError};

fn seeds() -> Vec<(String, Vec<u8>)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/acpi_table_gate");
    let mut all: Vec<_> = std::fs::read_dir(&dir)
        .expect("the seeds")
        .map(|e| {
            let p = e.expect("a seed").path();
            (p.file_name().unwrap().to_string_lossy().into_owned(), std::fs::read(&p).unwrap())
        })
        .collect();
    all.sort();
    all
}

fn sig(name: &str) -> [u8; 4] {
    match name {
        n if n.contains("facs") => *b"FACS",
        n if n.contains("ssdt") => *b"SSDT",
        n if n.contains("apic") => *b"APIC",
        _ => *b"DSDT",
    }
}

#[test]
fn every_seed_passes_the_fuzz_check() {
    let all = seeds();
    assert!(all.len() >= 18, "seeds gone: {}", all.len());
    for (name, bytes) in &all {
        check(bytes);
        let want = match name.split('_').next() {
            Some("sound") => Ok(()),
            Some("wrong") if name.contains("checksum") => Err(TableError::Checksum),
            Some("wrong") => Err(TableError::Signature),
            _ => Err(TableError::Length),
        };
        assert_eq!(verify(bytes, sig(name)), want, "{name}");
    }
}
