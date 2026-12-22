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

//! The stack guard check of spawn_proof (capsule_spawn_proof/src/
//! overflow_verdict.rs): a SIGSEGV end passes only after the thread said its
//! stack was spent, and only a verdict of the child or that end passes.

use crate::overflow_verdict::{verdict, CORRUPTED, INTACT, MARK, RETURNED, SHALLOW, SIGSEGV_END};

#[test]
fn the_guard_fault_ending_the_process_after_the_stack_is_spent_passes() {
    let said = format!("{MARK}\n");
    let ok = verdict(Some(SIGSEGV_END), said.as_bytes()).expect("the guard stopped it");
    assert!(ok.contains("SIGSEGV") && ok.contains("896 KiB"), "{ok}");
    assert!(verdict(Some(INTACT), b"").is_ok(), "a kernel that ends the thread alone");
}

#[test]
fn a_sigsegv_before_the_stack_is_spent_is_a_fault_and_fails() {
    let early = verdict(Some(SIGSEGV_END), b"").unwrap_err();
    assert!(early.contains("not the guard"), "{early}");
    assert!(verdict(Some(SIGSEGV_END), b"spawn_proof overflow:").is_err(), "a cut line");
}

#[test]
fn every_other_end_fails_and_says_which() {
    let said = MARK.as_bytes();
    for (code, word) in [(CORRUPTED, "heap"), (RETURNED, "returned"), (SHALLOW, "before")] {
        assert!(verdict(Some(code), said).unwrap_err().contains(word), "{code}");
    }
    for code in [Some(134), Some(1), Some(0), None] {
        assert!(verdict(code, said).unwrap_err().contains("not with a verdict"), "{code:?}");
    }
}
