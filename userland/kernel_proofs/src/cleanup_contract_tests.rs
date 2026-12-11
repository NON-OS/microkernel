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
//! Freeing an address space is sound only when no CPU is on its tables and
//! nothing else touches its frames, which the paging manager cannot see. So
//! cleanup_address_space_keeping is an unsafe fn whose contract says so,
//! and each caller says how it holds it (formal/proof-targets.md, K1).

const API: &str = include_str!("../../../src/memory/paging/manager/api/address_space.rs");
const CLEANUP: &str = include_str!("../../../src/memory/paging/manager/address_space/cleanup.rs");
const RELEASE: &str = include_str!("../../../src/process/address_space/lifecycle/release.rs");
const RELOC: &str = include_str!("../../../src/userspace/capsule_attack/reloc.rs");

fn flat(s: &str) -> String {
    s.split_whitespace().collect()
}

#[test]
fn freeing_a_space_is_unsafe_with_its_contract_stated() {
    let api = flat(API);
    let f = api.find("pubunsafefncleanup_address_space_keeping(").expect("an unsafe fn");
    let doc = &api[..f];
    assert!(doc.rfind("#Safety").is_some_and(|d| doc[d..].contains("NoCPUrunson")));
    assert!(flat(CLEANUP).contains("unsafefnfree_taken(cr3:PhysAddr,keep:&[PhysAddr])"));
    assert!(!flat(CLEANUP).contains("pubfncleanup_address_space_keeping"), "no safe twin");
}

#[test]
fn each_caller_says_how_it_holds_the_contract() {
    for (name, src, why, call) in [
        (
            "release",
            RELEASE,
            "SAFETY:releaserunsoncenoCPUrunsathreadofthegroup",
            "unsafe{crate::memory::paging::manager::cleanup_address_space_keeping(asid,&keep)}",
        ),
        (
            "reloc",
            RELOC,
            "SAFETY:thisfunctionmadethespaceandneverranit",
            "unsafe{cleanup_address_space_keeping(asid,&[])}",
        ),
    ] {
        let s = flat(src);
        let said = s.find(why).expect(name);
        let at = s.find(call).expect(name);
        assert!(said < at, "{name}: the reason comes before the call");
    }
}
