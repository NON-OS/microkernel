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

//! The module table hands the rollback record to its rule at any length,
//! an empty one too, and the rule places it before it is read.

const MODULES: &str = include_str!("../../../../src/syscall/microkernel/install_source_modules.rs");

#[test]
fn a_rollback_module_of_any_length_reaches_the_rule() {
    let text: String = MODULES.chars().filter(|c| !c.is_whitespace()).collect();
    let body = &text[text.find("fnwell_formed(").expect("well_formed")..];
    let body = &body[..body.find("_=>true,").expect("its end")];
    assert!(!body.contains("MODULE_KIND_ROLLBACK"), "the rule refuses a wrong length, said");
}

use super::rollback_rule::{place, RollbackRefusal};

#[test]
fn an_empty_or_unmapped_record_is_refused_not_absent() {
    let mapped = |p: u64| (p < 0x1_0000_0000).then_some(p + 0xFFFF_8000_0000_0000);
    assert_eq!(place(0x1000, 24, mapped), Ok(0xFFFF_8000_0000_1000));
    assert_eq!(place(0x1000, 0, mapped), Err(RollbackRefusal::Length), "an empty module");
    assert_eq!(place(0x1000, 23, mapped), Err(RollbackRefusal::Length));
    assert_eq!(place(0x2_0000_0000, 24, mapped), Err(RollbackRefusal::Place), "unmapped");
    assert_eq!(place(0xFFFF_FFF0, 24, mapped), Err(RollbackRefusal::Place), "its end unmapped");
    assert_eq!(place(u64::MAX - 4, 24, mapped), Err(RollbackRefusal::Place), "an end past 2^64");
    let high = |p: u64| (p >= 0x2000).then_some(p);
    assert_eq!(place(0x1FF0, 24, high), Err(RollbackRefusal::Place), "its start unmapped");
}

#[test]
fn the_kernel_looks_the_record_up_whatever_its_size() {
    let flat = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let modules = flat(MODULES);
    assert!(modules.contains("pubfnfind_kind(kind:u64)->Option<Module>{table()?.iter().copied().find(|m|m.kindasu64==kind)}"));
    let api = flat(include_str!("../../../../src/boot/handoff/api/rollback.rs"));
    assert!(api.contains("letm=find_kind(u64::from(MODULE_KIND_ROLLBACK))?;"));
    assert!(api.contains(
        "letvirt=matchplace(m.base,m.size,translate){Ok(v)=>v,Err(e)=>returnSome(Err(e)),};"
    ));
}
