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

//! A start refuses a verdict of another image before it makes anything (its
//! reply name or its process), and the kernel loader has no caller but the
//! load every start goes through and the relocation self-test.

use super::measured_tests::{read, SPAWN};
use super::tokens::{followed, renames};

#[test]
fn every_start_refuses_a_verdict_of_another_image_before_it_creates_anything() {
    let asked = "if super::measured_bytes::bound(image, verdict.measurement())?.is_empty() {";
    for (route, first) in [
        ("install.rs", "claim_reply_name("),
        ("local.rs", "create_installing("),
        ("copy.rs", "create_installing_copy("),
    ] {
        let text = read(&format!("{SPAWN}runner/install/{route}"));
        let at = text.find(asked).unwrap_or_else(|| panic!("{route}: no early refusal"));
        assert!(at < text.find(first).expect("the first thing it makes"), "{route}");
    }
}

#[test]
fn the_kernel_loader_has_its_three_callers() {
    let word = "load_elf_entry_into";
    let want = [
        "elf/loader/global.rs".to_string(),
        format!("{SPAWN}runner/install/load_elf_into_pid.rs"),
        "userspace/capsule_attack/reloc.rs".to_string(),
    ];
    assert_eq!(followed(word, |r| r.starts_with('(')), want, "a load past the comparison");
    assert_eq!(followed(word, renames), Vec::<String>::new(), "the loader renamed");
    assert!(read("elf/loader/global.rs").contains("pub fn load_elf_entry_into("));
}
