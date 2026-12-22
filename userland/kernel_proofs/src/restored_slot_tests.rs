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

//! Each CPU has a just-restored flag of its own: the slot is the roster
//! index on every architecture, never a hardware id folded onto the table.

use std::path::Path;

fn code(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src").join(rel);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{rel}: {e}"));
    text.lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .flat_map(|l| l.chars())
        .filter(|c| !c.is_whitespace())
        .collect()
}

#[test]
fn the_restored_flag_is_indexed_by_the_roster_index() {
    for (rel, index) in [
        ("process/context/full/save.rs", "crate::smp::cpu_id()"),
        ("arch/aarch64/context/restored.rs", "crate::arch::aarch64::cpu::cpu_id()"),
        ("arch/riscv64/context/restored.rs", "crate::arch::riscv64::cpu::cpu_id()"),
    ] {
        let src = code(rel);
        let body = format!("fncurrent_cpu_index()->usize{{{index}}}");
        assert!(src.contains(&body), "{rel}: the slot is not the roster index");
        assert!(!src.contains("%MAX_CPUS"), "{rel}: a CPU id is folded onto the table");
    }
}
