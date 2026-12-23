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

//! The copy of the loader's tables into the pool, read as the kernel files
//! stand: paging init copies before it adopts a root and before the kernel
//! space or the MMU handle names one; the copy is loaded with global
//! translations dropped before any old table is wiped; an old pool table
//! goes back to the pool and a short copy gives back all it took.

const INIT: &str = include_str!("../../../../../src/memory/paging/manager/core/init.rs");
const TAKE: &str = include_str!("../../../../../src/memory/paging/table_takeover.rs");
const ADOPT: &str = include_str!("../../../../../src/arch/x86_64/paging/adopt_root.rs");
const VM: &str =
    include_str!("../../../../../src/kernel_core/init/entry/init_vm_and_protection.rs");

fn flat(s: &str) -> String {
    let code = s.lines().filter(|l| !l.trim_start().starts_with("//"));
    code.collect::<String>().chars().filter(|c| !c.is_whitespace()).collect()
}

fn order(text: &str, steps: &[&str]) {
    let at: Vec<usize> =
        steps.iter().map(|s| text.find(s).unwrap_or_else(|| panic!("{s}"))).collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]), "{steps:?} at {at:?}");
}

#[test]
fn paging_init_copies_before_any_root_is_named() {
    let init = flat(INIT);
    order(
        &init,
        &[
            "letroot=read_root();",
            "#[cfg(all(feature=\"nonos-ro-page-tables\",target_arch=\"x86_64\"))]",
            "table_takeover::adopt(root)}.ok_or(",
            "self.active_page_table=Some(PhysAddr::new(root));",
            "self.create_kernel_address_space()?;",
        ],
    );
    order(&flat(VM), &["init_unified_vm()", "init_mmu()"]);
}

#[test]
fn the_copy_runs_before_an_old_table_is_wiped() {
    let take = flat(TAKE);
    order(&take, &["copy(old,&mutLive,&in_direct_map)", "adopt_root(c.root)", "for&fin&c.old{"]);
    order(&take, &["entry_store::clear(", "table_pool::give(", "phys::free_zeroed("]);
    order(&take, &["Err(taken)=>{", "table_frames::give(", "returnNone;"]);
}

#[test]
fn the_load_drops_global_translations() {
    let adopt = flat(ADOPT);
    assert!(adopt.contains("constPGE:u64=1<<7;"));
    order(&adopt, &["\"movcr3,{r}\"", "\"movcr4,{t}\"", "\"movcr4,{c}\"", "m=in(reg)!PGE,"]);
    assert!(!adopt.contains("nomem"), "an asm the wipe could move across");
}
