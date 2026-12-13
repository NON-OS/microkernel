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

//! W^X for the user half, bound to the code. Verification proves on the
//! extracted PagePermissions that is_wx_violation holds exactly when a
//! mapping asks for WRITE and EXECUTE (PolicyRefinement.is_wx_violation_iff).
//! These pins carry that to every page table entry the paging manager
//! installs: install_mapping is called from map_page alone, and
//! install_mapping_in_asid from map_page_in_asid and from reprotect_in_asid
//! (MkMprotect), and each caller refuses on is_wx_violation before it
//! installs. A new caller of either installer, or the refusal moved after
//! the install, fails here. The loader's identity map of low memory, live
//! until clear_low_half, is the one W+X mapping and is outside this
//! (docs/kernel/memory-and-paging.md).

use std::path::{Path, PathBuf};

const MAP: &str = include_str!("../../../src/memory/paging/manager/mapping/map.rs");
const MAP_IN_ASID: &str = include_str!("../../../src/memory/paging/manager/mapping/map_in_asid.rs");
const REPROTECT: &str =
    include_str!("../../../src/memory/paging/manager/mapping/reprotect_in_asid.rs");
const MMU_PAGE: &str = include_str!("../../../src/memory/mmu/mmu/mapping/page.rs");
const ADDRESS_SPACE: &str = include_str!("../../../src/process/address_space/ops.rs");

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Every call of `name(` in the kernel's source, as `path:line`, leaving
/// out its definition and comments.
fn calls(name: &str) -> Vec<String> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    let mut found = Vec::new();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        for (i, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if code.contains(&format!("{name}(")) && !code.contains(&format!("fn {name}(")) {
                let rel = f.strip_prefix(&src).unwrap().display().to_string();
                found.push(format!("{rel}:{}", i + 1));
            }
        }
    }
    found.sort();
    found
}

#[test]
fn each_installer_has_one_caller_and_it_is_its_map() {
    let plain = calls("install_mapping");
    assert_eq!(plain.len(), 1, "install_mapping is called from {plain:?}");
    assert!(plain[0].starts_with("memory/paging/manager/mapping/map.rs:"), "{plain:?}");
    let asid = calls("install_mapping_in_asid");
    assert_eq!(asid.len(), 2, "install_mapping_in_asid is called from {asid:?}");
    assert!(asid[0].starts_with("memory/paging/manager/mapping/map_in_asid.rs:"), "{asid:?}");
    assert!(asid[1].starts_with("memory/paging/manager/mapping/reprotect_in_asid.rs:"), "{asid:?}");
}

/// In `src`, the W^X refusal comes before the call of `install`.
fn refuses_before(src: &str, install: &str) {
    let refuse = src.find("if permissions.is_wx_violation() {").expect("the W^X check");
    let err =
        refuse + src[refuse..].find("return Err(PagingError::WXViolation);").expect("refused");
    let installs = src.find(&format!("self.{install}(")).expect("the install");
    assert!(err < installs, "{install}: refused before it installs");
    assert_eq!(src.matches(&format!("self.{install}(")).count(), 1, "{install} once");
}

#[test]
fn each_map_refuses_write_and_execute_before_it_installs() {
    refuses_before(MAP, "install_mapping");
    refuses_before(MAP_IN_ASID, "install_mapping_in_asid");
    refuses_before(REPROTECT, "install_mapping_in_asid");
}

/// The two other writers of page table entries check the same decision
/// before they write: the MMU module's map_single_page and a process
/// address space's map_page.
#[test]
fn the_other_two_page_writers_refuse_write_and_execute_first() {
    let mmu = &MMU_PAGE[MMU_PAGE.find("fn map_single_page(").expect("map_single_page")..];
    let check = mmu.find("if permissions.is_wx_violation() {").expect("its W^X check");
    let err = check + mmu[check..].find("return Err(MmuError::WXViolation);").expect("refused");
    assert!(err < mmu.find("unsafe {").expect("the table walk"), "refused before the walk");
    let ops = &ADDRESS_SPACE[ADDRESS_SPACE.find("pub fn map_page(").expect("map_page")..];
    let check = ops.find("if prot.is_wx_violation() {").expect("its W^X check");
    assert!(
        check < ops.find("let flags = prot.to_pte_flags();").expect("the entry built"),
        "refused first"
    );
}
