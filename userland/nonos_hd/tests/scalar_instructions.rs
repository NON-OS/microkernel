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

//! Inspect the release instructions for the two private scalar operations.
#![cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]

use std::process::Command;

fn conditional_jump(op: &str) -> bool {
    if cfg!(target_arch = "x86_64") {
        return op.starts_with('j') && !matches!(op, "jmp" | "jmpq");
    }
    op.starts_with("b.") || matches!(op, "cbz" | "cbnz" | "tbz" | "tbnz")
}

#[test]
fn scalar_operations_have_no_value_dependent_jump() {
    let source = concat!(env!("CARGO_MANIFEST_DIR"), "/src/bip32/scalar.rs");
    let output = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
        .args([
            "--edition=2021",
            "--crate-type=lib",
            "-Copt-level=3",
            "-Csymbol-mangling-version=v0",
            "--emit=asm",
            source,
            "-o",
            "-",
        ])
        .output()
        .expect("compile the scalar module");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let assembly = String::from_utf8(output.stdout).expect("assembly text");
    for name in ["is_valid_scalar", "add_mod_n"] {
        let mut lines = assembly.lines();
        assert!(lines.any(|s| s.contains(name) && s.ends_with(':')), "{name} missing");
        let mut returned = false;
        for line in lines {
            let Some(op) = line.split_whitespace().next() else { continue };
            if op == ".cfi_endproc" || op.starts_with(".Lfunc_end") || op.starts_with("Lfunc_end") {
                break;
            }
            assert!(!conditional_jump(op), "{name} branches on a scalar: {line}");
            returned |= matches!(op, "ret" | "retq");
        }
        assert!(returned, "{name} has no return instruction");
    }
}
