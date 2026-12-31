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

//! The index of names beside the entries of the store
//! (`capsule_vfs/src/store/fdtable/lookup.rs`): a lookup answers from it,
//! so every change that adds, removes, moves or renames entries keeps it,
//! and a store of thousands of names, as a build leaves, finds each one
//! and none that is gone. The names one owner may make follow the names the
//! store holds (`budget.rs` owner_share, `budget_size.rs` names_for).

use crate::store::budget_size::{names_for, NAMES_CEIL};
use crate::store::{owner_share, OpenMode, Store, NAMES_PER_OWNER};

/// Four owners, as a build beside three other runs: 1500 names each.
const OWNERS: [u32; 4] = [11, 12, 13, 14];
const EACH: usize = 1500;

fn path(owner: u32, i: usize) -> String {
    format!("/w{owner}/f{i}")
}

/// File `i` of each owner holds `i % 251 + 1` bytes, so a lookup that
/// lands on another entry reads the wrong size.
fn bytes(i: usize) -> u64 {
    (i % 251 + 1) as u64
}

fn built() -> Store {
    let mut s = Store::new();
    for owner in OWNERS {
        s.mkdir(&format!("/w{owner}"), owner).expect("its folder");
        for i in 0..EACH {
            let fd = s.open(&path(owner, i), owner, OpenMode::REPLACE).expect("a name");
            s.write(fd, owner, &vec![b'x'; bytes(i) as usize]).expect("its bytes");
            s.close(fd, owner).expect("closed");
        }
    }
    s
}

fn size(s: &Store, p: &str) -> Option<u64> {
    s.stat(p).ok().map(|(len, _, _, _)| len)
}

#[test]
fn every_name_of_thousands_is_found_where_it_is() {
    let s = built();
    for owner in OWNERS {
        for i in (0..EACH).step_by(7) {
            assert_eq!(size(&s, &path(owner, i)), Some(bytes(i)), "{}", path(owner, i));
        }
        assert!(!s.exists(&path(owner, EACH)), "a name never made");
    }
}

#[test]
fn a_removed_name_is_gone_and_those_after_it_are_still_found() {
    let mut s = built();
    let owner = OWNERS[1];
    for i in (0..EACH).step_by(3) {
        s.unlink(&path(owner, i)).expect("removed");
    }
    for i in 0..EACH {
        let want = (i % 3 != 0).then(|| bytes(i));
        assert_eq!(size(&s, &path(owner, i)), want, "{}", path(owner, i));
    }
    assert_eq!(
        size(&s, &path(OWNERS[3], EACH - 1)),
        Some(bytes(EACH - 1)),
        "the last of another owner"
    );
}

#[test]
fn a_build_that_renames_and_removes_file_by_file_is_not_held_up() {
    let mut s = built();
    let owner = OWNERS[2];
    let started = std::time::Instant::now();
    for i in 0..EACH {
        let new = format!("/w{owner}/g{}", EACH - i);
        s.rename(&path(owner, i), &new).expect("renamed");
        assert_eq!(size(&s, &new), Some(bytes(i)), "{new}");
        assert!(!s.exists(&path(owner, i)), "f{i} under its old name");
    }
    for i in 0..EACH {
        s.unlink(&format!("/w{owner}/g{}", EACH - i)).expect("removed");
        assert_eq!(size(&s, &path(OWNERS[3], i)), Some(bytes(i)), "one after it, moved down");
    }
    let each = started.elapsed() / (2 * EACH as u32);
    println!("a rename or a removal among {} names: {each:?}", OWNERS.len() * EACH);
}

#[test]
fn a_file_replaced_by_a_rename_leaves_one_of_its_name() {
    let mut s = built();
    let owner = OWNERS[0];
    s.rename(&path(owner, 9), &path(owner, 700)).expect("replaced");
    assert_eq!(size(&s, &path(owner, 700)), Some(bytes(9)));
    s.unlink(&path(owner, 700)).expect("removed");
    assert!(!s.exists(&path(owner, 700)) && !s.exists(&path(owner, 9)));
    assert_eq!(size(&s, &path(OWNERS[3], 3)), Some(bytes(3)));
}

#[test]
fn a_renamed_folder_is_found_by_its_new_names_only() {
    let mut s = built();
    let owner = OWNERS[0];
    s.rename(&format!("/w{owner}"), "/moved").expect("renamed");
    for i in (0..EACH).step_by(5) {
        assert_eq!(size(&s, &format!("/moved/f{i}")), Some(bytes(i)), "f{i} moved");
        assert!(!s.exists(&path(owner, i)), "f{i} under its old name");
    }
    let fd = s.open(&path(owner, 0), owner, OpenMode::REPLACE);
    assert!(fd.is_err() || size(&s, &path(owner, 0)) == Some(0), "the old name is free");
}

#[test]
fn a_removed_tree_takes_its_names_and_leaves_the_rest() {
    let mut s = built();
    let gone = OWNERS[2];
    s.rmdir(&format!("/w{gone}"), true).expect("the tree removed");
    for i in (0..EACH).step_by(11) {
        assert!(!s.exists(&path(gone, i)), "{}", path(gone, i));
        assert_eq!(size(&s, &path(OWNERS[3], i)), Some(bytes(i)), "{}", path(OWNERS[3], i));
    }
    let fd = s.open(&path(OWNERS[3], EACH), OWNERS[3], OpenMode::REPLACE).expect("one more");
    s.write(fd, OWNERS[3], b"new").expect("written");
    assert_eq!(size(&s, &path(OWNERS[3], EACH)), Some(3), "added after the removal");
}

#[test]
fn one_owner_may_make_a_quarter_of_the_names_the_store_holds() {
    assert_eq!(NAMES_PER_OWNER, 2048, "the smallest store, 8192 names");
    assert_eq!(owner_share(names_for(1 << 30)), NAMES_CEIL / 4, "a store of 1 GiB");
    assert_eq!(owner_share(names_for(788 << 20)), 25216 / 4, "the 4g class");
    assert_eq!(owner_share(names_for(160 << 20)), NAMES_PER_OWNER, "the floor");
}
