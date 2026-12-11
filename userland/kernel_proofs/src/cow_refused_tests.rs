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
//! Copy-on-write shares a frame between address spaces and nothing counts
//! its holders: the CoW fault replaces the shared leaf without releasing it
//! and teardown frees every leaf, so two exits would free the frame twice.
//! Until a share count exists, both map paths refuse a PERM_COW mapping
//! before anything is installed. And a frame zero_frame could not clear is
//! never used as cleared.

const MAP: &str = include_str!("../../../src/memory/paging/manager/mapping/map.rs");
const MAP_ASID: &str = include_str!("../../../src/memory/paging/manager/mapping/map_in_asid.rs");
const ZERO: &str = include_str!("../../../src/memory/frame_alloc/manager/zero.rs");
const ALLOC: &str = include_str!("../../../src/memory/frame_alloc/manager/alloc.rs");

fn flat(s: &str) -> String {
    s.split_whitespace().collect()
}

#[test]
fn a_cow_mapping_is_refused_before_it_is_installed() {
    for (name, src) in [("map", MAP), ("map_in_asid", MAP_ASID)] {
        let f = flat(src);
        let refuse = f.find("ifpermissions.contains(PagePermissions::COW){returnErr(PagingError::PermissionDenied);}");
        let install = f.find("install_mapping").expect("the install");
        assert!(refuse.is_some_and(|r| r < install), "{name}");
    }
}

#[test]
fn a_frame_that_could_not_be_cleared_is_not_handed_out_as_cleared() {
    let z = flat(ZERO);
    assert!(z.contains("#[must_use]pubunsafefnzero_frame(addr:PhysAddr)->bool"));
    assert!(z.contains("returnfalse;"));
    let a = flat(ALLOC);
    assert!(a.contains("ifunsafe{super::zero::zero_frame(frame)}{returnSome(frame);}"));
    assert!(a.contains("let_=deallocate_frame(frame);None"));
}
