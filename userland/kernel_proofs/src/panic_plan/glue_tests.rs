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

//! The panic path's place in the kernel, read from the source: the soft-off
//! read never waits on the ACPI tables' lock, and the panic proof cannot be
//! built into a release. The halt line and the wipe: `panic_stage`.

const PREPARED: &str = include_str!("../../../../src/arch/power/prepared.rs");
const TABLES: &str = include_str!("../../../../src/arch/x86_64/acpi/parser/getters_table.rs");
const INJECTED: &str = include_str!("../../../../src/userspace/init/injected.rs");

fn at(text: &str, needle: &str) -> usize {
    text.find(needle).unwrap_or_else(|| panic!("missing: {needle}"))
}

#[test]
fn the_soft_off_read_tries_the_tables_lock_and_never_takes_it() {
    // The panic path's read, `prepare`; `prepare_waiting` is the ordinary
    // power-off's, whose other CPUs still run when it waits.
    let from = at(PREPARED, "pub(crate) fn prepare() -> Prepared {");
    let to = at(PREPARED, "pub(crate) fn prepare_waiting() -> Prepared {");
    let tried = &PREPARED[from..to];
    assert!(tried.contains("off: prepare_shutdown(try_with_data).ok(),"));
    assert!(tried.contains("fadt: try_with_data(|d| d.fadt).flatten(),"));
    assert!(!tried.replace("try_with_data", "").contains("with_data"), "the panic path waits");
    let panic = include_str!("../../../../src/security/zerostate/panic_wipe.rs");
    assert!(panic.contains("crate::arch::power::prepare();") && !panic.contains("prepare_waiting"));
    let tried = at(TABLES, "pub fn try_with_data<F, R>(f: F) -> Option<R>");
    assert!(TABLES[tried..].contains("TABLES.try_read()?.as_ref().map(|t| f(&t.data))"));
}

#[test]
fn the_panic_proof_refuses_a_production_or_release_build() {
    let guard = "#[cfg(all(\n    feature = \"nonos-panic-proof\",\n    any(feature = \"nonos-production\", feature = \"nonos-release\")\n))]\ncompile_error!(";
    assert!(INJECTED.contains(guard), "the guard is gone or weakened");
    let fault = guard.replace("nonos-panic-proof", "nonos-fault-proof");
    assert!(INJECTED.contains(&fault), "the fault proof's guard is gone or weakened");
    assert!(
        INJECTED.contains("#[cfg(all(feature = \"nonos-fault-proof\", target_arch = \"x86_64\"))]")
    );
    assert!(INJECTED.contains("unsafe { core::arch::asm!(\"ud2\") }"));
}

#[test]
fn the_wipe_keeps_the_window_the_stack_proofs_place() {
    let wipe = include_str!("../../../../src/security/zerostate/panic_wipe.rs");
    assert!(wipe.contains("let stack = stack_keep(sp, KSTACK_SIZE as u64);"));
    assert!(wipe.contains("keep[0] = stack;"));
}
