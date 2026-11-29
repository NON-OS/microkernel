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

use super::rule::{decide, inside, Is, Refused, Rename};

const F: Option<Is> = Some(Is::File);
const D: Option<Is> = Some(Is::Dir);

#[test]
fn a_free_name_is_taken() {
    assert_eq!(decide("/a", "/b", F, None, false), Ok(Rename::Move));
    assert_eq!(decide("/a", "/b", D, None, false), Ok(Rename::Move));
}

#[test]
fn a_file_replaces_a_file() {
    // The temporary-then-rename write cargo, rustc and git depend on.
    assert_eq!(decide("/t/x.tmp", "/t/x", F, F, false), Ok(Rename::Replace));
}

#[test]
fn a_directory_replaces_only_an_empty_directory() {
    assert_eq!(decide("/a", "/b", D, D, false), Ok(Rename::Replace));
    assert_eq!(decide("/a", "/b", D, D, true), Err(Refused::NotEmpty));
}

#[test]
fn kinds_never_replace_each_other() {
    assert_eq!(decide("/a", "/b", F, D, false), Err(Refused::IsDir));
    assert_eq!(decide("/a", "/b", F, D, true), Err(Refused::IsDir));
    assert_eq!(decide("/a", "/b", D, F, false), Err(Refused::NotDir));
}

#[test]
fn a_missing_name_is_not_found_whatever_the_target() {
    for new_is in [None, F, D] {
        assert_eq!(decide("/a", "/b", None, new_is, false), Err(Refused::NotFound));
    }
}

#[test]
fn the_same_name_changes_nothing() {
    assert_eq!(decide("/a", "/a", F, F, false), Ok(Rename::Nothing));
    assert_eq!(decide("/a", "/a", D, D, true), Ok(Rename::Nothing), "not NotEmpty: it is itself");
}

#[test]
fn a_directory_never_moves_inside_itself() {
    assert_eq!(decide("/a", "/a/b", D, None, false), Err(Refused::Inval));
    assert_eq!(decide("/a", "/a/b/c", D, None, false), Err(Refused::Inval));
    assert_eq!(decide("/a/b", "/a/b/b", D, None, false), Err(Refused::Inval));
}

#[test]
fn a_name_that_only_starts_alike_is_not_inside() {
    assert_eq!(decide("/a", "/ab", D, None, false), Ok(Rename::Move));
    assert_eq!(decide("/a", "/a.old", D, None, false), Ok(Rename::Move));
    assert!(!inside("/ab", "/a") && !inside("/a", "/a") && !inside("/", "/a"));
    assert!(inside("/a/b", "/a") && inside("/a//", "/a"));
}

#[test]
fn a_directory_onto_its_own_ancestor_is_refused_as_not_empty() {
    // /a holds /a/b, so it is not empty.
    assert_eq!(decide("/a/b", "/a", D, D, true), Err(Refused::NotEmpty));
}

#[test]
fn a_file_never_moves_below_its_own_name() {
    // The new path runs through the file as if it were a directory.
    assert_eq!(decide("/a", "/a/b", F, None, false), Err(Refused::NotDir));
    assert_eq!(decide("/a", "/ab", F, None, false), Ok(Rename::Move));
}

#[test]
fn the_root_is_never_renamed_or_replaced() {
    for (old, new) in [("/", "/b"), ("/a", "/"), ("/", "/")] {
        for old_is in [None, F, D] {
            assert_eq!(decide(old, new, old_is, D, true), Err(Refused::Inval), "{old} -> {new}");
        }
    }
}
